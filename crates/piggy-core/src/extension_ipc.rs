//! Versioned, bounded JSON lines for an extension's private Unix socket pair.

use serde::{Deserialize, Serialize};

pub const VERSION: u16 = 1;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub name: String,
    pub skin: String,
    pub happiness: u8,
    pub satiety: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Hello { version: u16 },
    Snapshot(Snapshot),
    Heartbeat,
    Shutdown,
}

#[cfg(unix)]
mod unix {
    use super::*;
    use std::io::{self, Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::{Duration, Instant};

    const MAX_FRAME: usize = 4096;
    const MAX_BUFFER: usize = 4 * MAX_FRAME;
    pub const HEARTBEAT: Duration = Duration::from_secs(2);
    const TIMEOUT: Duration = Duration::from_secs(20);

    #[derive(Clone, Copy)]
    pub enum Role {
        Host,
        Extension,
    }

    pub struct Peer {
        stream: UnixStream,
        role: Role,
        input: Vec<u8>,
        output: Vec<u8>,
        connected: bool,
        last_rx: Instant,
        last_heartbeat: Instant,
    }

    impl Peer {
        pub fn new(stream: UnixStream, role: Role, now: Instant) -> io::Result<Self> {
            stream.set_nonblocking(true)?;
            let mut peer = Self {
                stream,
                role,
                input: Vec::new(),
                output: Vec::new(),
                connected: false,
                last_rx: now,
                last_heartbeat: now,
            };
            peer.queue(&Message::Hello { version: VERSION })?;
            Ok(peer)
        }

        pub fn connected(&self) -> bool {
            self.connected
        }

        pub fn send(&mut self, message: &Message) -> io::Result<()> {
            if !self.connected
                || !matches!(self.role, Role::Host)
                || !matches!(message, Message::Snapshot(_) | Message::Shutdown)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid outgoing IPC message",
                ));
            }
            self.queue(message)
        }

        pub fn poll(&mut self, now: Instant) -> io::Result<Vec<Message>> {
            let mut messages = Vec::new();
            let mut bytes = [0u8; MAX_FRAME];
            for _ in 0..4 {
                let count = match self.stream.read(&mut bytes) {
                    Ok(0) => return Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
                    Ok(count) => count,
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                };
                self.input.extend_from_slice(&bytes[..count]);
                while let Some(end) = self.input.iter().position(|&byte| byte == b'\n') {
                    if end >= MAX_FRAME {
                        return Err(invalid("IPC frame too large"));
                    }
                    let message = serde_json::from_slice(&self.input[..end])?;
                    self.input.drain(..=end);
                    self.receive(message, &mut messages)?;
                    self.last_rx = now;
                }
                if self.input.len() >= MAX_FRAME {
                    return Err(invalid("IPC frame too large"));
                }
            }
            if now.duration_since(self.last_rx) >= TIMEOUT {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "IPC heartbeat expired",
                ));
            }
            if self.connected && now.duration_since(self.last_heartbeat) >= HEARTBEAT {
                self.queue(&Message::Heartbeat)?;
                self.last_heartbeat = now;
            }
            self.flush()?;
            Ok(messages)
        }

        fn receive(&mut self, message: Message, messages: &mut Vec<Message>) -> io::Result<()> {
            match (self.connected, self.role, message) {
                (false, _, Message::Hello { version: VERSION }) => self.connected = true,
                (false, _, Message::Hello { .. }) => {
                    return Err(invalid("unsupported IPC version"));
                }
                (true, _, Message::Heartbeat) => {}
                (true, Role::Extension, message @ (Message::Snapshot(_) | Message::Shutdown)) => {
                    messages.push(message);
                }
                _ => return Err(invalid("unexpected IPC message")),
            }
            Ok(())
        }

        fn queue(&mut self, message: &Message) -> io::Result<()> {
            let line = serde_json::to_vec(message)?;
            if line.len() >= MAX_FRAME || line.len() + 1 + self.output.len() > MAX_BUFFER {
                return Err(invalid("IPC output too large"));
            }
            self.output.extend(line);
            self.output.push(b'\n');
            Ok(())
        }

        fn flush(&mut self) -> io::Result<()> {
            while !self.output.is_empty() {
                match self.stream.write(&self.output) {
                    Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero)),
                    Ok(count) => {
                        self.output.drain(..count);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        }
    }

    fn invalid(message: &'static str) -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, message)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn handshake_snapshot_heartbeat_and_shutdown() {
            let (host, extension) = UnixStream::pair().unwrap();
            let now = Instant::now();
            let mut host = Peer::new(host, Role::Host, now).unwrap();
            let mut extension = Peer::new(extension, Role::Extension, now).unwrap();
            assert!(host.send(&Message::Shutdown).is_err());
            host.poll(now).unwrap();
            extension.poll(now).unwrap();
            host.poll(now).unwrap();
            assert!(host.connected() && extension.connected());

            let snapshot = Message::Snapshot(Snapshot {
                name: "团子".into(),
                skin: "mint".into(),
                happiness: 75,
                satiety: 40,
            });
            host.send(&snapshot).unwrap();
            host.poll(now).unwrap();
            assert_eq!(extension.poll(now).unwrap(), [snapshot]);

            let tick = now + HEARTBEAT;
            host.poll(tick).unwrap();
            assert!(extension.poll(tick).unwrap().is_empty());
            host.send(&Message::Shutdown).unwrap();
            host.poll(tick).unwrap();
            assert_eq!(extension.poll(tick).unwrap(), [Message::Shutdown]);
            drop(host);
            assert_eq!(
                extension.poll(tick).unwrap_err().kind(),
                io::ErrorKind::UnexpectedEof
            );
        }

        #[test]
        fn keeps_partial_frame_and_rejects_wrong_version() {
            let (mut host, extension) = UnixStream::pair().unwrap();
            let now = Instant::now();
            let mut extension = Peer::new(extension, Role::Extension, now).unwrap();
            host.write_all(br#"{"type":"hello","#).unwrap();
            extension.poll(now).unwrap();
            assert!(!extension.connected());
            host.write_all(b"\"version\":99}\n").unwrap();
            assert_eq!(
                extension.poll(now).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }

        #[test]
        fn bounds_unterminated_frames_and_times_out_silent_peers() {
            let (mut host, extension) = UnixStream::pair().unwrap();
            let now = Instant::now();
            let mut extension = Peer::new(extension, Role::Extension, now).unwrap();
            assert_eq!(
                extension.poll(now + TIMEOUT).unwrap_err().kind(),
                io::ErrorKind::TimedOut
            );
            host.write_all(&[b'x'; MAX_FRAME]).unwrap();
            assert_eq!(
                extension.poll(now).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
    }
}

#[cfg(unix)]
pub use unix::{HEARTBEAT, Peer, Role};
