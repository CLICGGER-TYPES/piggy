//! `piggy-room` service entry point (M3.1 protocol core).
//!
//! M3.1 serves in-memory rooms over TCP. Deployment, persistence, health checks
//! and the admin socket land in M3.2.

use std::error::Error;
use std::net::{IpAddr, SocketAddr};

use piggy_room::server::{DEFAULT_LISTEN_PORT, Server, ServerConfig};

fn main() {
    if let Err(err) = run() {
        eprintln!("piggy-room: {err}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cfg = parse_args(&args)?;
    let server = Server::bind(cfg)?;
    server.run(None)?;
    Ok(())
}

fn usage() -> &'static str {
    "usage: piggy-room [--addr IP:PORT] [--listen IP] [--port PORT]\n\
     \x20                  [--max-rooms N] [--max-players N] [--max-connections N]\n\
     \x20                  [--idle-timeout SECS] [--rate CAPACITY] [--refill PER_SEC]\n\
     \x20                  [--no-log] [--help]\n\n\
     Defaults: 127.0.0.1:47824, 256 rooms, 2 players/room, 512 connections,\n\
     20-frame burst / 10 fps refill, 90s idle timeout."
}

fn take(args: &[String], index: &mut usize, name: &str) -> Result<String, Box<dyn Error>> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn parse_args(args: &[String]) -> Result<ServerConfig, Box<dyn Error>> {
    let mut cfg = ServerConfig::default();
    let mut addr: Option<SocketAddr> = None;
    let mut ip: Option<IpAddr> = None;
    let mut port: Option<u16> = None;

    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--addr" | "--listen-addr" => {
                addr = Some(take(args, &mut index, "--addr")?.parse()?);
            }
            "--listen" => {
                ip = Some(take(args, &mut index, "--listen")?.parse()?);
            }
            "--port" => {
                port = Some(take(args, &mut index, "--port")?.parse()?);
            }
            "--max-rooms" => {
                cfg.hub.max_rooms = take(args, &mut index, "--max-rooms")?.parse()?;
            }
            "--max-players" => {
                cfg.hub.max_players = take(args, &mut index, "--max-players")?.parse()?;
                if cfg.hub.max_players == 0 || cfg.hub.max_players > 8 {
                    return Err("--max-players must be 1..=8".into());
                }
            }
            "--max-connections" => {
                cfg.max_connections = take(args, &mut index, "--max-connections")?.parse()?;
            }
            "--idle-timeout" => {
                let secs: u64 = take(args, &mut index, "--idle-timeout")?.parse()?;
                cfg.idle_timeout = std::time::Duration::from_secs(secs.max(1));
            }
            "--rate" => {
                cfg.rate_capacity = take(args, &mut index, "--rate")?.parse::<u32>()?.max(1);
            }
            "--refill" => {
                cfg.rate_refill_per_sec =
                    take(args, &mut index, "--refill")?.parse::<u32>()?.max(1);
            }
            "--no-log" => cfg.log = false,
            "--help" | "-h" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            other => {
                return Err(format!("unknown argument {other}\n{}", usage()).into());
            }
        }
        index += 1;
    }

    cfg.listen = addr.unwrap_or_else(|| {
        SocketAddr::new(
            ip.unwrap_or(IpAddr::from([127, 0, 0, 1])),
            port.unwrap_or(DEFAULT_LISTEN_PORT),
        )
    });
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn defaults_are_loopback() {
        let cfg = parse_args(&args(&[])).unwrap();
        assert_eq!(cfg.listen.to_string(), "127.0.0.1:47824");
        assert_eq!(cfg.hub.max_players, 2);
    }

    #[test]
    fn overrides_are_applied() {
        let cfg = parse_args(&args(&[
            "--listen",
            "0.0.0.0",
            "--port",
            "50000",
            "--max-rooms",
            "3",
            "--max-players",
            "4",
            "--rate",
            "7",
        ]))
        .unwrap();
        assert_eq!(cfg.listen.to_string(), "0.0.0.0:50000");
        assert_eq!(cfg.hub.max_rooms, 3);
        assert_eq!(cfg.hub.max_players, 4);
        assert_eq!(cfg.rate_capacity, 7);
    }

    #[test]
    fn addr_wins_over_ip_and_port() {
        let cfg = parse_args(&args(&[
            "--addr",
            "127.0.0.1:49999",
            "--listen",
            "0.0.0.0",
            "--port",
            "1234",
        ]))
        .unwrap();
        assert_eq!(cfg.listen.to_string(), "127.0.0.1:49999");
    }

    #[test]
    fn rejects_unknown_arguments() {
        assert!(parse_args(&args(&["--nope"])).is_err());
    }
}
