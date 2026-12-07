//! TCP server runtime for protocol v1.
//!
//! One acceptor thread plus one thread per connection. Inbound frames are
//! rate limited per connection; room mutations go through [`crate::hub::Hub`];
//! outbound replies and broadcast events are written under a per-socket lock.

use std::collections::{HashMap, VecDeque};
use std::io::{self, BufRead, BufReader, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde_json::{Value, json};

use crate::hub::{Hub, HubConfig, HubEvent, now_ms};
use crate::limiter::RateLimiter;
use crate::protocol::{self, ErrorCode, MAX_FRAME_BYTES, PROTOCOL, Reply, Request, RoomError};
use crate::{SERVICE_NAME, SERVICE_VERSION};

/// Default loopback port for local play and integration evidence.
pub const DEFAULT_LISTEN_PORT: u16 = 47824;

/// Nonblocking accept poll interval.
const ACCEPT_POLL: Duration = Duration::from_millis(5);

/// A connection may send this many bad frames before it is closed.
const MAX_MALFORMED_FRAMES: u8 = 3;

/// Sliding window for duplicate request ids.
const SEEN_ID_WINDOW: usize = 64;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub listen: SocketAddr,
    pub hub: HubConfig,
    pub max_connections: usize,
    pub idle_timeout: Duration,
    pub handshake_timeout: Duration,
    pub write_timeout: Duration,
    pub rate_capacity: u32,
    pub rate_refill_per_sec: u32,
    /// Print one line per lifecycle event to stdout.
    pub log: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen: SocketAddr::from(([127, 0, 0, 1], DEFAULT_LISTEN_PORT)),
            hub: HubConfig::default(),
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

struct Shared {
    cfg: ServerConfig,
    hub: Hub,
    writers: Mutex<HashMap<u64, Arc<Mutex<TcpStream>>>>,
    connections: AtomicUsize,
    next_conn: AtomicU64,
    log: bool,
}

impl Shared {
    fn log(&self, message: &str) {
        if self.log {
            println!("ts={} level=info {}", now_ms(), message);
            let _ = io::stdout().flush();
        }
    }
}

/// Bound server, ready to run.
pub struct Server {
    listener: TcpListener,
    shared: Arc<Shared>,
}

impl Server {
    pub fn bind(cfg: ServerConfig) -> io::Result<Self> {
        let listener = TcpListener::bind(cfg.listen)?;
        listener.set_nonblocking(true)?;
        let log = cfg.log;
        let shared = Arc::new(Shared {
            hub: Hub::new(cfg.hub.clone()),
            writers: Mutex::new(HashMap::new()),
            connections: AtomicUsize::new(0),
            next_conn: AtomicU64::new(0),
            cfg,
            log,
        });
        let server = Self { listener, shared };
        if server.shared.cfg.log {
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
            let _ = io::stdout().flush();
        }
        Ok(server)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Accept until `stop` flips (or forever when `stop` is `None`).
    pub fn run(self, stop: Option<Arc<AtomicBool>>) -> io::Result<()> {
        loop {
            if stop
                .as_ref()
                .map(|flag| flag.load(Ordering::SeqCst))
                .unwrap_or(false)
            {
                break;
            }
            match self.listener.accept() {
                Ok((stream, peer)) => self.accept(stream, peer),
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => thread::sleep(ACCEPT_POLL),
                Err(err) => {
                    self.shared.log(&format!("event=accept_error error={err}"));
                    thread::sleep(Duration::from_millis(50));
                }
            }
        }
        Ok(())
    }

    fn accept(&self, stream: TcpStream, peer: SocketAddr) {
        let current = self.shared.connections.fetch_add(1, Ordering::SeqCst);
        if current >= self.shared.cfg.max_connections {
            self.shared.connections.fetch_sub(1, Ordering::SeqCst);
            self.shared.log(&format!(
                "event=connection_rejected peer={peer} reason=CONNECTION_LIMIT"
            ));
            reject_connection(&stream);
            return;
        }

        let conn_id = self.shared.next_conn.fetch_add(1, Ordering::SeqCst) + 1;
        let shared = Arc::clone(&self.shared);
        let result = thread::Builder::new()
            .name(format!("piggy-room-conn-{conn_id}"))
            .spawn(move || {
                handle_connection(stream, peer, conn_id, shared);
            });
        if result.is_err() {
            self.shared.connections.fetch_sub(1, Ordering::SeqCst);
            self.shared
                .log("event=connection_error reason=spawn_failed");
        }
    }
}

/// Server running on a background thread (used by tests and embedders).
pub struct RunningServer {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl RunningServer {
    pub fn start(cfg: ServerConfig) -> io::Result<Self> {
        let server = Server::bind(cfg)?;
        let addr = server.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let handle = thread::Builder::new()
            .name("piggy-room-accept".to_string())
            .spawn(move || {
                let _ = server.run(Some(flag));
            })?;
        Ok(Self {
            addr,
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
    Eof,
    TooLarge,
}

struct FrameReader {
    inner: BufReader<TcpStream>,
    max: usize,
}

impl FrameReader {
    fn new(stream: TcpStream, max: usize) -> Self {
        Self {
            inner: BufReader::new(stream),
            max,
        }
    }

    fn set_read_timeout(&self, timeout: Duration) {
        let _ = self.inner.get_ref().set_read_timeout(Some(timeout));
    }

    fn read_frame(&mut self) -> io::Result<FrameRead> {
        let mut out = Vec::new();
        loop {
            let (found, consumed) = {
                let available = self.inner.fill_buf()?;
                if available.is_empty() {
                    if out.is_empty() {
                        return Ok(FrameRead::Eof);
                    }
                    return Ok(FrameRead::Line(out));
                }
                match available.iter().position(|b| *b == b'\n') {
                    Some(pos) => {
                        out.extend_from_slice(&available[..pos]);
                        (true, pos + 1)
                    }
                    None => {
                        out.extend_from_slice(available);
                        (false, available.len())
                    }
                }
            };
            self.inner.consume(consumed);
            if found {
                if out.last() == Some(&b'\r') {
                    out.pop();
                }
                if out.len() > self.max {
                    return Ok(FrameRead::TooLarge);
                }
                return Ok(FrameRead::Line(out));
            }
            if out.len() > self.max {
                return Ok(FrameRead::TooLarge);
            }
        }
    }
}

fn handle_connection(stream: TcpStream, peer: SocketAddr, conn_id: u64, shared: Arc<Shared>) {
    let cfg = &shared.cfg;
    shared.log(&format!(
        "event=conn_open conn={conn_id} peer={peer} active={}",
        shared.connections.load(Ordering::SeqCst)
    ));

    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(cfg.write_timeout));
    let writer = match stream.try_clone() {
        Ok(clone) => Arc::new(Mutex::new(clone)),
        Err(err) => {
            shared.log(&format!(
                "event=conn_error conn={conn_id} error={err} reason=clone_failed"
            ));
            shared.connections.fetch_sub(1, Ordering::SeqCst);
            return;
        }
    };
    {
        let mut writers = shared.writers.lock().unwrap_or_else(|err| err.into_inner());
        writers.insert(conn_id, Arc::clone(&writer));
    }

    let mut reader = FrameReader::new(stream, MAX_FRAME_BYTES);
    let mut conn = Conn::new(cfg);
    let close_reason;

    loop {
        reader.set_read_timeout(match conn.phase {
            Phase::New => cfg.handshake_timeout,
            Phase::Idle | Phase::InRoom => cfg.idle_timeout,
        });
        let frame = match reader.read_frame() {
            Ok(frame) => frame,
            Err(err) => {
                close_reason = if err.kind() == io::ErrorKind::WouldBlock
                    || err.kind() == io::ErrorKind::TimedOut
                {
                    if conn.phase == Phase::New {
                        "handshake_timeout"
                    } else {
                        "idle_timeout"
                    }
                } else {
                    "read_error"
                };
                shared.log(&format!(
                    "event=conn_close conn={conn_id} reason={close_reason}"
                ));
                break;
            }
        };

        let bytes = match frame {
            FrameRead::Line(bytes) => bytes,
            FrameRead::Eof => {
                close_reason = "eof";
                break;
            }
            FrameRead::TooLarge => {
                let _ = send(
                    &writer,
                    &Reply::error(None, RoomError::new(ErrorCode::FrameTooLarge)),
                );
                close_reason = "frame_too_large";
                break;
            }
        };

        if let Err(retry_after_ms) = conn.limiter.check() {
            shared.log(&format!(
                "event=rate_limited conn={conn_id} retry_after_ms={retry_after_ms}"
            ));
            let _ = send(
                &writer,
                &Reply::error(
                    None,
                    RoomError::new(ErrorCode::RateLimited).with_retry_after(retry_after_ms),
                ),
            );
            continue;
        }

        let req = match protocol::parse_request(&bytes, MAX_FRAME_BYTES) {
            Ok(req) => req,
            Err(err) => {
                conn.malformed += 1;
                let _ = send(&writer, &Reply::error(None, err));
                if conn.malformed >= MAX_MALFORMED_FRAMES {
                    close_reason = "malformed_frames";
                    break;
                }
                continue;
            }
        };

        if conn.phase == Phase::New {
            if req.op != "hello" {
                let _ = send(
                    &writer,
                    &Reply::error(req.id, RoomError::new(ErrorCode::NotHello)),
                );
                close_reason = "not_hello";
                break;
            }
            match protocol::parse_hello(&req) {
                Ok(hello) if hello.proto == PROTOCOL => {
                    conn.phase = Phase::Idle;
                    let client = hello.client.unwrap_or_default();
                    shared.log(&format!(
                        "event=hello conn={conn_id} client={} version={} instance={}",
                        sanitize(&client.name),
                        sanitize(&client.version),
                        sanitize(&client.instance)
                    ));
                    let welcome = json!({
                        "proto": PROTOCOL,
                        "server": {
                            "name": SERVICE_NAME,
                            "version": SERVICE_VERSION,
                        },
                        "session": format!("{conn_id:08x}"),
                        "limits": {
                            "max_players": cfg.hub.max_players,
                            "frame_bytes": MAX_FRAME_BYTES,
                            "idle_timeout_ms": cfg.idle_timeout.as_millis() as u64,
                            "rate": {
                                "capacity": cfg.rate_capacity,
                                "refill_per_sec": cfg.rate_refill_per_sec,
                            },
                        },
                    });
                    if send(&writer, &Reply::welcome(welcome)).is_err() {
                        close_reason = "write_error";
                        break;
                    }
                }
                Ok(_) => {
                    let _ = send(
                        &writer,
                        &Reply::error(req.id, RoomError::new(ErrorCode::UnsupportedProtocol)),
                    );
                    close_reason = "unsupported_protocol";
                    break;
                }
                Err(err) => {
                    let _ = send(&writer, &Reply::error(req.id, err));
                    close_reason = "bad_hello";
                    break;
                }
            }
            continue;
        }

        if let Some(id) = req.id
            && !conn.remember_id(id)
        {
            let _ = send(
                &writer,
                &Reply::error(Some(id), RoomError::new(ErrorCode::Replay)),
            );
            continue;
        }

        let mut events: Vec<HubEvent> = Vec::new();
        let result = dispatch(&shared, &mut conn, &req, conn_id, now_ms(), &mut events);

        match result {
            Ok(data) => {
                if send(&writer, &Reply::ok(req.id, data)).is_err() {
                    close_reason = "write_error";
                    break;
                }
            }
            Err(err) => {
                shared.log(&format!(
                    "event=error conn={conn_id} op={} code={}",
                    sanitize(&req.op),
                    err.code
                ));
                if send(&writer, &Reply::error(req.id, err)).is_err() {
                    close_reason = "write_error";
                    break;
                }
            }
        }

        broadcast(&shared, events, conn_id);
    }

    if let Some((code, _token)) = conn.member.take() {
        shared.hub.disconnect(conn_id, now_ms());
        shared.log(&format!(
            "event=seat_detached conn={conn_id} room={code} reason=disconnect"
        ));
    }
    {
        let mut writers = shared.writers.lock().unwrap_or_else(|err| err.into_inner());
        writers.remove(&conn_id);
    }
    shared.connections.fetch_sub(1, Ordering::SeqCst);
    shared.log(&format!(
        "event=conn_closed conn={conn_id} reason={close_reason} active={}",
        shared.connections.load(Ordering::SeqCst)
    ));
    let _ = writer
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .shutdown(Shutdown::Both);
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
            let create = protocol::parse_create(req)?;
            let (issued, more) = shared.hub.create(create.player.name.trim(), conn_id, ts)?;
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
            let join = protocol::parse_join(req)?;
            let name = join.player.as_ref().map(|p| p.name.trim());
            let (issued, more) =
                shared
                    .hub
                    .join(&join.code, name, join.token.as_deref(), conn_id, ts)?;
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

fn send(writer: &Mutex<TcpStream>, reply: &Reply) -> io::Result<()> {
    let line = reply.to_line();
    let mut stream = writer.lock().unwrap_or_else(|err| err.into_inner());
    stream.write_all(&line)?;
    stream.flush()
}

fn broadcast(shared: &Shared, events: Vec<HubEvent>, origin: u64) {
    for event in events {
        let payload = event.kind.to_wire();
        let targets: Vec<Arc<Mutex<TcpStream>>> = {
            let writers = shared.writers.lock().unwrap_or_else(|err| err.into_inner());
            event
                .targets
                .iter()
                .filter(|id| **id != origin)
                .filter_map(|id| writers.get(id).cloned())
                .collect()
        };
        for target in targets {
            let _ = send(&target, &Reply::event(payload.clone()));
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
