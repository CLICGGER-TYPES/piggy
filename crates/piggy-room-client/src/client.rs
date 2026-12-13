//! RoomClient: connection state machine, reconnect/backoff, event stream.
//!
//! The client is poll-driven: callers invoke [`RoomClient::poll`] from a UI
//! timer or a demo loop. No threads, sleeps or wall-clock reads happen here
//! beyond the injected [`Clock`] and [`Transport`].

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use piggy_room::protocol::{self, InboundReply, PROTOCOL, Request};

use crate::CLIENT_VERSION;
use crate::clock::Clock;
use crate::error::{ClientError, ClientErrorCode};
use crate::event::ClientEvent;
use crate::model::{
    PigPose, PlayerSnapshot, RoomGameSnapshot, RoomInvite, RoomSnapshot, SessionInfo,
};
use crate::transport::{Connection, RecvOutcome, TLS_PREFIX, Transport};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Joined,
    Reconnecting,
    Fatal,
}

#[derive(Clone)]
pub struct ClientConfig {
    pub handshake_timeout_ms: i64,
    pub connect_timeout_ms: u64,
    pub reconnect_base_ms: i64,
    pub reconnect_max_ms: i64,
    pub ping_interval_ms: i64,
    pub idle_timeout_ms: i64,
    /// Optional credential sent with each connection's hello.
    pub access_key: Option<String>,
}

impl std::fmt::Debug for ClientConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClientConfig")
            .field("handshake_timeout_ms", &self.handshake_timeout_ms)
            .field("connect_timeout_ms", &self.connect_timeout_ms)
            .field("reconnect_base_ms", &self.reconnect_base_ms)
            .field("reconnect_max_ms", &self.reconnect_max_ms)
            .field("ping_interval_ms", &self.ping_interval_ms)
            .field("idle_timeout_ms", &self.idle_timeout_ms)
            .field(
                "access_key",
                &self.access_key.as_ref().map(|_| "[redacted]"),
            )
            .finish()
    }
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            handshake_timeout_ms: 5_000,
            connect_timeout_ms: 5_000,
            reconnect_base_ms: 250,
            reconnect_max_ms: 30_000,
            ping_interval_ms: 30_000,
            idle_timeout_ms: 90_000,
            access_key: None,
        }
    }
}

#[derive(Clone)]
enum Action {
    Create {
        name: String,
        max_players: Option<u8>,
        password: Option<String>,
    },
    Join {
        code: String,
        name: String,
        password: Option<String>,
    },
    Resume {
        code: String,
        token: String,
    },
}

struct Session {
    addr: String,
    action: Action,
    tls: bool,
}

#[derive(Debug, Clone)]
struct Me {
    player_id: String,
    seat: u8,
    role: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Purpose {
    Initial,
    Reconnect,
}

#[derive(Debug)]
enum Awaiting {
    Welcome {
        deadline_ms: i64,
    },
    Result {
        id: u64,
        deadline_ms: i64,
        purpose: Purpose,
    },
    State {
        id: u64,
    },
    Leave {
        id: u64,
    },
}

#[derive(Debug, Clone, Copy)]
enum PendingKind {
    Welcome,
    Joined(Purpose),
    State,
    Leave,
}

#[derive(Debug, Deserialize)]
struct YouData {
    player_id: String,
    seat: u8,
    role: String,
    #[serde(default)]
    token: Option<String>,
}

#[derive(Deserialize)]
struct GameUpdate {
    room: String,
    seq: u64,
    game: Option<RoomGameSnapshot>,
}

pub struct RoomClient {
    cfg: ClientConfig,
    transport: Box<dyn Transport>,
    clock: Arc<dyn Clock>,
    state: ConnectionState,
    session: Option<Session>,
    conn: Option<Box<dyn Connection>>,
    awaiting: Option<Awaiting>,
    next_request_id: u64,
    room: Option<RoomSnapshot>,
    me: Option<Me>,
    last_error: Option<ClientError>,
    attempt: u32,
    next_retry_at_ms: i64,
    last_rx_ms: i64,
    last_ping_ms: i64,
    pending: VecDeque<ClientEvent>,
}

impl RoomClient {
    pub fn new(cfg: ClientConfig, transport: Box<dyn Transport>, clock: Arc<dyn Clock>) -> Self {
        Self {
            cfg,
            transport,
            clock,
            state: ConnectionState::Disconnected,
            session: None,
            conn: None,
            awaiting: None,
            next_request_id: 0,
            room: None,
            me: None,
            last_error: None,
            attempt: 0,
            next_retry_at_ms: 0,
            last_rx_ms: 0,
            last_ping_ms: 0,
            pending: VecDeque::new(),
        }
    }

