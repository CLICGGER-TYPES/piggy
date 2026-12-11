//! Loopback demo: two real RoomClients, then a forced transport cut on A.
//!
//! Server lifecycle is external (`scripts/room-serve.sh`); this binary only
//! connects to `--addr` and writes before/after snapshots to `--out-dir`.
//!
//! The cut is simulated inside the client transport: the TCP socket is marked
//! closed from the client side, the server process keeps running.

use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use piggy_room_client::client::{ClientConfig, ConnectionState, RoomClient};
use piggy_room_client::clock::SystemClock;
use piggy_room_client::transport::{Connection, RecvOutcome, TcpTransport, Transport};

struct CutHandle(Arc<AtomicBool>);

impl CutHandle {
    fn cut(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct CuttableTransport {
    inner: TcpTransport,
    cut: Arc<AtomicBool>,
}

impl Transport for CuttableTransport {
    fn connect(&mut self, addr: &str, timeout: Duration) -> io::Result<Box<dyn Connection>> {
        self.cut.store(false, Ordering::SeqCst);
        let inner = self.inner.connect(addr, timeout)?;
        Ok(Box::new(CuttableConnection {
            inner,
            cut: Arc::clone(&self.cut),
        }))
    }
}

struct CuttableConnection {
    inner: Box<dyn Connection>,
    cut: Arc<AtomicBool>,
}

impl Connection for CuttableConnection {
    fn send_line(&mut self, line: &[u8]) -> io::Result<()> {
        if self.cut.load(Ordering::SeqCst) {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "cut"));
        }
        self.inner.send_line(line)
    }

    fn recv_line(&mut self) -> io::Result<RecvOutcome> {
        if self.cut.load(Ordering::SeqCst) {
            return Ok(RecvOutcome::Closed);
        }
        self.inner.recv_line()
    }

    fn close(&mut self) {
        self.inner.close();
    }
}

struct Args {
    addr: String,
    out_dir: PathBuf,
    name_a: String,
    name_b: String,
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let mut addr = None;
    let mut out_dir = None;
    let mut name_a = "甲".to_string();
    let mut name_b = "乙".to_string();
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut index = 0;
    while index < argv.len() {
        let take = |index: &mut usize| -> Result<String, Box<dyn Error>> {
            *index += 1;
            argv.get(*index)
                .cloned()
                .ok_or_else(|| format!("{} requires a value", argv[*index - 1]).into())
        };
        match argv[index].as_str() {
            "--addr" => addr = Some(take(&mut index)?),
            "--out-dir" => out_dir = Some(PathBuf::from(take(&mut index)?)),
            "--name-a" => name_a = take(&mut index)?,
            "--name-b" => name_b = take(&mut index)?,
            other => return Err(format!("unknown argument {other}").into()),
        }
        index += 1;
    }
    Ok(Args {
        addr: addr.ok_or("--addr is required")?,
        out_dir: out_dir.ok_or("--out-dir is required")?,
        name_a,
        name_b,
    })
}

fn config() -> ClientConfig {
    ClientConfig {
        handshake_timeout_ms: 3_000,
        connect_timeout_ms: 3_000,
        reconnect_base_ms: 100,
        reconnect_max_ms: 2_000,
        ping_interval_ms: 30_000,
        idle_timeout_ms: 90_000,
        access_key: None,
    }
}

fn pump(
    label: &str,
    client: &mut RoomClient,
    timeout: Duration,
    mut done: impl FnMut(&RoomClient) -> bool,
) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        for event in client.poll() {
            println!(
                "{label} event {}",
                serde_json::to_string(&event).unwrap_or_default()
            );
        }
        if done(client) {
            return true;
        }
        thread::sleep(Duration::from_millis(10));
    }
    false
}

fn fail(message: impl Into<String>) -> Box<dyn Error> {
    message.into().into()
}

