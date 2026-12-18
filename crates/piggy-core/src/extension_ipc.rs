//! Versioned, bounded JSON lines for private desktop and scene connections.

use serde::{Deserialize, Serialize};

pub const VERSION: u16 = 1;
pub const CHAT_HISTORY: usize = 12;
pub const CHAT_LIMIT: usize = 80;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RoomChatEntry {
    pub id: u64,
    pub sender_id: String,
    pub sender_name: String,
    pub text: String,
    pub is_self: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct VisitorSnapshot {
    pub player_id: String,
    pub name: String,
    pub skin: String,
    pub action: String,
    pub bubble: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub name: String,
    pub skin: String,
    /// Only the owner's visible slots travel over IPC. Visitors stay independent.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub wardrobe: std::collections::BTreeMap<crate::wardrobe::WardrobeSlot, String>,
    pub happiness: u8,
    pub satiety: u8,
    #[serde(default)]
    pub visitors: Vec<VisitorSnapshot>,
    #[serde(default)]
    pub has_visitors: bool,
    #[serde(default)]
    pub room_connected: bool,
    #[serde(default)]
    pub room_code: Option<String>,
    #[serde(default)]
    pub room_chat: Vec<RoomChatEntry>,
    // Version 1 hosts pre-dating chat reject unknown outgoing messages.
    #[serde(default)]
    pub room_commands: bool,
    /// Older hosts reject unknown messages. Negotiate chirps explicitly.
    #[serde(default)]
    pub scene_voice: bool,
    #[serde(default)]
    pub save_dir: Option<String>,
    #[serde(default)]
    pub bubble: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Hello {
        version: u16,
    },
    Snapshot(Snapshot),
    SendRoomChat {
        text: String,
    },
    SendRoomInteract {
        target_player_id: String,
        action: String,
    },
    Chirp {
        profile: u8,
        pitch_hz: u16,
        duration_ms: u8,
        soft: bool,
    },
    Heartbeat,
    Shutdown,
}

#[cfg(any(windows, test))]
pub mod loopback;

mod protocol {
    use super::*;
    use std::io::{self, Read, Write};
    #[cfg(windows)]
    use std::net::TcpStream as Stream;
    #[cfg(unix)]
    use std::os::unix::net::UnixStream as Stream;
    use std::time::{Duration, Instant};

    const MAX_FRAME: usize = 16_384;
    const MAX_BUFFER: usize = 4 * MAX_FRAME;
    pub const HEARTBEAT: Duration = Duration::from_secs(2);
    const TIMEOUT: Duration = Duration::from_secs(20);

    #[derive(Clone, Copy)]
    pub enum Role {
        Host,
        Extension,
    }

    impl Role {
        fn can_send(self, message: &Message) -> bool {
            matches!(
                (self, message),
                (Self::Host, Message::Snapshot(_) | Message::Shutdown)
                    | (
                        Self::Extension,
                        Message::SendRoomChat { .. }
                            | Message::SendRoomInteract { .. }
                            | Message::Chirp { .. }
                    )
            )
        }
    }

    pub struct Peer {
        stream: Stream,
        role: Role,
        input: Vec<u8>,
        output: Vec<u8>,
        connected: bool,
        last_rx: Instant,
        last_heartbeat: Instant,
    }

    impl Peer {
        pub fn new(stream: Stream, role: Role, now: Instant) -> io::Result<Self> {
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
            if !self.connected || !self.role.can_send(message) {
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
                (true, Role::Extension, message) if Role::Host.can_send(&message) => {
                    messages.push(message)
                }
                (true, Role::Host, message) if Role::Extension.can_send(&message) => {
                    messages.push(message)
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

    #[cfg(all(test, unix))]
    mod tests {
        use super::*;

        #[test]
        fn handshake_snapshot_heartbeat_and_shutdown() {
            let (host, extension) = Stream::pair().unwrap();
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
                wardrobe: [
                    (crate::wardrobe::WardrobeSlot::Base, "peach".into()),
                    (crate::wardrobe::WardrobeSlot::Head, "beret".into()),
                ]
                .into(),
                happiness: 75,
                satiety: 40,
                ..Snapshot::default()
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
        fn legacy_snapshot_and_full_room_roundtrip() {
            let mut snapshot: Snapshot = serde_json::from_str(
                r#"{"name":"团子","skin":"mint","happiness":81,"satiety":47}"#,
            )
            .unwrap();
            assert!(
                !snapshot.has_visitors
                    && snapshot.visitors.is_empty()
                    && snapshot.save_dir.is_none()
            );
            assert!(
                !snapshot.room_connected
                    && snapshot.room_code.is_none()
                    && snapshot.room_chat.is_empty()
                    && !snapshot.room_commands
            );
            snapshot.room_commands = true;
            snapshot.room_connected = true;
            snapshot.room_code = Some("ABC234".into());
            snapshot.room_chat = (0..CHAT_HISTORY)
                .map(|id| RoomChatEntry {
                    id: id as u64,
                    sender_name: "薄荷".repeat(8),
                    sender_id: "p2".into(),
                    text: "🐷".repeat(CHAT_LIMIT),
                    is_self: id % 2 == 0,
                })
                .collect();
            snapshot.has_visitors = true;
            snapshot.visitors = (1..=3)
                .map(|id| VisitorSnapshot {
                    player_id: id.to_string(),
                    name: "访客".into(),
                    action: "play".into(),
                    skin: "wizard".into(),
                    bubble: Some("你好".repeat(300)),
                })
                .collect();
            let (host, extension) = Stream::pair().unwrap();
            let now = Instant::now();
            let mut host = Peer::new(host, Role::Host, now).unwrap();
            let mut extension = Peer::new(extension, Role::Extension, now).unwrap();
            host.poll(now).unwrap();
            extension.poll(now).unwrap();
            host.poll(now).unwrap();
            let message = Message::Snapshot(snapshot);
            host.send(&message).unwrap();
            host.poll(now).unwrap();
            assert_eq!(extension.poll(now).unwrap(), [message]);
        }

        #[test]
        fn room_commands_require_handshake_and_travel_only_to_host() {
            let (a, b) = Stream::pair().unwrap();
            let now = Instant::now();
            let mut host = Peer::new(a, Role::Host, now).unwrap();
            let mut scene = Peer::new(b, Role::Extension, now).unwrap();
            let chat = Message::SendRoomChat {
                text: "你好\n世界".into(),
            };
            let wave = Message::SendRoomInteract {
                target_player_id: "p2".into(),
                action: "wave".into(),
            };
            assert!(scene.send(&chat).is_err());
            scene.poll(now).unwrap();
            host.poll(now).unwrap();
            scene.poll(now).unwrap();
            assert!(host.send(&wave).is_err());
            assert!(host.send(&chat).is_err());
            assert!(scene.send(&Message::Shutdown).is_err());
            assert!(scene.send(&Message::Snapshot(Snapshot::default())).is_err());
            assert!(
                scene
                    .send(&Message::SendRoomChat {
                        text: "长".repeat(MAX_FRAME)
                    })
                    .is_err()
            );
            scene.send(&chat).unwrap();
            scene.send(&wave).unwrap();
            scene.poll(now).unwrap();
            assert_eq!(host.poll(now).unwrap(), [chat, wave]);
            // A malformed peer cannot bypass the receive-side role check.
            scene.queue(&Message::Shutdown).unwrap();
            scene.poll(now).unwrap();
            assert_eq!(
                host.poll(now).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }

        #[test]
        fn keeps_partial_frame_and_rejects_wrong_version() {
            let (mut host, extension) = Stream::pair().unwrap();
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
            let (mut host, extension) = Stream::pair().unwrap();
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

pub use protocol::{HEARTBEAT, Peer, Role};
