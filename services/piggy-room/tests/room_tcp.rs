//! End-to-end protocol v1 tests over loopback TCP.
//!
//! Covers the legal create/join/state/leave flow, illegal flows (unknown room,
//! full room, replayed request id, cross-room token, revoked token), concurrency
//! and per-connection rate limiting.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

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

    fn send_raw(&mut self, bytes: &[u8]) {
        self.stream.write_all(bytes).unwrap();
        self.stream.flush().unwrap();
    }

    fn send(&mut self, id: u64, op: &str, data: Value) {
        let frame = json!({"id": id, "op": op, "data": data});
        let mut line = serde_json::to_vec(&frame).unwrap();
        line.push(b'\n');
        self.send_raw(&line);
    }

    fn recv(&mut self) -> Value {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).expect("read frame");
        assert!(read > 0, "server closed the connection");
        serde_json::from_str(line.trim_end()).expect("valid json frame")
    }

    fn hello(&mut self) -> Value {
        self.send(
            0,
            "hello",
            json!({"proto": PROTOCOL, "client": {"name": "test", "version": "0"}}),
        );
        let welcome = self.recv();
        assert_eq!(welcome["op"], "welcome", "{welcome}");
        assert_eq!(welcome["data"]["proto"], PROTOCOL);
        welcome
    }

    /// Send a request with an auto id and return its reply, skipping events.
    fn request(&mut self, op: &str, data: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(id, op, data);
        self.wait_reply(id)
    }

    fn wait_reply(&mut self, id: u64) -> Value {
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

fn start() -> RunningServer {
    start_with(|_| {})
}

fn code_of(value: &Value) -> &str {
    value["data"]["code"].as_str().unwrap_or("<none>")
}

fn create_room(client: &mut Client, name: &str) -> (String, String, String) {
    let reply = client.request("create", json!({"player": {"name": name}}));
    assert_eq!(reply["op"], "ok", "{reply}");
    let code = reply["data"]["room"]["code"].as_str().unwrap().to_string();
    let token = reply["data"]["you"]["token"].as_str().unwrap().to_string();
    let player_id = reply["data"]["you"]["player_id"]
        .as_str()
        .unwrap()
        .to_string();
    (code, token, player_id)
}

fn join_room(client: &mut Client, code: &str, name: &str) -> Value {
    client.request("join", json!({"code": code, "player": {"name": name}}))
}

#[test]
fn welcome_reports_protocol_and_limits() {
    let server = start();
    let mut client = Client::connect(server.addr);
    let welcome = client.hello();
    assert_eq!(welcome["data"]["server"]["name"], "piggy-room");
    assert_eq!(welcome["data"]["limits"]["max_players"], 2);
    assert_eq!(welcome["data"]["limits"]["rate"]["capacity"], 20);
    assert!(
        welcome["data"]["session"]
            .as_str()
            .unwrap()
            .chars()
            .all(|c| c.is_ascii_hexdigit())
    );
}

#[test]
fn legal_create_join_state_leave_flow() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, token_a, player_a) = create_room(&mut a, "甲");
    assert_eq!(code.len(), 6);

    let mut b = Client::connect(server.addr);
    b.hello();
    let joined = join_room(&mut b, &code, "乙");
    assert_eq!(joined["op"], "ok", "{joined}");
    let token_b = joined["data"]["you"]["token"].as_str().unwrap().to_string();
    assert_eq!(joined["data"]["you"]["role"], "guest");
    assert_eq!(joined["data"]["you"]["seat"], 1);

    let event = a.recv();
    assert_eq!(event["op"], "event");
    assert_eq!(event["data"]["type"], "player_joined");
    assert_eq!(event["data"]["player"]["name"], "乙");

    let state_b = b.request("state", json!({"code": code, "token": token_b}));
    assert_eq!(state_b["op"], "ok", "{state_b}");
    assert_eq!(
        state_b["data"]["room"]["players"].as_array().unwrap().len(),
        2
    );
    assert_eq!(state_b["data"]["room"]["seq"], 2);
    assert!(state_b["data"]["you"].get("token").is_none());

    let left_b = b.request("leave", json!({"code": code, "token": token_b}));
    assert_eq!(left_b["op"], "ok", "{left_b}");
    assert_eq!(left_b["data"]["left"], true);
    assert_eq!(left_b["data"]["room_closed"], false);

    let event = a.recv();
    assert_eq!(event["data"]["type"], "player_left");

    let state_a = a.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(state_a["op"], "ok", "{state_a}");
    assert_eq!(
        state_a["data"]["room"]["players"].as_array().unwrap().len(),
        1
    );
    assert_eq!(state_a["data"]["you"]["player_id"], player_a);

    let left_a = a.request("leave", json!({"code": code, "token": token_a}));
    assert_eq!(left_a["op"], "ok", "{left_a}");
    assert_eq!(left_a["data"]["room_closed"], true);

    let mut c = Client::connect(server.addr);
    c.hello();
    let gone = c.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(code_of(&gone), "UNKNOWN_ROOM", "{gone}");
}

