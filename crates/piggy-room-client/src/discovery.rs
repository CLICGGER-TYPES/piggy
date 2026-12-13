//! UDP LAN discovery client (broadcast query + collect advertisements).

use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub use piggy_room::discovery::{DISCOVERY_FORMAT, DISCOVERY_VERSION, DiscoveryPacket, RoomAd};
use piggy_room::discovery::{DiscoveryQuery, parse_packet};

pub const DEFAULT_DISCOVERY_PORT: u16 = piggy_room::discovery::DEFAULT_DISCOVERY_PORT;

/// Broadcast query on the default LAN port.
pub fn discover(timeout: Duration) -> io::Result<Vec<DiscoveryPacket>> {
    discover_on(DEFAULT_DISCOVERY_PORT, timeout)
}

pub fn discover_on(port: u16, timeout: Duration) -> io::Result<Vec<DiscoveryPacket>> {
    let target = SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), port);
    discover_from(target, timeout)
}

/// Query a concrete target (used by tests and manual diagnosis).
pub fn discover_from(target: SocketAddr, timeout: Duration) -> io::Result<Vec<DiscoveryPacket>> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    socket.send_to(&DiscoveryQuery::new().to_bytes(), target)?;
    let deadline = Instant::now() + timeout;
    let mut buffer = [0u8; 2048];
    let mut found: Vec<DiscoveryPacket> = Vec::new();
    loop {
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        socket.set_read_timeout(Some(deadline - now))?;
        match socket.recv_from(&mut buffer) {
            Ok((size, _source)) => {
                let Some(packet) = parse_packet(&buffer[..size]) else {
                    continue;
                };
                if let Some(existing) = found
                    .iter_mut()
                    .find(|existing| existing.instance == packet.instance)
                {
                    if packet.sent_at_ms > existing.sent_at_ms {
                        *existing = packet;
                    }
                } else {
                    found.push(packet);
                }
            }
            Err(err)
                if err.kind() == io::ErrorKind::WouldBlock
                    || err.kind() == io::ErrorKind::TimedOut =>
            {
                break;
            }
            Err(err) => return Err(err),
        }
    }
    found.sort_by(|a, b| (a.addr.as_str(), a.port).cmp(&(b.addr.as_str(), b.port)));
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use piggy_room::discovery::{DISCOVERY_FORMAT, DISCOVERY_VERSION, RoomAd};

    fn packet(instance: &str, sent: i64) -> DiscoveryPacket {
        DiscoveryPacket {
            tls: false,
            format: DISCOVERY_FORMAT.to_string(),
            version: DISCOVERY_VERSION,
            service: "piggy-room".to_string(),
            server_version: "test".to_string(),
            instance: instance.to_string(),
            addr: "127.0.0.1".to_string(),
            port: 47824,
            rooms: vec![RoomAd {
                code: "ABC234".to_string(),
                room_name: "团子的房间".into(),
                host_name: "团子".into(),
                has_password: false,
                players: 2,
                max_players: 2,
            }],
            sent_at_ms: sent,
        }
    }

    #[test]
    fn collects_and_dedupes_local_responses() {
        let server = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        let addr = server.local_addr().unwrap();
        let worker = std::thread::spawn(move || {
            let mut buffer = [0u8; 1024];
            let (size, source) = server.recv_from(&mut buffer).unwrap();
            assert!(piggy_room::discovery::parse_query(&buffer[..size]).is_some());
            server
                .send_to(&packet("aaa", 1).to_bytes(), source)
                .unwrap();
            server
                .send_to(&packet("aaa", 2).to_bytes(), source)
                .unwrap();
            server
                .send_to(&packet("bbb", 1).to_bytes(), source)
                .unwrap();
        });
        let found = discover_from(addr, Duration::from_millis(800)).unwrap();
        worker.join().unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].instance, "aaa");
        assert_eq!(found[0].sent_at_ms, 2);
        assert_eq!(found[1].instance, "bbb");
    }

    #[test]
    fn timeout_returns_empty() {
        let socket = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        let addr = socket.local_addr().unwrap();
        let found = discover_from(addr, Duration::from_millis(120)).unwrap();
        assert!(found.is_empty());
    }
}
