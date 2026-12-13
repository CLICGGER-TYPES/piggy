//! `piggy-room` service entry point (M3.1 protocol core, M3.2 persistence).
//!
//! Persistence, health, the local admin socket and the one-click lifecycle
//! script are described in `docs/notes/m3.2-persist.md`.

use std::error::Error;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use piggy_room::server::{DEFAULT_LISTEN_PORT, Server, ServerConfig};

/// Default loopback HTTP health port.
const DEFAULT_HEALTH_PORT: u16 = 47825;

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
     \x20                  [--data-dir DIR] [--state-file PATH] [--no-persist]\n\
     \x20                  [--health-listen IP:PORT] [--no-health]\n\
     \x20                  [--admin-socket PATH] [--no-admin]\n\
     \x20                  [--tls-cert PATH --tls-key PATH] [--access-key KEY]\n\
     \x20                  [--admin-http IP:PORT] [--admin-token TOKEN] [--admin-https]\n\
     \x20                  [--reconnect-grace SECS]\n\
     \x20                  [--max-rooms N] [--max-players N] [--max-connections N]\n\
     \x20                  [--idle-timeout SECS] [--rate CAPACITY] [--refill PER_SEC]\n\
     \x20                  [--no-log] [--help]\n\n\
     Defaults: 127.0.0.1:47824, 127.0.0.1:47825 health, no persistence,\n\
     256 rooms, 2 players/room, 512 connections, 20-frame burst / 10 fps refill,\n\
     90s idle timeout. --data-dir enables state.json and admin.sock under DIR."
}

