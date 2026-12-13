//! Online-page UI state: forms, one RoomClient, event feed and log hook.

use std::collections::{HashMap, VecDeque};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use gpui::Entity;
use piggy_room_client::client::{ClientConfig, ConnectionState, RoomClient};
use piggy_room_client::clock::SystemClock;
use piggy_room_client::discovery::{DEFAULT_DISCOVERY_PORT, discover_on};
use piggy_room_client::error::{ClientError, ClientErrorCode};
use piggy_room_client::event::ClientEvent;
use piggy_room_client::model::{
    InteractionKind, PlayerSnapshot, RoomChatEvent, RoomGameSnapshot, RoomInteractEvent,
    RoomInvite, RoomSnapshot, normalize_join_code, valid_address,
};
use piggy_room_client::transport::{TlsOptions, TlsTransport};
use piggy_ui::components::TextField;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnlineMode {
    Local,
    Server,
}

impl OnlineMode {
    pub(crate) fn label(self) -> &'static str {
        match self {
            OnlineMode::Local => "本地",
            OnlineMode::Server => "服务器",
        }
    }

    pub(crate) fn hint(self) -> &'static str {
        match self {
            OnlineMode::Local => "本机自动建房，同一局域网（LAN）可加入",
            OnlineMode::Server => "填写服务器地址，也可以粘贴邀请串加入",
        }
    }
}

const BUBBLE_TIME: Duration = Duration::from_secs(5);
const REACTION_TIME: Duration = Duration::from_secs(3);
const TLS_PREFIX: &str = "tls://";

#[derive(Clone)]
pub(crate) enum OnlineRequest {
    Create {
        addr: String,
        name: String,
    },
    Join {
        addr: String,
        code: String,
        name: String,
    },
    Invite {
        addr: String,
        text: String,
        name: String,
    },
}

impl OnlineRequest {
    pub(crate) fn addr(&self) -> &str {
        match self {
            OnlineRequest::Create { addr, .. }
            | OnlineRequest::Join { addr, .. }
            | OnlineRequest::Invite { addr, .. } => addr,
        }
    }

    pub(crate) fn destination(
        &self,
        tls_enabled: bool,
    ) -> Result<(String, Option<RoomInvite>), ClientError> {
        let invite = match self {
            Self::Invite { addr, text, .. } => {
                Some(RoomInvite::parse(text).or_else(|_| RoomInvite::new(addr, text, None))?)
            }
            _ => None,
        };
        let addr = invite
            .as_ref()
            .map_or(self.addr(), |invite| &invite.addr)
            .trim();
        if addr.is_empty() || addr == TLS_PREFIX {
            return Err(
                ClientError::new(ClientErrorCode::InviteInvalid).with_detail("地址不能为空")
            );
        }
        let tls = tls_enabled || invite.as_ref().is_some_and(|invite| invite.tls);
        let addr = if tls && !addr.starts_with(TLS_PREFIX) {
            format!("{TLS_PREFIX}{addr}")
        } else {
            addr.to_owned()
        };
        Ok((addr, invite))
    }

    pub(crate) fn auto(raw: &str, default_name: &str) -> Option<(Self, String)> {
        let mut parts = raw.split('|').map(str::trim);
        let addr = parts.next()?.to_owned();
        let code = parts.next().unwrap_or_default();
        let name = parts
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or(default_name)
            .to_owned();
        if addr.is_empty() {
            return None;
        }
        let request = if addr.starts_with("piggy-room://") || addr.starts_with("piggy-room+tls://")
        {
            Self::Invite {
                text: addr,
                addr: String::new(),
                name: name.clone(),
            }
        } else if code.is_empty() {
            Self::Create {
                addr,
                name: name.clone(),
            }
        } else if code.starts_with("piggy-room://") || code.starts_with("piggy-room+tls://") {
            Self::Invite {
                addr,
                text: code.to_owned(),
                name: name.clone(),
            }
        } else {
            Self::Join {
                addr,
                code: code.to_owned(),
                name: name.clone(),
            }
        };
        Some((request, name))
    }
}

