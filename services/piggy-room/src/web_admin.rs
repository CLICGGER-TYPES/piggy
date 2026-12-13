//! Optional, token-authenticated HTTP administration for the room service.

use std::io::{self, Read};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::connection_io::{ConnectionIo, retry_io};
use crate::server::{ServerConfig, Shared, admin_command};
use crate::token::credential_matches;

const HEADER_LIMIT: usize = 8192;
const BODY_LIMIT: usize = 8192;
const CONNECTION_LIMIT: usize = 32;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const DASHBOARD: &str = include_str!("web_admin.html");

pub(crate) fn bind(cfg: &ServerConfig, tls_available: bool) -> io::Result<Option<TcpListener>> {
    let Some(addr) = cfg.admin_http_listen else {
        return Ok(None);
    };
    if !cfg
        .admin_http_token
        .as_deref()
        .is_some_and(|token| token.len() >= 8 && token.bytes().all(|byte| byte.is_ascii_graphic()))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--admin-http requires --admin-token or PIGGY_ROOM_ADMIN_TOKEN with at least 8 visible ASCII characters",
        ));
    }
    if cfg.admin_http_tls && !tls_available {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "--admin-https requires --tls-cert and --tls-key",
        ));
    }
    let listener = TcpListener::bind(addr)?;
    listener.set_nonblocking(true)?;
    Ok(Some(listener))
}

