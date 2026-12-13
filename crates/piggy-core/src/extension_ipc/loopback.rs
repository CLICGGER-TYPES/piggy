//! Authenticate the Windows scene before exposing any JSON or save data.
use std::{
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::{Duration, Instant},
};

const TOKEN_LEN: usize = 64;

pub fn connect(address: &str, token: &str) -> io::Result<TcpStream> {
    let addr: SocketAddr = address.parse().map_err(io::Error::other)?;
    if !addr.ip().is_loopback()
        || token.len() != TOKEN_LEN
        || !token.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(3))?;
    stream.set_nodelay(true)?;
    writeln!(stream, "{token}")?;
    Ok(stream)
}

pub struct Listener {
    socket: TcpListener,
    token: String,
    deadline: Instant,
    pending: Vec<Candidate>,
}

struct Candidate {
    stream: TcpStream,
    line: [u8; TOKEN_LEN + 1],
    read: usize,
    deadline: Instant,
}

impl Listener {
    pub fn new(socket: TcpListener) -> io::Result<Self> {
        if !socket.local_addr()?.ip().is_loopback() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        socket.set_nonblocking(true)?;
        let mut bytes = [0; TOKEN_LEN / 2];
        getrandom::getrandom(&mut bytes).map_err(|_| io::Error::other("no entropy"))?;
        Ok(Self {
            socket,
            token: bytes.iter().map(|b| format!("{b:02x}")).collect(),
            deadline: Instant::now() + Duration::from_secs(20),
            pending: Vec::new(),
        })
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    // Called on the GUI tick. Bound both work and memory, and never read into
    // the following Hello frame, even when TCP coalesces both writes.
    pub fn poll(&mut self, now: Instant) -> io::Result<Option<TcpStream>> {
        if now >= self.deadline {
            return Err(io::ErrorKind::TimedOut.into());
        }
        while self.pending.len() < 8 {
            match self.socket.accept() {
                Ok((stream, _)) => {
                    stream.set_nonblocking(true)?;
                    self.pending.push(Candidate {
                        stream,
                        line: [0; TOKEN_LEN + 1],
                        read: 0,
                        deadline: now + Duration::from_secs(2),
                    });
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => return Err(err),
            }
        }
        for i in (0..self.pending.len()).rev() {
            let candidate = &mut self.pending[i];
            if now < candidate.deadline {
                match candidate.stream.read(&mut candidate.line[candidate.read..]) {
                    Ok(0) => (),
                    Ok(n) => {
                        candidate.read += n;
                        if candidate.read < candidate.line.len() {
                            continue;
                        }
                        if candidate.line[TOKEN_LEN] == b'\n'
                            && candidate.line[..TOKEN_LEN] == *self.token.as_bytes()
                        {
                            let stream = self.pending.swap_remove(i).stream;
                            stream.set_nodelay(true)?;
                            return Ok(Some(stream));
                        }
                    }
                    Err(err) if err.kind() == io::ErrorKind::WouldBlock => continue,
                    Err(_) => (),
                }
            }
            self.pending.swap_remove(i);
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_impostors_and_preserves_coalesced_hello() {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = socket.local_addr().unwrap().to_string();
        let mut listener = Listener::new(socket).unwrap();
        let _idle = TcpStream::connect(&addr).unwrap();
        let _wrong = connect(&addr, &"0".repeat(64)).unwrap();
        assert!(listener.poll(Instant::now()).unwrap().is_none());
        let mut client = connect(&addr, listener.token()).unwrap();
        let hello = b"{\"type\":\"hello\",\"version\":1}\n";
        client.write_all(hello).unwrap();
        let mut stream = loop {
            if let Some(s) = listener.poll(Instant::now()).unwrap() {
                break s;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let mut bytes = vec![0; hello.len()];
        stream.read_exact(&mut bytes).unwrap();
        assert_eq!(bytes, hello);
        assert!(connect("192.0.2.1:9", listener.token()).is_err());
        assert_eq!(
            listener.poll(listener.deadline).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }

    #[cfg(windows)]
    #[test]
    fn authenticated_tcp_peer_exchanges_snapshot_chat_and_shutdown() {
        use crate::extension_ipc::{Message, Peer, Role, Snapshot};
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = socket.local_addr().unwrap().to_string();
        let mut listener = Listener::new(socket).unwrap();
        let client = connect(&addr, listener.token()).unwrap();
        let mut scene = Peer::new(client, Role::Extension, Instant::now()).unwrap();
        scene.poll(Instant::now()).unwrap();
        let stream = loop {
            if let Some(s) = listener.poll(Instant::now()).unwrap() {
                break s;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        let mut host = Peer::new(stream, Role::Host, Instant::now()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !(host.connected() && scene.connected()) {
            assert!(Instant::now() < deadline);
            host.poll(Instant::now()).unwrap();
            scene.poll(Instant::now()).unwrap();
            std::thread::sleep(Duration::from_millis(1));
        }
        let snapshot = Message::Snapshot(Snapshot {
            name: "团子".into(),
            ..Default::default()
        });
        let chat = Message::SendRoomChat {
            text: "你好".into(),
        };
        host.send(&snapshot).unwrap();
        host.send(&Message::Shutdown).unwrap();
        scene.send(&chat).unwrap();
        let (mut incoming, mut outgoing) = (Vec::new(), Vec::new());
        while incoming.is_empty() || outgoing.len() < 2 {
            assert!(Instant::now() < deadline);
            incoming.extend(host.poll(Instant::now()).unwrap());
            outgoing.extend(scene.poll(Instant::now()).unwrap());
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(incoming, [chat]);
        assert_eq!(outgoing, [snapshot, Message::Shutdown]);
    }
}
