mod support;

use std::fs::{self, File};
use std::io::{BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream, UdpSocket};
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use piggy_room::audit::{AuditEntry, AuditLog};
use piggy_room::discovery::{DiscoveryQuery, parse_packet};
use piggy_room::server::{RunningServer, Server, ServerConfig};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use serde_json::{Value, json};
use support::{IO_TIMEOUT, Peer, TestDir, config, tcp};

const ADMIN_TOKEN: &str = "test-admin-token";
const ACCESS_KEY: &str = "test-game-key";

struct Certificates {
    dir: TestDir,
    client: Arc<ClientConfig>,
}

impl Certificates {
    fn new() -> Self {
        let dir = TestDir::new("certificate");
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
            .expect("openssl is required for TLS integration tests");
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
        let client = ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        Self {
            dir,
            client: Arc::new(client),
        }
    }

    fn server_config(&self) -> ServerConfig {
        ServerConfig {
            tls_cert: Some(self.dir.path().join("cert.pem")),
            tls_key: Some(self.dir.path().join("key.pem")),
            admin_http_listen: Some("127.0.0.1:0".parse().unwrap()),
            admin_http_token: Some(ADMIN_TOKEN.to_string()),
            audit_log: Some(self.dir.path().join("audit.log")),
            access_key: Some(ACCESS_KEY.to_string()),
            ..config()
        }
    }

    fn connect(&self, addr: SocketAddr) -> StreamOwned<ClientConnection, TcpStream> {
        let socket = tcp(addr);
        let conn = ClientConnection::new(
            self.client.clone(),
            ServerName::try_from("localhost").unwrap(),
        )
        .unwrap();
        StreamOwned::new(conn, socket)
    }
}

fn http_with(
    mut stream: impl Read + Write,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: Option<Value>,
) -> (u16, String) {
    let text = body.map(|value| value.to_string()).unwrap_or_default();
    let authorization = auth
        .map(|token| format!("Authorization: Bearer {token}\r\n"))
        .unwrap_or_default();
    write!(stream,
        "{method} {path} HTTP/1.1\r\nHost: localhost\r\n{authorization}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()
    ).unwrap();
    stream.flush().unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    let (headers, body) = response.split_once("\r\n\r\n").expect(&response);
    let status = headers.split_whitespace().nth(1).unwrap().parse().unwrap();
    if status == 401 {
        assert!(headers.contains("WWW-Authenticate: Bearer"));
    }
    assert!(headers.contains(&format!("Content-Length: {}\r\n", body.len())));
    (status, body.to_string())
}

fn http(
    addr: SocketAddr,
    method: &str,
    path: &str,
    auth: Option<&str>,
    body: Option<Value>,
) -> (u16, String) {
    http_with(tcp(addr), method, path, auth, body)
}

fn api(addr: SocketAddr, path: &str, body: Option<Value>) -> Value {
    let method = if body.is_some() { "POST" } else { "GET" };
    let (status, body) = http(addr, method, path, Some(ADMIN_TOKEN), body);
    assert_eq!(status, 200, "{body}");
    assert!(!body.contains("token_hash"));
    assert!(!body.contains("password_hash"));
    assert!(!body.contains(ADMIN_TOKEN));
    assert!(!body.contains(ACCESS_KEY));
    serde_json::from_str(&body).unwrap()
}

fn assert_plaintext_rejected(addr: SocketAddr) {
    let mut stream = tcp(addr);
    let _ = stream.write_all(b"{\"op\":\"hello\",\"data\":{\"proto\":\"piggy-room/1\"}}\n");
    let _ = stream.shutdown(Shutdown::Write);
    let mut data = Vec::new();
    match stream.read_to_end(&mut data) {
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::ConnectionReset => {}
        Err(error) => panic!("TLS port did not reject plaintext promptly: {error}"),
    }
    assert!(!String::from_utf8_lossy(&data).contains("welcome"));
    assert!(!String::from_utf8_lossy(&data).contains("HTTP/"));
}

