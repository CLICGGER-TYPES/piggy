//! Client-side snapshot and invite types.
//!
//! These mirror the JSON the server already emits; they do not duplicate the
//! protocol codec, which stays in `piggy_room::protocol`.

use serde::{Deserialize, Serialize};

pub use piggy_room::protocol::PigPose;

use crate::error::{ClientError, ClientErrorCode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSnapshot {
    pub player_id: String,
    pub name: String,
    pub seat: u8,
    pub role: String,
    pub connected: bool,
    pub joined_at_ms: i64,
    #[serde(default)]
    pub pig: Option<PigPose>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomSnapshot {
    pub code: String,
    pub created_at_ms: i64,
    pub seq: u64,
    pub status: String,
    pub host: String,
    pub players: Vec<PlayerSnapshot>,
}

impl RoomSnapshot {
    pub fn player(&self, player_id: &str) -> Option<&PlayerSnapshot> {
        self.players.iter().find(|p| p.player_id == player_id)
    }

    pub fn seat_of(&self, player_id: &str) -> Option<u8> {
        self.player(player_id).map(|player| player.seat)
    }
}

/// Stable view of the local seat for UI/status display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionInfo {
    pub player_id: String,
    pub seat: u8,
    pub role: String,
    pub room_code: String,
}

/// Invite link shared between players.
///
/// Format: `piggy-room://<addr>/<code>[?token=<64 hex>]`
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomInvite {
    pub addr: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl RoomInvite {
    pub fn new(addr: &str, code: &str, token: Option<&str>) -> Result<Self, ClientError> {
        let code = piggy_room::room_code::normalize(code)
            .ok_or_else(|| ClientError::new(ClientErrorCode::InviteInvalid))?;
        if addr.trim().is_empty() {
            return Err(ClientError::new(ClientErrorCode::InviteInvalid));
        }
        Ok(Self {
            addr: addr.trim().to_string(),
            code,
            token: token
                .map(|token| token.trim().to_string())
                .filter(|t| !t.is_empty()),
        })
    }

    pub fn parse(input: &str) -> Result<Self, ClientError> {
        let rest = input
            .trim()
            .strip_prefix("piggy-room://")
            .ok_or_else(|| ClientError::new(ClientErrorCode::InviteInvalid))?;
        let (addr, tail) = rest
            .split_once('/')
            .ok_or_else(|| ClientError::new(ClientErrorCode::InviteInvalid))?;
        let (code, query) = match tail.split_once('?') {
            Some((code, query)) => (code, Some(query)),
            None => (tail, None),
        };
        let mut token = None;
        if let Some(query) = query {
            for pair in query.split('&') {
                if let Some(value) = pair.strip_prefix("token=") {
                    token = Some(value.to_string());
                }
            }
        }
        Self::new(addr, code, token.as_deref())
    }

    pub fn render(&self) -> String {
        match &self.token {
            Some(token) => format!("piggy-room://{}/{}?token={token}", self.addr, self.code),
            None => format!("piggy-room://{}/{}", self.addr, self.code),
        }
    }
}

impl std::fmt::Display for RoomInvite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_roundtrip_with_token() {
        let invite = RoomInvite::new("127.0.0.1:47824", "abc-234", Some("abc")).unwrap();
        assert_eq!(invite.code, "ABC234");
        let rendered = invite.render();
        assert_eq!(rendered, "piggy-room://127.0.0.1:47824/ABC234?token=abc");
        assert_eq!(RoomInvite::parse(&rendered).unwrap(), invite);
    }

    #[test]
    fn invite_roundtrip_without_token() {
        let invite = RoomInvite::parse(" piggy-room://example:1/ABC234 ").unwrap();
        assert_eq!(invite.addr, "example:1");
        assert_eq!(invite.code, "ABC234");
        assert_eq!(invite.token, None);
        assert_eq!(invite.render(), "piggy-room://example:1/ABC234");
    }

    #[test]
    fn invite_rejects_bad_input() {
        for bad in [
            "",
            "ABC234",
            "piggy-room://",
            "piggy-room://host",
            "piggy-room://host/ABC",
            "piggy-room://host/ABC230",
            "https://host/ABC234",
        ] {
            assert!(RoomInvite::parse(bad).is_err(), "{bad} should be rejected");
        }
    }

    #[test]
    fn snapshot_helpers() {
        let room: RoomSnapshot = serde_json::from_value(serde_json::json!({
            "code": "ABC234",
            "created_at_ms": 1,
            "seq": 2,
            "status": "open",
            "host": "p1",
            "players": [
                {"player_id": "p1", "name": "A", "seat": 0, "role": "host", "connected": true, "joined_at_ms": 1}
            ]
        }))
        .unwrap();
        assert!(room.player("p1").is_some());
        assert_eq!(room.seat_of("p1"), Some(0));
        assert!(room.player("p2").is_none());
    }
}