    // ---- public state -------------------------------------------------

    pub fn state(&self) -> ConnectionState {
        self.state
    }

    pub fn room(&self) -> Option<&RoomSnapshot> {
        self.room.as_ref()
    }

    pub fn room_code(&self) -> Option<&str> {
        self.room.as_ref().map(|room| room.code.as_str())
    }

    pub fn session_info(&self) -> Option<SessionInfo> {
        let me = self.me.as_ref()?;
        let room = self.room.as_ref()?;
        Some(SessionInfo {
            player_id: me.player_id.clone(),
            seat: me.seat,
            role: me.role.clone(),
            room_code: room.code.clone(),
        })
    }

    pub fn last_error(&self) -> Option<&ClientError> {
        self.last_error.as_ref()
    }

    pub fn next_retry_at_ms(&self) -> i64 {
        self.next_retry_at_ms
    }

    pub fn retry_attempt(&self) -> u32 {
        self.attempt
    }

    pub fn is_joined(&self) -> bool {
        self.state == ConnectionState::Joined
    }

    /// Skip the remaining backoff wait (UI "立即重试").
    pub fn retry_now(&mut self) {
        if self.state == ConnectionState::Reconnecting {
            self.next_retry_at_ms = self.clock.now_ms();
        }
    }

    /// Address + room code only; never exposes the seat credential token.
    pub fn room_invite(&self) -> Option<RoomInvite> {
        self.room_invite_with_tls(self.session.as_ref()?.tls)
    }

    pub fn room_invite_with_tls(&self, tls: bool) -> Option<RoomInvite> {
        let session = self.session.as_ref()?;
        let room = self.room.as_ref()?;
        let addr = session
            .addr
            .strip_prefix(TLS_PREFIX)
            .unwrap_or(&session.addr);
        RoomInvite::new_with_tls(addr, &room.code, None, tls).ok()
    }

    // ---- connect / leave ----------------------------------------------

    pub fn connect_create(&mut self, addr: &str, name: &str) -> Result<(), ClientError> {
        self.connect_create_with(addr, name, None, None)
    }

    pub fn connect_create_with(
        &mut self,
        addr: &str,
        name: &str,
        max_players: Option<u8>,
        password: Option<String>,
    ) -> Result<(), ClientError> {
        self.begin(
            addr,
            Action::Create {
                name: name.trim().to_string(),
                max_players,
                password,
            },
        )
    }

    pub fn connect_join(&mut self, addr: &str, code: &str, name: &str) -> Result<(), ClientError> {
        self.connect_join_with(addr, code, name, None)
    }

    /// Direct address for a dedicated, single-room host.
    pub fn connect_host(
        &mut self,
        addr: &str,
        name: &str,
        password: Option<String>,
    ) -> Result<(), ClientError> {
        self.begin(
            addr,
            Action::Join {
                code: String::new(),
                name: name.trim().to_owned(),
                password,
            },
        )
    }

    pub fn connect_join_with(
        &mut self,
        addr: &str,
        code: &str,
        name: &str,
        password: Option<String>,
    ) -> Result<(), ClientError> {
        let code = crate::model::normalize_join_code(code)
            .ok_or_else(|| ClientError::new(ClientErrorCode::InviteInvalid))?;
        self.begin(
            addr,
            Action::Join {
                code,
                name: name.trim().to_string(),
                password,
            },
        )
    }

    pub fn connect_resume(
        &mut self,
        addr: &str,
        code: &str,
        token: &str,
    ) -> Result<(), ClientError> {
        let code = crate::model::normalize_join_code(code)
            .ok_or_else(|| ClientError::new(ClientErrorCode::InviteInvalid))?;
        if token.trim().is_empty() {
            return Err(ClientError::new(ClientErrorCode::TokenInvalid));
        }
        self.begin(
            addr,
            Action::Resume {
                code,
                token: token.trim().to_string(),
            },
        )
    }

    pub fn connect_invite(
        &mut self,
        invite: &RoomInvite,
        name: Option<&str>,
    ) -> Result<(), ClientError> {
        let addr = if invite.tls && !invite.addr.starts_with(TLS_PREFIX) {
            &format!("{TLS_PREFIX}{}", invite.addr)
        } else {
            &invite.addr
        };
        match &invite.token {
            Some(token) => self.connect_resume(addr, &invite.code, token),
            None => {
                let name = name.ok_or_else(|| {
                    ClientError::new(ClientErrorCode::InviteInvalid).with_detail("name required")
                })?;
                self.connect_join_with(addr, &invite.code, name, invite.password.clone())
            }
        }
    }

