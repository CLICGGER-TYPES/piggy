//! One persistent RoomClient for cross-machine evidence (headless).
//!
//! Usage:
//!   peer_demo --addr HOST:PORT --name NAME --create [--seconds 30] [--out-dir DIR]
//!   peer_demo --addr HOST:PORT --name NAME --join CODE [--seconds 30] [--out-dir DIR]
//!
//! Prints events as JSON lines and writes the final room snapshot; reconnects
//! automatically after the server restarts.

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use piggy_room_client::client::{ClientConfig, ConnectionState, RoomClient};
use piggy_room_client::clock::SystemClock;
use piggy_room_client::event::ClientEvent;
use piggy_room_client::transport::TcpTransport;

struct Args {
    addr: String,
    name: String,
    create: bool,
    join: Option<String>,
    seconds: u64,
    out_dir: Option<PathBuf>,
}

fn parse() -> Result<Args, Box<dyn Error>> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let mut addr = None;
    let mut name = None;
    let mut create = false;
    let mut join = None;
    let mut seconds = 30u64;
    let mut out_dir = None;
    let mut i = 0;
    while i < argv.len() {
        let take = |i: &mut usize| -> Result<String, Box<dyn Error>> {
            *i += 1;
            argv.get(*i)
                .cloned()
                .ok_or_else(|| "option requires value".into())
        };
        match argv[i].as_str() {
            "--addr" => addr = Some(take(&mut i)?),
            "--name" => name = Some(take(&mut i)?),
            "--create" => create = true,
            "--join" => join = Some(take(&mut i)?),
            "--seconds" => seconds = take(&mut i)?.parse()?,
            "--out-dir" => out_dir = Some(PathBuf::from(take(&mut i)?)),
            other => return Err(format!("unknown argument {other}").into()),
        }
        i += 1;
    }
    Ok(Args {
        addr: addr.ok_or("--addr required")?,
        name: name.ok_or("--name required")?,
        create,
        join,
        seconds,
        out_dir,
    })
}

fn main() {
    if let Err(err) = run() {
        eprintln!("peer_demo: {err}");
        std::process::exit(1);
    }
}

fn write_state(client: &RoomClient, dir: &Option<PathBuf>, label: &str) {
    let Some(dir) = dir else { return };
    let _ = fs::create_dir_all(dir);
    let value = json!({
        "label": label,
        "state": client.state(),
        "room": client.room(),
        "session": client.session_info(),
        "error": client.last_error(),
    });
    let _ = fs::write(
        dir.join(format!("{label}.json")),
        serde_json::to_vec_pretty(&value).unwrap_or_default(),
    );
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = parse()?;
    println!("PEER_ADDR {}", args.addr);
    let mut client = RoomClient::new(
        ClientConfig {
            handshake_timeout_ms: 5_000,
            connect_timeout_ms: 5_000,
            reconnect_base_ms: 250,
            reconnect_max_ms: 4_000,
            ..ClientConfig::default()
        },
        Box::new(TcpTransport::new()),
        Arc::new(SystemClock),
    );
    if args.create {
        client.connect_create(&args.addr, &args.name)?;
    } else {
        let code = args.join.ok_or("--join required unless --create")?;
        client.connect_join(&args.addr, &code, &args.name)?;
    }

    let mut joined_once = false;
    let mut last_state_request = Instant::now() - Duration::from_secs(5);
    let deadline = Instant::now() + Duration::from_secs(args.seconds);
    while Instant::now() < deadline {
        for event in client.poll() {
            println!("{}", serde_json::to_string(&event).unwrap_or_default());
            if matches!(
                event,
                ClientEvent::StateChanged {
                    state: ConnectionState::Joined
                }
            ) {
                joined_once = true;
            }
        }
        if client.is_joined()
            && last_state_request.elapsed() >= Duration::from_secs(2)
            && client.request_state().is_ok()
        {
            last_state_request = Instant::now();
        }
        if joined_once && client.is_joined() {
            let first = args
                .out_dir
                .as_ref()
                .map(|path| path.join("peer-ready.json"));
            if let Some(path) = first
                && !path.exists()
            {
                write_state(&client, &args.out_dir, "peer-ready");
                println!(
                    "PEER_READY {}",
                    serde_json::to_string(&json!(client.room())).unwrap_or_default()
                );
            }
        }
        if let Some(error) = client.last_error()
            && !error.retryable()
        {
            write_state(&client, &args.out_dir, "peer-final");
            return Err(format!("fatal: {error}").into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    write_state(&client, &args.out_dir, "peer-final");
    println!(
        "PEER_FINAL state={:?} players={}",
        client.state(),
        client.room().map(|room| room.players.len()).unwrap_or(0)
    );
    Ok(())
}