fn take(args: &[String], index: &mut usize, name: &str) -> Result<String, Box<dyn Error>> {
    *index += 1;
    args.get(*index)
        .cloned()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn parse_args(args: &[String]) -> Result<ServerConfig, Box<dyn Error>> {
    let mut cfg = ServerConfig {
        access_key: std::env::var("PIGGY_ROOM_ACCESS_KEY").ok(),
        admin_http_token: std::env::var("PIGGY_ROOM_ADMIN_TOKEN").ok(),
        ..ServerConfig::default()
    };
    let mut addr: Option<SocketAddr> = None;
    let mut ip: Option<IpAddr> = None;
    let mut port: Option<u16> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut state_file: Option<PathBuf> = None;
    let mut admin_socket: Option<PathBuf> = None;
    let mut policy_file: Option<PathBuf> = None;
    let mut audit_log: Option<PathBuf> = None;
    let mut discovery_port: Option<u16> = Some(47826);
    let mut health_listen: Option<SocketAddr> = None;
    let mut no_persist = false;
    let mut no_admin = false;
    let mut no_health = false;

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
            "--data-dir" => {
                data_dir = Some(PathBuf::from(take(args, &mut index, "--data-dir")?));
            }
            "--state-file" => {
                state_file = Some(PathBuf::from(take(args, &mut index, "--state-file")?));
            }
            "--no-persist" => no_persist = true,
            "--health-listen" => {
                health_listen = Some(take(args, &mut index, "--health-listen")?.parse()?);
            }
            "--no-health" => no_health = true,
            "--admin-socket" => {
                admin_socket = Some(PathBuf::from(take(args, &mut index, "--admin-socket")?));
            }
            "--policy-file" => {
                policy_file = Some(PathBuf::from(take(args, &mut index, "--policy-file")?));
            }
            "--audit-log" => {
                audit_log = Some(PathBuf::from(take(args, &mut index, "--audit-log")?));
            }
            "--discovery-port" => {
                discovery_port = Some(take(args, &mut index, "--discovery-port")?.parse()?);
            }
            "--no-discovery" => discovery_port = None,
            "--advertise-addr" => {
                cfg.advertise_addr = Some(take(args, &mut index, "--advertise-addr")?.parse()?);
            }
            "--no-admin" => no_admin = true,
            "--tls-cert" => {
                cfg.tls_cert = Some(PathBuf::from(take(args, &mut index, "--tls-cert")?))
            }
            "--tls-key" => cfg.tls_key = Some(PathBuf::from(take(args, &mut index, "--tls-key")?)),
            "--access-key" => cfg.access_key = Some(take(args, &mut index, "--access-key")?),
            "--admin-http" => {
                cfg.admin_http_listen = Some(take(args, &mut index, "--admin-http")?.parse()?)
            }
            "--admin-token" => {
                cfg.admin_http_token = Some(take(args, &mut index, "--admin-token")?)
            }
            "--admin-https" => cfg.admin_http_tls = true,
            "--reconnect-grace" => {
                let secs: i64 = take(args, &mut index, "--reconnect-grace")?.parse()?;
                cfg.hub.reconnect_grace_ms = secs.max(1) * 1000;
            }
            "--max-rooms" => {
                cfg.hub.max_rooms = take(args, &mut index, "--max-rooms")?.parse()?;
            }
            "--max-players" => {
                cfg.hub.max_players = take(args, &mut index, "--max-players")?.parse()?;
                if !(2..=4).contains(&cfg.hub.max_players) {
                    return Err("--max-players must be 2..=4".into());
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

    if !no_persist {
        if let Some(dir) = &data_dir
            && state_file.is_none()
        {
            state_file = Some(dir.join("state.json"));
        }
        cfg.state_file = state_file;
    }

    if !no_admin || cfg.admin_http_listen.is_some() {
        if let Some(dir) = &data_dir {
            #[cfg(unix)]
            if admin_socket.is_none() {
                admin_socket = Some(dir.join("admin.sock"));
            }
            if !no_persist && policy_file.is_none() {
                policy_file = Some(dir.join("admin.json"));
            }
            if audit_log.is_none() {
                audit_log = Some(dir.join("audit.log"));
            }
        }
        if !no_admin {
            cfg.admin_socket = admin_socket;
        }
        cfg.admin_policy_file = policy_file;
        cfg.audit_log = audit_log;
    }

    if !no_health {
        cfg.health_listen = health_listen.or(Some(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            DEFAULT_HEALTH_PORT,
        )));
    }
    cfg.discovery_port = discovery_port;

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
        assert_eq!(cfg.health_listen.unwrap().to_string(), "127.0.0.1:47825");
        assert!(cfg.state_file.is_none());
        assert!(cfg.admin_socket.is_none());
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
    fn data_dir_derives_state_and_admin_paths() {
        let cfg = parse_args(&args(&["--data-dir", "/tmp/room-data"])).unwrap();
        assert_eq!(
            cfg.state_file.unwrap(),
            PathBuf::from("/tmp/room-data/state.json")
        );
        #[cfg(not(unix))]
        assert!(cfg.admin_socket.is_none());
        #[cfg(unix)]
        assert_eq!(
            cfg.admin_socket.unwrap(),
            PathBuf::from("/tmp/room-data/admin.sock")
        );
        assert_eq!(
            cfg.admin_policy_file.unwrap(),
            PathBuf::from("/tmp/room-data/admin.json")
        );
        assert_eq!(
            cfg.audit_log.unwrap(),
            PathBuf::from("/tmp/room-data/audit.log")
        );
    }

    #[test]
    fn explicit_state_and_admin_override_data_dir() {
        let cfg = parse_args(&args(&[
            "--data-dir",
            "/tmp/room-data",
            "--state-file",
            "/tmp/custom/state.json",
            "--admin-socket",
            "/tmp/custom/admin.sock",
        ]))
        .unwrap();
        assert_eq!(
            cfg.state_file.unwrap(),
            PathBuf::from("/tmp/custom/state.json")
        );
        assert_eq!(
            cfg.admin_socket.unwrap(),
            PathBuf::from("/tmp/custom/admin.sock")
        );
    }

    #[test]
    fn disable_flags_turn_optional_services_off() {
        let cfg = parse_args(&args(&[
            "--data-dir",
            "/tmp/room-data",
            "--no-persist",
            "--no-admin",
            "--no-health",
        ]))
        .unwrap();
        assert!(cfg.state_file.is_none());
        assert!(cfg.admin_socket.is_none());
        assert!(cfg.admin_policy_file.is_none());
        assert!(cfg.audit_log.is_none());
        assert!(cfg.health_listen.is_none());
    }

    #[test]
    fn reconnect_grace_is_seconds() {
        let cfg = parse_args(&args(&["--reconnect-grace", "5"])).unwrap();
        assert_eq!(cfg.hub.reconnect_grace_ms, 5_000);
    }

    #[test]
    fn rejects_unknown_arguments() {
        assert!(parse_args(&args(&["--nope"])).is_err());
    }
}