pub(crate) struct DesktopVisitor {
    pub(crate) player_id: String,
    pub(crate) name: String,
    pub(crate) skin: String,
    pub(crate) action: String,
    pub(crate) bubble: Option<String>,
    pub(crate) reaction: Option<String>,
    pub(crate) reaction_age_secs: Option<f32>,
}

pub(crate) fn online_reaction(kind: InteractionKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        InteractionKind::Pet => ("pet", "❤️ 被摸摸", "摸了摸你"),
        InteractionKind::Feed => ("feed", "🍎 被投喂", "给你投喂了点心"),
        InteractionKind::Gift => ("gift", "🎁 收到礼物", "送了你一份礼物"),
        InteractionKind::Cheer => ("cheer", "✨ 加油", "为你加油"),
        InteractionKind::Wave => ("wave", "👋 挥手", "向你挥了挥手"),
    }
}

pub(crate) struct OnlineUiState {
    pub(crate) mode: OnlineMode,
    pub(crate) client: Option<RoomClient>,
    pub(crate) request: Option<OnlineRequest>,
    pub(crate) notice: Option<String>,
    pub(crate) event_log: VecDeque<String>,
    pub(crate) name_input: Option<Entity<TextField>>,
    pub(crate) addr_input: Option<Entity<TextField>>,
    pub(crate) host: Option<piggy_room::server::EmbeddedHost>,
    pub(crate) password_prompt: bool,
    pub(crate) edit_password: bool,
    pub(crate) invite_input: Option<Entity<TextField>>,
    pub(crate) password_input: Option<Entity<TextField>>,
    pub(crate) access_key_input: Option<Entity<TextField>>,
    pub(crate) ca_path_input: Option<Entity<TextField>>,
    pub(crate) chat_input: Option<Entity<TextField>>,
    pub(crate) name_seed: String,
    pub(crate) addr_seed: String,

    pub(crate) invite_seed: String,
    pub(crate) password_seed: String,
    pub(crate) access_key_seed: String,
    pub(crate) ca_path_seed: String,
    pub(crate) max_players: u8,
    pub(crate) tls_enabled: bool,
    pub(crate) show_join: bool,
    pub(crate) show_security_opts: bool,
    pub(crate) chat_log: VecDeque<RoomChatEvent>,
    local_chat: VecDeque<piggy_core::extension_ipc::RoomChatEntry>,
    local_spoke: Option<Instant>,
    pub(crate) selected_target: Option<String>,
    pub(crate) bubbles: HashMap<String, (String, Instant)>,
    pub(crate) reactions: HashMap<String, (String, Instant)>,
    pub(crate) game: Option<RoomGameSnapshot>,
    pub(crate) scores: HashMap<String, u32>,
    pub(crate) leave_requested: bool,
    pub(crate) last_desktop_pet: Option<Instant>,
    room_player_count: usize,
    pub(crate) ticker_started: bool,
    pub(crate) last_state: ConnectionState,
    pub(crate) discovery_port: u16,
    pub(crate) discovered: Vec<piggy_room_client::discovery::DiscoveryPacket>,
    pub(crate) discovery_rx:
        Option<Receiver<std::io::Result<Vec<piggy_room_client::discovery::DiscoveryPacket>>>>,
    pub(crate) discovery_busy: bool,
    pub(crate) discovery_error: Option<String>,
    pub(crate) auto_join: Option<OnlineRequest>,
    pub(crate) instance_label: String,
    pub(crate) pose_tick: u64,
}

