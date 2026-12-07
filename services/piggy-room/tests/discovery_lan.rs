//! LAN discovery integration: service answers a unicast query with its rooms.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::time::Duration;

use serde_json::json;

use piggy_room::discovery::{DiscoveryQuery, parse_packet};
use piggy_room::protocol::PROTOCOL;
use piggy_room::server::{RunningServer, ServerConfig};

fn create_room(addr: std::net::SocketAddr, name: &str) -> String {
    let stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut writer = stream;
    let send = |writer: &mut TcpStream, value: serde_json::Value| {
        let mut line = serde_json::to_vec(&value).unwrap();
        line.push(b'\n');
        writer.write_all(&line).unwrap();
        writer.flush().unwrap();
    };
    send(&mut writer, json!({"op":"hello","data":{"proto":PROTOCOL}}));
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    send(
        &mut writer,
        json!({"id":1,"op":"create","data":{"player":{"name":name}}}),
    );
    line.clear();
    reader.read_line(&mut line).unwrap();
    let reply: serde_json::Value = serde_json::from_str(line.trim_end()).unwrap();
    reply["data"]["room"]["code"].as_str().unwrap().to_string()
}

#[test]
fn discovery_query_returns_room_and_address() {
    let mut cfg = ServerConfig {
        listen: "127.0.0.1:0".parse().unwrap(),
        log: false,
        discovery_port: Some(0),
        advertise_addr: Some("127.0.0.1".parse().unwrap()),
        discovery_interval_ms: 200,
        ..ServerConfig::default()
    };
    cfg.health_listen = None;
    let server = RunningServer::start(cfg).unwrap();
    let code = create_room(server.addr, "甲");
    let discovery = server.discovery_addr.expect("discovery socket");
    let target = std::net::SocketAddr::new("127.0.0.1".parse().unwrap(), discovery.port());
    let socket = std::net::UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_millis(800)))
        .unwrap();
    socket
        .send_to(&DiscoveryQuery::new().to_bytes(), target)
        .unwrap();
    let mut buffer = [0u8; 2048];
    let (size, _) = socket.recv_from(&mut buffer).unwrap();
    let packet = parse_packet(&buffer[..size]).expect("discovery packet");
    assert_eq!(packet.addr, "127.0.0.1");
    assert_eq!(packet.port, server.addr.port());
    assert!(packet.rooms.iter().any(|room| room.code == code));
    let room = packet.rooms.iter().find(|room| room.code == code).unwrap();
    assert_eq!(room.players, 1);
    assert_eq!(room.max_players, 2);
}
