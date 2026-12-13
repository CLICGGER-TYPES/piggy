//! M3.2 integration tests: persistence, restart recovery, health and admin.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
#[cfg(unix)]
use std::path::Path;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use piggy_room::protocol::PROTOCOL;
#[cfg(unix)]
use piggy_room::server::Server;
use piggy_room::server::{RunningServer, ServerConfig};

struct Client {
    stream: TcpStream,
    reader: BufReader<TcpStream>,
    next_id: u64,
}

impl Client {
    fn connect(addr: SocketAddr) -> Self {
        let stream = TcpStream::connect(addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let reader = BufReader::new(stream.try_clone().unwrap());
        Self {
            stream,
            reader,
            next_id: 1,
        }
    }

    fn hello(&mut self) {
        let frame = json!({
            "op": "hello",
            "data": {"proto": PROTOCOL, "client": {"name": "test", "version": "0"}},
        });
        self.send_value(&frame);
        let welcome = self.recv();
        assert_eq!(welcome["op"], "welcome", "{welcome}");
    }

    fn send_value(&mut self, value: &Value) {
        let mut line = serde_json::to_vec(value).unwrap();
        line.push(b'\n');
        self.stream.write_all(&line).unwrap();
        self.stream.flush().unwrap();
    }

    fn recv(&mut self) -> Value {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).expect("read frame");
        assert!(read > 0, "server closed the connection");
        serde_json::from_str(line.trim_end()).unwrap()
    }

    fn request(&mut self, op: &str, data: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send_value(&json!({"id": id, "op": op, "data": data}));
        loop {
            let value = self.recv();
            if value["op"] == "event" {
                continue;
            }
            if value["re"] == id || value["op"] == "error" {
                return value;
            }
        }
    }
}

fn test_dir(name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    // Keep paths short enough for the Unix socket SUN_LEN limit; canonicalize
    // so the raw path has no `..` components.
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../..")
        .join("tmp/m3.2-tests");
    fs::create_dir_all(&base).unwrap();
    let base = fs::canonicalize(base).unwrap();
    let dir = base.join(format!("it-{name}-{}-{unique}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn start_with(configure: impl FnOnce(&mut ServerConfig)) -> RunningServer {
    let mut cfg = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        handshake_timeout: Duration::from_secs(3),
        idle_timeout: Duration::from_secs(5),
        write_timeout: Duration::from_secs(3),
        ..ServerConfig::default()
    };
    configure(&mut cfg);
    RunningServer::start(cfg).expect("start server")
}

fn create_room(client: &mut Client, name: &str) -> (String, String, String) {
    let reply = client.request("create", json!({"player": {"name": name}}));
    assert_eq!(reply["op"], "ok", "{reply}");
    (
        reply["data"]["room"]["code"].as_str().unwrap().to_string(),
        reply["data"]["you"]["token"].as_str().unwrap().to_string(),
        reply["data"]["you"]["player_id"]
            .as_str()
            .unwrap()
            .to_string(),
    )
}

fn join_room(client: &mut Client, code: &str, name: &str) -> (String, String) {
    let reply = client.request("join", json!({"code": code, "player": {"name": name}}));
    assert_eq!(reply["op"], "ok", "{reply}");
    (
        reply["data"]["you"]["token"].as_str().unwrap().to_string(),
        reply["data"]["you"]["player_id"]
            .as_str()
            .unwrap()
            .to_string(),
    )
}

fn http_get(addr: SocketAddr, path: &str) -> (u16, Value) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).unwrap();
    let (head, body) = raw.split_once("\r\n\r\n").expect("http response");
    let code = head
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let value = serde_json::from_str(body).unwrap_or(Value::Null);
    (code, value)
}