impl OnlineUiState {
    pub(crate) fn new(default_name: &str, default_addr: &str) -> Self {
        let mut name_seed =
            std::env::var("PIGGY_ONLINE_NAME").unwrap_or_else(|_| default_name.to_string());
        let auto_join = std::env::var("PIGGY_ROOM_AUTO")
            .ok()
            .and_then(|raw| OnlineRequest::auto(&raw, &name_seed))
            .map(|(request, name)| {
                name_seed = name;
                request
            });
        let addr_seed =
            std::env::var("PIGGY_ONLINE_ADDR").unwrap_or_else(|_| default_addr.to_string());
        let code_seed = std::env::var("PIGGY_ONLINE_CODE").unwrap_or_default();
        let invite_seed = std::env::var("PIGGY_ONLINE_INVITE").unwrap_or_default();
        let tls_enabled = std::env::var("PIGGY_ONLINE_TLS")
            .is_ok_and(|value| value == "1" || value.eq_ignore_ascii_case("true"));
        let access_key_seed = std::env::var("PIGGY_ONLINE_ACCESS_KEY").unwrap_or_default();
        let ca_path_seed = std::env::var("PIGGY_ONLINE_CA").unwrap_or_default();
        let mode = if std::env::var("PIGGY_ONLINE_MODE").as_deref() == Ok("server")
            || (!addr_seed.is_empty() && addr_seed != default_addr)
        {
            OnlineMode::Server
        } else {
            OnlineMode::Local
        };
        Self {
            mode,
            client: None,
            request: None,
            notice: None,
            event_log: VecDeque::new(),
            name_input: None,
            addr_input: None,
            host: None,
            password_prompt: false,
            edit_password: false,
            invite_input: None,
            password_input: None,
            access_key_input: None,
            ca_path_input: None,
            chat_input: None,
            name_seed,
            addr_seed,
            invite_seed: if invite_seed.is_empty() {
                code_seed
            } else {
                invite_seed
            },
            password_seed: std::env::var("PIGGY_ONLINE_PASSWORD").unwrap_or_default(),
            access_key_seed,
            ca_path_seed,
            max_players: std::env::var("PIGGY_ONLINE_MAX_PLAYERS")
                .ok()
                .and_then(|value| value.parse().ok())
                .filter(|value| (2..=4).contains(value))
                .unwrap_or(4),
            tls_enabled,
            show_join: false,
            show_security_opts: false,
            chat_log: VecDeque::new(),
            local_chat: VecDeque::new(),
            local_spoke: None,
            selected_target: None,
            bubbles: HashMap::new(),
            reactions: HashMap::new(),
            game: None,
            scores: HashMap::new(),
            leave_requested: false,
            last_desktop_pet: None,
            room_player_count: 0,
            ticker_started: false,
            last_state: ConnectionState::Disconnected,
            discovery_port: std::env::var("PIGGY_DISCOVERY_PORT")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(DEFAULT_DISCOVERY_PORT),
            discovered: Vec::new(),
            discovery_rx: None,
            discovery_busy: false,
            discovery_error: None,
            auto_join,
            instance_label: std::env::var("PIGGY_INSTANCE_NAME")
                .unwrap_or_else(|_| "本机".to_string()),
            pose_tick: 0,
        }
    }