#[test]
fn unknown_room_and_bad_code_are_distinct() {
    let server = start();
    let mut client = Client::connect(server.addr);
    client.hello();

    let reply = join_room(&mut client, "ZZZZZZ", "乙");
    assert_eq!(code_of(&reply), "UNKNOWN_ROOM", "{reply}");

    for bad in ["", "ABC", "ABC23O", "ABC23!"] {
        let reply = join_room(&mut client, bad, "乙");
        assert_eq!(code_of(&reply), "BAD_ROOM_CODE", "{bad}: {reply}");
    }

    // Lowercase and dashes normalize to the same valid format.
    let reply = join_room(&mut client, "zzz-zzz", "乙");
    assert_eq!(code_of(&reply), "UNKNOWN_ROOM", "{reply}");
}

#[test]
fn room_full_rejects_third_player() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, _token, _) = create_room(&mut a, "甲");

    let mut b = Client::connect(server.addr);
    b.hello();
    assert_eq!(join_room(&mut b, &code, "乙")["op"], "ok");

    let mut c = Client::connect(server.addr);
    c.hello();
    let reply = join_room(&mut c, &code, "丙");
    assert_eq!(code_of(&reply), "ROOM_FULL", "{reply}");
}

#[test]
fn duplicate_request_id_is_replayed() {
    let server = start();
    let mut client = Client::connect(server.addr);
    client.hello();

    client.send(7, "ping", json!({}));
    let first = client.wait_reply(7);
    assert_eq!(first["op"], "ok", "{first}");

    client.send(7, "ping", json!({}));
    let second = client.wait_reply(7);
    assert_eq!(code_of(&second), "REPLAY", "{second}");

    client.send(8, "ping", json!({}));
    assert_eq!(client.wait_reply(8)["op"], "ok");
}

#[test]
fn cross_room_token_is_rejected() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (_code_a, token_a, _) = create_room(&mut a, "甲");

    let mut b = Client::connect(server.addr);
    b.hello();
    let (code_b, _token_b, _) = create_room(&mut b, "乙");

    let mut c = Client::connect(server.addr);
    c.hello();
    let reply = c.request("state", json!({"code": code_b, "token": token_a}));
    assert_eq!(code_of(&reply), "TOKEN_ROOM_MISMATCH", "{reply}");

    let reply = c.request("leave", json!({"code": code_b, "token": token_a}));
    assert_eq!(code_of(&reply), "TOKEN_ROOM_MISMATCH", "{reply}");
}

