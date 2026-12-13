mod support;

use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use piggy_room::protocol::MAX_FRAME_BYTES;
use piggy_room::server::RunningServer;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use serde_json::json;
use support::{IO_TIMEOUT, Peer, TestDir, config, tcp};

fn run_four_player_room<F, T>(mut connect: F, room_idx: usize)
where
    F: FnMut() -> T,
    T: Read + Write,
{
    let mut host = Peer::new(connect());
    host.welcome(None);
    let created = host.ok(
        "create",
        json!({
            "player": { "name": format!("房主{room_idx}") },
            "max_players": 4,
            "password": format!("pw-{room_idx}")
        }),
    );
    let code = created["room"]["code"].as_str().unwrap().to_string();
    let host_token = created["you"]["token"].as_str().unwrap().to_string();
    let host_id = created["you"]["player_id"].as_str().unwrap().to_string();

    let mut guests = Vec::with_capacity(3);
    let mut guest_tokens = Vec::with_capacity(3);
    for seat in 1..=3 {
        let mut guest = Peer::new(connect());
        guest.welcome(None);
        let joined = guest.ok(
            "join",
            json!({
                "code": code,
                "player": { "name": format!("访客{room_idx}_{seat}") },
                "password": format!("pw-{room_idx}")
            }),
        );
        assert_eq!(joined["you"]["seat"], seat);
        guest_tokens.push(joined["you"]["token"].as_str().unwrap().to_string());
        guests.push(guest);
    }

    // Chat broadcast reaches all 4 players.
    host.ok(
        "chat",
        json!({
            "code": code,
            "token": host_token,
            "text": format!("hello room {room_idx}"),
            "emote": "👋"
        }),
    );
    for guest in &mut guests {
        let ev = guest.event("room_chat");
        assert_eq!(ev["text"], format!("hello room {room_idx}"));
    }

    // Guest 1 pets host -> host receives interaction event.
    guests[0].ok(
        "interact",
        json!({
            "code": code,
            "token": guest_tokens[0],
            "target_player_id": host_id,
            "kind": "pet"
        }),
    );
    let pet_ev = host.event("room_interact");
    assert_eq!(pet_ev["kind"], "pet");
    assert_eq!(pet_ev["target_player_id"], host_id);

    // 4-player RPS round: host picks rock, all 3 guests pick scissors -> host wins alone.
    host.ok(
        "game",
        json!({
            "code": code,
            "token": host_token,
            "action": "move",
            "choice": "rock"
        }),
    );
    for (idx, guest) in guests.iter_mut().enumerate() {
        guest.ok(
            "game",
            json!({
                "code": code,
                "token": guest_tokens[idx],
                "action": "move",
                "choice": "scissors"
            }),
        );
    }

    // Confirm final settled state via state query.
    let state = host.ok("state", json!({ "code": code, "token": host_token }));
    let game = &state["room"]["game"];
    assert_eq!(game["state"], "settled", "{state}");
    assert_eq!(game["winners"], json!([host_id]));
    assert_eq!(game["scores"][&host_id], 1);
}

#[test]
fn concurrent_sixteen_four_player_rooms_chat_interact_and_rps() {
    let mut cfg = config();
    cfg.max_connections = 256;
    cfg.hub.max_rooms = 64;
    let server = RunningServer::start(cfg).unwrap();
    let addr = server.addr;

    let started = Instant::now();
    let mut handles = Vec::new();
    for room_idx in 0..16 {
        handles.push(thread::spawn(move || {
            run_four_player_room(|| tcp(addr), room_idx);
        }));
    }
    for handle in handles {
        handle.join().expect("room worker panicked");
    }
    assert!(
        started.elapsed() < Duration::from_secs(15),
        "64-client stress run took too long: {:?}",
        started.elapsed()
    );
}