    pub(crate) fn start_discovery(&mut self) {
        if self.discovery_busy {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let port = self.discovery_port;
        std::thread::spawn(move || {
            let result = discover_on(port, Duration::from_millis(900));
            let _ = tx.send(result);
        });
        self.discovery_busy = true;
        self.discovery_error = None;
        self.notice = None;
        self.discovery_rx = Some(rx);
    }

    pub(crate) fn poll_discovery(&mut self) -> bool {
        let Some(rx) = self.discovery_rx.as_ref() else {
            return false;
        };
        match rx.try_recv() {
            Ok(Ok(found)) => {
                let count = found.len();
                self.discovered = found;
                self.discovery_busy = false;
                self.discovery_rx = None;
                if !self.show_join {
                    self.notice = Some(format!("发现 {count} 个附近服务"));
                }
                true
            }
            Ok(Err(error)) => {
                self.discovery_busy = false;
                self.discovery_rx = None;
                self.discovery_error = Some(error.to_string());
                self.notice = Some("发现失败，请检查网络".to_string());
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.discovery_busy = false;
                self.discovery_rx = None;
                true
            }
        }
    }

    pub(crate) fn state(&self) -> ConnectionState {
        self.client
            .as_ref()
            .map(RoomClient::state)
            .unwrap_or(ConnectionState::Disconnected)
    }

    pub(crate) fn error(&self) -> Option<&ClientError> {
        self.client.as_ref().and_then(RoomClient::last_error)
    }

    pub(crate) fn transport_options(&self, addr: &str) -> TlsOptions {
        TlsOptions {
            enabled: addr.starts_with(TLS_PREFIX),
            ca_cert_path: nonempty(&self.ca_path_seed).map(PathBuf::from),
            ..TlsOptions::default()
        }
    }

    pub(crate) fn host_local(&mut self, name: String) -> Result<(), ClientError> {
        let host = piggy_room::server::EmbeddedHost::start(self.discovery_port).map_err(|_| {
            self.notice = Some("本机无法监听局域网端口，请检查网络权限".into());
            ClientError::new(ClientErrorCode::Network)
        })?;
        let addr = host.loopback().to_string();
        self.host = Some(host);
        self.start(OnlineRequest::Create { addr, name })
            .inspect_err(|_| self.host = None)
    }

    pub(crate) fn share_invite(&self) -> Option<RoomInvite> {
        let client = self.client.as_ref()?;
        let mut invite = client.room_invite()?;
        if let Some(host) = &self.host {
            invite.addr = host.lan_addr.to_string();
        }
        if client.room()?.has_password && client.session_info()?.role == "host" {
            invite.password = nonempty(&self.password_seed);
        }
        Some(invite)
    }

    pub(crate) fn smart_join(
        &self,
        text: &str,
        name: String,
    ) -> Result<OnlineRequest, &'static str> {
        let text = text.trim();
        if text.is_empty() {
            return Err("粘贴邀请码，或输入地址、房间号");
        }
        if text.starts_with("piggy-room") {
            let invite = RoomInvite::parse(text).map_err(|_| "邀请码格式不正确")?;
            return Ok(OnlineRequest::Invite {
                addr: String::new(),
                text: invite.render(),
                name,
            });
        }
        if text.contains(':') {
            let raw = text.strip_prefix(TLS_PREFIX).unwrap_or(text);
            let (addr, code) = raw.split_once('/').unwrap_or((raw, ""));
            if !valid_address(addr) {
                return Err("请检查地址，例如 127.0.0.1:47824");
            }
            let addr = if text.starts_with(TLS_PREFIX) {
                format!("{TLS_PREFIX}{addr}")
            } else {
                addr.to_owned()
            };
            return Ok(OnlineRequest::Join {
                addr,
                code: code.to_string(),
                name,
            });
        }
        let code = normalize_join_code(text).ok_or("请输入 6 位房间号")?;
        let mut matches = self
            .discovered
            .iter()
            .filter(|packet| packet.rooms.iter().any(|r| r.code == code));
        if let Some(packet) = matches.next() {
            if matches.next().is_some() {
                return Err("发现多个同号房间，请直接选择附近房间");
            }
            return Ok(OnlineRequest::Invite {
                addr: String::new(),
                text: packet_invite(packet, &code),
                name,
            });
        }
        if self.mode == OnlineMode::Server && !self.addr_seed.trim().is_empty() {
            return Ok(OnlineRequest::Join {
                addr: self.addr_seed.clone(),
                code,
                name,
            });
        }
        Err("附近未找到该房间，请刷新或向朋友要邀请码")
    }