#[test]
fn revoked_token_cannot_be_reused() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, _token_a, _) = create_room(&mut a, "甲");

    let mut b = Client::connect(server.addr);
    b.hello();
    let joined = join_room(&mut b, &code, "乙");
    let token_b = joined["data"]["you"]["token"].as_str().unwrap().to_string();

    assert_eq!(
        b.request("leave", json!({"code": code, "token": token_b}))["op"],
        "ok"
    );

    let mut c = Client::connect(server.addr);
    c.hello();
    let reply = c.request("state", json!({"code": code, "token": token_b}));
    assert_eq!(code_of(&reply), "TOKEN_CONSUMED", "{reply}");

    let reply = c.request(
        "join",
        json!({"code": code, "token": token_b, "player": {"name": "丙"}}),
    );
    assert_eq!(code_of(&reply), "TOKEN_CONSUMED", "{reply}");

    let reply = c.request("state", json!({"code": code, "token": "f".repeat(64)}));
    assert_eq!(code_of(&reply), "UNAUTHORIZED", "{reply}");
}

#[test]
fn concurrent_joins_fill_exactly_one_seat() {
    let server = start();
    let mut host = Client::connect(server.addr);
    host.hello();
    let (code, _token, _) = create_room(&mut host, "host");

    let addr = server.addr;
    let code = Arc::new(code);
    let mut handles = Vec::new();
    for index in 0..16 {
        let code = Arc::clone(&code);
        handles.push(thread::spawn(move || {
            let mut client = Client::connect(addr);
            client.hello();
            let reply = client.request(
                "join",
                json!({"code": code.as_str(), "player": {"name": format!("p{index}")}}),
            );
            if reply["op"] == "ok" {
                String::from("ok")
            } else {
                code_of(&reply).to_string()
            }
        }));
    }

    let mut ok = 0;
    let mut full = 0;
    for handle in handles {
        match handle.join().unwrap().as_str() {
            "ok" => ok += 1,
            "ROOM_FULL" => full += 1,
            other => panic!("unexpected join outcome {other}"),
        }
    }
    assert_eq!(ok, 1, "exactly one join may win the last seat");
    assert_eq!(full, 15);

    let state = host.request("state", json!({"code": code.as_str(), "token": _token}));
    assert_eq!(state["op"], "ok", "{state}");
    assert_eq!(
        state["data"]["room"]["players"].as_array().unwrap().len(),
        2
    );
}

#[test]
fn rate_limit_triggers_under_burst() {
    let server = start_with(|cfg| {
        cfg.rate_capacity = 5;
        cfg.rate_refill_per_sec = 1;
    });
    let mut client = Client::connect(server.addr);
    client.hello();

    let mut limited = 0;
    let mut ok = 0;
    for _ in 0..12 {
        let reply = client.request("ping", json!({}));
        if reply["op"] == "ok" {
            ok += 1;
        } else {
            assert_eq!(code_of(&reply), "RATE_LIMITED", "{reply}");
            assert!(reply["data"]["retry_after_ms"].as_u64().unwrap() >= 1);
            limited += 1;
        }
    }
    assert_eq!(ok, 4, "hello consumed one of five burst tokens");
    assert_eq!(limited, 8);
}

#[test]
fn room_limit_is_enforced_over_tcp() {
    let server = start_with(|cfg| cfg.hub.max_rooms = 1);
    let mut a = Client::connect(server.addr);
    a.hello();
    create_room(&mut a, "甲");

    let mut b = Client::connect(server.addr);
    b.hello();
    let reply = b.request("create", json!({"player": {"name": "乙"}}));
    assert_eq!(code_of(&reply), "ROOM_LIMIT", "{reply}");
}

#[test]
fn connection_limit_rejects_extra_socket() {
    let server = start_with(|cfg| cfg.max_connections = 1);
    let mut first = Client::connect(server.addr);
    first.hello();

    let second = TcpStream::connect(server.addr).unwrap();
    second
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut reader = BufReader::new(second.try_clone().unwrap());
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let value: Value = serde_json::from_str(line.trim_end()).unwrap();
    assert_eq!(code_of(&value), "CONNECTION_LIMIT", "{value}");
}