#[cfg(unix)]
fn admin_call(path: &Path, request: Value) -> Value {
    use std::os::unix::net::UnixStream;
    let mut stream = UnixStream::connect(path).expect("admin connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut line = serde_json::to_vec(&request).unwrap();
    line.push(b'\n');
    stream.write_all(&line).unwrap();
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader.read_line(&mut reply).unwrap();
    serde_json::from_str(reply.trim_end()).unwrap()
}

fn wait_until(mut condition: impl FnMut() -> bool) {
    for _ in 0..100 {
        if condition() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("condition not met within 2s");
}

#[test]
fn restart_restores_room_seats_and_credentials() {
    let dir = test_dir("restart");
    let state_file = dir.join("state.json");

    let server = start_with(|cfg| {
        cfg.state_file = Some(state_file.clone());
        cfg.health_listen = Some("127.0.0.1:0".parse().unwrap());
        cfg.hub.reconnect_grace_ms = 60_000;
    });
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, token_a, player_a) = create_room(&mut a, "甲");
    let mut b = Client::connect(server.addr);
    b.hello();
    let (token_b, player_b) = join_room(&mut b, &code, "乙");

    let raw = fs::read_to_string(&state_file).unwrap();
    assert!(raw.contains("\"format\": \"piggy-room-state\""));
    assert!(
        !raw.contains(&token_a),
        "plaintext token must not be stored"
    );
    assert_eq!(raw.matches("\"code\"").count(), 1);

    drop(a);
    drop(b);
    wait_until(|| {
        let Ok(raw) = fs::read_to_string(&state_file) else {
            return false;
        };
        let Ok(value) = serde_json::from_str::<Value>(&raw) else {
            return false;
        };
        value["rooms"][0]["players"]
            .as_array()
            .is_some_and(|players| {
                players
                    .iter()
                    .all(|player| !player["disconnected_at_ms"].is_null())
            })
    });
    let before: Value = serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    drop(server);

    let restarted = start_with(|cfg| {
        cfg.state_file = Some(state_file.clone());
        cfg.health_listen = Some("127.0.0.1:0".parse().unwrap());
    });
    let (status, health) = http_get(restarted.health_addr.unwrap(), "/health");
    assert_eq!(status, 200, "{health}");
    assert_eq!(health["persistence"]["load_status"], "restored");
    assert_eq!(health["persistence"]["rooms_loaded"], 1);
    assert_eq!(health["persistence"]["players_loaded"], 2);
    assert_eq!(health["rooms"], 1);

    let mut c = Client::connect(restarted.addr);
    c.hello();
    let state = c.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(state["op"], "ok", "{state}");
    assert_eq!(state["data"]["you"]["player_id"], player_a);
    assert_eq!(state["data"]["you"]["seat"], 0);
    assert_eq!(
        state["data"]["room"]["players"].as_array().unwrap().len(),
        2
    );

    let mut d = Client::connect(restarted.addr);
    d.hello();
    let state = d.request("state", json!({"code": code, "token": token_b}));
    assert_eq!(state["op"], "ok", "{state}");
    assert_eq!(state["data"]["you"]["player_id"], player_b);

    let after: Value = serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    assert_eq!(before["rooms"][0]["code"], after["rooms"][0]["code"]);
    assert_eq!(
        before["rooms"][0]["players"][0]["player_id"],
        after["rooms"][0]["players"][0]["player_id"]
    );
    assert_eq!(before["next_player"], after["next_player"]);

    drop(c);
    drop(d);
    std::thread::sleep(Duration::from_millis(50));
    drop(restarted);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupt_state_is_quarantined_and_service_starts_empty() {
    let dir = test_dir("corrupt");
    let state_file = dir.join("state.json");
    fs::write(&state_file, b"{ definitely broken").unwrap();

    let server = start_with(|cfg| {
        cfg.state_file = Some(state_file.clone());
        cfg.health_listen = Some("127.0.0.1:0".parse().unwrap());
    });

    let (code, health) = http_get(server.health_addr.unwrap(), "/health");
    assert_eq!(code, 200, "{health}");
    assert_eq!(health["status"], "degraded");
    assert_eq!(health["persistence"]["load_status"], "recovered_corrupt");
    let backup = health["persistence"]["corrupt_backup"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(fs::read(&backup).unwrap(), b"{ definitely broken");

    let quarantined: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
        .filter(|name| name.contains(".corrupt-"))
        .collect();
    assert_eq!(quarantined.len(), 1);

    let mut client = Client::connect(server.addr);
    client.hello();
    let created = client.request("create", json!({"player": {"name": "新猪"}}));
    assert_eq!(created["op"], "ok", "{created}");
    let rewritten: Value = serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
    assert_eq!(rewritten["rooms"].as_array().unwrap().len(), 1);

    drop(client);
    std::thread::sleep(Duration::from_millis(50));
    drop(server);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn health_reports_ok_then_unhealthy_when_saves_fail() {
    let dir = test_dir("health");
    let state_file = dir.join("state.json");
    let server = start_with(|cfg| {
        cfg.state_file = Some(state_file.clone());
        cfg.health_listen = Some("127.0.0.1:0".parse().unwrap());
    });
    let health_addr = server.health_addr.unwrap();

    let (code, health) = http_get(health_addr, "/health");
    assert_eq!(code, 200, "{health}");
    assert_eq!(health["status"], "ok");
    assert_eq!(health["rooms"], 0);
    assert_eq!(health["version"], env!("CARGO_PKG_VERSION"));

    let mut client = Client::connect(server.addr);
    client.hello();
    let _ = create_room(&mut client, "甲");
    let (code, health) = http_get(health_addr, "/health");
    assert_eq!(code, 200, "{health}");
    assert_eq!(health["rooms"], 1);
    assert_eq!(health["players"], 1);

    let (code, _) = http_get(health_addr, "/nope");
    assert_eq!(code, 404);

    // Turn the data directory into a file so every atomic save fails.
    fs::remove_dir_all(&dir).unwrap();
    fs::write(&dir, b"blocked").unwrap();
    let mut other = Client::connect(server.addr);
    other.hello();
    let created = other.request("create", json!({"player": {"name": "乙"}}));
    assert_eq!(created["op"], "ok", "{created}");
    wait_until(|| {
        let (code, _) = http_get(health_addr, "/health");
        code == 503
    });
    let (code, health) = http_get(health_addr, "/health");
    assert_eq!(code, 503, "{health}");
    assert_eq!(health["status"], "unhealthy");
    assert_eq!(health["ok"], false);
    assert!(
        !health["persistence"]["last_save_error"]
            .as_str()
            .unwrap()
            .is_empty()
    );

    drop(other);
    drop(client);
    std::thread::sleep(Duration::from_millis(50));
    drop(server);
    fs::remove_file(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn admin_socket_commands_are_read_only_and_private() {
    use std::os::unix::fs::PermissionsExt;

    let dir = test_dir("admin");
    let state_file = dir.join("state.json");
    let admin_path = dir.join("a.sock");
    let server = start_with(|cfg| {
        cfg.state_file = Some(state_file.clone());
        cfg.admin_socket = Some(admin_path.clone());
    });
    let mut client = Client::connect(server.addr);
    client.hello();
    let (code, token, _) = create_room(&mut client, "甲");

    let before = fs::read(&state_file).unwrap();
    let mode = fs::metadata(&admin_path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    let ping = admin_call(&admin_path, json!({"op": "ping"}));
    assert_eq!(ping["ok"], true, "{ping}");
    assert_eq!(ping["pong"], true);
    assert_eq!(ping["version"], env!("CARGO_PKG_VERSION"));

    let stats = admin_call(&admin_path, json!({"op": "stats"}));
    assert_eq!(stats["ok"], true, "{stats}");
    assert_eq!(stats["rooms"], 1);
    assert_eq!(stats["players"], 1);
    assert!(stats["persistence"]["state_file"].as_str().is_some());

    let dump = admin_call(&admin_path, json!({"op": "dump"}));
    assert_eq!(dump["ok"], true, "{dump}");
    assert_eq!(dump["state"]["rooms"][0]["code"], code);
    let dump_text = serde_json::to_string(&dump).unwrap();
    assert!(!dump_text.contains(&token), "dump must not expose tokens");
    assert!(
        !dump_text.contains("token_hash"),
        "dump must not expose hashes"
    );

    let unknown = admin_call(&admin_path, json!({"op": "nope"}));
    assert_eq!(unknown["ok"], false);
    assert_eq!(unknown["error"], "UNKNOWN_COMMAND");

    let after = fs::read(&state_file).unwrap();
    assert_eq!(before, after, "read-only admin commands must not save");

    let second = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        admin_socket: Some(admin_path.clone()),
        health_listen: None,
        log: false,
        ..ServerConfig::default()
    };
    match Server::bind(second) {
        Ok(_) => panic!("second admin socket must be refused"),
        Err(err) => assert_eq!(err.kind(), std::io::ErrorKind::AddrInUse, "{err}"),
    }

    drop(client);
    std::thread::sleep(Duration::from_millis(50));
    drop(server);
    assert!(!admin_path.exists(), "admin socket is removed on shutdown");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn disabled_persistence_and_admin_leave_no_files() {
    let dir = test_dir("disabled");
    let state_file = dir.join("state.json");
    let server = start_with(|cfg| {
        cfg.state_file = None;
        cfg.admin_socket = None;
        cfg.health_listen = None;
    });
    let mut client = Client::connect(server.addr);
    client.hello();
    let _ = create_room(&mut client, "甲");
    assert!(!state_file.exists());
    assert!(fs::read_dir(&dir).unwrap().next().is_none());
    drop(client);
    drop(server);
    fs::remove_dir_all(dir).unwrap();
}
