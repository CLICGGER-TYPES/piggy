//! TCP server runtime for protocol v1.
//!
//! One acceptor thread plus one thread per connection. Inbound frames are
//! rate limited per connection; room mutations go through [`crate::hub::Hub`];
//! bounded outbound queues leave all stream I/O to each connection's thread.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::discovery::{DISCOVERY_FORMAT, DISCOVERY_VERSION, DiscoveryPacket, parse_query};

use serde_json::{Value, json};

use crate::audit::{AuditEntry, AuditLog};
use crate::connection_io::{self, ConnectionIo, retry_io};
use crate::hub::{EventKind, Hub, HubConfig, HubEvent, LoadReport, now_ms};
use crate::limiter::RateLimiter;
use crate::policy::{BanRequest, BanScope, Policy, TargetIds};
use crate::protocol::{self, ErrorCode, MAX_FRAME_BYTES, PROTOCOL, Reply, Request, RoomError};
use crate::store::Store;
use crate::{SERVICE_NAME, SERVICE_VERSION, token, web_admin};

/// Default loopback port for local play and integration evidence.
pub const DEFAULT_LISTEN_PORT: u16 = 47824;

/// Nonblocking accept poll interval.
const ACCEPT_POLL: Duration = Duration::from_millis(5);

/// A connection may send this many bad frames before it is closed.
const MAX_MALFORMED_FRAMES: u8 = 3;

/// Sliding window for duplicate request ids.
const SEEN_ID_WINDOW: usize = 64;

const OUTBOUND_LIMIT: usize = 64;
const OPEN: u8 = 0;
const OVERLOADED: u8 = 1;
const KICKED: u8 = 2;

#[derive(Clone)]
pub struct ServerConfig {
    pub listen: SocketAddr,
    pub hub: HubConfig,
    /// Persisted state file; `None` keeps the service in-memory.
    pub state_file: Option<PathBuf>,
    /// Loopback HTTP `/health` listener; `None` disables it.
    pub health_listen: Option<SocketAddr>,
    pub tls_cert: Option<PathBuf>,
    pub tls_key: Option<PathBuf>,
    pub access_key: Option<String>,
    pub admin_http_listen: Option<SocketAddr>,
    pub admin_http_token: Option<String>,
    pub admin_http_tls: bool,
    /// Local Unix admin socket; `None` disables it.
    pub admin_socket: Option<PathBuf>,
    /// Persisted bans/whitelist; `None` keeps policy in memory.
    pub admin_policy_file: Option<PathBuf>,
    /// Append-only audit log; mutations are refused when unset/unwritable.
    pub audit_log: Option<PathBuf>,
    /// UDP LAN discovery port; `None` disables advertisements/listening.
    pub discovery_port: Option<u16>,
    /// IP advertised to LAN clients; `None` auto-detects.
    pub advertise_addr: Option<IpAddr>,
    pub discovery_interval_ms: u64,
    pub max_connections: usize,
    pub idle_timeout: Duration,
    pub handshake_timeout: Duration,
    pub write_timeout: Duration,
    pub rate_capacity: u32,
    pub rate_refill_per_sec: u32,
    /// Print one line per lifecycle event to stdout.
    pub log: bool,
}

impl std::fmt::Debug for ServerConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServerConfig")
            .field("listen", &self.listen)
            .field("hub", &self.hub)
            .field("tls_cert", &self.tls_cert)
            .field("admin_http_listen", &self.admin_http_listen)
            .field("admin_http_tls", &self.admin_http_tls)
            .finish_non_exhaustive()
    }
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen: SocketAddr::from(([127, 0, 0, 1], DEFAULT_LISTEN_PORT)),
            hub: HubConfig::default(),
            state_file: None,
            health_listen: None,
            tls_cert: None,
            tls_key: None,
            access_key: None,
            admin_http_listen: None,
            admin_http_token: None,
            admin_http_tls: false,
            admin_socket: None,
            admin_policy_file: None,
            audit_log: None,
            discovery_port: None,
            advertise_addr: None,
            discovery_interval_ms: 2_000,
            max_connections: 512,
            idle_timeout: Duration::from_secs(90),
            handshake_timeout: Duration::from_secs(10),
            write_timeout: Duration::from_secs(10),
            rate_capacity: 20,
            rate_refill_per_sec: 10,
            log: true,
        }
    }
}

#[derive(Clone)]
struct Outbound {
    frames: SyncSender<Vec<u8>>,
    status: Arc<AtomicU8>,
}

impl Outbound {
    fn send(&self, frame: Vec<u8>) {
        if self.status.load(Ordering::Acquire) == OPEN
            && let Err(TrySendError::Full(_)) = self.frames.try_send(frame)
        {
            let _ =
                self.status
                    .compare_exchange(OPEN, OVERLOADED, Ordering::AcqRel, Ordering::Acquire);
        }
    }
}

pub(crate) struct Shared {
    pub(crate) cfg: ServerConfig,
    pub(crate) hub: Hub,
    pub(crate) tls: Option<Arc<rustls::ServerConfig>>,
    writers: Mutex<HashMap<u64, Outbound>>,
    // Order hub transitions and their queue inserts consistently across connections.
    transitions: Mutex<()>,
    connections: AtomicUsize,
    next_conn: AtomicU64,
    started_at: Instant,
    last_persist_error: Mutex<Option<String>>,
    pub(crate) audit: Option<AuditLog>,
    #[cfg(unix)]
    admin_identity: String,
    admin_policy_file: Option<PathBuf>,
    game_addr: SocketAddr,
    discovery_instance: String,
    embedded: bool,
    log: bool,
}

impl Shared {
    pub(crate) fn log(&self, message: &str) {
        if self.log {
            println!("ts={} level=info {}", now_ms(), message);
            let _ = io::stdout().flush();
        }
    }

    fn warn(&self, message: &str) {
        if self.log {
            println!("ts={} level=warn {}", now_ms(), message);
            let _ = io::stdout().flush();
        }
    }

    fn uptime_ms(&self) -> u64 {
        self.started_at.elapsed().as_millis().min(u64::MAX as u128) as u64
    }

    pub(crate) fn health_json(&self) -> Value {
        let stats = self.hub.stats();
        let persistence = self.hub.persistence();
        let unhealthy = persistence.last_save_error.is_some();
        let degraded = persistence.load_status == "recovered_corrupt";
        let status = if unhealthy {
            "unhealthy"
        } else if degraded {
            "degraded"
        } else {
            "ok"
        };
        let policy = self.hub.policy().snapshot();
        json!({
            "ok": !unhealthy,
            "status": status,
            "service": SERVICE_NAME,
            "version": SERVICE_VERSION,
            "uptime_ms": self.uptime_ms(),
            "rooms": stats.rooms,
            "players": stats.players,
            "connections": self.connections.load(Ordering::SeqCst),
            "persistence": persistence,
            "policy": {
                "bans": policy.bans.len(),
                "whitelist_enabled": policy.whitelist_enabled,
                "whitelist": policy.whitelist.len(),
            },
        })
    }