    fn begin(&mut self, addr: &str, action: Action) -> Result<(), ClientError> {
        let addr = addr.trim();
        if addr.is_empty() {
            return Err(ClientError::new(ClientErrorCode::InviteInvalid));
        }
        self.release_conn();
        self.pending.clear();
        self.session = Some(Session {
            addr: addr.to_string(),
            action,
            tls: addr.starts_with(TLS_PREFIX),
        });
        self.room = None;
        self.me = None;
        self.last_error = None;
        self.attempt = 0;
        self.next_retry_at_ms = self.clock.now_ms();
        self.state = ConnectionState::Disconnected;
        self.set_state(ConnectionState::Connecting);
        Ok(())
    }

    /// Disconnect immediately without notifying the server (network-drop style).
    pub fn disconnect(&mut self) -> Vec<ClientEvent> {
        self.release_conn();
        self.awaiting = None;
        self.session = None;
        self.room = None;
        self.me = None;
        self.set_state(ConnectionState::Disconnected);
        self.pending.drain(..).collect()
    }

    /// Ask to leave the current room. The reply is processed by `poll`.
    pub fn leave(&mut self) -> Result<(), ClientError> {
        if self.state != ConnectionState::Joined {
            let events = self.disconnect();
            self.pending.extend(events);
            return Ok(());
        }
        if self.awaiting.is_some() {
            return Err(ClientError::new(ClientErrorCode::Busy));
        }
        let (code, token) = self.resume_credentials()?;
        let id = self.next_id();
        let request = Request::new(Some(id), "leave", json!({"code": code, "token": token}));
        self.send_request(&request).map_err(|err| {
            ClientError::new(ClientErrorCode::Network).with_detail(err.to_string())
        })?;
        self.awaiting = Some(Awaiting::Leave { id });
        Ok(())
    }

    /// Publish this pig's pose. Fire-and-forget: the server's `ok` is ignored;
    /// other clients pick it up on their next `state` poll.
    pub fn send_pose(&mut self, pig: PigPose) -> Result<(), ClientError> {
        if self.state != ConnectionState::Joined {
            return Err(ClientError::new(ClientErrorCode::Network));
        }
        let (code, token) = self.resume_credentials()?;
        let request = Request::new(
            None,
            "pose",
            json!({"code": code, "token": token, "pig": pig}),
        );
        self.send_request(&request)
            .map_err(|err| ClientError::new(ClientErrorCode::Network).with_detail(err.to_string()))
    }

    /// Send text, an emote, or both. Delivery and rejection arrive via `poll`.
    pub fn send_chat(
        &mut self,
        text: Option<&str>,
        emote: Option<&str>,
    ) -> Result<(), ClientError> {
        self.send_room_action("chat", json!({"text": text, "emote": emote}))
    }

    pub fn send_interact(
        &mut self,
        target_player_id: &str,
        kind: &str,
        item_id: Option<&str>,
        item_name: Option<&str>,
    ) -> Result<(), ClientError> {
        self.send_room_action(
            "interact",
            json!({
                "target_player_id": target_player_id,
                "kind": kind,
                "item_id": item_id,
                "item_name": item_name,
            }),
        )
    }

    pub fn send_game_start(&mut self) -> Result<(), ClientError> {
        self.send_room_action("game", json!({"action": "start"}))
    }

    pub fn send_game_move(&mut self, choice: &str) -> Result<(), ClientError> {
        self.send_room_action("game", json!({"action": "move", "choice": choice}))
    }

    pub fn send_game_cancel(&mut self) -> Result<(), ClientError> {
        self.send_room_action("game", json!({"action": "cancel"}))
    }

    fn send_room_action(&mut self, op: &str, mut data: Value) -> Result<(), ClientError> {
        if !self.is_joined() {
            return Err(ClientError::new(ClientErrorCode::Network));
        }
        let (code, token) = self.resume_credentials()?;
        data["code"] = json!(code);
        data["token"] = json!(token);
        let request = Request::new(Some(self.next_id()), op, data);
        if let Err(err) = self.send_request(&request) {
            let error = ClientError::new(ClientErrorCode::Network).with_detail(err.to_string());
            self.retry_with_error(error.clone(), self.clock.now_ms());
            return Err(error);
        }
        Ok(())
    }