pub(crate) fn serve(listener: TcpListener, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    let active = Arc::new(AtomicUsize::new(0));
    while !stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((stream, peer)) => {
                let _ = stream.set_nonblocking(false);
                if active.load(Ordering::Relaxed) >= CONNECTION_LIMIT {
                    continue;
                }
                active.fetch_add(1, Ordering::Relaxed);
                let (shared, stop, count) = (shared.clone(), stop.clone(), active.clone());
                let result = thread::Builder::new()
                    .name("piggy-room-web-request".to_string())
                    .spawn(move || {
                        handle_request(stream, peer, &shared, &stop);
                        count.fetch_sub(1, Ordering::Relaxed);
                    });
                if result.is_err() {
                    active.fetch_sub(1, Ordering::Relaxed);
                }
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(5));
            }
            Err(err) => {
                shared.log(&format!("event=admin_http_accept_error error={err}"));
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

fn handle_request(socket: TcpStream, peer: SocketAddr, shared: &Shared, stop: &AtomicBool) {
    let tls = shared.tls.as_ref().filter(|_| shared.cfg.admin_http_tls);
    let Ok(mut stream) = ConnectionIo::new(socket, tls) else {
        return;
    };
    let stopped = || stop.load(Ordering::Acquire);
    if stream
        .handshake(shared.cfg.handshake_timeout, stopped)
        .is_err()
    {
        return;
    }

    let start = Instant::now();
    let mut received = Vec::new();
    let mut chunk = [0u8; 4096];
    let response = (|| {
        let mut header_search = 0;
        let header_end = loop {
            if let Some(end) = received[header_search..]
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
            {
                break header_search + end + 4;
            }
            if received.len() >= HEADER_LIMIT {
                return Err(Response::error(413, "REQUEST_TOO_LARGE"));
            }
            header_search = received.len().saturating_sub(3);
            read_chunk(&mut stream, &mut received, &mut chunk, start, stopped)?;
        };
        if header_end > HEADER_LIMIT {
            return Err(Response::error(413, "REQUEST_TOO_LARGE"));
        }
        let request = RequestHead::parse(&received[..header_end])?;
        let (path, query) = request
            .target
            .split_once('?')
            .unwrap_or((&request.target, ""));
        if request.method == "GET" && path == "/" {
            return Ok(Response {
                status: 200,
                content_type: "text/html; charset=utf-8",
                body: DASHBOARD.to_string(),
            });
        }
        if !path.starts_with("/api/") {
            return Err(Response::error(404, "NOT_FOUND"));
        }
        let expected = shared
            .cfg
            .admin_http_token
            .as_deref()
            .expect("admin token validated at startup");
        if !credential_matches(expected, request.bearer.as_deref().unwrap_or_default()) {
            return Err(Response::error(401, "UNAUTHORIZED"));
        }
        if request.length > BODY_LIMIT {
            return Err(Response::error(413, "REQUEST_TOO_LARGE"));
        }

        let body = if request.method == "POST" {
            let body_end = header_end + request.length;
            while received.len() < body_end {
                read_chunk(&mut stream, &mut received, &mut chunk, start, stopped)?;
            }
            match serde_json::from_slice(&received[header_end..body_end]) {
                Ok(Value::Object(body)) => Some(body),
                _ => return Err(Response::error(400, "BAD_REQUEST")),
            }
        } else {
            None
        };
        route(shared, &request.method, path, query, body, peer)
    })()
    .unwrap_or_else(|response| response);
    response.send(
        &mut stream,
        shared.cfg.write_timeout.min(REQUEST_TIMEOUT),
        stopped,
    );
    stream.close();
}

fn read_chunk(
    stream: &mut ConnectionIo,
    received: &mut Vec<u8>,
    chunk: &mut [u8],
    start: Instant,
    stopped: impl Fn() -> bool,
) -> Result<(), Response> {
    while start.elapsed() < REQUEST_TIMEOUT && !stopped() {
        match stream.read(chunk) {
            Ok(0) => break,
            Ok(n) => {
                received.extend_from_slice(&chunk[..n]);
                return Ok(());
            }
            Err(err) if retry_io(&err) => {}
            Err(_) => break,
        }
    }
    Err(Response::error(400, "INCOMPLETE_REQUEST"))
}

struct RequestHead {
    method: String,
    target: String,
    bearer: Option<String>,
    length: usize,
}

impl RequestHead {
    fn parse(bytes: &[u8]) -> Result<Self, Response> {
        let bad_request = || Response::error(400, "BAD_REQUEST");
        let header = std::str::from_utf8(bytes).map_err(|_| bad_request())?;
        let mut lines = header.split("\r\n");
        let mut first = lines.next().unwrap_or_default().split_ascii_whitespace();
        let method = first.next().ok_or_else(bad_request)?.to_string();
        let target = first
            .next()
            .filter(|path| path.starts_with('/'))
            .ok_or_else(bad_request)?
            .to_string();
        if !matches!(first.next(), Some("HTTP/1.0" | "HTTP/1.1")) || first.next().is_some() {
            return Err(bad_request());
        }
        let mut authorization = None;
        let mut length = None;
        for line in lines.take_while(|line| !line.is_empty()) {
            let (key, value) = line.split_once(':').ok_or_else(bad_request)?;
            if key.is_empty() || key.bytes().any(|b| b.is_ascii_whitespace()) {
                return Err(bad_request());
            }
            if key.eq_ignore_ascii_case("authorization") {
                if authorization.replace(value.trim()).is_some() {
                    return Err(bad_request());
                }
            } else if key.eq_ignore_ascii_case("content-length") {
                if length.is_some() {
                    return Err(bad_request());
                }
                length = Some(value.trim().parse().map_err(|_| bad_request())?);
            } else if key.eq_ignore_ascii_case("transfer-encoding") {
                return Err(bad_request());
            }
        }
        let bearer = authorization.and_then(|value| {
            let (scheme, token) = value.split_once(' ')?;
            scheme
                .eq_ignore_ascii_case("bearer")
                .then(|| token.trim_start().to_string())
        });
        Ok(Self {
            method,
            target,
            bearer,
            length: length.unwrap_or_default(),
        })
    }
}

fn route(
    shared: &Shared,
    method: &str,
    path: &str,
    query: &str,
    body: Option<serde_json::Map<String, Value>>,
    peer: SocketAddr,
) -> Result<Response, Response> {
    let operator = format!("http:{}", peer.ip());
    let result = match (method, path) {
        ("GET", "/api/stats") => {
            let mut stats = shared.health_json();
            stats["tls"] = json!(shared.tls.is_some());
            stats["access_key_required"] = json!(shared.access_key().is_some());
            stats["admin_https"] = json!(shared.cfg.admin_http_tls);
            stats
        }
        ("GET", "/api/rooms") => json!({"ok": true, "rooms": shared.hub.room_views()}),
        ("GET", "/api/bans") => admin_command(shared, &json!({"op": "list-bans"}), &operator),
        ("GET", "/api/whitelist") => admin_command(
            shared,
            &json!({"op": "whitelist", "action": "list"}),
            &operator,
        ),
        ("GET", "/api/audit") => {
            let limit = query
                .split('&')
                .find_map(|param| param.strip_prefix("limit="))
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(100)
                .min(200);
            let entries = shared
                .audit
                .as_ref()
                .map(|audit| audit.tail(limit))
                .transpose()
                .map_err(|_| Response::error(500, "AUDIT_READ_FAILED"))?
                .unwrap_or_default();
            json!({"ok": true, "entries": entries})
        }
        ("POST", "/api/kick" | "/api/ban" | "/api/unban" | "/api/whitelist") => {
            let mut body = body.ok_or_else(|| Response::error(400, "BAD_REQUEST"))?;
            if path == "/api/whitelist"
                && !matches!(
                    body.get("action").and_then(Value::as_str),
                    Some("on" | "off" | "add" | "remove")
                )
            {
                return Err(Response::error(400, "BAD_REQUEST"));
            }
            body.insert("op".to_string(), json!(&path[5..]));
            admin_command(shared, &Value::Object(body), &operator)
        }
        (
            _,
            "/api/stats" | "/api/rooms" | "/api/bans" | "/api/whitelist" | "/api/audit"
            | "/api/kick" | "/api/ban" | "/api/unban",
        ) => {
            return Err(Response::error(405, "METHOD_NOT_ALLOWED"));
        }
        _ => return Err(Response::error(404, "NOT_FOUND")),
    };
    let status = match result["error"].as_str() {
        None => 200,
        Some("NOT_FOUND") => 404,
        Some("AUDIT_DISABLED" | "AUDIT_WRITE_FAILED" | "POLICY_WRITE_FAILED") => 503,
        Some(_) => 400,
    };
    Ok(Response::json(status, &result))
}

struct Response {
    status: u16,
    content_type: &'static str,
    body: String,
}

impl Response {
    fn error(status: u16, code: &str) -> Self {
        Self::json(status, &json!({"ok": false, "error": code}))
    }

    fn json(status: u16, body: &Value) -> Self {
        Self {
            status,
            content_type: "application/json",
            body: body.to_string(),
        }
    }

    fn send(self, stream: &mut ConnectionIo, timeout: Duration, stopped: impl Fn() -> bool) {
        let reason = match self.status {
            200 => "OK",
            400 => "Bad Request",
            401 => "Unauthorized",
            404 => "Not Found",
            405 => "Method Not Allowed",
            413 => "Content Too Large",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        };
        let challenge = if self.status == 401 {
            "WWW-Authenticate: Bearer\r\n"
        } else {
            ""
        };
        let response = format!(
            "HTTP/1.1 {} {reason}\r\nContent-Type: {}\r\nContent-Length: {}\r\n\
             Connection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\n\
             Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\
             {challenge}\r\n{}",
            self.status,
            self.content_type,
            self.body.len(),
            self.body,
        );
        let _ = stream.write_all(response.as_bytes(), timeout, stopped);
    }
}