#[test]
fn tls_room_and_http_admin_use_real_connections_and_audited_policy() {
    let cert = Certificates::new();
    let mut cfg = cert.server_config();
    cfg.discovery_port = Some(0);
    cfg.advertise_addr = Some("127.0.0.1".parse().unwrap());
    let server = RunningServer::start(cfg).unwrap();
    let admin = server.admin_http_addr.unwrap();

    assert_plaintext_rejected(server.addr);
    assert_eq!(http(admin, "GET", "/", None, None).0, 200);
    let (_, page) = http(admin, "GET", "/", None, None);
    for marker in [
        "Piggy Room Admin",
        "sessionStorage",
        "Recent audit log",
        "Kick",
        "Ban",
        "Unban",
        "whitelist",
    ] {
        assert!(page.contains(marker), "missing {marker}");
    }
    assert!(!page.contains(ADMIN_TOKEN));
    for (method, path) in [
        ("GET", "/api/stats"),
        ("GET", "/api/rooms"),
        ("GET", "/api/bans"),
        ("GET", "/api/whitelist"),
        ("GET", "/api/audit?limit=100"),
        ("POST", "/api/kick"),
        ("POST", "/api/ban"),
        ("POST", "/api/unban"),
        ("POST", "/api/whitelist"),
    ] {
        for token in [None, Some("wrong-admin-token")] {
            let (status, body) = http(admin, method, path, token, None);
            assert_eq!(status, 401, "{method} {path}: {body}");
            assert_eq!(
                serde_json::from_str::<Value>(&body).unwrap()["error"],
                "UNAUTHORIZED"
            );
        }
    }

    let mut host = Peer::new(cert.connect(server.addr));
    host.welcome(Some(ACCESS_KEY));
    let room_password = "room-password-unique";
    let created = host.ok(
        "create",
        json!({"player": {"name": "Host"}, "password": room_password, "max_players": 4}),
    );
    let room = &created["room"]["code"];
    let mut guest = Peer::new(cert.connect(server.addr));
    guest.welcome(Some(ACCESS_KEY));
    let joined = guest.ok(
        "join",
        json!({"code": room, "player": {"name": "Guest"}, "password": room_password}),
    );
    guest.ok(
        "chat",
        json!({"code": room, "token": joined["you"]["token"], "text": "Hello TLS chat"}),
    );
    assert_eq!(guest.event("room_chat"), host.event("room_chat"));

    let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
    udp.set_read_timeout(Some(IO_TIMEOUT)).unwrap();
    let discovery = SocketAddr::new(server.addr.ip(), server.discovery_addr.unwrap().port());
    udp.send_to(&DiscoveryQuery::new().to_bytes(), discovery)
        .unwrap();
    let mut bytes = [0u8; 2048];
    let len = udp.recv(&mut bytes).unwrap();
    let packet = parse_packet(&bytes[..len]).unwrap();
    assert!(packet.tls);
    assert_eq!(packet.rooms[0].max_players, 4);

    let stats = api(admin, "/api/stats", None);
    assert_eq!(stats["rooms"], 1);
    assert_eq!(stats["players"], 2);
    assert_eq!(stats["tls"], true);
    assert_eq!(stats["access_key_required"], true);
    assert_eq!(stats["admin_https"], false);
    let rooms = api(admin, "/api/rooms", None);
    assert_eq!(rooms["rooms"][0]["code"], room.clone());
    assert_eq!(rooms["rooms"][0]["has_password"], true);
    assert_eq!(rooms["rooms"][0]["players"][1]["name"], "Guest");
    let serialized = rooms.to_string();
    assert!(!serialized.contains(room_password));
    assert!(!serialized.contains(joined["you"]["token"].as_str().unwrap()));

    let kicked = api(
        admin,
        "/api/kick",
        Some(json!({"room": room, "player": joined["you"]["player_id"]})),
    );
    assert_eq!(kicked["kicked_connection"], true);
    assert_eq!(guest.read()["data"]["code"], "KICKED");
    guest.assert_closed();

    let mut banned_guest = Peer::new(cert.connect(server.addr));
    banned_guest.welcome(Some(ACCESS_KEY));
    let joined = banned_guest.ok(
        "join",
        json!({"code": room, "player": {"name": "Guest"}, "password": room_password}),
    );
    let ban = api(
        admin,
        "/api/ban",
        Some(json!({
            "scope": "room", "room": room, "player": joined["you"]["player_id"], "duration_secs": 120
        })),
    );
    let id = &ban["ban"]["id"];
    assert_eq!(ban["kicked"], 1);
    assert_eq!(banned_guest.read()["data"]["code"], "KICKED");
    let mut retry = Peer::new(cert.connect(server.addr));
    retry.welcome(Some(ACCESS_KEY));
    let join = json!({"code": room, "player": {"name": "Guest"}, "password": room_password});
    assert_eq!(
        retry.request("join", join.clone())["data"]["code"],
        "BANNED"
    );
    assert_eq!(
        api(admin, "/api/bans", None)["bans"][0]["ban"]["id"],
        id.clone()
    );
    assert_eq!(
        api(admin, "/api/unban", Some(json!({"id": id})))["action"],
        "unban"
    );
    assert_eq!(retry.ok("join", join)["you"]["role"], "guest");

    let entry = api(
        admin,
        "/api/whitelist",
        Some(json!({"action": "add", "player": "Allowed"})),
    );
    assert_eq!(
        api(admin, "/api/whitelist", Some(json!({"action": "on"})))["enabled"],
        true
    );
    let mut allowed = Peer::new(cert.connect(server.addr));
    allowed.welcome(Some(ACCESS_KEY));
    assert_eq!(
        allowed.request(
            "join",
            json!({"code": room, "player": {"name": "Denied"}, "password": room_password})
        )["data"]["code"],
        "WHITELIST_DENIED"
    );
    assert_eq!(
        allowed.ok(
            "join",
            json!({"code": room, "player": {"name": "Allowed"}, "password": room_password})
        )["you"]["role"],
        "guest"
    );
    assert_eq!(
        api(admin, "/api/whitelist", None)["entries"][0]["name"],
        "Allowed"
    );
    assert_eq!(
        api(
            admin,
            "/api/whitelist",
            Some(json!({"action": "remove", "id": entry["entry"]["id"]}))
        )["action"],
        "whitelist_remove"
    );
    assert_eq!(
        api(admin, "/api/whitelist", Some(json!({"action": "off"})))["enabled"],
        false
    );

    let audit = api(admin, "/api/audit?limit=100", None);
    let entries = audit["entries"].as_array().unwrap();
    assert_eq!(
        entries
            .iter()
            .map(|e| e["action"].as_str().unwrap())
            .collect::<Vec<_>>(),
        [
            "kick",
            "ban",
            "unban",
            "whitelist_add",
            "whitelist_on",
            "whitelist_remove",
            "whitelist_off"
        ]
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry["operator"] == "http:127.0.0.1")
    );
    assert_eq!(
        api(admin, "/api/audit?limit=1", None)["entries"][0],
        entries[6]
    );
}

