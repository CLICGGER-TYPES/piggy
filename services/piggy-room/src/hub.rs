//! In-process room table: single lock, explicit seats, token-backed membership.
//!
//! The hub is transport-free. It takes a connection id and a caller-provided
//! `now_ms`, returns snapshots and event intents, and never touches sockets.
//! That keeps the state machine deterministic and directly unit testable.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use serde_json::{Value, json};

use crate::protocol::{ErrorCode, RoomError};
use crate::{room_code, token};

pub const DEFAULT_MAX_ROOMS: usize = 256;
pub const DEFAULT_MAX_PLAYERS: usize = 2;
pub const DEFAULT_MAX_NAME_CHARS: usize = 24;
pub const DEFAULT_RECONNECT_GRACE_MS: i64 = 60_000;
pub const DEFAULT_CODE_RETRIES: usize = 16;

/// Server-side room limits. M3.1 keeps these process-wide and static.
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerView {
    pub player_id: String,
    pub name: String,
    pub seat: u8,
    pub role: String,
    pub connected: bool,
    pub joined_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomView {
    pub code: String,
    pub created_at_ms: i64,
    pub seq: u64,
    pub status: String,
    pub host: String,
    pub players: Vec<PlayerView>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    PlayerJoined { room: RoomView, player: PlayerView },
    PlayerLeft { room: RoomView, player: PlayerView },
    RoomClosed { code: String, reason: &'static str },
}

impl EventKind {
    pub fn to_wire(&self) -> Value {
        match self {
            EventKind::PlayerJoined { room, player } => json!({
                "type": "player_joined",
                "room": room,
                "player": player,
            }),
            EventKind::PlayerLeft { room, player } => json!({
                "type": "player_left",
                "room": room,
                "player": player,
            }),
            EventKind::RoomClosed { code, reason } => json!({
                "type": "room_closed",
                "code": code,
                "reason": reason,
            }),
        }
    }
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
}

#[derive(Debug, Clone)]
struct TokenRecord {
    code: String,
    seat: u8,
    consumed: bool,
}

#[derive(Debug, Default)]
struct Inner {
    rooms: HashMap<String, Room>,
    tokens: HashMap<String, TokenRecord>,
    next_player: u64,
}

impl Inner {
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
            let view = room.view();
            events.push(HubEvent {
                targets: room.target_conns(),
                kind: EventKind::PlayerLeft {
                    room: view,
                    player: removed.view(),
                },
            });
        }
        events
    }

    fn create(
        &mut self,
        cfg: &HubConfig,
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
        };
        let room = Room {
            code: code.clone(),
            created_at_ms: now_ms,
            seq: 1,
            host: player_id.clone(),
            players: vec![player],
        };
        let view = room.view();
        self.tokens.insert(
            token_hash,
            TokenRecord {
                code,
                seat: 0,
                consumed: false,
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
        cfg: &HubConfig,
        code: &str,
        name: Option<&str>,
        token: Option<&str>,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        if self.member_of_conn(conn_id).is_some() {
            return Err(RoomError::new(ErrorCode::AlreadyInRoom));
        }
        if !self.rooms.contains_key(code) {
            return Err(RoomError::new(ErrorCode::UnknownRoom));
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
        if room.players.len() >= cfg.max_players {
            return Err(RoomError::new(ErrorCode::RoomFull));
        }
        if room
            .players
            .iter()
            .any(|p| p.name.to_lowercase() == name.to_lowercase())
        {
            return Err(RoomError::new(ErrorCode::NameTaken));
        }
        let seat = (0..cfg.max_players as u8)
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

    fn leave(&mut self, code: &str, token: &str) -> Result<(Left, Vec<HubEvent>), RoomError> {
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
        let view = room.view();
        let events = vec![HubEvent {
            targets: room.target_conns(),
            kind: EventKind::PlayerLeft {
                room: view,
                player: removed.view(),
            },
        }];
        Ok((
            Left {
                code: code.to_string(),
                left: true,
                room_closed: false,
            },
            events,
        ))
    }

    fn disconnect(&mut self, conn_id: u64, now_ms: i64) {
        for room in self.rooms.values_mut() {
            if let Some(player) = room
                .players
                .iter_mut()
                .find(|p| p.connected && p.conn_id == conn_id)
            {
                player.connected = false;
                player.disconnected_at_ms = Some(now_ms);
                room.seq += 1;
                return;
            }
        }
    }
}

/// Thread-safe room table.
#[derive(Debug)]
pub struct Hub {
    inner: Mutex<Inner>,
    cfg: HubConfig,
}

impl Hub {
    pub fn new(cfg: HubConfig) -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            cfg,
        }
    }

    pub fn config(&self) -> &HubConfig {
        &self.cfg
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|err| err.into_inner())
    }

    pub fn create(
        &self,
        name: &str,
        conn_id: u64,
        now_ms: i64,
    ) -> Result<(Issued, Vec<HubEvent>), RoomError> {
        let name = validate_name(name, self.cfg.max_name_chars)?;
        let mut inner = self.lock();
        let mut events = inner.sweep(now_ms, &self.cfg);
        match inner.create(&self.cfg, &name, conn_id, now_ms) {
            Ok((issued, mut more)) => {
                events.append(&mut more);
                Ok((issued, events))
            }
            Err(err) => Err(err),
        }
    }

    pub fn join(
        &self,
        code: &str,
        name: Option<&str>,
        token: Option<&str>,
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
        match inner.join(&self.cfg, &code, name.as_deref(), token, conn_id, now_ms) {
            Ok((issued, mut more)) => {
                events.append(&mut more);
                Ok((issued, events))
            }
            Err(err) => Err(err),
        }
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
        inner.state(&code, token, conn_id)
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
        match inner.leave(&code, token) {
            Ok((left, mut more)) => {
                events.append(&mut more);
                Ok((left, events))
            }
            Err(err) => Err(err),
        }
    }

    pub fn disconnect(&self, conn_id: u64, now_ms: i64) {
        let mut inner = self.lock();
        inner.disconnect(conn_id, now_ms);
    }

    pub fn stats(&self) -> HubStats {
        let inner = self.lock();
        HubStats {
            rooms: inner.rooms.len(),
            players: inner.rooms.values().map(|r| r.players.len()).sum(),
        }
    }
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

    const T0: i64 = 1_765_000_000_000;

    fn hub() -> Hub {
        Hub::new(HubConfig::default())
    }

    fn create(hub: &Hub, conn: u64, name: &str) -> Issued {
        hub.create(name, conn, T0).unwrap().0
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
}
