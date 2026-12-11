//! Client event stream consumed by the UI.

use serde::Serialize;

use crate::client::ConnectionState;
use crate::error::ClientError;
use crate::model::{
    PlayerSnapshot, RoomChatEvent, RoomGameSnapshot, RoomInteractEvent, RoomSnapshot,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientEvent {
    StateChanged { state: ConnectionState },
    PlayerJoined { player: PlayerSnapshot },
    PlayerLeft { player: PlayerSnapshot },
    SeatChanged { player_id: String, from: u8, to: u8 },
    RoomState { room: RoomSnapshot },
    Chat { message: RoomChatEvent },
    Interaction { interaction: RoomInteractEvent },
    GameUpdated { game: Option<RoomGameSnapshot> },
    Escalation { error: ClientError },
    Left { room_code: String },
}