    pub(crate) fn access_key(&self) -> Option<&str> {
        self.cfg.access_key.as_deref().filter(|key| !key.is_empty())
    }

    fn check_persist_change(&self) {
        let current = self.hub.persistence().last_save_error;
        let mut previous = self
            .last_persist_error
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        if *previous == current {
            return;
        }
        match &current {
            Some(error) => self.warn(&format!("event=persist_error error={}", sanitize(error))),
            None if previous.is_some() => self.log("event=persist_recovered"),
            None => {}
        }
        *previous = current;
    }
}

/// Bound server, ready to run.
pub struct Server {
    listener: TcpListener,
    health_listener: Option<TcpListener>,
    web_admin_listener: Option<TcpListener>,
    #[cfg(unix)]
    admin_listener: Option<UnixListener>,
    admin_path: Option<PathBuf>,
    discovery_listener: Option<UdpSocket>,
    discovery_addr: Option<SocketAddr>,
    shared: Arc<Shared>,
}

impl Server {
    pub fn bind(cfg: ServerConfig) -> io::Result<Self> {
        Self::bind_inner(cfg, false)
    }

    fn bind_inner(cfg: ServerConfig, embedded: bool) -> io::Result<Self> {
        #[cfg(not(unix))]
        if cfg.admin_socket.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Unix admin sockets are unavailable, use --admin-http instead",
            ));
        }
        let tls = match (&cfg.tls_cert, &cfg.tls_key) {
            (Some(cert), Some(key)) => Some(connection_io::tls_config(cert, key)?),
            (None, None) => None,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "--tls-cert and --tls-key must be supplied together",
                ));
            }
        };
        let web_admin_listener = web_admin::bind(&cfg, tls.is_some())?;
        let listener = TcpListener::bind(cfg.listen)?;
        listener.set_nonblocking(true)?;

        let health_listener = match cfg.health_listen {
            Some(addr) => {
                let listener = TcpListener::bind(addr)?;
                listener.set_nonblocking(true)?;
                Some(listener)
            }
            None => None,
        };

        let log = cfg.log;
        let store = cfg.state_file.clone().map(Store::new);
        let state_file = cfg.state_file.clone();
        let policy_file = cfg.admin_policy_file.clone();
        let (policy, policy_report) = Policy::open(policy_file.clone(), now_ms())?;
        let (hub, report) =
            Hub::open_with_policy(cfg.hub.clone(), store, Arc::clone(&policy), now_ms())?;
        let audit = cfg.audit_log.clone().map(AuditLog::new);
        #[cfg(unix)]
        let admin_identity = cfg
            .admin_socket
            .as_ref()
            .map(|path| format!("unix:{}", path.display()))
            .unwrap_or_else(|| "unix:-".to_string());

        #[cfg(unix)]
        let admin_listener = match &cfg.admin_socket {
            Some(path) => Some(bind_admin_socket(path)?),
            None => None,
        };
        let admin_path = cfg.admin_socket.clone();
        let discovery_listener = match cfg.discovery_port {
            Some(port) => {
                // Multiple pets on one machine must all receive broadcast queries.
                let socket =
                    socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::DGRAM, None)?;
                socket.set_reuse_address(true)?;
                socket.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into())?;
                let socket = UdpSocket::from(socket);
                socket.set_broadcast(true)?;
                socket.set_nonblocking(true)?;
                Some(socket)
            }
            None => None,
        };
        let discovery_addr = discovery_listener
            .as_ref()
            .map(|socket| socket.local_addr())
            .transpose()?;
        let game_addr = listener.local_addr()?;
        let mut instance = [0u8; 4];
        let _ = getrandom::getrandom(&mut instance);
        let discovery_instance = instance
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        let shared = Arc::new(Shared {
            writers: Mutex::new(HashMap::new()),
            transitions: Mutex::new(()),
            tls,
            connections: AtomicUsize::new(0),
            next_conn: AtomicU64::new(0),
            started_at: Instant::now(),
            last_persist_error: Mutex::new(None),
            audit,
            #[cfg(unix)]
            admin_identity,
            admin_policy_file: policy_file,
            game_addr,
            discovery_instance,
            embedded,
            hub,
            cfg,
            log,
        });
        let server = Self {
            listener,
            health_listener,
            web_admin_listener,
            #[cfg(unix)]
            admin_listener,
            admin_path,
            discovery_listener,
            discovery_addr,
            shared,
        };

        if server.shared.log {
            let listen = server.local_addr()?;
            println!(
                "ts={} level=info event=start service={} version={} listen={} max_connections={} max_rooms={} max_players={}",
                now_ms(),
                SERVICE_NAME,
                SERVICE_VERSION,
                listen,
                server.shared.cfg.max_connections,
                server.shared.cfg.hub.max_rooms,
                server.shared.cfg.hub.max_players,
            );
            log_load_report(&server.shared, state_file.as_deref(), &report);
            if let Some(addr) = server.health_local_addr()? {
                server
                    .shared
                    .log(&format!("event=health_listen addr={addr}"));
            }
            if let Some(path) = &server.admin_path {
                server
                    .shared
                    .log(&format!("event=admin_socket path={}", path.display()));
            }
            if let Some(addr) = server.admin_http_local_addr()? {
                server.shared.log(&format!(
                    "event=admin_http_listen addr={addr} tls={}",
                    server.shared.cfg.admin_http_tls
                ));
            }
            if let Some(path) = &server.shared.admin_policy_file {
                server.shared.log(&format!(
                    "event=admin_policy path={} load={} bans={} whitelist={} whitelist_enabled={}",
                    path.display(),
                    policy_report.status,
                    policy_report.bans,
                    policy_report.whitelist,
                    policy_report.whitelist_enabled
                ));
                if let Some(backup) = &policy_report.backup {
                    server.shared.warn(&format!(
                        "event=admin_policy_corrupt backup={} reason={}",
                        backup,
                        sanitize(policy_report.reason.as_deref().unwrap_or("-"))
                    ));
                }
            }
            if let Some(audit) = &server.shared.audit {
                server
                    .shared
                    .log(&format!("event=audit_log path={}", audit.path().display()));
            }
            if let Some(addr) = server.discovery_addr {
                server.shared.log(&format!(
                    "event=discovery addr={addr} game_port={} advertise={}",
                    server.shared.game_addr.port(),
                    server
                        .shared
                        .cfg
                        .advertise_addr
                        .map(|ip| ip.to_string())
                        .unwrap_or_else(|| "auto".to_string())
                ));
            }
            let _ = io::stdout().flush();
        }

        Ok(server)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn health_local_addr(&self) -> io::Result<Option<SocketAddr>> {
        self.health_listener
            .as_ref()
            .map(|listener| listener.local_addr())
            .transpose()
    }

    pub fn admin_path(&self) -> Option<&std::path::Path> {
        self.admin_path.as_deref()
    }

    pub fn admin_http_local_addr(&self) -> io::Result<Option<SocketAddr>> {
        self.web_admin_listener
            .as_ref()
            .map(TcpListener::local_addr)
            .transpose()
    }

    pub fn discovery_addr(&self) -> Option<SocketAddr> {
        self.discovery_addr
    }

    /// Accept until `stop` flips (or forever when `stop` is `None`).
    pub fn run(mut self, stop: Option<Arc<AtomicBool>>) -> io::Result<()> {
        let stop = stop.unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        let mut listeners = Vec::new();

        if let Some(listener) = self.health_listener.take() {
            let shared = Arc::clone(&self.shared);
            let flag = Arc::clone(&stop);
            listeners.push(
                thread::Builder::new()
                    .name("piggy-room-health".to_string())
                    .spawn(move || serve_health(listener, shared, flag))?,
            );
        }
        #[cfg(unix)]
        if let Some(listener) = self.admin_listener.take() {
            let shared = Arc::clone(&self.shared);
            let flag = Arc::clone(&stop);
            listeners.push(
                thread::Builder::new()
                    .name("piggy-room-admin".to_string())
                    .spawn(move || serve_admin(listener, shared, flag))?,
            );
        }
        if let Some(listener) = self.web_admin_listener.take() {
            let shared = Arc::clone(&self.shared);
            let flag = Arc::clone(&stop);
            listeners.push(
                thread::Builder::new()
                    .name("piggy-room-web-admin".to_string())
                    .spawn(move || web_admin::serve(listener, shared, flag))?,
            );
        }
        if let Some(socket) = self.discovery_listener.take() {
            let shared = Arc::clone(&self.shared);
            let flag = Arc::clone(&stop);
            listeners.push(
                thread::Builder::new()
                    .name("piggy-room-discovery".to_string())
                    .spawn(move || serve_discovery(socket, shared, flag))?,
            );
        }

        let mut workers: Vec<JoinHandle<()>> = Vec::new();
        loop {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            match self.listener.accept() {
                Ok((stream, peer)) => {
                    workers.retain(|worker| !worker.is_finished());
                    workers.extend(self.accept(stream, peer, &stop));
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => thread::sleep(ACCEPT_POLL),
                Err(err) => {
                    self.shared.log(&format!("event=accept_error error={err}"));
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
        for handle in workers.into_iter().chain(listeners) {
            let _ = handle.join();
        }
        Ok(())
    }

    fn accept(
        &self,
        stream: TcpStream,
        peer: SocketAddr,
        stop: &Arc<AtomicBool>,
    ) -> Option<JoinHandle<()>> {
        let current = self.shared.connections.fetch_add(1, Ordering::SeqCst);
        if current >= self.shared.cfg.max_connections {
            self.shared.connections.fetch_sub(1, Ordering::SeqCst);
            self.shared.log(&format!(
                "event=connection_rejected peer={peer} reason=CONNECTION_LIMIT"
            ));
            if self.shared.tls.is_none() {
                reject_connection(&stream);
            }
            return None;
        }

        let conn_id = self.shared.next_conn.fetch_add(1, Ordering::SeqCst) + 1;
        let shared = Arc::clone(&self.shared);
        let stop = Arc::clone(stop);
        let result = thread::Builder::new()
            .name(format!("piggy-room-conn-{conn_id}"))
            .spawn(move || {
                handle_connection(stream, peer, conn_id, shared, stop);
            });
        if result.is_err() {
            self.shared.connections.fetch_sub(1, Ordering::SeqCst);
            self.shared
                .log("event=connection_error reason=spawn_failed");
        }
        result.ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(path) = &self.admin_path {
            let _ = fs::remove_file(path);
        }
    }
}

/// Server running on a background thread (used by tests and embedders).
pub struct RunningServer {
    pub addr: SocketAddr,
    pub health_addr: Option<SocketAddr>,
    pub admin_http_addr: Option<SocketAddr>,
    pub admin_path: Option<PathBuf>,
    pub discovery_addr: Option<SocketAddr>,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl RunningServer {
    pub fn start(cfg: ServerConfig) -> io::Result<Self> {
        Self::spawn(Server::bind(cfg)?)
    }

    fn spawn(server: Server) -> io::Result<Self> {
        let addr = server.local_addr()?;
        let health_addr = server.health_local_addr()?;
        let admin_http_addr = server.admin_http_local_addr()?;
        let admin_path = server.admin_path().map(|path| path.to_path_buf());
        let discovery_addr = server.discovery_addr();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let handle = thread::Builder::new()
            .name("piggy-room-accept".to_string())
            .spawn(move || {
                let _ = server.run(Some(flag));
            })?;
        Ok(Self {
            addr,
            health_addr,
            admin_http_addr,
            admin_path,
            discovery_addr,
            stop,
            handle: Some(handle),
        })
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if let Some(path) = &self.admin_path {
            let _ = fs::remove_file(path);
        }
    }
}

fn reject_connection(stream: &TcpStream) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let line = Reply::error(None, RoomError::new(ErrorCode::ConnectionLimit)).to_line();
    let mut stream = stream;
    let _ = stream.write_all(&line);
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Both);
}

fn log_load_report(shared: &Shared, state_file: Option<&std::path::Path>, report: &LoadReport) {
    let Some(path) = state_file else {
        shared.log("event=persist disabled");
        return;
    };
    shared.log(&format!(
        "event=persist state_file={} load={} rooms={} players={}",
        path.display(),
        report.status,
        report.rooms,
        report.players
    ));
    if let Some(backup) = &report.backup {
        shared.warn(&format!(
            "event=state_corrupt backup={} reason={}",
            backup,
            sanitize(report.reason.as_deref().unwrap_or("-"))
        ));
    }
}

#[cfg(unix)]
fn bind_admin_socket(path: &std::path::Path) -> io::Result<UnixListener> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    if path.exists() {
        match UnixStream::connect(path) {
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    format!("admin socket {} is already in use", path.display()),
                ));
            }
            Err(_) => {
                // Stale socket left by a previous run.
                fs::remove_file(path)?;
            }
        }
    }
    let listener = UnixListener::bind(path)?;
    listener.set_nonblocking(true)?;
    if let Err(err) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
        drop(listener);
        let _ = fs::remove_file(path);
        return Err(err);
    }
    Ok(listener)
}