#[test]
fn https_dashboard_reuses_the_configured_certificate() {
    let cert = Certificates::new();
    let mut cfg = cert.server_config();
    cfg.admin_http_tls = true;
    let server = RunningServer::start(cfg).unwrap();
    let addr = server.admin_http_addr.unwrap();
    assert_plaintext_rejected(addr);
    let (status, body) = http_with(cert.connect(addr), "GET", "/", None, None);
    assert_eq!(status, 200);
    assert!(body.contains("Piggy Room Admin"));
    let (status, body) = http_with(
        cert.connect(addr),
        "GET",
        "/api/stats",
        Some(ADMIN_TOKEN),
        None,
    );
    assert_eq!(status, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["admin_https"],
        true
    );
}

#[test]
fn invalid_tls_or_admin_configuration_fails_at_startup() {
    let dir = TestDir::new("invalid-config");
    let missing = dir.path().join("missing.pem");
    let error = |cfg| {
        Server::bind(cfg)
            .err()
            .expect("invalid configuration")
            .to_string()
    };
    for (cert, key) in [(Some(missing.clone()), None), (None, Some(missing.clone()))] {
        assert!(
            error(ServerConfig {
                tls_cert: cert,
                tls_key: key,
                ..config()
            })
            .contains("must be supplied together")
        );
    }
    assert!(
        error(ServerConfig {
            tls_cert: Some(missing.clone()),
            tls_key: Some(missing),
            ..config()
        })
        .contains("TLS certificate")
    );
    let cert = Certificates::new();
    let bad_key = dir.path().join("invalid.key");
    fs::write(&bad_key, "not a key").unwrap();
    let mut cfg = cert.server_config();
    cfg.tls_key = Some(bad_key);
    assert!(error(cfg).contains("TLS private key"));

    for token in [None, Some(""), Some("short")] {
        assert!(
            error(ServerConfig {
                admin_http_listen: Some("127.0.0.1:0".parse().unwrap()),
                admin_http_token: token.map(str::to_string),
                ..config()
            })
            .contains("at least 8")
        );
    }
    assert!(
        error(ServerConfig {
            admin_http_listen: Some("127.0.0.1:0".parse().unwrap()),
            admin_http_token: Some("12345678".to_string()),
            admin_http_tls: true,
            ..config()
        })
        .contains("--admin-https requires")
    );
    let disabled = RunningServer::start(ServerConfig {
        admin_http_token: Some(ADMIN_TOKEN.to_string()),
        ..config()
    })
    .unwrap();
    assert!(disabled.admin_http_addr.is_none());
}

