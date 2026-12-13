//! LAN discovery wire format shared by the service and clients.
//!
//! UDP broadcast was chosen over mDNS: no extra dependency, no DNS-SD
//! service-type registration, and the packet is small enough to be trivially
//! audited. Scope is a single broadcast domain (same LAN); no WAN discovery.

use serde::{Deserialize, Serialize};

pub const DISCOVERY_FORMAT: &str = "piggy-room-discovery";
pub const DISCOVERY_QUERY_FORMAT: &str = "piggy-room-discovery-query";
pub const DISCOVERY_VERSION: u32 = 1;
/// Default UDP port for discovery (game TCP port is separate).
pub const DEFAULT_DISCOVERY_PORT: u16 = 47826;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomAd {
    pub code: String,
    #[serde(default)]
    pub room_name: String,
    #[serde(default)]
    pub host_name: String,
    #[serde(default)]
    pub has_password: bool,
    pub players: u8,
    pub max_players: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryPacket {
    pub format: String,
    pub version: u32,
    pub service: String,
    pub server_version: String,
    pub instance: String,
    /// LAN address clients should use (IP literal).
    pub addr: String,
    /// Game TCP port.
    pub port: u16,
    #[serde(default)]
    pub tls: bool,
    pub rooms: Vec<RoomAd>,
    pub sent_at_ms: i64,
}

impl DiscoveryPacket {
    pub fn validate(&self) -> bool {
        self.format == DISCOVERY_FORMAT
            && self.version == DISCOVERY_VERSION
            && self.service == "piggy-room"
            && !self.instance.is_empty()
            && !self.addr.is_empty()
            && self.port > 0
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscoveryQuery {
    pub format: String,
    pub version: u32,
}

impl DiscoveryQuery {
    pub fn new() -> Self {
        Self {
            format: DISCOVERY_QUERY_FORMAT.to_string(),
            version: DISCOVERY_VERSION,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
}

impl Default for DiscoveryQuery {
    fn default() -> Self {
        Self::new()
    }
}

pub fn parse_packet(bytes: &[u8]) -> Option<DiscoveryPacket> {
    let packet: DiscoveryPacket = serde_json::from_slice(bytes).ok()?;
    packet.validate().then_some(packet)
}

pub fn parse_query(bytes: &[u8]) -> Option<DiscoveryQuery> {
    let query: DiscoveryQuery = serde_json::from_slice(bytes).ok()?;
    (query.format == DISCOVERY_QUERY_FORMAT && query.version == DISCOVERY_VERSION).then_some(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn packet() -> DiscoveryPacket {
        DiscoveryPacket {
            format: DISCOVERY_FORMAT.to_string(),
            version: DISCOVERY_VERSION,
            service: "piggy-room".to_string(),
            server_version: "0.1.0-alpha.0".to_string(),
            instance: "abc12345".to_string(),
            addr: "192.0.2.22".to_string(),
            port: 47824,
            tls: false,
            rooms: vec![RoomAd {
                code: "ABC234".to_string(),
                room_name: "团子的房间".into(),
                host_name: "团子".into(),
                has_password: false,
                players: 2,
                max_players: 2,
            }],
            sent_at_ms: 1,
        }
    }

    #[test]
    fn packet_roundtrip() {
        let packet = packet();
        assert!(packet.validate());
        let parsed = parse_packet(&packet.to_bytes()).unwrap();
        assert_eq!(parsed, packet);
    }

    #[test]
    fn rejects_bad_packets_and_queries() {
        let mut bad = packet();
        bad.port = 0;
        assert!(!bad.validate());
        bad.port = 47824;
        bad.format = "other".to_string();
        assert!(!bad.validate());
        assert!(parse_query(br#"{"format":"piggy-room-discovery-query","version":1}"#).is_some());
        assert!(parse_query(br#"{"format":"piggy-room-discovery-query","version":2}"#).is_none());
    }
}