fn main() {
    if let Err(err) = run() {
        eprintln!("reconnect-demo: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = parse_args()?;
    fs::create_dir_all(&args.out_dir)?;

    let cut = Arc::new(AtomicBool::new(false));
    let cut_handle = CutHandle(Arc::clone(&cut));
    let mut a = RoomClient::new(
        config(),
        Box::new(CuttableTransport {
            inner: TcpTransport::new(),
            cut: Arc::clone(&cut),
        }),
        Arc::new(SystemClock),
    );
    let mut b = RoomClient::new(
        config(),
        Box::new(TcpTransport::new()),
        Arc::new(SystemClock),
    );

    a.connect_create(&args.addr, &args.name_a)?;
    if !pump("A", &mut a, Duration::from_secs(8), RoomClient::is_joined) {
        return Err(fail(format!(
            "A did not join: state={:?} error={:?}",
            a.state(),
            a.last_error()
        )));
    }
    let code = a
        .room()
        .map(|room| room.code.clone())
        .ok_or("A has no room")?;
    let player_a = a
        .session_info()
        .ok_or("A has no session")?
        .player_id
        .clone();
    println!("A joined room={code} player={player_a}");

    b.connect_join(&args.addr, &code, &args.name_b)?;
    if !pump("B", &mut b, Duration::from_secs(8), RoomClient::is_joined) {
        return Err(fail(format!(
            "B did not join: state={:?} error={:?}",
            b.state(),
            b.last_error()
        )));
    }
    println!(
        "B joined seat={} player={}",
        b.session_info().unwrap().seat,
        b.session_info().unwrap().player_id
    );

    a.request_state()?;
    pump("A", &mut a, Duration::from_millis(500), |_client| false);
    b.request_state()?;
    pump("B", &mut b, Duration::from_millis(500), |_client| false);

    let before = json!({
        "room": a.room(),
        "session": a.session_info(),
    });
    fs::write(
        args.out_dir.join("before-reconnect.json"),
        serde_json::to_vec_pretty(&before)?,
    )?;

    println!("A cutting its transport (server stays up)");
    cut_handle.cut();
    if !pump("A", &mut a, Duration::from_secs(5), |client| {
        client.state() == ConnectionState::Reconnecting
    }) {
        return Err(fail(format!(
            "A never entered Reconnecting: state={:?}",
            a.state()
        )));
    }
    if !pump("A", &mut a, Duration::from_secs(10), RoomClient::is_joined) {
        return Err(fail(format!(
            "A did not reconnect: state={:?} error={:?}",
            a.state(),
            a.last_error()
        )));
    }

    let after = json!({
        "room": a.room(),
        "session": a.session_info(),
    });
    fs::write(
        args.out_dir.join("after-reconnect.json"),
        serde_json::to_vec_pretty(&after)?,
    )?;

    let after_room = a.room().ok_or("A lost its room after reconnect")?;
    if after_room.code != code {
        return Err(fail("room code changed after reconnect"));
    }
    let after_player = a
        .session_info()
        .ok_or("A lost its session after reconnect")?
        .player_id
        .clone();
    if after_player != player_a {
        return Err(fail("player id changed after reconnect"));
    }
    println!(
        "A reconnected room={} player={} seat={}",
        after_room.code,
        after_player,
        after_room.seat_of(&after_player).unwrap_or(255)
    );

    b.request_state()?;
    pump("B", &mut b, Duration::from_millis(500), |_client| false);
    let observer = json!({
        "room": b.room(),
        "session": b.session_info(),
    });
    fs::write(
        args.out_dir.join("observer-state.json"),
        serde_json::to_vec_pretty(&observer)?,
    )?;
    println!(
        "B observer players={}",
        b.room().map(|room| room.players.len()).unwrap_or(0)
    );

    b.leave()?;
    if !pump("B", &mut b, Duration::from_secs(5), |client| {
        client.state() == ConnectionState::Disconnected
    }) {
        return Err(fail("B did not leave cleanly"));
    }
    a.leave()?;
    if !pump("A", &mut a, Duration::from_secs(5), |client| {
        client.state() == ConnectionState::Disconnected
    }) {
        return Err(fail("A did not leave cleanly"));
    }

    println!("DEMO OK");
    Ok(())
}
