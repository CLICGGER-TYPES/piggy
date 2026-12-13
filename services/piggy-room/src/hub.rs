//! In-process room table: single lock, explicit seats, token-backed membership.
//!
//! The hub is transport-free. It takes a connection id and a caller-provided
//! `now_ms`, returns snapshots and event intents, and never touches sockets.
//! That keeps the state machine deterministic and directly unit testable.

use std::collections::{HashMap, VecDeque};
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::policy::Policy;
use crate::protocol::{
    ChatData, ErrorCode, GameData, InteractData, InteractionKind, PigPose, RoomError, SeatData,
};
use crate::room_game::{RoomGame, RoomGameView};
use crate::store::{LoadResult, Store, StoredPlayer, StoredRoom, StoredState};
use crate::{SERVICE_VERSION, room_code, token};

pub const DEFAULT_MAX_ROOMS: usize = 256;
pub const DEFAULT_MAX_PLAYERS: usize = 2;
pub const ROOM_CAPACITY_RANGE: std::ops::RangeInclusive<u8> = 2..=4;
const CHAT_HISTORY_LIMIT: usize = 20;
pub const DEFAULT_MAX_NAME_CHARS: usize = 24;
pub const DEFAULT_RECONNECT_GRACE_MS: i64 = 60_000;
pub const DEFAULT_CODE_RETRIES: usize = 16;

/// Server-side limits and defaults for new rooms.
#[derive(Debug, Clone)]
pub struct HubConfig {
    pub max_rooms: usize,
    pub max_players: usize,
    pub max_name_chars: usize,
    /// How long a disconnected seat is held for a token-based resume.
    pub reconnect_grace_ms: i64,
    /// Room-code collision retries before giving up.
    pub code_retries: usize,
}

