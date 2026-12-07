//! Print LAN discovery responses as NDJSON for evidence/manual checks.

use std::time::Duration;

fn main() {
    let mut port = piggy_room_client::discovery::DEFAULT_DISCOVERY_PORT;
    let mut timeout_ms = 1200u64;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--port" => port = args.next().and_then(|v| v.parse().ok()).unwrap_or(port),
            "--timeout-ms" => {
                timeout_ms = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(timeout_ms)
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    match piggy_room_client::discovery::discover_on(port, Duration::from_millis(timeout_ms)) {
        Ok(found) => {
            println!("DISCOVERED {}", found.len());
            for packet in found {
                println!("{}", serde_json::to_string(&packet).unwrap_or_default());
            }
        }
        Err(err) => {
            eprintln!("discover: {err}");
            std::process::exit(1);
        }
    }
}
