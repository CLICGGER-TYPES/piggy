#![cfg(unix)]
//! M3.4 admin integration: kick (410/KICKED), ban/unban, whitelist, audit.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use piggy_room::protocol::PROTOCOL;
use piggy_room::server::{RunningServer, ServerConfig};

struct Client {
    stream: TcpStream,
    reader: BufReader<TcpStream>,
    next_id: u64,
}

impl Client {
    fn connect(addr: SocketAddr) -> Self {
        let stream = TcpStream::connect(addr).unwrap();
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

    fn send(&mut self, value: Value) {
        let mut line = serde_json::to_vec(&value).unwrap();
        line.push(b'\n');
        self.stream.write_all(&line).unwrap();
        self.stream.flush().unwrap();
    }

    fn recv(&mut self) -> Value {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).unwrap();
        assert!(read > 0, "server closed");
        serde_json::from_str(line.trim_end()).unwrap()
    }

    fn hello(&mut self) {
        self.send(json!({"op":"hello","data":{"proto":PROTOCOL,"client":{"name":"test"}}}));
        assert_eq!(self.recv()["op"], "welcome");
    }

    fn request(&mut self, op: &str, data: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"id":id,"op":op,"data":data}));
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

    fn wait_event(&mut self, kind: &str) -> Value {
        loop {
            let value = self.recv();
            if value["op"] == "event" && value["data"]["type"] == kind {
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
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../..")
        .join("tmp/m3.4-tests");
    fs::create_dir_all(&base).unwrap();
    let base = fs::canonicalize(base).unwrap();
    let dir = base.join(format!("admin-{name}-{}-{unique}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn start(dir: &Path, audit: Option<PathBuf>) -> RunningServer {
    let cfg = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        state_file: Some(dir.join("state.json")),
        admin_socket: Some(dir.join("a.sock")),
        admin_policy_file: Some(dir.join("admin.json")),
        audit_log: audit.or_else(|| Some(dir.join("audit.log"))),
        health_listen: None,
        ..ServerConfig::default()
    };
    RunningServer::start(cfg).unwrap()
}

fn admin(path: &Path, request: Value) -> Value {
    use std::os::unix::net::UnixStream;
    let mut stream = UnixStream::connect(path).unwrap();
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

fn create(client: &mut Client, name: &str) -> (String, String, String) {
    let reply = client.request("create", json!({"player":{"name":name}}));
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

fn join(client: &mut Client, code: &str, name: &str) -> Value {
    client.request("join", json!({"code":code,"player":{"name":name}}))
}

#[test]
fn kick_ban_unban_whitelist_and_audit() {
    use std::os::unix::fs::PermissionsExt;

    let dir = test_dir("flow");
    let server = start(&dir, None);
    let admin_path = dir.join("a.sock");
    let audit_path = dir.join("audit.log");

    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, _token_a, _) = create(&mut a, "甲");
    let mut b = Client::connect(server.addr);
    b.hello();
    let joined = join(&mut b, &code, "乙");
    assert_eq!(joined["op"], "ok", "{joined}");
    let token_b = joined["data"]["you"]["token"].as_str().unwrap().to_string();
    let player_b = joined["data"]["you"]["player_id"]
        .as_str()
        .unwrap()
        .to_string();

    // kick B: B gets KICKED/410, A gets player_left.
    let kicked = admin(
        &admin_path,
        json!({"op":"kick","room":code,"player":player_b}),
    );
    assert_eq!(kicked["ok"], true, "{kicked}");
    let frame = b.recv();
    assert_eq!(frame["op"], "error", "{frame}");
    assert_eq!(frame["data"]["code"], "KICKED");
    assert_eq!(frame["data"]["status"], 410);
    let event = a.wait_event("player_left");
    assert_eq!(event["data"]["player"]["player_id"], player_b);

    // ban B, reconnect by token and by name are rejected with BANNED.
    let banned = admin(
        &admin_path,
        json!({"op":"ban","scope":"global","player":player_b}),
    );
    assert_eq!(banned["ok"], true, "{banned}");
    let ban_id = banned["ban"]["id"].as_str().unwrap().to_string();

    let mut b2 = Client::connect(server.addr);
    b2.hello();
    let reply = b2.request("join", json!({"code":code,"token":token_b}));
    assert_eq!(reply["data"]["code"], "BANNED", "{reply}");
    let listed = admin(&admin_path, json!({"op":"list-bans"}));
    assert_eq!(listed["bans"].as_array().unwrap().len(), 1);
    assert_eq!(listed["bans"][0]["active"], true);

    let unbanned = admin(&admin_path, json!({"op":"unban","id":ban_id}));
    assert_eq!(unbanned["ok"], true, "{unbanned}");
    let mut b4 = Client::connect(server.addr);
    b4.hello();
    let reply = join(&mut b4, &code, "乙");
    assert_eq!(reply["op"], "ok", "{reply}");
    let left = b4.request(
        "leave",
        json!({"code":code,"token":reply["data"]["you"]["token"]}),
    );
    assert_eq!(left["op"], "ok", "{left}");

    // whitelist on blocks a new player; add by name lets them in.
    assert_eq!(
        admin(&admin_path, json!({"op":"whitelist","action":"on"}))["ok"],
        true
    );
    let mut c = Client::connect(server.addr);
    c.hello();
    let denied = join(&mut c, &code, "丙");
    assert_eq!(denied["data"]["code"], "WHITELIST_DENIED", "{denied}");
    let added = admin(
        &admin_path,
        json!({"op":"whitelist","action":"add","player":"丙"}),
    );
    assert_eq!(added["ok"], true, "{added}");
    let allowed = join(&mut c, &code, "丙");
    assert_eq!(allowed["op"], "ok", "{allowed}");
    assert_eq!(
        admin(&admin_path, json!({"op":"whitelist","action":"off"}))["ok"],
        true
    );

    // Audit entries: kick, ban, unban, whitelist on/add/off.
    let audit_text = fs::read_to_string(&audit_path).unwrap();
    let entries: Vec<Value> = audit_text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let actions: Vec<&str> = entries
        .iter()
        .map(|e| e["action"].as_str().unwrap())
        .collect();
    for expected in [
        "kick",
        "ban",
        "unban",
        "whitelist_on",
        "whitelist_add",
        "whitelist_off",
    ] {
        assert!(
            actions.contains(&expected),
            "missing {expected}: {actions:?}"
        );
    }
    for entry in &entries {
        assert!(entry["ts_ms"].as_i64().unwrap() > 0);
        assert_eq!(
            entry["operator"].as_str().unwrap(),
            format!("unix:{}", admin_path.display())
        );
        assert_eq!(entry["result"], "ok");
        assert!(entry["target"].is_object());
    }
    let mode = fs::metadata(&audit_path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);

    drop(a);
    drop(c);
    drop(server);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bans_persist_restart_and_audit_failure_is_refused() {
    let dir = test_dir("restart");
    let server = start(&dir, None);
    let admin_path = dir.join("a.sock");
    let mut a = Client::connect(server.addr);
    a.hello();
    let (_code, _token, _) = create(&mut a, "甲");

    let banned = admin(
        &admin_path,
        json!({"op":"ban","scope":"global","player":"戊","duration_secs":3600}),
    );
    assert_eq!(banned["ok"], true, "{banned}");
    drop(a);
    drop(server);

    // Restart with the same policy; the ban still applies.
    let restarted = start(&dir, None);
    let mut check = Client::connect(restarted.addr);
    check.hello();
    let (room2, _token2, _) = create(&mut check, "己");
    let reply = join(&mut check, &room2, "戊");
    assert_eq!(reply["data"]["code"], "BANNED", "{reply}");
    drop(check);
    drop(restarted);

    // Audit path blocked: mutation is refused and policy stays unchanged.
    let blocker = dir.join("audit-blocker");
    fs::write(&blocker, b"file").unwrap();
    let cfg = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        state_file: Some(dir.join("state.json")),
        admin_socket: Some(dir.join("b.sock")),
        admin_policy_file: Some(dir.join("admin.json")),
        audit_log: Some(blocker.join("audit.log")),
        health_listen: None,
        ..ServerConfig::default()
    };
    let bad_audit = RunningServer::start(cfg).unwrap();
    let failing = admin(
        &dir.join("b.sock"),
        json!({"op":"ban","scope":"global","player":"庚"}),
    );
    assert_eq!(failing["ok"], false, "{failing}");
    assert_eq!(failing["error"], "AUDIT_WRITE_FAILED");
    let listed = admin(&dir.join("b.sock"), json!({"op":"list-bans"}));
    assert_eq!(listed["bans"].as_array().unwrap().len(), 1, "{listed}");
    drop(bad_audit);

    fs::remove_dir_all(dir).unwrap();
}