#[test]
fn handshake_is_required_and_only_once() {
    let server = start();

    let mut raw = Client::connect(server.addr);
    raw.send(1, "ping", json!({}));
    let reply = raw.recv();
    assert_eq!(code_of(&reply), "NOT_HELLO", "{reply}");

    let mut client = Client::connect(server.addr);
    client.hello();
    client.send(2, "hello", json!({"proto": PROTOCOL}));
    let reply = client.wait_reply(2);
    assert_eq!(code_of(&reply), "ALREADY_HELLO", "{reply}");

    let mut wrong = Client::connect(server.addr);
    wrong.send(3, "hello", json!({"proto": "piggy-room/99"}));
    let reply = wrong.recv();
    assert_eq!(code_of(&reply), "UNSUPPORTED_PROTOCOL", "{reply}");
}

#[test]
fn malformed_frame_is_reported_without_killing_the_connection() {
    let server = start();
    let mut client = Client::connect(server.addr);
    client.hello();

    client.send_raw(b"not json\n");
    let reply = client.recv();
    assert_eq!(code_of(&reply), "MALFORMED_FRAME", "{reply}");

    let reply = client.request("ping", json!({}));
    assert_eq!(reply["op"], "ok", "{reply}");
}

#[test]
fn oversized_frame_is_rejected_and_closed() {
    let server = start();
    let mut client = Client::connect(server.addr);
    client.hello();

    let mut frame = vec![b'x'; 9000];
    frame.push(b'\n');
    client.send_raw(&frame);
    let reply = client.recv();
    assert_eq!(code_of(&reply), "FRAME_TOO_LARGE", "{reply}");

    let mut probe = BufReader::new(client.stream.try_clone().unwrap());
    let mut line = String::new();
    let read = probe.read_line(&mut line).unwrap_or(0);
    assert_eq!(read, 0, "server should close after FRAME_TOO_LARGE");
}

#[test]
fn disconnected_seat_resumes_with_token() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, token_a, player_a) = create_room(&mut a, "甲");
    drop(a);

    let mut resumed = None;
    for _ in 0..40 {
        let mut client = Client::connect(server.addr);
        client.hello();
        let reply = client.request(
            "join",
            json!({"code": code, "token": token_a, "player": {"name": "ignored"}}),
        );
        match code_of(&reply) {
            "TOKEN_IN_USE" => {
                thread::sleep(Duration::from_millis(50));
                continue;
            }
            _ => {
                resumed = Some(reply);
                break;
            }
        }
    }
    let reply = resumed.expect("seat should become resumable");
    assert_eq!(reply["op"], "ok", "{reply}");
    assert_eq!(reply["data"]["you"]["player_id"], player_a);
    assert_eq!(reply["data"]["you"]["seat"], 0);
    assert_eq!(
        reply["data"]["room"]["players"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn connection_cannot_operate_another_room() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code_a, token_a, _) = create_room(&mut a, "甲");

    let mut b = Client::connect(server.addr);
    b.hello();
    let (code_b, token_b, _) = create_room(&mut b, "乙");

    let reply = a.request("state", json!({"code": code_b, "token": token_b}));
    assert_eq!(code_of(&reply), "ALREADY_IN_ROOM", "{reply}");
    let reply = a.request("leave", json!({"code": code_b, "token": token_b}));
    assert_eq!(code_of(&reply), "ALREADY_IN_ROOM", "{reply}");

    // Room B is untouched and A can still operate its own room.
    let state_b = b.request("state", json!({"code": code_b, "token": token_b}));
    assert_eq!(state_b["op"], "ok", "{state_b}");
    assert_eq!(
        state_b["data"]["room"]["players"].as_array().unwrap().len(),
        1
    );
    let state_a = a.request("state", json!({"code": code_a, "token": token_a}));
    assert_eq!(state_a["op"], "ok", "{state_a}");
}

#[test]
fn state_from_second_live_connection_is_rejected() {
    let server = start();
    let mut a = Client::connect(server.addr);
    a.hello();
    let (code, token_a, _) = create_room(&mut a, "甲");

    let mut other = Client::connect(server.addr);
    other.hello();
    let reply = other.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(code_of(&reply), "TOKEN_IN_USE", "{reply}");
}