impl Default for HubConfig {
    fn default() -> Self {
        Self {
            max_rooms: DEFAULT_MAX_ROOMS,
            max_players: DEFAULT_MAX_PLAYERS,
            max_name_chars: DEFAULT_MAX_NAME_CHARS,
            reconnect_grace_ms: DEFAULT_RECONNECT_GRACE_MS,
            code_retries: DEFAULT_CODE_RETRIES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Host,
    Guest,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Host => "host",
            Role::Guest => "guest",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub player_id: String,
    pub name: String,
    pub seat: u8,
    pub role: String,
    pub connected: bool,
    pub joined_at_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pig: Option<PigPose>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomView {
    pub code: String,
    pub created_at_ms: i64,
    pub seq: u64,
    pub status: String,
    pub host: String,
    pub players: Vec<PlayerView>,
    #[serde(default = "default_room_capacity")]
    pub max_players: u8,
    #[serde(default)]
    pub has_password: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<RoomGameView>,
}

fn default_room_capacity() -> u8 {
    DEFAULT_MAX_PLAYERS as u8
}

/// The caller's own seat. `token` is populated exactly once, on create/join.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct YouView {
    pub player_id: String,
    pub seat: u8,
    pub role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issued {
    pub room: RoomView,
    pub you: YouView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomState {
    pub room: RoomView,
    pub you: YouView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Left {
    pub code: String,
    pub left: bool,
    pub room_closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventKind {
    PlayerJoined {
        room: RoomView,
        player: PlayerView,
    },
    PlayerLeft {
        room: RoomView,
        player: PlayerView,
    },
    RoomClosed {
        code: String,
        reason: &'static str,
    },
    RoomChat(RoomChat),
    RoomInteract {
        room: String,
        seq: u64,
        from_player_id: String,
        from_name: String,
        target_player_id: String,
        target_name: String,
        kind: InteractionKind,
        item_id: Option<String>,
        item_name: Option<String>,
        at_ms: i64,
    },
    RoomGame {
        room: String,
        seq: u64,
        game: Option<RoomGameView>,
    },
}

impl EventKind {
    pub fn to_wire(&self) -> Value {
        serde_json::to_value(self).expect("event serializes")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomChat {
    room: String,
    seq: u64,
    from_player_id: String,
    from_name: String,
    text: Option<String>,
    emote: Option<String>,
    at_ms: i64,
}

/// An event plus the connection ids it should be written to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubEvent {
    pub targets: Vec<u64>,
    pub kind: EventKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HubStats {
    pub rooms: usize,
    pub players: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerLookup {
    pub room: String,
    pub player_id: String,
    pub name: String,
    pub conn_id: u64,
    pub connected: bool,
    pub ip: String,
}

#[derive(Debug, Clone)]
pub struct KickOutcome {
    pub conn_id: u64,
    pub room: String,
    pub player_id: String,
    pub name: String,
    pub room_closed: bool,
    pub events: Vec<HubEvent>,
}

/// Persistence state exposed to health/admin probes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersistInfo {
    pub enabled: bool,
    pub state_file: Option<String>,
    pub load_status: String,
    pub corrupt_backup: Option<String>,
    pub last_save_ms: Option<i64>,
    pub last_save_error: Option<String>,
    pub rooms_loaded: usize,
    pub players_loaded: usize,
}

impl Default for PersistInfo {
    fn default() -> Self {
        Self {
            enabled: false,
            state_file: None,
            load_status: "disabled".to_string(),
            corrupt_backup: None,
            last_save_ms: None,
            last_save_error: None,
            rooms_loaded: 0,
            players_loaded: 0,
        }
    }
}

/// Startup load result for logs and evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LoadReport {
    pub status: String,
    pub state_file: Option<String>,
    pub backup: Option<String>,
    pub reason: Option<String>,
    pub rooms: usize,
    pub players: usize,
}

#[derive(Debug)]
struct Player {
    player_id: String,
    name: String,
    seat: u8,
    role: Role,
    connected: bool,
    joined_at_ms: i64,
    token_hash: String,
    conn_id: u64,
    disconnected_at_ms: Option<i64>,
    pig: Option<PigPose>,
}

impl Player {
    fn view(&self) -> PlayerView {
        PlayerView {
            player_id: self.player_id.clone(),
            name: self.name.clone(),
            seat: self.seat,
            role: self.role.as_str().to_string(),
            connected: self.connected,
            joined_at_ms: self.joined_at_ms,
            pig: self.pig.clone(),
        }
    }
}

#[derive(Debug)]
struct Room {
    code: String,
    created_at_ms: i64,
    seq: u64,
    host: String,
    players: Vec<Player>,
    options: RoomOptions,
    chat: VecDeque<RoomChat>,
    game: RoomGame,
}

#[derive(Debug)]
struct RoomOptions {
    max_players: u8,
    password_hash: Option<token::PasswordHash>,
}

impl Room {
    fn view(&self) -> RoomView {
        RoomView {
            code: self.code.clone(),
            created_at_ms: self.created_at_ms,
            seq: self.seq,
            status: "open".to_string(),
            host: self.host.clone(),
            players: self.players.iter().map(Player::view).collect(),
            max_players: self.options.max_players,
            has_password: self.options.password_hash.is_some(),
            game: self.game.view(),
        }
    }

    fn targets_except(&self, player_id: &str) -> Vec<u64> {
        self.players
            .iter()
            .filter(|p| p.connected && p.player_id != player_id)
            .map(|p| p.conn_id)
            .collect()
    }

    fn target_conns(&self) -> Vec<u64> {
        self.players
            .iter()
            .filter(|p| p.connected)
            .map(|p| p.conn_id)
            .collect()
    }

    fn event(&self, kind: EventKind) -> HubEvent {
        HubEvent {
            targets: self.target_conns(),
            kind,
        }
    }

    fn game_event(&self) -> HubEvent {
        self.event(EventKind::RoomGame {
            room: self.code.clone(),
            seq: self.seq,
            game: self.game.view(),
        })
    }

    fn settle_game(&mut self, now_ms: i64) -> bool {
        let connected: Vec<_> = self
            .players
            .iter()
            .filter(|p| p.connected)
            .map(|p| p.player_id.as_str())
            .collect();
        self.game.settle(&connected, now_ms)
    }

    fn after_departure(&mut self, player_id: &str, now_ms: i64) -> Option<HubEvent> {
        let removed_pick = self.game.remove_pick(player_id, now_ms);
        let settled = self.settle_game(now_ms);
        (settled || removed_pick).then(|| self.game_event())
    }
}

#[derive(Debug, Clone)]
struct TokenRecord {
    code: String,
    seat: u8,
    consumed: bool,
    player_id: String,
    name: String,
}

#[derive(Debug, Default)]
struct Inner {
    rooms: HashMap<String, Room>,
    tokens: HashMap<String, TokenRecord>,
    peers: HashMap<u64, String>,
    next_player: u64,
    persist: PersistInfo,
}

impl Inner {
    fn peer_ip(&self, conn_id: u64) -> String {
        self.peers.get(&conn_id).cloned().unwrap_or_default()
    }

    fn resume_identity(&self, code: &str, token: &str) -> Option<(String, String)> {
        let record = self.tokens.get(&token::hash(token))?;
        if record.code != code {
            return None;
        }
        Some((record.player_id.clone(), record.name.clone()))
    }

    fn issue_player_id(&mut self) -> String {
        self.next_player = self.next_player.wrapping_add(1);
        format!("{:08x}", self.next_player)
    }

    fn member_of_conn(&self, conn_id: u64) -> Option<&str> {
        self.rooms
            .values()
            .find(|room| {
                room.players
                    .iter()
                    .any(|p| p.connected && p.conn_id == conn_id)
            })
            .map(|room| room.code.as_str())
    }

    fn authorize(&self, code: &str, token: &str) -> Result<TokenRecord, RoomError> {
        if !self.rooms.contains_key(code) {
            return Err(RoomError::new(ErrorCode::UnknownRoom));
        }
        let record = self
            .tokens
            .get(&token::hash(token))
            .cloned()
            .ok_or_else(|| RoomError::new(ErrorCode::Unauthorized))?;
        if record.consumed {
            return Err(RoomError::new(ErrorCode::TokenConsumed));
        }
        if record.code != code {
            return Err(RoomError::new(ErrorCode::TokenRoomMismatch));
        }
        let room = self.rooms.get(code).expect("checked above");
        if !room.players.iter().any(|p| p.seat == record.seat) {
            return Err(RoomError::new(ErrorCode::NotInRoom));
        }
        Ok(record)
    }

    fn close_room(&mut self, code: &str, reason: &'static str) -> (Vec<HubEvent>, bool) {
        let Some(room) = self.rooms.remove(code) else {
            return (Vec::new(), false);
        };
        let targets = room.target_conns();
        for player in &room.players {
            if let Some(record) = self.tokens.get_mut(&player.token_hash) {
                record.consumed = true;
            }
        }
        let event = HubEvent {
            targets,
            kind: EventKind::RoomClosed {
                code: code.to_string(),
                reason,
            },
        };
        (vec![event], true)
    }

    /// Drop seats whose reconnect grace expired. A host expiry closes the room.
    fn sweep(&mut self, now_ms: i64, cfg: &HubConfig) -> Vec<HubEvent> {
        let mut expired: Vec<(String, String, bool)> = Vec::new();
        for room in self.rooms.values() {
            for player in &room.players {
                if player.connected {
                    continue;
                }
                let Some(since) = player.disconnected_at_ms else {
                    continue;
                };
                if now_ms.saturating_sub(since) >= cfg.reconnect_grace_ms {
                    expired.push((
                        room.code.clone(),
                        player.player_id.clone(),
                        player.role == Role::Host,
                    ));
                }
            }
        }

        let mut events = Vec::new();
        for (code, player_id, is_host) in expired {
            if is_host {
                let (mut closed, _) = self.close_room(&code, "reconnect_timeout");
                events.append(&mut closed);
                continue;
            }
            let Some(room) = self.rooms.get_mut(&code) else {
                continue;
            };
            let Some(pos) = room.players.iter().position(|p| p.player_id == player_id) else {
                continue;
            };
            let removed = room.players.remove(pos);
            room.seq += 1;
            if let Some(record) = self.tokens.get_mut(&removed.token_hash) {
                record.consumed = true;
            }
            if room.players.is_empty() {
                self.rooms.remove(&code);
                continue;
            }
            let game_event = room.after_departure(&removed.player_id, now_ms);
            let view = room.view();
            events.push(HubEvent {
                targets: room.target_conns(),
                kind: EventKind::PlayerLeft {
                    room: view,
                    player: removed.view(),
                },
            });
            events.extend(game_event);
        }
        events
    }

    fn create(
        &mut self,
        cfg: &HubConfig,
        options: RoomOptions,
        name: &str,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        if self.member_of_conn(conn_id).is_some() {
            return Err(RoomError::new(ErrorCode::AlreadyInRoom));
        }
        if self.rooms.len() >= cfg.max_rooms {
            return Err(RoomError::new(ErrorCode::RoomLimit));
        }
        let code = room_code::generate_unique(|c| self.rooms.contains_key(c), cfg.code_retries)
            .ok_or_else(|| RoomError::new(ErrorCode::Internal))?;
        let token = token::generate().ok_or_else(|| RoomError::new(ErrorCode::Internal))?;
        let token_hash = token::hash(&token);
        let player_id = self.issue_player_id();
        let player = Player {
            player_id: player_id.clone(),
            name: name.to_string(),
            seat: 0,
            role: Role::Host,
            connected: true,
            joined_at_ms: now_ms,
            token_hash: token_hash.clone(),
            conn_id,
            disconnected_at_ms: None,
            pig: None,
        };
        let room = Room {
            code: code.clone(),
            created_at_ms: now_ms,
            seq: 1,
            host: player_id.clone(),
            players: vec![player],
            options,
            chat: VecDeque::new(),
            game: RoomGame::default(),
        };
        let view = room.view();
        self.tokens.insert(
            token_hash,
            TokenRecord {
                code,
                seat: 0,
                consumed: false,
                player_id: player_id.clone(),
                name: name.to_string(),
            },
        );
        self.rooms.insert(view.code.clone(), room);
        Ok((
            Issued {
                room: view,
                you: YouView {
                    player_id,
                    seat: 0,
                    role: Role::Host.as_str().to_string(),
                    token: Some(token),
                },
            },
            Vec::new(),
        ))
    }

    fn join(
        &mut self,
        code: &str,
        name: Option<&str>,
        token: Option<&str>,
        password: Option<&str>,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        if self.member_of_conn(conn_id).is_some() {
            return Err(RoomError::new(ErrorCode::AlreadyInRoom));
        }
        let room = self.rooms.get(code).ok_or(ErrorCode::UnknownRoom)?;
        if let Some(hash) = &room.options.password_hash
            && !token.is_some_and(|token| self.authorize(code, token).is_ok())
            && !hash.matches(password.unwrap_or_default().trim())
        {
            return Err(ErrorCode::BadPassword.into());
        }

        if let Some(token) = token {
            let record = self
                .tokens
                .get(&token::hash(token))
                .cloned()
                .ok_or_else(|| RoomError::new(ErrorCode::Unauthorized))?;
            if record.consumed {
                return Err(RoomError::new(ErrorCode::TokenConsumed));
            }
            if record.code != code {
                return Err(RoomError::new(ErrorCode::TokenRoomMismatch));
            }
            let room = self.rooms.get_mut(code).expect("checked above");
            let Some(player) = room.players.iter_mut().find(|p| p.seat == record.seat) else {
                return Err(RoomError::new(ErrorCode::NotInRoom));
            };
            if player.connected && player.conn_id != conn_id {
                return Err(RoomError::new(ErrorCode::TokenInUse));
            }
            player.connected = true;
            player.conn_id = conn_id;
            player.disconnected_at_ms = None;
            room.seq += 1;
            let view = room.view();
            let me = room
                .players
                .iter()
                .find(|p| p.seat == record.seat)
                .expect("seat exists")
                .view();
            return Ok((
                Issued {
                    room: view,
                    you: YouView {
                        player_id: me.player_id,
                        seat: me.seat,
                        role: me.role,
                        token: None,
                    },
                },
                Vec::new(),
            ));
        }

        let Some(name) = name else {
            return Err(RoomError::new(ErrorCode::BadRequest)
                .with_message("player.name is required to join"));
        };
        let token = token::generate().ok_or_else(|| RoomError::new(ErrorCode::Internal))?;
        let token_hash = token::hash(&token);
        let player_id = self.issue_player_id();
        let room = self.rooms.get_mut(code).expect("checked above");
        if room.players.len() >= usize::from(room.options.max_players) {
            return Err(RoomError::new(ErrorCode::RoomFull));
        }
        if room
            .players
            .iter()
            .any(|p| p.name.to_lowercase() == name.to_lowercase())
        {
            return Err(RoomError::new(ErrorCode::NameTaken));
        }
        let seat = (0..room.options.max_players)
            .find(|seat| !room.players.iter().any(|p| p.seat == *seat))
            .ok_or_else(|| RoomError::new(ErrorCode::RoomFull))?;
        let role = if room.players.is_empty() {
            Role::Host
        } else {
            Role::Guest
        };
        let player = Player {
            player_id: player_id.clone(),
            name: name.to_string(),
            seat,
            role,
            connected: true,
            joined_at_ms: now_ms,
            token_hash: token_hash.clone(),
            conn_id,
            disconnected_at_ms: None,
            pig: None,
        };
        let player_view = player.view();
        room.players.push(player);
        room.seq += 1;
        let view = room.view();
        let targets = room.targets_except(&player_id);
        self.tokens.insert(
            token_hash,
            TokenRecord {
                code: code.to_string(),
                seat,
                consumed: false,
                player_id: player_id.clone(),
                name: name.to_string(),
            },
        );
        Ok((
            Issued {
                room: view.clone(),
                you: YouView {
                    player_id,
                    seat,
                    role: role.as_str().to_string(),
                    token: Some(token),
                },
            },
            vec![HubEvent {
                targets,
                kind: EventKind::PlayerJoined {
                    room: view,
                    player: player_view,
                },
            }],
        ))
    }

    fn state(&mut self, code: &str, token: &str, conn_id: u64) -> Result<RoomState, RoomError> {
        if self
            .member_of_conn(conn_id)
            .is_some_and(|member| member != code)
        {
            return Err(RoomError::new(ErrorCode::AlreadyInRoom));
        }
        let record = self.authorize(code, token)?;
        let room = self.rooms.get_mut(code).expect("authorize checked");
        let (seat, player_id, role) = {
            let player = room
                .players
                .iter_mut()
                .find(|p| p.seat == record.seat)
                .ok_or_else(|| RoomError::new(ErrorCode::NotInRoom))?;
            if player.connected && player.conn_id != conn_id {
                return Err(RoomError::new(ErrorCode::TokenInUse));
            }
            if !player.connected {
                player.connected = true;
                player.conn_id = conn_id;
                player.disconnected_at_ms = None;
                room.seq += 1;
            }
            (
                player.seat,
                player.player_id.clone(),
                player.role.as_str().to_string(),
            )
        };
        Ok(RoomState {
            room: room.view(),
            you: YouView {
                player_id,
                seat,
                role,
                token: None,
            },
        })
    }

    fn pose(
        &mut self,
        code: &str,
        token: &str,
        pig: PigPose,
        conn_id: u64,
    ) -> Result<RoomView, RoomError> {
        let record = self.authorize(code, token)?;
        let room = self.rooms.get_mut(code).expect("authorize checked");
        let player = room
            .players
            .iter_mut()
            .find(|player| player.seat == record.seat)
            .ok_or_else(|| RoomError::new(ErrorCode::NotInRoom))?;
        if player.conn_id != conn_id {
            return Err(RoomError::new(ErrorCode::TokenInUse));
        }
        player.pig = Some(pig);
        room.seq += 1;
        Ok(room.view())
    }

    fn active_member(
        &mut self,
        seat: &SeatData,
        conn_id: u64,
    ) -> Result<(&mut Room, usize), RoomError> {
        let code = room_code::normalize(&seat.code).ok_or(ErrorCode::BadRoomCode)?;
        let record = self.authorize(&code, &seat.token)?;
        let room = self.rooms.get_mut(&code).expect("authorize checked");
        let pos = room
            .players
            .iter()
            .position(|p| p.seat == record.seat)
            .ok_or(ErrorCode::NotInRoom)?;
        if !room.players[pos].connected {
            return Err(ErrorCode::NotInRoom.into());
        }
        if room.players[pos].conn_id != conn_id {
            return Err(ErrorCode::TokenInUse.into());
        }
        Ok((room, pos))
    }

    fn leave(
        &mut self,
        code: &str,
        token: &str,
        now_ms: i64,
    ) -> Result<(Left, Vec<HubEvent>), RoomError> {
        let record = self.authorize(code, token)?;
        let removed = {
            let room = self.rooms.get_mut(code).expect("authorize checked");
            let pos = room
                .players
                .iter()
                .position(|p| p.seat == record.seat)
                .ok_or_else(|| RoomError::new(ErrorCode::NotInRoom))?;
            let player = room.players.remove(pos);
            room.seq += 1;
            if let Some(record) = self.tokens.get_mut(&player.token_hash) {
                record.consumed = true;
            }
            player
        };

        if removed.role == Role::Host {
            let (events, closed) = self.close_room(code, "host_left");
            return Ok((
                Left {
                    code: code.to_string(),
                    left: true,
                    room_closed: closed,
                },
                events,
            ));
        }

        let room = self.rooms.get_mut(code).expect("authorize checked");
        if room.players.is_empty() {
            self.rooms.remove(code);
            return Ok((
                Left {
                    code: code.to_string(),
                    left: true,
                    room_closed: false,
                },
                Vec::new(),
            ));
        }
        let game_event = room.after_departure(&removed.player_id, now_ms);
        let view = room.view();
        let mut events = vec![HubEvent {
            targets: room.target_conns(),
            kind: EventKind::PlayerLeft {
                room: view,
                player: removed.view(),
            },
        }];
        events.extend(game_event);
        Ok((
            Left {
                code: code.to_string(),
                left: true,
                room_closed: false,
            },
            events,
        ))
    }

    fn disconnect(&mut self, conn_id: u64, now_ms: i64) -> (bool, Option<HubEvent>) {
        for room in self.rooms.values_mut() {
            if let Some(player) = room
                .players
                .iter_mut()
                .find(|p| p.connected && p.conn_id == conn_id)
            {
                player.connected = false;
                player.disconnected_at_ms = Some(now_ms);
                room.seq += 1;
                let player_id = player.player_id.clone();
                let event = room.after_departure(&player_id, now_ms);
                return (true, event);
            }
        }
        (false, None)
    }

    fn to_stored(&self, now_ms: i64) -> StoredState {
        let mut rooms: Vec<&Room> = self.rooms.values().collect();
        rooms.sort_by(|a, b| a.code.cmp(&b.code));
        let rooms = rooms
            .into_iter()
            .map(|room| {
                let mut players: Vec<&Player> = room.players.iter().collect();
                players.sort_by_key(|player| player.seat);
                StoredRoom {
                    code: room.code.clone(),
                    created_at_ms: room.created_at_ms,
                    seq: room.seq,
                    host: room.host.clone(),
                    max_players: Some(room.options.max_players),
                    password_hash: room.options.password_hash.clone(),
                    players: players
                        .into_iter()
                        .map(|player| StoredPlayer {
                            player_id: player.player_id.clone(),
                            name: player.name.clone(),
                            seat: player.seat,
                            role: player.role.as_str().to_string(),
                            joined_at_ms: player.joined_at_ms,
                            token_hash: player.token_hash.clone(),
                            disconnected_at_ms: if player.connected {
                                None
                            } else {
                                player.disconnected_at_ms
                            },
                            pig: player.pig.clone(),
                        })
                        .collect(),
                }
            })
            .collect();
        StoredState::new(now_ms, SERVICE_VERSION, self.next_player, rooms)
    }

    fn apply_stored(
        &mut self,
        state: StoredState,
        default_capacity: u8,
        now_ms: i64,
    ) -> (usize, usize) {
        self.next_player = state.next_player;
        let mut players_total = 0;
        for room in state.rooms {
            let mut players = Vec::with_capacity(room.players.len());
            for stored in room.players {
                let role = if stored.role == "host" {
                    Role::Host
                } else {
                    Role::Guest
                };
                players.push(Player {
                    player_id: stored.player_id,
                    name: stored.name,
                    seat: stored.seat,
                    role,
                    connected: false,
                    joined_at_ms: stored.joined_at_ms,
                    token_hash: stored.token_hash,
                    conn_id: 0,
                    disconnected_at_ms: Some(now_ms),
                    pig: stored.pig,
                });
            }
            players_total += players.len();
            for player in &players {
                self.tokens.insert(
                    player.token_hash.clone(),
                    TokenRecord {
                        code: room.code.clone(),
                        seat: player.seat,
                        consumed: false,
                        player_id: player.player_id.clone(),
                        name: player.name.clone(),
                    },
                );
            }
            let max_players = room.max_players.unwrap_or_else(|| {
                let occupied = players.iter().map(|p| p.seat + 1).max().unwrap_or(0);
                default_capacity.max(occupied)
            });
            self.rooms.insert(
                room.code.clone(),
                Room {
                    code: room.code,
                    created_at_ms: room.created_at_ms,
                    seq: room.seq,
                    host: room.host,
                    players,
                    options: RoomOptions {
                        max_players,
                        password_hash: room.password_hash,
                    },
                    chat: VecDeque::new(),
                    game: RoomGame::default(),
                },
            );
        }
        (self.rooms.len(), players_total)
    }

    fn room_views(&self) -> Vec<RoomView> {
        let mut rooms: Vec<&Room> = self.rooms.values().collect();
        rooms.sort_by(|a, b| a.code.cmp(&b.code));
        rooms.into_iter().map(Room::view).collect()
    }

    fn dump(&self, now_ms: i64) -> Value {
        let active_tokens = self
            .tokens
            .values()
            .filter(|record| !record.consumed)
            .count();
        let consumed_tokens = self.tokens.len().saturating_sub(active_tokens);
        json!({
            "now_ms": now_ms,
            "next_player": self.next_player,
            "tokens": {
                "active": active_tokens,
                "consumed": consumed_tokens,
            },
            "rooms": self.room_views(),
        })
    }
}

/// Thread-safe room table.
#[derive(Debug)]
pub struct Hub {
    inner: Mutex<Inner>,
    cfg: HubConfig,
    store: Option<Store>,
    policy: Arc<Policy>,
}

impl Hub {
    pub fn new(cfg: HubConfig) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            cfg,
            store: None,
            policy: Policy::in_memory(),
        }
    }

    pub fn policy(&self) -> &Arc<Policy> {
        &self.policy
    }

    /// Open a hub without admin policy (tests / in-memory embedders).
    pub fn open(
        cfg: HubConfig,
        store: Option<Store>,
        now_ms: i64,
    ) -> io::Result<(Self, LoadReport)> {
        Self::open_with_policy(cfg, store, Policy::in_memory(), now_ms)
    }

    /// Open a hub, loading persisted state when a store is supplied.
    ///
    /// Corrupt files are quarantined by [`Store::load`] and the hub starts
    /// empty; I/O failures (cannot read, quarantine or write the fresh
    /// snapshot) abort startup so we never silently run without persistence.
    pub fn open_with_policy(
        cfg: HubConfig,
        store: Option<Store>,
        policy: Arc<Policy>,
        now_ms: i64,
    ) -> io::Result<(Self, LoadReport)> {
        let Some(store) = store else {
            return Ok((
                Self {
                    inner: Mutex::new(Inner::default()),
                    cfg,
                    store: None,
                    policy,
                },
                LoadReport {
                    status: "disabled".to_string(),
                    state_file: None,
                    backup: None,
                    reason: None,
                    rooms: 0,
                    players: 0,
                },
            ));
        };
        let state_file = store.path().display().to_string();
        let mut inner = Inner::default();
        inner.persist.enabled = true;
        inner.persist.state_file = Some(state_file.clone());

        let mut report = LoadReport {
            status: "fresh".to_string(),
            state_file: Some(state_file),
            backup: None,
            reason: None,
            rooms: 0,
            players: 0,
        };
        match store.load(now_ms)? {
            LoadResult::Missing => {
                inner.persist.load_status = "fresh".to_string();
            }
            LoadResult::Loaded(state) => {
                let (rooms, players) =
                    inner.apply_stored(*state, cfg.max_players.clamp(1, 8) as u8, now_ms);
                report.status = "restored".to_string();
                report.rooms = rooms;
                report.players = players;
                inner.persist.load_status = "restored".to_string();
                inner.persist.rooms_loaded = rooms;
                inner.persist.players_loaded = players;
            }
            LoadResult::Corrupt { backup, reason } => {
                let backup = backup.display().to_string();
                report.status = "recovered_corrupt".to_string();
                report.backup = Some(backup.clone());
                report.reason = Some(reason);
                inner.persist.load_status = "recovered_corrupt".to_string();
                inner.persist.corrupt_backup = Some(backup);
            }
        }

        let hub = Self {
            inner: Mutex::new(inner),
            cfg,
            store: Some(store),
            policy,
        };
        {
            let mut inner = hub.lock();
            let snapshot = inner.to_stored(now_ms);
            hub.store.as_ref().expect("store is set").save(&snapshot)?;
            inner.persist.last_save_ms = Some(now_ms);
        }
        Ok((hub, report))
    }

    pub fn config(&self) -> &HubConfig {
        &self.cfg
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }

    fn persist(&self, inner: &mut Inner, now_ms: i64) {
        let Some(store) = self.store.as_ref() else {
            return;
        };
        let snapshot = inner.to_stored(now_ms);
        match store.save(&snapshot) {
            Ok(()) => {
                inner.persist.last_save_ms = Some(now_ms);
                inner.persist.last_save_error = None;
            }
            Err(err) => {
                inner.persist.last_save_error = Some(err.to_string());
            }
        }
    }

    pub fn persistence(&self) -> PersistInfo {
        self.lock().persist.clone()
    }

    pub fn dump(&self, now_ms: i64) -> Value {
        self.lock().dump(now_ms)
    }

    pub(crate) fn room_views(&self) -> Vec<RoomView> {
        self.lock().room_views()
    }

    pub fn create(
        &self,
        name: &str,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        self.create_with_options(name, None, None, conn_id, now_ms)
    }

    pub fn create_with_options(
        &self,
        name: &str,
        max_players: Option<u8>,
        password: Option<&str>,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        let name = validate_name(name, self.cfg.max_name_chars)?;
        if max_players.is_some_and(|max| !ROOM_CAPACITY_RANGE.contains(&max)) {
            return Err(
                RoomError::new(ErrorCode::BadRequest).with_message("max_players must be 2..=4")
            );
        }
        let options = RoomOptions {
            max_players: max_players.unwrap_or(self.cfg.max_players.clamp(1, 8) as u8),
            password_hash: password_hash(password)?,
        };
        let mut inner = self.lock();
        let mut events = inner.sweep(now_ms, &self.cfg);
        let peer_ip = inner.peer_ip(conn_id);
        if let Err(code) = self
            .policy
            .check_create(Some(&name), Some(&peer_ip), now_ms)
        {
            self.persist(&mut inner, now_ms);
            return Err(RoomError::new(code));
        }
        let result = match inner.create(&self.cfg, options, &name, conn_id, now_ms) {
            Ok((issued, mut more)) => {
                events.append(&mut more);
                Ok((issued, events))
            }
            Err(err) => Err(err),
        };
        self.persist(&mut inner, now_ms);
        result
    }

    pub fn join(
        &self,
        code: &str,
        name: Option<&str>,
        token: Option<&str>,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        self.join_with_password(code, name, token, None, conn_id, now_ms)
    }

    pub fn join_with_password(
        &self,
        code: &str,
        name: Option<&str>,
        token: Option<&str>,
        password: Option<&str>,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        let code =
            room_code::normalize(code).ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
        let name = if token.is_some() {
            None
        } else {
            match name {
                Some(name) => Some(validate_name(name, self.cfg.max_name_chars)?),
                None => None,
            }
        };
        let mut inner = self.lock();
        let mut events = inner.sweep(now_ms, &self.cfg);
        if inner.rooms.contains_key(&code) {
            let peer_ip = inner.peer_ip(conn_id);
            let (resume_id, resume_name) = token
                .and_then(|token| inner.resume_identity(&code, token))
                .map(|(id, name)| (Some(id), Some(name)))
                .unwrap_or((None, None));
            let candidate_name = resume_name.as_deref().or(name.as_deref());
            if let Err(error_code) = self.policy.check_join(
                &code,
                resume_id.as_deref(),
                candidate_name,
                Some(&peer_ip),
                now_ms,
            ) {
                self.persist(&mut inner, now_ms);
                return Err(RoomError::new(error_code));
            }
        }
        let result = match inner.join(&code, name.as_deref(), token, password, conn_id, now_ms) {
            Ok((issued, mut more)) => {
                events.append(&mut more);
                Ok((issued, events))
            }
            Err(err) => Err(err),
        };
        self.persist(&mut inner, now_ms);
        result
    }

    pub fn state(
        &self,
        code: &str,
        token: &str,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<RoomState, RoomError> {
        let code =
            room_code::normalize(code).ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
        let mut inner = self.lock();
        let _ = inner.sweep(now_ms, &self.cfg);
        let result = inner.state(&code, token, conn_id);
        self.persist(&mut inner, now_ms);
        result
    }

    pub fn pose(
        &self,
        code: &str,
        token: &str,
        pig: PigPose,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<RoomView, RoomError> {
        let code =
            room_code::normalize(code).ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
        if !pig.valid() {
            return Err(RoomError::new(ErrorCode::BadRequest).with_message("pig pose is invalid"));
        }
        let mut inner = self.lock();
        let _ = inner.sweep(now_ms, &self.cfg);
        let result = inner.pose(&code, token, pig, conn_id);
        self.persist(&mut inner, now_ms);
        result
    }

    pub(crate) fn chat(
        &self,
        data: ChatData,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<HubEvent, RoomError> {
        let text = bounded_text(data.text.as_deref(), 80)?;
        let emote = bounded_text(data.emote.as_deref(), 16)?;
        if text.is_none() && emote.is_none() {
            return Err(RoomError::new(ErrorCode::BadRequest)
                .with_message("chat requires text or an emote"));
        }
        let mut inner = self.lock();
        let (room, sender) = inner.active_member(&data.seat, conn_id)?;
        room.seq += 1;
        let from = &room.players[sender];
        let chat = RoomChat {
            room: room.code.clone(),
            seq: room.seq,
            from_player_id: from.player_id.clone(),
            from_name: from.name.clone(),
            text,
            emote,
            at_ms: now_ms,
        };
        if room.chat.len() >= CHAT_HISTORY_LIMIT {
            room.chat.pop_front();
        }
        room.chat.push_back(chat.clone());
        Ok(room.event(EventKind::RoomChat(chat)))
    }

    pub(crate) fn interact(
        &self,
        data: InteractData,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<HubEvent, RoomError> {
        let mut inner = self.lock();
        let (room, sender) = inner.active_member(&data.seat, conn_id)?;
        let from = &room.players[sender];
        let target = room
            .players
            .iter()
            .find(|p| p.player_id == data.target_player_id)
            .ok_or_else(|| {
                RoomError::new(ErrorCode::BadRequest).with_message("target is not in the room")
            })?;
        if target.player_id == from.player_id && data.kind != InteractionKind::Wave {
            return Err(RoomError::new(ErrorCode::BadRequest)
                .with_message("interaction requires another player"));
        }
        room.seq += 1;
        Ok(room.event(EventKind::RoomInteract {
            room: room.code.clone(),
            seq: room.seq,
            from_player_id: from.player_id.clone(),
            from_name: from.name.clone(),
            target_player_id: target.player_id.clone(),
            target_name: target.name.clone(),
            kind: data.kind,
            item_id: data.item_id,
            item_name: data.item_name,
            at_ms: now_ms,
        }))
    }

    pub(crate) fn game(
        &self,
        data: GameData,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<HubEvent, RoomError> {
        let mut inner = self.lock();
        let (room, sender) = inner.active_member(&data.seat, conn_id)?;
        let sender = room.players[sender].player_id.clone();
        room.game.apply(data.action, sender, now_ms);
        room.settle_game(now_ms);
        room.seq += 1;
        Ok(room.game_event())
    }

    pub fn leave(
        &self,
        code: &str,
        token: &str,
        now_ms: i64,
    ) -> Result<(Left, Vec<HubEvent>), RoomError> {
        let code =
            room_code::normalize(code).ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
        let mut inner = self.lock();
        let mut events = inner.sweep(now_ms, &self.cfg);
        let result = match inner.leave(&code, token, now_ms) {
            Ok((left, mut more)) => {
                events.append(&mut more);
                Ok((left, events))
            }
            Err(err) => Err(err),
        };
        self.persist(&mut inner, now_ms);
        result
    }

    pub fn disconnect(&self, conn_id: u64, now_ms: i64) {
        self.disconnect_with_event(conn_id, now_ms);
    }

    pub(crate) fn disconnect_with_event(&self, conn_id: u64, now_ms: i64) -> Option<HubEvent> {
        let mut inner = self.lock();
        let (changed, event) = inner.disconnect(conn_id, now_ms);
        if changed {
            self.persist(&mut inner, now_ms);
        }
        event
    }

    pub fn note_peer(&self, conn_id: u64, ip: &str) {
        self.lock().peers.insert(conn_id, ip.to_string());
    }

    pub fn forget_peer(&self, conn_id: u64) {
        self.lock().peers.remove(&conn_id);
    }

    pub fn peer_ip(&self, conn_id: u64) -> String {
        self.lock().peer_ip(conn_id)
    }

    /// Resolve a live/known player by id, name (case-insensitive) or peer IP.
    pub fn find_players(&self, room_filter: Option<&str>, target: &str) -> Vec<PlayerLookup> {
        let filter = room_filter.and_then(room_code::normalize);
        let inner = self.lock();
        let mut found = Vec::new();
        for room in inner.rooms.values() {
            if let Some(filter) = &filter
                && &room.code != filter
            {
                continue;
            }
            for player in &room.players {
                let ip = inner.peer_ip(player.conn_id);
                if player.player_id == target
                    || player.name.eq_ignore_ascii_case(target)
                    || (!ip.is_empty() && ip == target)
                {
                    found.push(PlayerLookup {
                        room: room.code.clone(),
                        player_id: player.player_id.clone(),
                        name: player.name.clone(),
                        conn_id: player.conn_id,
                        connected: player.connected,
                        ip,
                    });
                }
            }
        }
        found
    }

    /// Remove one seat and return the connection that must be kicked.
    pub fn kick(&self, code: &str, player_id: &str, now_ms: i64) -> Result<KickOutcome, RoomError> {
        let code =
            room_code::normalize(code).ok_or_else(|| RoomError::new(ErrorCode::BadRoomCode))?;
        let mut inner = self.lock();
        let mut events = inner.sweep(now_ms, &self.cfg);
        let (removed, room_closed) = {
            let room = inner
                .rooms
                .get_mut(&code)
                .ok_or_else(|| RoomError::new(ErrorCode::UnknownRoom))?;
            let pos = room
                .players
                .iter()
                .position(|player| player.player_id == player_id)
                .ok_or_else(|| RoomError::new(ErrorCode::NotInRoom))?;
            let removed = room.players.remove(pos);
            room.seq += 1;
            if let Some(record) = inner.tokens.get_mut(&removed.token_hash) {
                record.consumed = true;
            }
            let is_host = removed.role == Role::Host;
            (removed, is_host)
        };

        let mut outcome = KickOutcome {
            conn_id: removed.conn_id,
            room: code.clone(),
            player_id: removed.player_id.clone(),
            name: removed.name.clone(),
            room_closed,
            events: Vec::new(),
        };
        if room_closed {
            let (mut closed, _) = inner.close_room(&code, "kicked_host");
            events.append(&mut closed);
            outcome.events = events;
            self.persist(&mut inner, now_ms);
            return Ok(outcome);
        }

        if let Some(room) = inner.rooms.get_mut(&code) {
            let game_event = room.after_departure(&removed.player_id, now_ms);
            let targets = room.target_conns();
            let view = room.view();
            let empty = room.players.is_empty();
            if empty {
                inner.rooms.remove(&code);
            } else {
                events.push(HubEvent {
                    targets,
                    kind: EventKind::PlayerLeft {
                        room: view,
                        player: removed.view(),
                    },
                });
                events.extend(game_event);
            }
        }
        outcome.events = events;
        self.persist(&mut inner, now_ms);
        Ok(outcome)
    }

    pub fn room_summaries(&self) -> Vec<(String, usize)> {
        self.room_ads()
            .into_iter()
            .map(|room| (room.code, usize::from(room.players)))
            .collect()
    }

    pub(crate) fn local_password(
        &self,
        code: &str,
        password: Option<&str>,
    ) -> Result<(), RoomError> {
        let hash = password_hash(password)?;
        let mut inner = self.lock();
        let room = inner.rooms.get_mut(code).ok_or(ErrorCode::UnknownRoom)?;
        room.options.password_hash = hash;
        room.seq += 1;
        Ok(())
    }

    pub(crate) fn room_ads(&self) -> Vec<crate::discovery::RoomAd> {
        let inner = self.lock();
        let mut rooms: Vec<_> = inner
            .rooms
            .values()
            .map(|room| {
                let host_name = room
                    .players
                    .iter()
                    .find(|p| p.role == Role::Host)
                    .map(|p| p.name.clone())
                    .unwrap_or_default();
                crate::discovery::RoomAd {
                    code: room.code.clone(),
                    room_name: format!("{host_name}的房间"),
                    host_name,
                    has_password: room.options.password_hash.is_some(),
                    players: room.players.len().min(u8::MAX as usize) as u8,
                    max_players: room.options.max_players,
                }
            })
            .collect();
        rooms.sort_unstable_by(|a, b| a.code.cmp(&b.code));
        rooms
    }

    pub fn stats(&self) -> HubStats {
        let inner = self.lock();
        HubStats {
            rooms: inner.rooms.len(),
            players: inner.rooms.values().map(|r| r.players.len()).sum(),
        }
    }
}

fn password_hash(password: Option<&str>) -> Result<Option<token::PasswordHash>, RoomError> {
    bounded_text(password, 32)?
        .map(|password| {
            token::PasswordHash::new(&password).ok_or_else(|| RoomError::new(ErrorCode::Internal))
        })
        .transpose()
}

fn bounded_text(value: Option<&str>, max_chars: usize) -> Result<Option<String>, RoomError> {
    let Some(text) = value.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    if text.chars().count() > max_chars {
        return Err(
            RoomError::new(ErrorCode::BadRequest).with_message("text exceeds its character limit")
        );
    }
    Ok(Some(text.to_string()))
}

/// Trim and validate a display name. Names are not identities; `player_id` is.
pub fn validate_name(raw: &str, max_chars: usize) -> Result<String, RoomError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 {
        return Err(RoomError::new(ErrorCode::BadRequest).with_message("name must not be empty"));
    }
    if count > max_chars {
        return Err(RoomError::new(ErrorCode::BadRequest).with_message("name is too long"));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(
            RoomError::new(ErrorCode::BadRequest).with_message("name contains control characters")
        );
    }
    Ok(trimmed.to_string())
}

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    const T0: i64 = 1_765_000_000_000;

    fn test_dir(name: &str) -> PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/m3.2")
            .join(format!("hub-{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn hub() -> Hub {
        Hub::new(HubConfig::default())
    }

    fn create(hub: &Hub, conn: u64, name: &str) -> Issued {
        hub.create(name, conn, T0).unwrap().0
    }

    #[test]
    fn old_room_view_defaults_to_two_public_seats_and_no_game() {
        let room: RoomView = serde_json::from_value(json!({
            "code": "ABC234", "created_at_ms": 1, "seq": 1,
            "status": "open", "host": "00000001", "players": [],
        }))
        .unwrap();
        assert_eq!(room.max_players, 2);
        assert!(!room.has_password);
        assert!(room.game.is_none());
    }

    #[test]
    fn chat_history_keeps_only_the_latest_twenty_items() {
        let hub = hub();
        let issued = create(&hub, 1, "Host");
        let code = issued.room.code;
        let token = issued.you.token.unwrap();
        for at_ms in 1..=25 {
            let data = ChatData {
                seat: SeatData {
                    code: code.clone(),
                    token: token.clone(),
                },
                text: Some(format!("message {at_ms}")),
                emote: None,
            };
            hub.chat(data, 1, at_ms).unwrap();
        }
        let inner = hub.lock();
        let items = &inner.rooms[&code].chat;
        assert_eq!(items.len(), 20);
        assert_eq!(items[0].text.as_deref(), Some("message 6"));
        assert_eq!(items[19].text.as_deref(), Some("message 25"));
    }

    #[test]
    fn pose_is_visible_to_the_room_snapshot() {
        let hub = hub();
        let issued = create(&hub, 1, "甲");
        let token = issued.you.token.as_deref().unwrap();
        let pose = PigPose {
            name: "甲".to_string(),
            skin: "mint".to_string(),
            action: "idle".to_string(),
            x: 250,
            y: 700,
            at_ms: 1,
            version: 1,
        };
        let room = hub
            .pose(&issued.room.code, token, pose.clone(), 1, T0)
            .unwrap();
        assert_eq!(room.players[0].pig.as_ref(), Some(&pose));
        let state = hub.state(&issued.room.code, token, 1, T0 + 1).unwrap();
        assert_eq!(state.room.players[0].pig.as_ref(), Some(&pose));
    }

    #[test]
    fn create_issues_valid_code_and_token() {
        let hub = hub();
        let issued = create(&hub, 1, "甲");
        assert!(room_code::is_valid(&issued.room.code));
        assert_eq!(issued.room.players.len(), 1);
        assert_eq!(issued.you.role, "host");
        assert_eq!(issued.you.seat, 0);
        let token = issued.you.token.unwrap();
        assert!(token::is_well_formed(&token));
        assert_eq!(
            hub.stats(),
            HubStats {
                rooms: 1,
                players: 1
            }
        );
    }

    #[test]
    fn second_connection_joins_as_guest_and_third_hits_full() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let (b, events) = hub.join(&a.room.code, Some("乙"), None, 2, T0 + 1).unwrap();
        assert_eq!(b.you.role, "guest");
        assert_eq!(b.you.seat, 1);
        assert_eq!(
            b.you.token.as_deref().map(token::is_well_formed),
            Some(true)
        );
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].targets, vec![1]);

        let err = hub
            .join(&a.room.code, Some("丙"), None, 3, T0 + 2)
            .unwrap_err();
        assert!(err.is(ErrorCode::RoomFull));
    }

    #[test]
    fn duplicate_name_is_rejected_case_insensitively() {
        let hub = hub();
        let a = create(&hub, 1, "Tuanzi");
        let err = hub
            .join(&a.room.code, Some("tuanzi"), None, 2, T0)
            .unwrap_err();
        assert!(err.is(ErrorCode::NameTaken));
    }

    #[test]
    fn state_requires_matching_token_and_room() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let b = create(&hub, 2, "乙");
        let token_a = a.you.token.as_deref().unwrap();

        let state = hub.state(&a.room.code, token_a, 1, T0).unwrap();
        assert_eq!(state.you.player_id, a.you.player_id);
        assert!(state.you.token.is_none());

        let err = hub.state(&b.room.code, token_a, 3, T0).unwrap_err();
        assert!(err.is(ErrorCode::TokenRoomMismatch));

        let err = hub.state(&a.room.code, &"0".repeat(64), 3, T0).unwrap_err();
        assert!(err.is(ErrorCode::Unauthorized));

        let err = hub.state("ZZZZZZ", token_a, 3, T0).unwrap_err();
        assert!(err.is(ErrorCode::UnknownRoom));
    }

    #[test]
    fn leave_guest_keeps_room_and_consumes_token() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        let token_b = b.you.token.unwrap();

        let (left, events) = hub.leave(&a.room.code, &token_b, T0 + 5).unwrap();
        assert!(left.left);
        assert!(!left.room_closed);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].targets, vec![1]);

        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0 + 5)
            .unwrap();
        assert_eq!(state.room.players.len(), 1);

        let err = hub.state(&a.room.code, &token_b, 3, T0 + 5).unwrap_err();
        assert!(err.is(ErrorCode::TokenConsumed));

        let err = hub
            .join(&a.room.code, None, Some(&token_b), 3, T0 + 5)
            .unwrap_err();
        assert!(err.is(ErrorCode::TokenConsumed));
    }

    #[test]
    fn host_leave_closes_room() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        let token_a = a.you.token.clone().unwrap();

        let (left, events) = hub.leave(&a.room.code, &token_a, T0 + 1).unwrap();
        assert!(left.room_closed);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].targets, vec![2]);
        assert!(matches!(events[0].kind, EventKind::RoomClosed { .. }));
        assert_eq!(
            hub.stats(),
            HubStats {
                rooms: 0,
                players: 0
            }
        );

        let err = hub
            .state(&a.room.code, b.you.token.as_deref().unwrap(), 2, T0 + 1)
            .unwrap_err();
        assert!(err.is(ErrorCode::UnknownRoom));
    }

    #[test]
    fn token_resume_after_disconnect_and_in_use_guard() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let token_a = a.you.token.clone().unwrap();

        let err = hub.state(&a.room.code, &token_a, 9, T0).unwrap_err();
        assert!(err.is(ErrorCode::TokenInUse));

        hub.disconnect(1, T0 + 1);
        let resumed = hub
            .join(&a.room.code, None, Some(&token_a), 9, T0 + 2)
            .unwrap()
            .0;
        assert_eq!(resumed.you.player_id, a.you.player_id);
        assert_eq!(resumed.room.players.len(), 1);

        hub.disconnect(9, T0 + 3);
        let state = hub.state(&a.room.code, &token_a, 10, T0 + 4).unwrap();
        assert_eq!(state.you.seat, 0);
    }

    #[test]
    fn grace_expiry_drops_guest_seat() {
        let hub = Hub::new(HubConfig {
            reconnect_grace_ms: 1_000,
            ..HubConfig::default()
        });
        let a = create(&hub, 1, "甲");
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        hub.disconnect(2, T0 + 10);

        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0 + 20)
            .unwrap();
        assert_eq!(state.room.players.len(), 2);

        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0 + 1_100)
            .unwrap();
        assert_eq!(state.room.players.len(), 1);
        let err = hub
            .state(&a.room.code, b.you.token.as_deref().unwrap(), 2, T0 + 1_100)
            .unwrap_err();
        assert!(err.is(ErrorCode::TokenConsumed));
    }

    #[test]
    fn host_grace_expiry_closes_room() {
        let hub = Hub::new(HubConfig {
            reconnect_grace_ms: 100,
            ..HubConfig::default()
        });
        let a = create(&hub, 1, "甲");
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        hub.disconnect(1, T0);

        // The guest polls after the host grace ends: the room is gone.
        let err = hub
            .state(&a.room.code, b.you.token.as_deref().unwrap(), 2, T0 + 200)
            .unwrap_err();
        assert!(err.is(ErrorCode::UnknownRoom));
        assert_eq!(
            hub.stats(),
            HubStats {
                rooms: 0,
                players: 0
            }
        );
    }

    #[test]
    fn one_connection_cannot_hold_two_seats() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let err = hub.join(&a.room.code, Some("乙"), None, 1, T0).unwrap_err();
        assert!(err.is(ErrorCode::AlreadyInRoom));
        let err = hub.create("乙", 1, T0).unwrap_err();
        assert!(err.is(ErrorCode::AlreadyInRoom));
    }

    #[test]
    fn state_cannot_switch_rooms_on_one_connection() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        let b = create(&hub, 2, "乙");
        let err = hub
            .state(&b.room.code, b.you.token.as_deref().unwrap(), 1, T0)
            .unwrap_err();
        assert!(err.is(ErrorCode::AlreadyInRoom));
        assert!(
            hub.state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0)
                .is_ok()
        );
    }

    #[test]
    fn room_limit_is_enforced() {
        let hub = Hub::new(HubConfig {
            max_rooms: 1,
            ..HubConfig::default()
        });
        let _ = create(&hub, 1, "甲");
        let err = hub.create("乙", 2, T0).unwrap_err();
        assert!(err.is(ErrorCode::RoomLimit));
    }

    #[test]
    fn bad_codes_and_names_are_rejected() {
        let hub = hub();
        let _a = create(&hub, 1, "甲");
        for code in ["", "ABC", "ABC23O", "ZZZZZ!"] {
            let err = hub.join(code, Some("乙"), None, 2, T0).unwrap_err();
            assert!(err.is(ErrorCode::BadRoomCode), "{code}");
        }
        assert!(
            hub.join("ZZZZZZ", Some("乙"), None, 2, T0)
                .unwrap_err()
                .is(ErrorCode::UnknownRoom)
        );
        assert!(
            hub.create("   ", 3, T0)
                .unwrap_err()
                .is(ErrorCode::BadRequest)
        );
        assert!(
            hub.create(&"长".repeat(25), 3, T0)
                .unwrap_err()
                .is(ErrorCode::BadRequest)
        );
    }

    #[test]
    fn sequence_advances_on_changes() {
        let hub = hub();
        let a = create(&hub, 1, "甲");
        assert_eq!(a.room.seq, 1);
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        assert_eq!(b.room.seq, 2);
        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0)
            .unwrap();
        assert_eq!(state.room.seq, 2);
        hub.leave(&a.room.code, b.you.token.as_deref().unwrap(), T0)
            .unwrap();
        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0)
            .unwrap();
        assert_eq!(state.room.seq, 3);
    }

    #[test]
    fn persistence_roundtrip_restores_rooms_and_tokens() {
        let dir = test_dir("restore");
        let path = dir.join("state.json");
        let cfg = HubConfig::default();
        let (hub, report) = Hub::open(cfg.clone(), Some(Store::new(&path)), T0).unwrap();
        assert_eq!(report.status, "fresh");

        let a = hub.create("甲", 1, T0).unwrap().0;
        let token_a = a.you.token.clone().unwrap();
        let b = hub
            .join(&a.room.code, Some("乙"), None, 2, T0 + 1)
            .unwrap()
            .0;
        let token_b = b.you.token.clone().unwrap();
        hub.disconnect(1, T0 + 2);
        hub.disconnect(2, T0 + 3);
        assert_eq!(hub.persistence().last_save_error, None);

        let raw = fs::read_to_string(&path).unwrap();
        assert!(
            !raw.contains(&token_a),
            "plaintext token must not be stored"
        );
        assert!(raw.contains(&token::hash(&token_a)));

        let (reopened, report) = Hub::open(cfg, Some(Store::new(&path)), T0 + 10).unwrap();
        assert_eq!(report.status, "restored");
        assert_eq!(report.rooms, 1);
        assert_eq!(report.players, 2);
        assert_eq!(
            reopened.stats(),
            HubStats {
                rooms: 1,
                players: 2
            }
        );
        assert_eq!(reopened.persistence().load_status, "restored");

        let state = reopened.state(&a.room.code, &token_a, 9, T0 + 11).unwrap();
        assert_eq!(state.you.player_id, a.you.player_id);
        assert_eq!(state.you.seat, 0);
        assert_eq!(state.room.players.len(), 2);
        assert!(state.room.players[0].connected);

        let state_b = reopened.state(&a.room.code, &token_b, 10, T0 + 12).unwrap();
        assert_eq!(state_b.you.player_id, b.you.player_id);
        assert_eq!(state_b.you.seat, 1);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn corrupt_persisted_file_starts_empty_and_quarantines() {
        let dir = test_dir("corrupt");
        let path = dir.join("state.json");
        fs::write(&path, b"{broken").unwrap();
        let (hub, report) = Hub::open(HubConfig::default(), Some(Store::new(&path)), T0).unwrap();
        assert_eq!(report.status, "recovered_corrupt");
        let backup = report.backup.expect("backup path");
        assert!(PathBuf::from(&backup).exists());
        assert_eq!(fs::read(&backup).unwrap(), b"{broken");
        assert_eq!(
            hub.stats(),
            HubStats {
                rooms: 0,
                players: 0
            }
        );
        assert_eq!(hub.persistence().load_status, "recovered_corrupt");
        assert_eq!(
            hub.persistence().corrupt_backup.as_deref(),
            Some(backup.as_str())
        );

        // The fresh snapshot is valid and new rooms work.
        let recreated = fs::read_to_string(&path).unwrap();
        assert!(recreated.contains("\"rooms\": []"), "{recreated}");
        let created = hub.create("新", 1, T0 + 1).unwrap().0;
        assert_eq!(created.room.players.len(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn save_failure_sets_last_error_but_keeps_serving() {
        let dir = test_dir("save-error");
        let path = dir.join("state.json");
        let (hub, _) = Hub::open(HubConfig::default(), Some(Store::new(&path)), T0).unwrap();
        assert_eq!(hub.persistence().last_save_error, None);

        fs::remove_dir_all(&dir).unwrap();
        fs::write(&dir, b"now a file").unwrap();

        let created = hub.create("甲", 1, T0 + 1).unwrap().0;
        assert_eq!(created.room.players.len(), 1);
        let persistence = hub.persistence();
        assert!(persistence.last_save_error.is_some(), "{persistence:?}");
        assert_eq!(
            hub.stats(),
            HubStats {
                rooms: 1,
                players: 1
            }
        );
        fs::remove_file(&dir).unwrap();
    }

    #[test]
    fn restored_seat_uses_fresh_grace_then_closes_room() {
        let dir = test_dir("grace");
        let path = dir.join("state.json");
        let cfg = HubConfig {
            reconnect_grace_ms: 100,
            ..HubConfig::default()
        };
        let (hub, _) = Hub::open(cfg.clone(), Some(Store::new(&path)), T0).unwrap();
        let a = hub.create("甲", 1, T0).unwrap().0;
        let token = a.you.token.unwrap();
        drop(hub);

        let (reopened, report) = Hub::open(cfg, Some(Store::new(&path)), T0 + 1_000).unwrap();
        assert_eq!(report.status, "restored");
        let state = reopened.state(&a.room.code, &token, 9, T0 + 1_050).unwrap();
        assert_eq!(state.you.player_id, a.you.player_id);

        // Reconnecting resets the seat, but the saved seat expires if untouched.
        let (reopened, _) = Hub::open(
            HubConfig {
                reconnect_grace_ms: 100,
                ..HubConfig::default()
            },
            Some(Store::new(&path)),
            T0 + 2_000,
        )
        .unwrap();
        let err = reopened
            .state(&a.room.code, &token, 10, T0 + 2_200)
            .unwrap_err();
        assert!(err.is(ErrorCode::UnknownRoom));
        assert_eq!(
            reopened.stats(),
            HubStats {
                rooms: 0,
                players: 0
            }
        );
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod m34_tests {
    use super::*;
    use crate::audit::AuditLog;
    use crate::policy::{BanRequest, BanScope, TargetIds};
    use std::fs;

    const T0: i64 = 1_765_000_000_000;

    fn dir(name: &str) -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/m3.4")
            .join(format!("hub-{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn audit(dir: &std::path::Path) -> AuditLog {
        AuditLog::new(dir.join("audit.log"))
    }

    #[test]
    fn global_ban_blocks_join_until_unban() {
        let dir = dir("ban");
        let hub = Hub::new(HubConfig::default());
        hub.note_peer(1, "10.1.1.1");
        let a = hub.create("甲", 1, T0).unwrap().0;
        let ban = hub
            .policy()
            .ban(
                BanRequest {
                    scope: BanScope::Global,
                    target: TargetIds {
                        player_id: Some(a.you.player_id.clone()),
                        name: Some("甲".to_string()),
                        ip: None,
                    },
                    duration_ms: None,
                },
                "unix:test",
                &audit(&dir),
                T0,
            )
            .unwrap();

        hub.note_peer(2, "10.1.1.2");
        let err = hub.join(&a.room.code, Some("甲"), None, 2, T0).unwrap_err();
        assert!(err.is(ErrorCode::Banned), "{err}");

        hub.policy()
            .unban(&ban.id, "unix:test", &audit(&dir), T0 + 1)
            .unwrap();
        hub.note_peer(3, "10.1.1.3");
        assert!(hub.join(&a.room.code, Some("乙"), None, 3, T0 + 2).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn whitelist_denies_strangers_and_allows_member() {
        let dir = dir("whitelist");
        let hub = Hub::new(HubConfig::default());
        hub.note_peer(1, "10.2.2.1");
        let a = hub.create("甲", 1, T0).unwrap().0;
        hub.policy()
            .set_whitelist(true, "unix:test", &audit(&dir), T0)
            .unwrap();
        hub.note_peer(2, "10.2.2.2");
        let err = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap_err();
        assert!(err.is(ErrorCode::WhitelistDenied), "{err}");

        hub.policy()
            .add_whitelist(
                TargetIds {
                    player_id: None,
                    name: Some("乙".to_string()),
                    ip: None,
                },
                "unix:test",
                &audit(&dir),
                T0 + 1,
            )
            .unwrap();
        assert!(hub.join(&a.room.code, Some("乙"), None, 2, T0 + 2).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn kick_removes_seat_and_consumes_token() {
        let hub = Hub::new(HubConfig::default());
        let a = hub.create("甲", 1, T0).unwrap().0;
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        let token_b = b.you.token.unwrap();
        let outcome = hub.kick(&a.room.code, &b.you.player_id, T0 + 1).unwrap();
        assert_eq!(outcome.player_id, b.you.player_id);
        assert!(!outcome.room_closed);
        assert_eq!(outcome.conn_id, 2);
        assert_eq!(outcome.events.len(), 1);

        let state = hub
            .state(&a.room.code, a.you.token.as_deref().unwrap(), 1, T0 + 2)
            .unwrap();
        assert_eq!(state.room.players.len(), 1);
        let err = hub.state(&a.room.code, &token_b, 2, T0 + 2).unwrap_err();
        assert!(err.is(ErrorCode::TokenConsumed), "{err}");
    }

    #[test]
    fn kick_host_closes_room_and_blocks_resume() {
        let hub = Hub::new(HubConfig::default());
        let a = hub.create("甲", 1, T0).unwrap().0;
        let b = hub.join(&a.room.code, Some("乙"), None, 2, T0).unwrap().0;
        let outcome = hub.kick(&a.room.code, &a.you.player_id, T0 + 1).unwrap();
        assert!(outcome.room_closed);
        assert_eq!(outcome.events.len(), 1);
        let err = hub
            .join(&a.room.code, None, b.you.token.as_deref(), 3, T0 + 2)
            .unwrap_err();
        assert!(err.is(ErrorCode::UnknownRoom), "{err}");
    }
}