#[test]
fn admin_mutations_require_a_writable_audit_and_tail_caps_at_200() {
    let dir = TestDir::new("audit");
    let mut cfg = ServerConfig {
        admin_http_listen: Some("127.0.0.1:0".parse().unwrap()),
        admin_http_token: Some(ADMIN_TOKEN.to_string()),
        ..config()
    };
    for path in [None, Some(dir.path().to_owned())] {
        cfg.audit_log = path;
        let server = RunningServer::start(cfg.clone()).unwrap();
        let admin = server.admin_http_addr.unwrap();
        let (status, _) = http(
            admin,
            "POST",
            "/api/whitelist",
            Some(ADMIN_TOKEN),
            Some(json!({"action": "on"})),
        );
        assert_eq!(status, 503);
        assert_eq!(api(admin, "/api/whitelist", None)["enabled"], false);
    }
    let path = dir.path().join("audit.log");
    for ts_ms in 0..205 {
        AuditLog::new(&path)
            .append(&AuditEntry {
                ts_ms,
                operator: "fixture".to_string(),
                action: "sample".to_string(),
                target: json!({}),
                result: "ok".to_string(),
                detail: None,
            })
            .unwrap();
    }
    cfg.audit_log = Some(path);
    let server = RunningServer::start(cfg).unwrap();
    let result = api(
        server.admin_http_addr.unwrap(),
        "/api/audit?limit=1000",
        None,
    );
    let entries = result["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 200);
    assert_eq!(entries[0]["ts_ms"], 5);
    assert_eq!(entries[199]["ts_ms"], 204);
}

#[test]
fn tls_and_protocol_handshakes_expire_without_blocking_other_connections() {
    let cert = Certificates::new();
    let mut cfg = cert.server_config();
    cfg.handshake_timeout = Duration::from_millis(400);
    let server = RunningServer::start(cfg).unwrap();
    let mut stalled = tcp(server.addr);
    stalled.write_all(&[0x16, 0x03, 0x01]).unwrap(); // An incomplete TLS record header.
    let mut active = Peer::new(cert.connect(server.addr));
    active.welcome(Some(ACCESS_KEY));
    let mut reads = [0; 1];
    let start = Instant::now();
    assert_eq!(stalled.read(&mut reads).unwrap(), 0);
    assert!(start.elapsed() < IO_TIMEOUT);

    let mut no_hello = cert.connect(server.addr);
    no_hello.conn.complete_io(&mut no_hello.sock).unwrap();
    assert_eq!(no_hello.read(&mut reads).unwrap(), 0);
    assert_eq!(active.ok("ping", json!({}))["pong"], true);
}

#[test]
fn cli_reads_tokens_from_the_environment_and_validates_tls_paths() {
    let output = Command::new(env!("CARGO_BIN_EXE_piggy-room"))
        .env("PIGGY_ROOM_ADMIN_TOKEN", "12345678")
        .args(["--admin-http", "127.0.0.1:0", "--admin-https"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--admin-https requires"));

    let output = Command::new(env!("CARGO_BIN_EXE_piggy-room"))
        .args(["--tls-cert", Path::new("missing.pem").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("must be supplied together"));
}
