//! Client-side snapshot and invite types.
//!
//! These mirror the JSON the server already emits; they do not duplicate the
//! protocol codec, which stays in `piggy_room::protocol`.

use serde::{Deserialize, Serialize};

pub use piggy_room::protocol::{Gesture, InteractionKind, PigPose};
pub use piggy_room::room_game::{RoomGameView as RoomGameSnapshot, RoundState};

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
    #[serde(default = "legacy_room_capacity")]
    pub max_players: u8,
    #[serde(default)]
    pub has_password: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<RoomGameSnapshot>,
}

fn legacy_room_capacity() -> u8 {
    piggy_room::hub::DEFAULT_MAX_PLAYERS as u8
}

impl RoomSnapshot {
    pub fn player(&self, player_id: &str) -> Option<&PlayerSnapshot> {
        self.players.iter().find(|p| p.player_id == player_id)
    }

    pub fn seat_of(&self, player_id: &str) -> Option<u8> {
        self.player(player_id).map(|player| player.seat)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomChatEvent {
    pub room: String,
    pub seq: u64,
    pub from_player_id: String,
    pub from_name: String,
    pub text: Option<String>,
    pub emote: Option<String>,
    pub at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomInteractEvent {
    pub room: String,
    pub seq: u64,
    pub from_player_id: String,
    pub from_name: String,
    pub target_player_id: String,
    pub target_name: String,
    pub kind: InteractionKind,
    pub item_id: Option<String>,
    pub item_name: Option<String>,
    pub at_ms: i64,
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
/// Uses `piggy-room://` for TCP and `piggy-room+tls://` for TLS.
/// Both schemes carry `<addr>/<code>[?token=<64 hex>]`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomInvite {
    pub addr: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tls: bool,
}

impl RoomInvite {
    pub fn new(addr: &str, code: &str, token: Option<&str>) -> Result<Self, ClientError> {
        Self::new_with_tls(addr, code, token, false)
    }

    pub fn new_with_tls(
        addr: &str,
        code: &str,
        token: Option<&str>,
        tls: bool,
    ) -> Result<Self, ClientError> {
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
            tls,
        })
    }

    pub fn parse(input: &str) -> Result<Self, ClientError> {
        let (rest, tls) = match input.trim().split_once("://") {
            Some(("piggy-room", rest)) => (rest, false),
            Some(("piggy-room+tls", rest)) => (rest, true),
            _ => return Err(ClientError::new(ClientErrorCode::InviteInvalid)),
        };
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
        Self::new_with_tls(addr, code, token.as_deref(), tls)
    }

    pub fn render(&self) -> String {
        let scheme = if self.tls {
            "piggy-room+tls"
        } else {
            "piggy-room"
        };
        match &self.token {
            Some(token) => format!("{scheme}://{}/{}?token={token}", self.addr, self.code),
            None => format!("{scheme}://{}/{}", self.addr, self.code),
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
        assert!(!invite.tls);
        assert_eq!(invite.render(), "piggy-room://example:1/ABC234");
    }

    #[test]
    fn tls_invite_roundtrip() {
        let invite = RoomInvite::new_with_tls("[::1]:47824", "abc-234", Some("abc"), true).unwrap();
        assert_eq!(
            invite.render(),
            "piggy-room+tls://[::1]:47824/ABC234?token=abc"
        );
        assert_eq!(RoomInvite::parse(&invite.render()).unwrap(), invite);

        let invite = RoomInvite::parse("piggy-room+tls://example:1/ABC234").unwrap();
        assert!(invite.tls);
        assert_eq!(invite.token, None);
        assert_eq!(invite.render(), "piggy-room+tls://example:1/ABC234");
    }

    #[test]
    fn game_snapshot_roundtrips_picking_and_settled() {
        let picking = serde_json::json!({
            "round_id": 1, "state": "picking", "submitted": ["p1"],
            "winners": [], "summary": "", "scores": {}, "updated_at_ms": 10
        });
        let game: RoomGameSnapshot = serde_json::from_value(picking.clone()).unwrap();
        assert_eq!(game.state, RoundState::Picking);
        assert_eq!(game.choices, None);
        assert_eq!(serde_json::to_value(game).unwrap(), picking);

        let settled = serde_json::json!({
            "round_id": 1, "state": "settled", "submitted": ["p1", "p2"],
            "choices": {"p1": "rock", "p2": "scissors"}, "winners": ["p1"],
            "summary": "p1 wins", "scores": {"p1": 1}, "updated_at_ms": 11
        });
        let game: RoomGameSnapshot = serde_json::from_value(settled.clone()).unwrap();
        assert_eq!(game.state, RoundState::Settled);
        assert_eq!(game.choices.as_ref().unwrap()["p1"], Gesture::Rock);
        assert_eq!(serde_json::to_value(game).unwrap(), settled);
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
        assert_eq!(room.max_players, 2);
        assert!(!room.has_password);
        assert!(room.game.is_none());
    }
}