fn serve_health(listener: TcpListener, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        match listener.accept() {
            Ok((stream, _peer)) => {
                let _ = stream.set_nonblocking(false);
                let shared = Arc::clone(&shared);
                let _ = thread::Builder::new()
                    .name("piggy-room-health-conn".to_string())
                    .spawn(move || handle_health(stream, shared));
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => thread::sleep(ACCEPT_POLL),
            Err(err) => {
                shared.log(&format!("event=health_accept_error error={err}"));
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

const HEALTH_REQUEST_LIMIT: usize = 4096;

fn handle_health(stream: TcpStream, shared: Arc<Shared>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let mut writer = match stream.try_clone() {
        Ok(clone) => clone,
        Err(_) => return,
    };
    let mut reader = BufReader::new(stream);
    let mut first_line = String::new();
    let mut total = 0usize;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if total > HEALTH_REQUEST_LIMIT {
                    http_json(
                        &mut writer,
                        400,
                        "Bad Request",
                        &json!({"ok": false, "error": "REQUEST_TOO_LARGE"}),
                    );
                    return;
                }
                if first_line.is_empty() {
                    first_line = line.trim_end().to_string();
                }
                if line == "\r\n" || line == "\n" {
                    break;
                }
            }
            Err(_) => return,
        }
    }

    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    if method != "GET" {
        http_json(
            &mut writer,
            405,
            "Method Not Allowed",
            &json!({"ok": false, "error": "METHOD_NOT_ALLOWED"}),
        );
        return;
    }
    if path.split('?').next() != Some("/health") {
        http_json(
            &mut writer,
            404,
            "Not Found",
            &json!({"ok": false, "error": "NOT_FOUND"}),
        );
        return;
    }
    let body = shared.health_json();
    if body["ok"] == true {
        http_json(&mut writer, 200, "OK", &body);
    } else {
        http_json(&mut writer, 503, "Service Unavailable", &body);
    }
}

fn http_json(stream: &mut TcpStream, code: u16, reason: &str, body: &Value) {
    let text = serde_json::to_string(body).unwrap_or_else(|_| "{\"ok\":false}".to_string());
    let response = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n{}",
        text.len(),
        text
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    let _ = stream.shutdown(Shutdown::Both);
}

#[cfg(unix)]
fn serve_admin(listener: UnixListener, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        match listener.accept() {
            Ok((stream, _peer)) => {
                let _ = stream.set_nonblocking(false);
                let shared = Arc::clone(&shared);
                let _ = thread::Builder::new()
                    .name("piggy-room-admin-conn".to_string())
                    .spawn(move || handle_admin(stream, shared));
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => thread::sleep(ACCEPT_POLL),
            Err(err) => {
                shared.log(&format!("event=admin_accept_error error={err}"));
                thread::sleep(Duration::from_millis(50));
            }
        }
    }
}

#[cfg(unix)]
fn handle_admin(stream: UnixStream, shared: Arc<Shared>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    let mut writer = match stream.try_clone() {
        Ok(clone) => clone,
        Err(_) => return,
    };
    let mut reader = BufReader::new(stream);
    const ADMIN_LINE_LIMIT: usize = 4096;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line.len() > ADMIN_LINE_LIMIT {
                    let reply = json!({"ok": false, "error": "REQUEST_TOO_LARGE"});
                    let _ = send_json_line(&mut writer, &reply);
                    break;
                }
                let reply = match serde_json::from_str::<Value>(line.trim_end()) {
                    Ok(value) => admin_command(&shared, &value, &shared.admin_identity),
                    Err(_) => json!({"ok": false, "error": "BAD_REQUEST"}),
                };
                if send_json_line(&mut writer, &reply).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let _ = writer.shutdown(Shutdown::Both);
}

#[cfg(unix)]
fn send_json_line(writer: &mut UnixStream, value: &Value) -> io::Result<()> {
    let mut line =
        serde_json::to_vec(value).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    line.push(b'\n');
    writer.write_all(&line)?;
    writer.flush()
}

fn discovery_packet(shared: &Shared, advertise: IpAddr) -> DiscoveryPacket {
    let rooms = shared.hub.room_ads();
    DiscoveryPacket {
        format: DISCOVERY_FORMAT.to_string(),
        version: DISCOVERY_VERSION,
        service: SERVICE_NAME.to_string(),
        server_version: SERVICE_VERSION.to_string(),
        instance: shared.discovery_instance.clone(),
        addr: advertise.to_string(),
        port: shared.game_addr.port(),
        tls: shared.tls.is_some(),
        rooms,
        sent_at_ms: now_ms(),
    }
}

fn detect_lan_ip() -> IpAddr {
    UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .and_then(|socket| {
            socket.connect((Ipv4Addr::new(8, 8, 8, 8), 80))?;
            socket.local_addr()
        })
        .map(|addr| addr.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

fn serve_discovery(socket: UdpSocket, shared: Arc<Shared>, stop: Arc<AtomicBool>) {
    let advertise = shared.cfg.advertise_addr.unwrap_or_else(detect_lan_ip);
    let interval = Duration::from_millis(shared.cfg.discovery_interval_ms.max(200));
    let broadcast_port = socket
        .local_addr()
        .map(|addr| addr.port())
        .unwrap_or(crate::discovery::DEFAULT_DISCOVERY_PORT);
    let mut last_broadcast = Instant::now() - interval;
    let mut buffer = [0u8; 2048];
    while !stop.load(Ordering::SeqCst) {
        if last_broadcast.elapsed() >= interval {
            let packet = discovery_packet(&shared, advertise);
            let _ = socket.send_to(
                &packet.to_bytes(),
                SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), broadcast_port),
            );
            last_broadcast = Instant::now();
        }
        match socket.recv_from(&mut buffer) {
            Ok((size, source)) => {
                if parse_query(&buffer[..size]).is_some() {
                    let packet = discovery_packet(&shared, advertise);
                    let _ = socket.send_to(&packet.to_bytes(), source);
                }
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(err) => {
                shared.log(&format!("event=discovery_error error={err}"));
                thread::sleep(Duration::from_millis(200));
            }
        }
    }
}

pub(crate) fn admin_command(shared: &Shared, value: &Value, operator: &str) -> Value {
    let _transition = shared
        .transitions
        .lock()
        .unwrap_or_else(|err| err.into_inner());
    let op = value.get("op").and_then(Value::as_str);
    match op {
        Some("ping") => json!({
            "ok": true,
            "pong": true,
            "now_ms": now_ms(),
            "service": SERVICE_NAME,
            "version": SERVICE_VERSION,
        }),
        Some("stats") => shared.health_json(),
        Some("dump") => json!({
            "ok": true,
            "now_ms": now_ms(),
            "state": shared.hub.dump(now_ms()),
        }),
        Some("kick") => admin_kick(shared, value, operator),
        Some("ban") => admin_ban(shared, value, operator),
        Some("unban") => admin_unban(shared, value, operator),
        Some("list-bans") => admin_list_bans(shared),
        Some("whitelist") => admin_whitelist(shared, value, operator),
        Some(other) => json!({"ok": false, "error": "UNKNOWN_COMMAND", "op": other}),
        None => json!({"ok": false, "error": "BAD_REQUEST"}),
    }
}

fn admin_fail(code: &str) -> Value {
    json!({"ok": false, "error": code})
}

fn admin_fail_detail(code: &str, detail: impl Into<String>) -> Value {
    json!({"ok": false, "error": code, "detail": detail.into()})
}

fn admin_string<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn require_audit(shared: &Shared) -> Result<&AuditLog, Value> {
    shared
        .audit
        .as_ref()
        .ok_or_else(|| admin_fail("AUDIT_DISABLED"))
}

fn audit_entry(operator: &str, action: &str, target: Value) -> AuditEntry {
    AuditEntry {
        ts_ms: now_ms(),
        operator: operator.to_string(),
        action: action.to_string(),
        target,
        result: "ok".to_string(),
        detail: None,
    }
}

fn kick_connection(shared: &Shared, conn_id: u64) -> bool {
    let writers = shared.writers.lock().unwrap_or_else(|err| err.into_inner());
    let Some(writer) = writers.get(&conn_id) else {
        return false;
    };
    writer.status.store(KICKED, Ordering::Release);
    true
}

fn admin_kick(shared: &Shared, value: &Value, operator: &str) -> Value {
    let Some(room) = admin_string(value, "room") else {
        return admin_fail("BAD_REQUEST");
    };
    let Some(player) = admin_string(value, "player") else {
        return admin_fail("BAD_REQUEST");
    };
    let Some(found) = shared
        .hub
        .find_players(Some(room), player)
        .into_iter()
        .next()
    else {
        return admin_fail("NOT_FOUND");
    };
    let Ok(audit) = require_audit(shared) else {
        return admin_fail("AUDIT_DISABLED");
    };
    let entry = audit_entry(
        operator,
        "kick",
        json!({
            "room": found.room,
            "player_id": found.player_id,
            "name": found.name,
            "ip": found.ip,
        }),
    );
    if let Err(err) = audit.append(&entry) {
        return admin_fail_detail("AUDIT_WRITE_FAILED", err.to_string());
    }
    match shared.hub.kick(&found.room, &found.player_id, now_ms()) {
        Ok(outcome) => {
            let sent = kick_connection(shared, outcome.conn_id);
            broadcast(shared, outcome.events, 0);
            json!({
                "ok": true,
                "action": "kick",
                "room": outcome.room,
                "player_id": outcome.player_id,
                "name": outcome.name,
                "room_closed": outcome.room_closed,
                "kicked_connection": sent,
            })
        }
        Err(err) => admin_fail_detail(err.code, err.message),
    }
}

fn parse_scope(value: &Value) -> Result<BanScope, Value> {
    match admin_string(value, "scope").unwrap_or("global") {
        "global" => Ok(BanScope::Global),
        "room" => {
            let Some(room) = admin_string(value, "room") else {
                return Err(admin_fail("BAD_REQUEST"));
            };
            let Some(code) = crate::room_code::normalize(room) else {
                return Err(admin_fail("BAD_REQUEST"));
            };
            Ok(BanScope::Room { code })
        }
        _ => Err(admin_fail("BAD_REQUEST")),
    }
}

fn target_ids(shared: &Shared, scope: &BanScope, player: &str, include_ip: bool) -> TargetIds {
    if IpAddr::from_str(player).is_ok() {
        return TargetIds {
            ip: Some(player.to_string()),
            ..TargetIds::default()
        };
    }
    let room_filter = match scope {
        BanScope::Global => None,
        BanScope::Room { code } => Some(code.as_str()),
    };
    if let Some(found) = shared
        .hub
        .find_players(room_filter, player)
        .into_iter()
        .next()
    {
        return TargetIds {
            player_id: Some(found.player_id),
            name: Some(found.name),
            ip: if include_ip { Some(found.ip) } else { None },
        };
    }
    if player.len() == 8 && player.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        TargetIds {
            player_id: Some(player.to_string()),
            ..TargetIds::default()
        }
    } else {
        TargetIds {
            name: Some(player.to_string()),
            ..TargetIds::default()
        }
    }
}

fn admin_ban(shared: &Shared, value: &Value, operator: &str) -> Value {
    let Some(player) = admin_string(value, "player") else {
        return admin_fail("BAD_REQUEST");
    };
    let scope = match parse_scope(value) {
        Ok(scope) => scope,
        Err(reply) => return reply,
    };
    let duration_ms = value
        .get("duration_ms")
        .and_then(Value::as_i64)
        .or_else(|| {
            value
                .get("duration_secs")
                .and_then(Value::as_i64)
                .map(|seconds| seconds.saturating_mul(1000))
        });
    let target = target_ids(shared, &scope, player, false);
    let Ok(audit) = require_audit(shared) else {
        return admin_fail("AUDIT_DISABLED");
    };
    let request = BanRequest {
        scope: scope.clone(),
        target,
        duration_ms,
    };
    let ban = match shared.hub.policy().ban(request, operator, audit, now_ms()) {
        Ok(ban) => ban,
        Err(err) => return err.to_json(),
    };

    let room_filter = match &scope {
        BanScope::Global => None,
        BanScope::Room { code } => Some(code.as_str()),
    };
    let matches = shared.hub.find_players(room_filter, player);
    let mut kicked = 0usize;
    for found in matches {
        if let Ok(outcome) = shared.hub.kick(&found.room, &found.player_id, now_ms()) {
            kicked += 1;
            kick_connection(shared, outcome.conn_id);
            broadcast(shared, outcome.events, 0);
        }
    }
    json!({"ok": true, "action": "ban", "ban": ban, "kicked": kicked})
}

fn admin_unban(shared: &Shared, value: &Value, operator: &str) -> Value {
    let Some(id) = admin_string(value, "id") else {
        return admin_fail("BAD_REQUEST");
    };
    let Ok(audit) = require_audit(shared) else {
        return admin_fail("AUDIT_DISABLED");
    };
    match shared.hub.policy().unban(id, operator, audit, now_ms()) {
        Ok(ban) => json!({"ok": true, "action": "unban", "ban": ban}),
        Err(err) => err.to_json(),
    }
}

fn admin_list_bans(shared: &Shared) -> Value {
    let now = now_ms();
    let bans: Vec<Value> = shared
        .hub
        .policy()
        .bans()
        .into_iter()
        .map(|ban| {
            let active = ban.active(now);
            json!({"ban": ban, "active": active})
        })
        .collect();
    json!({"ok": true, "now_ms": now, "bans": bans})
}

fn admin_whitelist(shared: &Shared, value: &Value, operator: &str) -> Value {
    let Some(action) = admin_string(value, "action") else {
        return admin_fail("BAD_REQUEST");
    };
    if action == "list" {
        let (enabled, entries) = shared.hub.policy().whitelist();
        return json!({"ok": true, "enabled": enabled, "entries": entries});
    }
    let Ok(audit) = require_audit(shared) else {
        return admin_fail("AUDIT_DISABLED");
    };
    match action {
        "on" | "off" => {
            match shared
                .hub
                .policy()
                .set_whitelist(action == "on", operator, audit, now_ms())
            {
                Ok(enabled) => json!({"ok": true, "action": "whitelist", "enabled": enabled}),
                Err(err) => err.to_json(),
            }
        }
        "add" => {
            let Some(player) = admin_string(value, "player") else {
                return admin_fail("BAD_REQUEST");
            };
            let target = target_ids(shared, &BanScope::Global, player, true);
            match shared
                .hub
                .policy()
                .add_whitelist(target, operator, audit, now_ms())
            {
                Ok(entry) => json!({"ok": true, "action": "whitelist_add", "entry": entry}),
                Err(err) => err.to_json(),
            }
        }
        "remove" => {
            let Some(id) = admin_string(value, "id") else {
                return admin_fail("BAD_REQUEST");
            };
            match shared
                .hub
                .policy()
                .remove_whitelist(id, operator, audit, now_ms())
            {
                Ok(entry) => json!({"ok": true, "action": "whitelist_remove", "entry": entry}),
                Err(err) => err.to_json(),
            }
        }
        _ => admin_fail("BAD_REQUEST"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    New,
    Idle,
    InRoom,
}

struct Conn {
    phase: Phase,
    member: Option<(String, String)>,
    seen_ids: VecDeque<u64>,
    malformed: u8,
    limiter: RateLimiter,
}

impl Conn {
    fn new(cfg: &ServerConfig) -> Self {
        Self {
            phase: Phase::New,
            member: None,
            seen_ids: VecDeque::new(),
            malformed: 0,
            limiter: RateLimiter::new(cfg.rate_capacity, cfg.rate_refill_per_sec),
        }
    }

    fn remember_id(&mut self, id: u64) -> bool {
        if self.seen_ids.contains(&id) {
            return false;
        }
        if self.seen_ids.len() >= SEEN_ID_WINDOW {
            self.seen_ids.pop_front();
        }
        self.seen_ids.push_back(id);
        true
    }
}

enum FrameRead {
    Line(Vec<u8>),
    Pending,
    Eof,
    TooLarge,
}

struct FrameReader {
    inner: BufReader<ConnectionIo>,
    pending: Vec<u8>,
}

impl FrameReader {
    fn poll_frame(&mut self) -> io::Result<FrameRead> {
        let available = match self.inner.fill_buf() {
            Ok(bytes) => bytes,
            Err(err) if retry_io(&err) => return Ok(FrameRead::Pending),
            Err(err) => return Err(err),
        };
        if available.is_empty() {
            return Ok(if self.pending.is_empty() {
                FrameRead::Eof
            } else {
                FrameRead::Line(std::mem::take(&mut self.pending))
            });
        }
        let newline = available.iter().position(|b| *b == b'\n');
        let len = newline.unwrap_or(available.len());
        self.pending.extend_from_slice(&available[..len]);
        self.inner.consume(len + usize::from(newline.is_some()));
        if self.pending.last() == Some(&b'\r') && newline.is_some() {
            self.pending.pop();
        }
        if self.pending.len() > MAX_FRAME_BYTES {
            return Ok(FrameRead::TooLarge);
        }
        if newline.is_some() {
            Ok(FrameRead::Line(std::mem::take(&mut self.pending)))
        } else {
            Ok(FrameRead::Pending)
        }
    }
}

fn handle_connection(
    stream: TcpStream,
    peer: SocketAddr,
    conn_id: u64,
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
) {
    let Ok(stream) = ConnectionIo::new(stream, shared.tls.as_ref()) else {
        shared.connections.fetch_sub(1, Ordering::SeqCst);
        return;
    };
    let (frames, receiver) = mpsc::sync_channel(OUTBOUND_LIMIT);
    let outbound = Outbound {
        frames,
        status: Arc::new(AtomicU8::new(OPEN)),
    };
    shared
        .writers
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .insert(conn_id, outbound.clone());
    shared.hub.note_peer(conn_id, &peer.ip().to_string());
    shared.log(&format!(
        "event=conn_open conn={conn_id} peer={peer} active={}",
        shared.connections.load(Ordering::SeqCst)
    ));

    let mut reader = FrameReader {
        inner: BufReader::new(stream),
        pending: Vec::new(),
    };
    let mut conn = Conn::new(&shared.cfg);
    let reason = run_connection(
        &shared,
        &mut conn,
        conn_id,
        &outbound,
        &receiver,
        &mut reader,
        &stop,
    );
    reader.inner.get_mut().close();

    {
        let _transition = shared
            .transitions
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        shared
            .writers
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .remove(&conn_id);
        if let Some((code, _token)) = conn.member.take() {
            if let Some(event) = shared.hub.disconnect_with_event(conn_id, now_ms()) {
                broadcast(&shared, vec![event], conn_id);
            }
            shared.check_persist_change();
            shared.log(&format!(
                "event=seat_detached conn={conn_id} room={code} reason=disconnect"
            ));
        }
        shared.hub.forget_peer(conn_id);
    }
    shared.connections.fetch_sub(1, Ordering::SeqCst);
    shared.log(&format!(
        "event=conn_closed conn={conn_id} reason={reason} active={}",
        shared.connections.load(Ordering::SeqCst)
    ));
}

fn run_connection(
    shared: &Shared,
    conn: &mut Conn,
    conn_id: u64,
    outbound: &Outbound,
    receiver: &mpsc::Receiver<Vec<u8>>,
    reader: &mut FrameReader,
    stop: &AtomicBool,
) -> &'static str {
    let cfg = &shared.cfg;
    let stopped = || stop.load(Ordering::Acquire);
    let interrupted = || stopped() || outbound.status.load(Ordering::Acquire) != OPEN;
    let handshake_started = Instant::now();
    if reader
        .inner
        .get_mut()
        .handshake(cfg.handshake_timeout, stopped)
        .is_err()
    {
        return "tls_handshake_failed";
    }
    let mut last_frame = Instant::now();
    'connection: loop {
        if stopped() {
            return "shutdown";
        }
        match outbound.status.load(Ordering::Acquire) {
            KICKED => {
                let frame = Reply::error(
                    None,
                    RoomError::new(ErrorCode::Kicked).with_message("removed by admin"),
                )
                .to_line();
                let timeout = cfg.write_timeout.min(connection_io::POLL_INTERVAL * 2);
                let _ = reader.inner.get_mut().write_all(&frame, timeout, stopped);
                return "kicked";
            }
            OVERLOADED => return "slow_peer",
            _ => {}
        }
        if conn.phase == Phase::New && handshake_started.elapsed() >= cfg.handshake_timeout {
            return "handshake_timeout";
        }
        if conn.phase != Phase::New && last_frame.elapsed() >= cfg.idle_timeout {
            return "idle_timeout";
        }
        for frame in receiver.try_iter().take(OUTBOUND_LIMIT) {
            match reader
                .inner
                .get_mut()
                .write_all(&frame, cfg.write_timeout, interrupted)
            {
                Ok(()) => {}
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue 'connection,
                Err(_) => return "write_error",
            }
        }
        if interrupted() {
            continue;
        }
        let bytes = match reader.poll_frame() {
            Ok(FrameRead::Line(bytes)) => bytes,
            Ok(FrameRead::Pending) => continue,
            Ok(FrameRead::Eof) => return "eof",
            Ok(FrameRead::TooLarge) => {
                let frame = Reply::error(None, ErrorCode::FrameTooLarge.into()).to_line();
                let _ = reader
                    .inner
                    .get_mut()
                    .write_all(&frame, cfg.write_timeout, interrupted);
                return "frame_too_large";
            }
            Err(_) => return "read_error",
        };
        last_frame = Instant::now();
        if let Err(retry_after_ms) = conn.limiter.check() {
            shared.log(&format!(
                "event=rate_limited conn={conn_id} retry_after_ms={retry_after_ms}"
            ));
            outbound.send(
                Reply::error(
                    None,
                    RoomError::new(ErrorCode::RateLimited).with_retry_after(retry_after_ms),
                )
                .to_line(),
            );
            continue;
        }
        let req = match protocol::parse_request(&bytes, MAX_FRAME_BYTES) {
            Ok(req) => req,
            Err(err) => {
                conn.malformed += 1;
                let frame = Reply::error(None, err).to_line();
                if conn.malformed >= MAX_MALFORMED_FRAMES {
                    let _ =
                        reader
                            .inner
                            .get_mut()
                            .write_all(&frame, cfg.write_timeout, interrupted);
                    return "malformed_frames";
                }
                outbound.send(frame);
                continue;
            }
        };

        if conn.phase == Phase::New {
            match hello(shared, &req, conn_id) {
                Ok(welcome) => {
                    conn.phase = Phase::Idle;
                    outbound.send(welcome.to_line());
                }
                Err(err) => {
                    let frame = Reply::error(req.id, err).to_line();
                    let _ =
                        reader
                            .inner
                            .get_mut()
                            .write_all(&frame, cfg.write_timeout, interrupted);
                    return "bad_hello";
                }
            }
            continue;
        }

        if let Some(id) = req.id
            && !conn.remember_id(id)
        {
            outbound.send(Reply::error(Some(id), ErrorCode::Replay.into()).to_line());
            continue;
        }
        let _transition = shared
            .transitions
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        if interrupted() {
            continue;
        }
        let mut events = Vec::new();
        let reply = match dispatch(shared, conn, &req, conn_id, now_ms(), &mut events) {
            Ok(data) => Reply::ok(req.id, data),
            Err(err) => {
                shared.log(&format!(
                    "event=error conn={conn_id} op={} code={}",
                    sanitize(&req.op),
                    err.code
                ));
                Reply::error(req.id, err)
            }
        };
        outbound.send(reply.to_line());
        broadcast(shared, events, conn_id);
        shared.check_persist_change();
    }
}

fn hello(shared: &Shared, req: &Request, conn_id: u64) -> Result<Reply, RoomError> {
    if req.op != "hello" {
        return Err(ErrorCode::NotHello.into());
    }
    let hello = protocol::parse_hello(req)?;
    if hello.proto != PROTOCOL {
        return Err(ErrorCode::UnsupportedProtocol.into());
    }
    if let Some(expected) = shared.access_key()
        && !token::credential_matches(expected, hello.access_key.as_deref().unwrap_or_default())
    {
        return Err(ErrorCode::BadAccessKey.into());
    }
    let client = hello.client.unwrap_or_default();
    shared.log(&format!(
        "event=hello conn={conn_id} client={} version={} instance={}",
        sanitize(&client.name),
        sanitize(&client.version),
        sanitize(&client.instance)
    ));
    let cfg = &shared.cfg;
    Ok(Reply::welcome(json!({
        "proto": PROTOCOL,
        "server": {"name": SERVICE_NAME, "version": SERVICE_VERSION},
        "session": format!("{conn_id:08x}"),
        "limits": {
            "max_players": cfg.hub.max_players,
            "frame_bytes": MAX_FRAME_BYTES,
            "idle_timeout_ms": cfg.idle_timeout.as_millis() as u64,
            "rate": {"capacity": cfg.rate_capacity, "refill_per_sec": cfg.rate_refill_per_sec},
        },
    })))
}

fn dispatch(
    shared: &Shared,
    conn: &mut Conn,
    req: &Request,
    conn_id: u64,
    ts: i64,
    events: &mut Vec<HubEvent>,
) -> Result<Value, RoomError> {
    match req.op.as_str() {
        "hello" => Err(RoomError::new(ErrorCode::AlreadyHello)),
        "ping" => Ok(json!({"pong": true, "now_ms": ts})),
        "create" => {
            if shared.embedded && shared.hub.peer_ip(conn_id) != "127.0.0.1" {
                return Err(ErrorCode::Unauthorized.into());
            }
            let create = protocol::parse_create(req)?;
            let (issued, more) = shared.hub.create_with_options(
                &create.player.name,
                create.max_players,
                create.password.as_deref(),
                conn_id,
                ts,
            )?;
            let token = issued.you.token.clone().unwrap_or_default();
            conn.member = Some((issued.room.code.clone(), token));
            conn.phase = Phase::InRoom;
            *events = more;
            shared.log(&format!(
                "event=create conn={conn_id} room={} player={} seq={}",
                issued.room.code, issued.you.player_id, issued.room.seq
            ));
            serde_json::to_value(&issued).map_err(|_| RoomError::new(ErrorCode::Internal))
        }
        "join" => {
            let mut join = protocol::parse_join(req)?;
            // Only a dedicated single-room host can resolve an address-only join.
            if shared.embedded && join.code.is_empty() {
                join.code = shared
                    .hub
                    .room_ads()
                    .pop()
                    .ok_or(ErrorCode::UnknownRoom)?
                    .code;
            }
            let name = join.player.as_ref().map(|p| p.name.trim());
            let (issued, more) = shared.hub.join_with_password(
                &join.code,
                name,
                join.token.as_deref(),
                join.password.as_deref(),
                conn_id,
                ts,
            )?;
            let token = issued
                .you
                .token
                .clone()
                .or_else(|| join.token.clone())
                .unwrap_or_default();
            conn.member = Some((issued.room.code.clone(), token));
            conn.phase = Phase::InRoom;
            *events = more;
            shared.log(&format!(
                "event=join conn={conn_id} room={} player={} seat={} seq={}",
                issued.room.code, issued.you.player_id, issued.you.seat, issued.room.seq
            ));
            serde_json::to_value(&issued).map_err(|_| RoomError::new(ErrorCode::Internal))
        }
        "state" => {
            let seat = protocol::parse_seat(req)?;
            if let Some((member_code, _)) = &conn.member
                && let Some(code) = crate::room_code::normalize(&seat.code)
                && code != *member_code
            {
                return Err(RoomError::new(ErrorCode::AlreadyInRoom));
            }
            let state = shared.hub.state(&seat.code, &seat.token, conn_id, ts)?;
            conn.member = Some((state.room.code.clone(), seat.token.clone()));
            conn.phase = Phase::InRoom;
            shared.log(&format!(
                "event=state conn={conn_id} room={} player={} seq={}",
                state.room.code, state.you.player_id, state.room.seq
            ));
            serde_json::to_value(&state).map_err(|_| RoomError::new(ErrorCode::Internal))
        }
        "pose" => {
            let pose = protocol::parse_pose(req)?;
            let member = conn
                .member
                .clone()
                .ok_or_else(|| RoomError::new(ErrorCode::NotInRoom))?;
            let normalized = crate::room_code::normalize(&pose.code)
                .ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
            if normalized != member.0 {
                return Err(RoomError::new(ErrorCode::AlreadyInRoom));
            }
            let room = shared
                .hub
                .pose(&pose.code, &pose.token, pose.pig, conn_id, ts)?;
            shared.log(&format!(
                "event=pose conn={conn_id} room={} players={} seq={}",
                room.code,
                room.players.len(),
                room.seq
            ));
            serde_json::to_value(&room).map_err(|_| RoomError::new(ErrorCode::Internal))
        }
        "chat" | "interact" | "game" => {
            let event = match req.op.as_str() {
                "chat" => shared.hub.chat(protocol::parse_data(req)?, conn_id, ts)?,
                "interact" => shared
                    .hub
                    .interact(protocol::parse_data(req)?, conn_id, ts)?,
                _ => shared.hub.game(protocol::parse_data(req)?, conn_id, ts)?,
            };
            events.push(event);
            Ok(json!({}))
        }
        "leave" => {
            let seat = protocol::parse_seat(req)?;
            if let Some((member_code, _)) = &conn.member
                && let Some(code) = crate::room_code::normalize(&seat.code)
                && code != *member_code
            {
                return Err(RoomError::new(ErrorCode::AlreadyInRoom));
            }
            let (left, more) = shared.hub.leave(&seat.code, &seat.token, ts)?;
            conn.member = None;
            conn.phase = Phase::Idle;
            *events = more;
            shared.log(&format!(
                "event=leave conn={conn_id} room={} room_closed={}",
                left.code, left.room_closed
            ));
            serde_json::to_value(&left).map_err(|_| RoomError::new(ErrorCode::Internal))
        }
        _ => Err(RoomError::new(ErrorCode::UnknownCommand)),
    }
}

fn broadcast(shared: &Shared, events: Vec<HubEvent>, origin: u64) {
    for event in events {
        let include_origin = matches!(
            event.kind,
            EventKind::RoomChat(_) | EventKind::RoomInteract { .. } | EventKind::RoomGame { .. }
        );
        let frame = Reply::event(event.kind.to_wire()).to_line();
        let writers = shared.writers.lock().unwrap_or_else(|err| err.into_inner());
        for id in event.targets {
            if (id != origin || include_origin)
                && let Some(target) = writers.get(&id)
            {
                target.send(frame.clone());
            }
        }
    }
}

/// Keep log fields on one line and bounded.
fn sanitize(input: &str) -> String {
    let cleaned: String = input.chars().filter(|c| !c.is_control()).take(48).collect();
    if cleaned.is_empty() {
        "-".to_string()
    } else {
        cleaned.replace(' ', "_")
    }
}

/// One in-memory LAN room. The owner connects over loopback and shares the
/// routable address. Dropping the handle stops and joins all network workers.
pub struct EmbeddedHost {
    server: RunningServer,
    shared: Arc<Shared>,
    pub lan_addr: SocketAddr,
}

impl EmbeddedHost {
    pub fn start(discovery_port: u16) -> io::Result<Self> {
        let ip = detect_lan_ip();
        let mut cfg = ServerConfig {
            listen: (Ipv4Addr::UNSPECIFIED, 0).into(),
            advertise_addr: Some(ip),
            discovery_port: Some(discovery_port),
            max_connections: 16,
            log: false,
            ..Default::default()
        };
        cfg.hub.max_rooms = 1;
        let bound = match Server::bind_inner(cfg.clone(), true) {
            // A legacy exclusive UDP listener must not prevent direct invites.
            Err(e) if e.kind() == io::ErrorKind::AddrInUse => {
                cfg.discovery_port = None;
                Server::bind_inner(cfg, true)?
            }
            other => other?,
        };
        let shared = bound.shared.clone();
        let server = RunningServer::spawn(bound)?;
        Ok(Self {
            lan_addr: SocketAddr::new(ip, server.addr.port()),
            server,
            shared,
        })
    }

    pub fn loopback(&self) -> SocketAddr {
        (Ipv4Addr::LOCALHOST, self.lan_addr.port()).into()
    }

    pub fn discovery_addr(&self) -> Option<SocketAddr> {
        self.server.discovery_addr
    }

    pub fn set_password(&self, code: &str, password: Option<&str>) -> Result<(), RoomError> {
        self.shared.hub.local_password(code, password)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_outbound_queue_shuts_down_only_the_slow_peer() {
        let (frames, slow_reader) = mpsc::sync_channel(1);
        let slow = Outbound {
            frames,
            status: Arc::new(AtomicU8::new(OPEN)),
        };
        let (frames, fast_reader) = mpsc::sync_channel(1);
        let fast = Outbound {
            frames,
            status: Arc::new(AtomicU8::new(OPEN)),
        };
        slow.send(vec![1]);
        slow.send(vec![2]);
        fast.send(vec![2]);

        assert_eq!(slow.status.load(Ordering::Acquire), OVERLOADED);
        assert_eq!(fast.status.load(Ordering::Acquire), OPEN);
        assert_eq!(slow_reader.try_recv().unwrap(), vec![1]);
        assert_eq!(fast_reader.try_recv().unwrap(), vec![2]);
        assert!(slow_reader.try_recv().is_err());
    }
}