    /// Re-read `state` and emit diff + `RoomState` for the response.
    pub fn request_state(&mut self) -> Result<(), ClientError> {
        if self.state != ConnectionState::Joined {
            return Err(ClientError::new(ClientErrorCode::Network));
        }
        if self.awaiting.is_some() {
            return Err(ClientError::new(ClientErrorCode::Busy));
        }
        let (code, token) = self.resume_credentials()?;
        let id = self.next_id();
        let request = Request::new(Some(id), "state", json!({"code": code, "token": token}));
        self.send_request(&request).map_err(|err| {
            ClientError::new(ClientErrorCode::Network).with_detail(err.to_string())
        })?;
        self.awaiting = Some(Awaiting::State { id });
        Ok(())
    }

    // ---- poll loop -----------------------------------------------------

    pub fn poll(&mut self) -> Vec<ClientEvent> {
        let now = self.clock.now_ms();
        self.check_deadline(now);
        if self.conn.is_some() {
            self.pump(64);
        }
        let now = self.clock.now_ms();
        match self.state {
            ConnectionState::Connecting | ConnectionState::Reconnecting => self.drive_connect(now),
            ConnectionState::Joined => self.drive_joined(now),
            ConnectionState::Disconnected | ConnectionState::Fatal => {}
        }
        self.pending.drain(..).collect()
    }

    fn check_deadline(&mut self, now: i64) {
        let expired = match &self.awaiting {
            Some(Awaiting::Welcome { deadline_ms }) => now >= *deadline_ms,
            Some(Awaiting::Result { deadline_ms, .. }) => now >= *deadline_ms,
            Some(Awaiting::State { .. }) | Some(Awaiting::Leave { .. }) | None => false,
        };
        if expired {
            self.retry_with_error(ClientError::new(ClientErrorCode::Timeout), now);
        }
    }

    fn drive_connect(&mut self, now: i64) {
        if self.conn.is_some() {
            return;
        }
        if self.state == ConnectionState::Reconnecting && now < self.next_retry_at_ms {
            return;
        }
        let Some(session) = self.session.as_mut() else {
            self.fatal(ClientError::new(ClientErrorCode::Server).with_detail("no session"));
            return;
        };
        let timeout = Duration::from_millis(self.cfg.connect_timeout_ms.max(1));
        match self.transport.connect(&session.addr, timeout) {
            Ok(conn) => {
                session.tls |= conn.is_tls();
                self.conn = Some(conn);
                let now = self.clock.now_ms();
                self.last_rx_ms = now;
                self.send_hello(now);
            }
            Err(err) => {
                let error = ClientError::new(ClientErrorCode::Network).with_detail(err.to_string());
                self.retry_with_error(error, self.clock.now_ms());
            }
        }
    }

    fn drive_joined(&mut self, now: i64) {
        if self.conn.is_none() {
            self.retry_with_error(ClientError::new(ClientErrorCode::Network), now);
            return;
        }
        if now.saturating_sub(self.last_rx_ms) >= self.cfg.idle_timeout_ms {
            self.retry_with_error(ClientError::new(ClientErrorCode::Timeout), now);
            return;
        }
        if now.saturating_sub(self.last_ping_ms) >= self.cfg.ping_interval_ms {
            let id = self.next_id();
            let request = Request::new(Some(id), "ping", json!({}));
            if let Err(err) = self.send_request(&request) {
                let error = ClientError::new(ClientErrorCode::Network).with_detail(err.to_string());
                self.retry_with_error(error, now);
                return;
            }
            self.last_ping_ms = now;
        }
    }

    fn pump(&mut self, limit: usize) {
        for _ in 0..limit {
            let outcome = match self.conn.as_mut() {
                Some(conn) => conn.recv_line(),
                None => break,
            };
            match outcome {
                Ok(RecvOutcome::Frame(line)) => {
                    self.last_rx_ms = self.clock.now_ms();
                    self.handle_frame(&line);
                }
                Ok(RecvOutcome::WouldBlock) => break,
                Ok(RecvOutcome::Closed) => {
                    self.retry_with_error(
                        ClientError::new(ClientErrorCode::Network)
                            .with_detail("server closed the connection"),
                        self.clock.now_ms(),
                    );
                    break;
                }
                Err(err) => {
                    self.retry_with_error(
                        ClientError::new(ClientErrorCode::Network).with_detail(err.to_string()),
                        self.clock.now_ms(),
                    );
                    break;
                }
            }
        }
    }

    // ---- helpers -------------------------------------------------------