#[test]
fn malicious_flood_does_not_degrade_legitimate_room() {
    let mut cfg = config();
    cfg.rate_capacity = 20;
    cfg.rate_refill_per_sec = 10;
    cfg.max_connections = 128;
    let server = RunningServer::start(cfg).unwrap();
    let addr = server.addr;

    let stop = Arc::new(AtomicBool::new(false));
    let rejected = Arc::new(AtomicUsize::new(0));
    let mut attackers = Vec::new();

    // 2 oversized-frame attackers
    for _ in 0..2 {
        let stop = Arc::clone(&stop);
        let rejected = Arc::clone(&rejected);
        attackers.push(thread::spawn(move || {
            let giant = format!("{}\n", "x".repeat(MAX_FRAME_BYTES + 256));
            while !stop.load(Ordering::Relaxed) {
                if let Ok(mut sock) = TcpStream::connect_timeout(&addr, IO_TIMEOUT) {
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));
                    let _ = sock.set_write_timeout(Some(Duration::from_millis(300)));
                    let _ = sock.write_all(giant.as_bytes());
                    let mut buf = [0u8; 256];
                    if let Ok(n) = sock.read(&mut buf)
                        && String::from_utf8_lossy(&buf[..n]).contains("FRAME_TOO_LARGE")
                    {
                        rejected.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }));
    }

    // 2 malformed-JSON attackers
    for _ in 0..2 {
        let stop = Arc::clone(&stop);
        let rejected = Arc::clone(&rejected);
        attackers.push(thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                if let Ok(mut sock) = TcpStream::connect_timeout(&addr, IO_TIMEOUT) {
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));
                    let _ = sock.set_write_timeout(Some(Duration::from_millis(300)));
                    for _ in 0..4 {
                        let _ = sock.write_all(b"{not-json\n");
                    }
                    let mut buf = [0u8; 512];
                    if let Ok(n) = sock.read(&mut buf)
                        && String::from_utf8_lossy(&buf[..n]).contains("MALFORMED_FRAME")
                    {
                        rejected.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }));
    }

    // 2 rate-limit burst attackers
    for _ in 0..2 {
        let stop = Arc::clone(&stop);
        let rejected = Arc::clone(&rejected);
        attackers.push(thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                if let Ok(sock) = TcpStream::connect_timeout(&addr, IO_TIMEOUT) {
                    let _ = sock.set_read_timeout(Some(Duration::from_millis(300)));
                    let _ = sock.set_write_timeout(Some(Duration::from_millis(300)));
                    let mut peer = Peer::new(sock);
                    let _ = peer.hello(None);
                    let mut hit_limit = false;
                    for _ in 0..35 {
                        peer.send("ping", json!({}));
                        let reply = peer.read();
                        if reply["op"] == "error" && reply["data"]["code"] == "RATE_LIMITED" {
                            hit_limit = true;
                            break;
                        }
                    }
                    if hit_limit {
                        rejected.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        }));
    }

    // Legitimate room operating concurrently under flood.
    let mut host = Peer::new(tcp(addr));
    host.welcome(None);
    let created = host.ok("create", json!({ "player": { "name": "正常房主" } }));
    let code = created["room"]["code"].as_str().unwrap().to_string();
    let host_token = created["you"]["token"].as_str().unwrap().to_string();

    let mut guest = Peer::new(tcp(addr));
    guest.welcome(None);
    let joined = guest.ok(
        "join",
        json!({ "code": code, "player": { "name": "正常访客" } }),
    );
    let guest_token = joined["you"]["token"].as_str().unwrap().to_string();
    let host_id = created["you"]["player_id"].as_str().unwrap().to_string();

    let started = Instant::now();
    for step in 0..10 {
        host.ok(
            "chat",
            json!({
                "code": code,
                "token": host_token,
                "text": format!("legit-{step}")
            }),
        );
        let ev = guest.event("room_chat");
        assert_eq!(ev["text"], format!("legit-{step}"));

        guest.ok(
            "interact",
            json!({
                "code": code,
                "token": guest_token,
                "target_player_id": host_id,
                "kind": "wave"
            }),
        );
        let wave = host.event("room_interact");
        assert_eq!(wave["kind"], "wave");
    }
    let elapsed = started.elapsed();

    stop.store(true, Ordering::Relaxed);
    for attacker in attackers {
        let _ = attacker.join();
    }

    assert!(
        rejected.load(Ordering::Relaxed) >= 3,
        "expected abusive frames to be rejected"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "legitimate room degraded under flood: {elapsed:?}"
    );
}

