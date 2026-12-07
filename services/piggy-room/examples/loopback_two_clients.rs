//! Persistent two-client loopback demo for M3.1 evidence.
//!
//! Starts the room server on an ephemeral loopback port, keeps both client
//! sockets open, and walks create -> join -> state -> leave while printing every
//! frame. Exits non-zero if any assertion fails, so the shell harness can treat
//! the log as a pass/fail artifact.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::{Value, json};

use piggy_room::protocol::PROTOCOL;
use piggy_room::server::{RunningServer, ServerConfig};

struct Client {
    name: &'static str,
    stream: TcpStream,
    reader: BufReader<TcpStream>,
    next_id: u64,
}

impl Client {
    fn connect(name: &'static str, addr: std::net::SocketAddr) -> Self {
        let stream = TcpStream::connect(addr).expect("connect");
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let reader = BufReader::new(stream.try_clone().unwrap());
        Self {
            name,
            stream,
            reader,
            next_id: 1,
        }
    }

    fn send(&mut self, id: u64, op: &str, data: Value) {
        let frame = json!({"id": id, "op": op, "data": data});
        println!("[{}] -> {}", self.name, frame);
        let mut line = serde_json::to_vec(&frame).unwrap();
        line.push(b'\n');
        self.stream.write_all(&line).unwrap();
        self.stream.flush().unwrap();
    }

    fn recv(&mut self) -> Value {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line).expect("read frame");
        assert!(read > 0, "[{}] server closed the connection", self.name);
        let value: Value = serde_json::from_str(line.trim_end()).unwrap();
        if value["op"] == "event" {
            println!("[{}] <- event {}", self.name, value["data"]["type"]);
        } else {
            println!("[{}] <- {}", self.name, value);
        }
        value
    }

    fn hello(&mut self, instance: &str) {
        self.send(
            0,
            "hello",
            json!({"proto": PROTOCOL, "client": {"name": self.name, "version": "demo", "instance": instance}}),
        );
        let welcome = self.recv();
        assert_eq!(welcome["op"], "welcome");
        assert_eq!(welcome["data"]["proto"], PROTOCOL);
    }

    fn request(&mut self, op: &str, data: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.send(id, op, data);
        loop {
            let value = self.recv();
            if value["re"] == id || value["op"] == "error" {
                return value;
            }
        }
    }
}

fn main() {
    let mut cfg = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        ..ServerConfig::default()
    };
    cfg.hub.reconnect_grace_ms = 5_000;
    let server = RunningServer::start(cfg).expect("start server");
    println!("server listening on {}", server.addr);

    let mut a = Client::connect("A", server.addr);
    let mut b = Client::connect("B", server.addr);
    a.hello("player-a");
    b.hello("player-b");

    let created = a.request("create", json!({"player": {"name": "甲"}}));
    assert_eq!(created["op"], "ok", "{created}");
    let code = created["data"]["room"]["code"]
        .as_str()
        .unwrap()
        .to_string();
    let token_a = created["data"]["you"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    let player_a = created["data"]["you"]["player_id"]
        .as_str()
        .unwrap()
        .to_string();
    println!("room={code} host={player_a}");

    let joined = b.request("join", json!({"code": code, "player": {"name": "乙"}}));
    assert_eq!(joined["op"], "ok", "{joined}");
    let token_b = joined["data"]["you"]["token"].as_str().unwrap().to_string();
    let player_b = joined["data"]["you"]["player_id"]
        .as_str()
        .unwrap()
        .to_string();

    // A is still connected, so it must receive the server push.
    let event = a.recv();
    assert_eq!(event["op"], "event");
    assert_eq!(event["data"]["type"], "player_joined");
    assert_eq!(event["data"]["player"]["player_id"], player_b);
    assert_eq!(
        event["data"]["room"]["players"].as_array().unwrap().len(),
        2
    );

    let state_a = a.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(state_a["op"], "ok", "{state_a}");
    assert_eq!(
        state_a["data"]["room"]["players"].as_array().unwrap().len(),
        2
    );
    assert_eq!(state_a["data"]["you"]["player_id"], player_a);

    let state_b = b.request("state", json!({"code": code, "token": token_b}));
    assert_eq!(state_b["op"], "ok", "{state_b}");
    assert_eq!(state_b["data"]["room"]["seq"], 2);

    let left_b = b.request("leave", json!({"code": code, "token": token_b}));
    assert_eq!(left_b["op"], "ok", "{left_b}");
    assert_eq!(left_b["data"]["room_closed"], false);

    let event = a.recv();
    assert_eq!(event["data"]["type"], "player_left");
    assert_eq!(event["data"]["player"]["player_id"], player_b);

    let state_a = a.request("state", json!({"code": code, "token": token_a}));
    assert_eq!(
        state_a["data"]["room"]["players"].as_array().unwrap().len(),
        1
    );

    let left_a = a.request("leave", json!({"code": code, "token": token_a}));
    assert_eq!(left_a["op"], "ok", "{left_a}");
    assert_eq!(left_a["data"]["room_closed"], true);

    println!("two-client loopback OK: create -> join(+event) -> state -> leave(+event)");
}