    fn send_hello(&mut self, now: i64) {
        let mut data = json!({
            "proto": PROTOCOL,
            "client": {
                "name": "piggy",
                "version": CLIENT_VERSION,
                "instance": "piggy-client",
            }
        });
        if let Some(key) = self.cfg.access_key.as_deref().filter(|key| !key.is_empty()) {
            data["access_key"] = json!(key);
        }
        let request = Request::new(Some(0), "hello", data);
        match self.send_request(&request) {
            Ok(()) => {
                self.awaiting = Some(Awaiting::Welcome {
                    deadline_ms: now.saturating_add(self.cfg.handshake_timeout_ms),
                });
            }
            Err(err) => {
                let error = ClientError::new(ClientErrorCode::Network).with_detail(err.to_string());
                self.retry_with_error(error, now);
            }
        }
    }

    fn send_action(&mut self, now: i64) {
        let Some(action) = self.session.as_ref().map(|session| session.action.clone()) else {
            self.fatal(ClientError::new(ClientErrorCode::Server).with_detail("no session"));
            return;
        };
        let purpose = match &action {
            Action::Resume { .. } => Purpose::Reconnect,
            _ => Purpose::Initial,
        };
        let id = self.next_id();
        let (op, mut data, password) = match action {
            Action::Create {
                name,
                max_players,
                password,
            } => {
                let mut data = json!({"player": {"name": name}});
                if let Some(max_players) = max_players {
                    data["max_players"] = json!(max_players);
                }
                ("create", data, password)
            }
            Action::Join {
                code,
                name,
                password,
            } => (
                "join",
                json!({"code": code, "player": {"name": name}}),
                password,
            ),
            Action::Resume { code, token } => ("join", json!({"code": code, "token": token}), None),
        };
        if let Some(password) = password {
            data["password"] = json!(password);
        }
        let request = Request::new(Some(id), op, data);
        match self.send_request(&request) {
            Ok(()) => {
                self.awaiting = Some(Awaiting::Result {
                    id,
                    deadline_ms: now.saturating_add(self.cfg.handshake_timeout_ms),
                    purpose,
                });
            }
            Err(err) => {
                let error = ClientError::new(ClientErrorCode::Network).with_detail(err.to_string());
                self.retry_with_error(error, now);
            }
        }
    }

    fn send_request(&mut self, request: &Request) -> std::io::Result<()> {
        let Some(conn) = self.conn.as_mut() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotConnected,
                "not connected",
            ));
        };
        conn.send_line(&request.to_line())
    }

    fn next_id(&mut self) -> u64 {
        self.next_request_id = self.next_request_id.wrapping_add(1);
        self.next_request_id
    }

    fn resume_credentials(&self) -> Result<(String, String), ClientError> {
        match self.session.as_ref().map(|session| &session.action) {
            Some(Action::Resume { code, token }) => Ok((code.clone(), token.clone())),
            _ => {
                Err(ClientError::new(ClientErrorCode::TokenInvalid)
                    .with_detail("no seat credential"))
            }
        }
    }

    fn release_conn(&mut self) {
        if let Some(mut conn) = self.conn.take() {
            conn.close();
        }
    }

    fn retry_with_error(&mut self, error: ClientError, now: i64) {
        self.release_conn();
        self.awaiting = None;
        self.emit_error(error);
        self.set_state(ConnectionState::Reconnecting);
        self.schedule_retry(now);
    }

    fn schedule_retry(&mut self, now: i64) {
        self.attempt = self.attempt.saturating_add(1);
        let shift = self.attempt.saturating_sub(1).min(20);
        let delay = self
            .cfg
            .reconnect_base_ms
            .saturating_mul(1i64 << shift)
            .min(self.cfg.reconnect_max_ms);
        self.next_retry_at_ms = now.saturating_add(delay);
    }

    fn fatal(&mut self, error: ClientError) {
        self.release_conn();
        self.awaiting = None;
        self.room = None;
        self.me = None;
        self.last_error = Some(error.clone());
        self.pending.push_back(ClientEvent::Escalation { error });
        self.set_state(ConnectionState::Fatal);
    }

    fn emit_error(&mut self, error: ClientError) {
        let changed = self.last_error.as_ref().map(|last| last.code) != Some(error.code);
        let force = !error.retryable();
        self.last_error = Some(error.clone());
        if changed || force {
            self.pending.push_back(ClientEvent::Escalation { error });
        }
    }

    fn set_state(&mut self, state: ConnectionState) {
        if self.state != state {
            self.state = state;
            self.pending.push_back(ClientEvent::StateChanged { state });
        }
    }
}

/// Re-exported so callers can assert the protocol revision they speak.
pub fn protocol_version() -> &'static str {
    protocol::PROTOCOL
}

mod incoming;