    pub(crate) fn start(&mut self, request: OnlineRequest) -> Result<(), ClientError> {
        let server = self.host.is_none() && self.mode == OnlineMode::Server;
        let (addr, invite) = request
            .destination(
                server && self.tls_enabled && !matches!(request, OnlineRequest::Invite { .. }),
            )
            .inspect_err(|error| {
                self.notice = Some(
                    error
                        .detail
                        .as_deref()
                        .unwrap_or_else(|| error.zh())
                        .to_owned(),
                );
            })?;
        let reconnect_base_ms = std::env::var("PIGGY_ONLINE_RECONNECT_BASE_MS")
            .ok()
            .and_then(|value| value.parse::<i64>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(300);
        let reconnect_max_ms = std::env::var("PIGGY_ONLINE_RECONNECT_MAX_MS")
            .ok()
            .and_then(|value| value.parse::<i64>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(8_000);
        let same_server =
            addr.trim_start_matches(TLS_PREFIX) == self.addr_seed.trim_start_matches(TLS_PREFIX);
        // Never forward a configured server key to an unrelated LAN advert.
        let send_key = self.host.is_none()
            && (same_server
                || self.addr_input.is_none()
                    && self.mode == OnlineMode::Local
                    && self.discovered.is_empty());
        let mut transport = TlsTransport::new(self.transport_options(&addr));
        // Polling runs on GPUI's event loop. Leave frame time for the desktop
        // pig when there is nothing waiting on the socket.
        transport.read_poll_timeout = Duration::from_millis(1);
        let mut client = RoomClient::new(
            ClientConfig {
                handshake_timeout_ms: 3_000,
                connect_timeout_ms: 3_000,
                reconnect_base_ms,
                reconnect_max_ms,
                access_key: nonempty(&self.access_key_seed).filter(|_| send_key),
                ..ClientConfig::default()
            },
            Box::new(transport),
            Arc::new(SystemClock),
        );
        let password = nonempty(&self.password_seed);
        let result = match (&request, invite) {
            (OnlineRequest::Create { name, .. }, _) => {
                client.connect_create_with(&addr, name, Some(self.max_players), password)
            }
            (OnlineRequest::Join { code, name, .. }, _) => {
                if code.is_empty() {
                    client.connect_host(&addr, name, password)
                } else {
                    client.connect_join_with(&addr, code, name, password)
                }
            }
            (OnlineRequest::Invite { name, .. }, Some(invite)) => match invite.token {
                Some(token) => client.connect_resume(&addr, &invite.code, &token),
                None => {
                    let password = if self.password_prompt {
                        password
                    } else {
                        invite.password.or(password)
                    };
                    client.connect_join_with(&addr, &invite.code, name, password)
                }
            },
            (OnlineRequest::Invite { .. }, None) => unreachable!("invite was resolved"),
        };
        match result {
            Ok(()) => {
                self.request = Some(request);
                self.discovery_rx = None;
                self.discovery_busy = false;
                self.client = Some(client);
                self.notice = Some(format!("正在连接 {addr} …"));
                self.event_log.clear();
                self.clear_room_activity();
                self.last_state = ConnectionState::Connecting;
                online_log(&format!("ui connect mode={:?} addr={addr}", self.mode));
                Ok(())
            }
            Err(error) => {
                self.notice = Some(error.zh().to_string());
                online_log(&format!(
                    "ui connect error={} ({})",
                    error.zh(),
                    error.code.as_str()
                ));
                Err(error)
            }
        }
    }

    pub(crate) fn retry(&mut self) -> Result<(), ClientError> {
        match self.request.clone() {
            Some(request) => self.start(request),
            None => Err(ClientError::new(ClientErrorCode::Busy).with_detail("没有可重试的连接")),
        }
    }

    pub(crate) fn disconnect(&mut self) {
        if let Some(client) = self.client.as_mut() {
            let _ = client.disconnect();
        }
        self.client = None;
        self.host = None;
        self.edit_password = false;
        self.password_prompt = false;
        self.password_input = None;
        self.password_seed.clear();
        self.request = None;
        self.show_security_opts = false;
        self.show_join = false;
        self.discovered.clear();
        self.invite_input = None;
        self.last_state = ConnectionState::Disconnected;
        self.clear_room_activity();
        online_log("ui disconnect");
    }

    fn clear_room_activity(&mut self) {
        self.chat_input = None;
        self.chat_log.clear();
        self.selected_target = None;
        self.bubbles.clear();
        self.reactions.clear();
        self.game = None;
        self.scores.clear();
        self.leave_requested = false;
        self.last_desktop_pet = None;
        self.room_player_count = 0;
        self.pose_tick = 0;
    }

    pub(crate) fn reset_to_entry(&mut self) {
        self.disconnect();
        self.notice = None;
        self.event_log.clear();
    }

    pub(crate) fn apply_events(&mut self, events: Vec<ClientEvent>) -> bool {
        let mut drop_client = false;
        for event in events {
            if !matches!(&event, ClientEvent::Chat { .. })
                && let Ok(json) = serde_json::to_string(&event)
            {
                online_log(&json);
            }
            // Periodic pose snapshots should keep portraits current without
            // replacing chat, connection and room activity in the event feed.
            if !matches!(&event, ClientEvent::RoomState { room } if room.players.len() == self.room_player_count)
            {
                self.event_log.push_back(event_summary(&event));
                if self.event_log.len() > 5 {
                    self.event_log.pop_front();
                }
            }
            match event {
                ClientEvent::StateChanged { state } => {
                    if self.last_state == ConnectionState::Reconnecting
                        && state == ConnectionState::Joined
                    {
                        self.notice = Some("已回到房间".to_owned());
                    }
                    if state == ConnectionState::Joined {
                        self.password_prompt = false;
                    }
                    self.last_state = state;
                }
                ClientEvent::RoomState { room } => {
                    if room.players.len() != self.room_player_count {
                        self.room_player_count = room.players.len();
                        // Occupancy is already visible in the joined room header.
                        self.notice = (self.state() != ConnectionState::Joined)
                            .then(|| format!("房间更新：{} 人", self.room_player_count));
                    }
                    self.update_game(room.game);
                }
                ClientEvent::PlayerJoined { player } => {
                    self.notice = Some(format!("{} 加入了房间", player.name));
                }
                ClientEvent::PlayerLeft { player } => {
                    self.notice = Some(format!("{} 离开了房间", player.name));
                }
                ClientEvent::SeatChanged {
                    player_id,
                    from,
                    to,
                } => {
                    self.notice = Some(format!("座位调整：{player_id} 从 {from} 号到 {to} 号"));
                }
                ClientEvent::Chat { message } => {
                    self.bubbles.insert(
                        message.from_player_id.clone(),
                        (chat_line(&message), Instant::now()),
                    );
                    if self.chat_log.len() == 20 {
                        self.chat_log.pop_front();
                    }
                    self.chat_log.push_back(message);
                }
                ClientEvent::Interaction { interaction } => self.record_reaction(&interaction),
                ClientEvent::GameUpdated { game } => self.update_game(game),
                ClientEvent::Escalation { error } => {
                    if error.code == ClientErrorCode::BadPassword {
                        self.password_prompt = true;
                        self.password_input = None;
                        self.password_seed.clear();
                    }
                    self.notice = Some(error.zh().to_string());
                }
                ClientEvent::Left { room_code } => {
                    self.notice = Some(format!("已离开房间 {room_code}"));
                    drop_client = true;
                }
            }
        }
        drop_client
    }

    fn update_game(&mut self, game: Option<RoomGameSnapshot>) {
        if let Some(game) = &game {
            self.scores.clone_from(&game.scores);
        }
        self.game = game;
    }

    fn record_reaction(&mut self, interaction: &RoomInteractEvent) {
        self.show_reaction(&interaction.target_player_id, interaction.kind);
    }

    pub(crate) fn show_reaction(&mut self, player_id: &str, kind: InteractionKind) {
        self.reactions.insert(
            player_id.to_owned(),
            (online_reaction(kind).1.to_owned(), Instant::now()),
        );
    }

    pub(crate) fn expire_visuals(&mut self, now: Instant) -> bool {
        let count = self.bubbles.len() + self.reactions.len();
        self.bubbles
            .retain(|_, (_, started)| now.duration_since(*started) < BUBBLE_TIME);
        self.reactions
            .retain(|_, (_, started)| now.duration_since(*started) < REACTION_TIME);
        count != self.bubbles.len() + self.reactions.len()
    }

    pub(crate) fn bubble(&self, id: &str, now: Instant) -> Option<&str> {
        self.bubbles
            .get(id)
            .filter(|(_, started)| now.duration_since(*started) < BUBBLE_TIME)
            .map(|(line, _)| line.as_str())
    }

    pub(crate) fn reaction(&self, id: &str, now: Instant) -> Option<(&str, f32)> {
        let (line, started) = self.reactions.get(id)?;
        let age = now.duration_since(*started);
        (age < REACTION_TIME).then_some((line.as_str(), age.as_secs_f32()))
    }

    pub(crate) fn joined_session(&self) -> Option<piggy_room_client::model::SessionInfo> {
        self.client
            .as_ref()
            .filter(|c| c.is_joined())?
            .session_info()
    }

    pub(crate) fn speak_locally(&mut self, name: &str, text: String) {
        use piggy_core::extension_ipc::{CHAT_HISTORY, RoomChatEntry};
        let id = self.local_chat.back().map_or(1, |m| m.id + 1);
        if self.local_chat.len() >= CHAT_HISTORY {
            self.local_chat.pop_front();
        }
        self.local_chat.push_back(RoomChatEntry {
            id,
            sender_id: "local".into(),
            sender_name: name.chars().take(80).collect(),
            text,
            is_self: true,
        });
        self.local_spoke = Some(Instant::now());
    }

    pub(crate) fn host_bubble(&self) -> Option<&str> {
        if let Some(me) = self.joined_session() {
            return self.bubble(&me.player_id, Instant::now());
        }
        self.local_spoke.filter(|t| t.elapsed() < BUBBLE_TIME)?;
        Some(&self.local_chat.back()?.text)
    }

    pub(crate) fn recent_chat(&self) -> Vec<piggy_core::extension_ipc::RoomChatEntry> {
        use piggy_core::extension_ipc::{CHAT_HISTORY, RoomChatEntry};
        let Some(me) = self.joined_session() else {
            return self.local_chat.iter().cloned().collect();
        };
        self.chat_log
            .iter()
            .skip(self.chat_log.len().saturating_sub(CHAT_HISTORY))
            .map(|m| RoomChatEntry {
                id: m.seq,
                sender_id: m.from_player_id.clone(),
                sender_name: m.from_name.clone(),
                text: chat_line(m),
                is_self: m.from_player_id == me.player_id,
            })
            .collect()
    }

    pub(crate) fn desktop_visitors(&self) -> Vec<DesktopVisitor> {
        if self.state() != ConnectionState::Joined {
            return Vec::new();
        }
        let Some((room, me)) = self
            .client
            .as_ref()
            .and_then(|client| client.room().zip(client.session_info()))
        else {
            return Vec::new();
        };
        self.visitors_at(room, &me.player_id, Instant::now())
    }

    pub(crate) fn visitors_at(
        &self,
        room: &RoomSnapshot,
        me: &str,
        now: Instant,
    ) -> Vec<DesktopVisitor> {
        let mut players: Vec<_> = room
            .players
            .iter()
            .filter(|player| player.connected && player.player_id != me)
            .collect();
        players.sort_unstable_by_key(|player| player.seat);
        players
            .into_iter()
            .take(3)
            .map(|player| {
                let id = &player.player_id;
                let (reaction, reaction_age_secs) =
                    self.reaction(id, now).map_or((None, None), |(line, age)| {
                        (Some(line.to_owned()), Some(age))
                    });
                DesktopVisitor {
                    player_id: id.clone(),
                    name: online_player_name(player).to_owned(),
                    skin: player
                        .pig
                        .as_ref()
                        .map_or("default", |pig| &pig.skin)
                        .to_owned(),
                    action: player
                        .pig
                        .as_ref()
                        .map_or("idle", |pig| &pig.action)
                        .to_owned(),
                    bubble: self.bubble(id, now).map(str::to_owned),
                    reaction,
                    reaction_age_secs,
                }
            })
            .collect()
    }

    pub(crate) fn select_target(&mut self, requested: Option<&str>) {
        let target = self.client.as_ref().and_then(|client| {
            let (room, me) = client.room().zip(client.session_info())?;
            let remote =
                |player: &&PlayerSnapshot| player.connected && player.player_id != me.player_id;
            requested
                .or(self.selected_target.as_deref())
                .and_then(|id| room.player(id))
                .filter(remote)
                .or_else(|| {
                    room.players
                        .iter()
                        .filter(remote)
                        .min_by_key(|player| player.seat)
                })
                .map(|player| player.player_id.clone())
        });
        self.selected_target = target;
    }

    pub(crate) fn retry_seconds(&self) -> i64 {
        let Some(client) = self.client.as_ref() else {
            return 0;
        };
        let remaining = client.next_retry_at_ms() - crate::now_ms();
        ((remaining.max(0) + 999) / 1000).max(0)
    }

    pub(crate) fn retry_attempt(&self) -> u32 {
        self.client
            .as_ref()
            .map(RoomClient::retry_attempt)
            .unwrap_or(0)
    }
}

pub(crate) fn packet_invite(
    packet: &piggy_room_client::discovery::DiscoveryPacket,
    code: &str,
) -> String {
    let addr = if packet.addr.contains(':') && !packet.addr.starts_with('[') {
        format!("[{}]", packet.addr)
    } else {
        packet.addr.clone()
    };
    let scheme = if packet.tls {
        "piggy-room+tls"
    } else {
        "piggy-room"
    };
    format!("{scheme}://{addr}:{}/{code}", packet.port)
}

fn nonempty(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

pub(crate) fn online_player_name(player: &PlayerSnapshot) -> &str {
    player.pig.as_ref().map_or(&player.name, |pig| &pig.name)
}

pub(crate) fn chat_line(message: &RoomChatEvent) -> String {
    match (&message.text, &message.emote) {
        (Some(text), Some(emote)) => format!("{emote} {text}"),
        (Some(text), None) => text.clone(),
        (None, emote) => emote.clone().unwrap_or_default(),
    }
}

pub(crate) fn online_status_label(state: ConnectionState) -> &'static str {
    match state {
        ConnectionState::Disconnected => "未连接",
        ConnectionState::Connecting => "连接中",
        ConnectionState::Joined => "已联机",
        ConnectionState::Reconnecting => "重连中",
        ConnectionState::Fatal => "连接失败",
    }
}

pub(crate) fn online_status_color(state: ConnectionState) -> u32 {
    match state {
        ConnectionState::Disconnected => piggy_ui::theme::TEXT_MUTED,
        ConnectionState::Connecting => 0xb7791f,
        ConnectionState::Joined => piggy_ui::theme::PRIMARY_ACTIVE,
        ConnectionState::Reconnecting => 0xd97706,
        ConnectionState::Fatal => 0xc0392b,
    }
}

fn event_summary(event: &ClientEvent) -> String {
    match event {
        ClientEvent::StateChanged { state } => {
            format!("状态 → {}", online_status_label(*state))
        }
        ClientEvent::RoomState { room } => format!("房间同步：{} 人", room.players.len()),
        ClientEvent::PlayerJoined { player } => format!("加入：{}", player.name),
        ClientEvent::PlayerLeft { player } => format!("离开：{}", player.name),
        ClientEvent::SeatChanged {
            player_id,
            from,
            to,
        } => {
            format!("座位：{player_id} {from}→{to}")
        }
        ClientEvent::Chat { message } => format!("聊天：{}", message.from_name),
        ClientEvent::Interaction { interaction } => {
            format!(
                "互动：{} → {}",
                interaction.from_name, interaction.target_name
            )
        }
        ClientEvent::GameUpdated { .. } => "猜拳状态已更新".to_string(),
        ClientEvent::Escalation { error } => format!("错误：{}", error.zh()),
        ClientEvent::Left { room_code } => format!("已离开：{room_code}"),
    }
}

pub(crate) fn player_role_label(player: &PlayerSnapshot) -> &'static str {
    if player.role == "host" {
        "房主"
    } else {
        "来宾"
    }
}

pub(crate) fn online_log(line: &str) {
    let Ok(path) = std::env::var("PIGGY_ONLINE_LOG") else {
        return;
    };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {line}", crate::now_ms());
    }
}