#[test]
fn reconnect_storm_after_server_restart_preserves_rooms() {
    let dir = TestDir::new("reconnect-storm");
    let state_file = dir.path().join("state.json");

    let mut saved_sessions: Vec<(String, String, u8, String)> = Vec::new();
    {
        let mut cfg = config();
        cfg.state_file = Some(state_file.clone());
        let server = RunningServer::start(cfg).unwrap();
        let addr = server.addr;

        for room_idx in 0..8 {
            let mut host = Peer::new(tcp(addr));
            host.welcome(None);
            let created = host.ok(
                "create",
                json!({ "player": { "name": format!("甲{room_idx}") }, "max_players": 4 }),
            );
            let code = created["room"]["code"].as_str().unwrap().to_string();
            saved_sessions.push((
                code.clone(),
                created["you"]["token"].as_str().unwrap().to_string(),
                0,
                format!("甲{room_idx}"),
            ));

            let mut guest = Peer::new(tcp(addr));
            guest.welcome(None);
            let joined = guest.ok(
                "join",
                json!({ "code": code, "player": { "name": format!("乙{room_idx}") } }),
            );
            saved_sessions.push((
                code,
                joined["you"]["token"].as_str().unwrap().to_string(),
                1,
                format!("乙{room_idx}"),
            ));
        }
    }

    // Restart server from persisted state and concurrently resume all 16 seats.
    let mut cfg = config();
    cfg.state_file = Some(state_file);
    let server = RunningServer::start(cfg).unwrap();
    let addr = server.addr;

    let mut handles = Vec::new();
    for (code, token, expected_seat, name) in saved_sessions {
        handles.push(thread::spawn(move || {
            let mut peer = Peer::new(tcp(addr));
            peer.welcome(None);
            let resumed = peer.ok("join", json!({ "code": code, "token": token }));
            assert_eq!(resumed["you"]["seat"], expected_seat);
            assert_eq!(resumed["room"]["code"], code);
            peer.ok(
                "chat",
                json!({
                    "code": code,
                    "token": token,
                    "text": format!("resumed {name}")
                }),
            );
        }));
    }
    for handle in handles {
        handle.join().expect("resume worker panicked");
    }
}

#[test]
fn concurrent_tls_rooms_handshake_and_broadcast() {
    let dir = TestDir::new("tls-stress");
    let output = Command::new("openssl")
        .current_dir(dir.path())
        .args([
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-days",
            "1",
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost",
            "-addext",
            "basicConstraints=critical,CA:FALSE",
            "-out",
            "cert.pem",
            "-keyout",
            "key.pem",
        ])
        .output()
        .expect("openssl is required for TLS stress test");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let _ = rustls::crypto::ring::default_provider().install_default();
    let mut cert = BufReader::new(File::open(dir.path().join("cert.pem")).unwrap());
    let mut roots = RootCertStore::empty();
    for cert in rustls_pemfile::certs(&mut cert) {
        roots.add(cert.unwrap()).unwrap();
    }
    let client_cfg = Arc::new(
        ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    );

    let mut cfg = config();
    cfg.tls_cert = Some(dir.path().join("cert.pem"));
    cfg.tls_key = Some(dir.path().join("key.pem"));
    let server = RunningServer::start(cfg).unwrap();
    let addr: SocketAddr = server.addr;

    let mut handles = Vec::new();
    for room_idx in 0..4 {
        let client_cfg = Arc::clone(&client_cfg);
        handles.push(thread::spawn(move || {
            run_four_player_room(
                || {
                    let socket = tcp(addr);
                    let conn = ClientConnection::new(
                        Arc::clone(&client_cfg),
                        ServerName::try_from("localhost").unwrap(),
                    )
                    .unwrap();
                    StreamOwned::new(conn, socket)
                },
                room_idx,
            );
        }));
    }
    for handle in handles {
        handle.join().expect("TLS room worker panicked");
    }
}
