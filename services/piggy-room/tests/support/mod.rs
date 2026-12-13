use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use piggy_room::protocol::{PROTOCOL, Request};
use piggy_room::server::ServerConfig;
use serde_json::{Value, json};

pub const IO_TIMEOUT: Duration = Duration::from_secs(12);

pub fn config() -> ServerConfig {
    ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        rate_capacity: 256,
        write_timeout: IO_TIMEOUT,
        ..ServerConfig::default()
    }
}

pub fn tcp(addr: SocketAddr) -> TcpStream {
    let stream = TcpStream::connect_timeout(&addr, IO_TIMEOUT).unwrap();
    stream.set_read_timeout(Some(IO_TIMEOUT)).unwrap();
    stream.set_write_timeout(Some(IO_TIMEOUT)).unwrap();
    stream.set_nodelay(true).unwrap();
    stream
}

pub struct Peer<T> {
    stream: BufReader<T>,
    next_id: u64,
}

impl<T: Read + Write> Peer<T> {
    pub fn new(stream: T) -> Self {
        Self {
            stream: BufReader::new(stream),
            next_id: 1,
        }
    }

    pub fn hello(&mut self, key: Option<&str>) -> Value {
        self.send("hello", json!({"proto": PROTOCOL, "access_key": key}));
        self.read()
    }

    pub fn welcome(&mut self, key: Option<&str>) {
        let reply = self.hello(key);
        assert_eq!(reply["op"], "welcome", "{reply}");
        assert_eq!(reply["data"]["proto"], PROTOCOL);
    }

    pub fn send(&mut self, op: &str, data: Value) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.stream
            .get_mut()
            .write_all(&Request::new(Some(id), op, data).to_line())
            .unwrap();
        self.stream.get_mut().flush().unwrap();
        id
    }

    pub fn read(&mut self) -> Value {
        let mut line = String::new();
        assert_ne!(
            self.stream.read_line(&mut line).unwrap(),
            0,
            "connection closed"
        );
        serde_json::from_str(&line).unwrap()
    }

    #[allow(dead_code)]
    pub fn assert_closed(&mut self) {
        let mut line = String::new();
        assert_eq!(self.stream.read_line(&mut line).unwrap(), 0, "{line}");
    }

    pub fn request(&mut self, op: &str, data: Value) -> Value {
        let id = self.send(op, data);
        loop {
            let reply = self.read();
            if reply["op"] != "event" {
                assert_eq!(reply["re"], id, "{reply}");
                return reply;
            }
        }
    }

    pub fn ok(&mut self, op: &str, data: Value) -> Value {
        let reply = self.request(op, data);
        assert_eq!(reply["op"], "ok", "{reply}");
        reply["data"].clone()
    }

    pub fn event(&mut self, event: &str) -> Value {
        loop {
            let frame = self.read();
            assert_eq!(frame["op"], "event", "{frame}");
            if frame["data"]["type"] == event {
                return frame["data"].clone();
            }
        }
    }
}

pub struct TestDir(PathBuf);

impl TestDir {
    pub fn new(name: &str) -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/online")
            .join(format!("{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
