//! Online-page UI state: forms, one RoomClient, event feed and log hook.

use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use gpui::Entity;
use piggy_room_client::client::{ClientConfig, ConnectionState, RoomClient};
use piggy_room_client::clock::SystemClock;
use piggy_room_client::discovery::{DEFAULT_DISCOVERY_PORT, discover_on};
use piggy_room_client::error::{ClientError, ClientErrorCode};
use piggy_room_client::event::ClientEvent;
use piggy_room_client::model::{PlayerSnapshot, RoomInvite};
use piggy_room_client::transport::TcpTransport;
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
            OnlineMode::Local => "同一局域网/LAN 直连，填主机地址",
            OnlineMode::Server => "自建服务器地址；可粘贴邀请串加入",
        }
    }
}

#[derive(Debug, Clone)]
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
}

pub(crate) struct OnlineUiState {
    pub(crate) mode: OnlineMode,
    pub(crate) client: Option<RoomClient>,
    pub(crate) request: Option<OnlineRequest>,
    pub(crate) notice: Option<String>,
    pub(crate) event_log: VecDeque<String>,
    pub(crate) name_input: Option<Entity<TextField>>,
    pub(crate) addr_input: Option<Entity<TextField>>,
    pub(crate) code_input: Option<Entity<TextField>>,
    pub(crate) invite_input: Option<Entity<TextField>>,
    pub(crate) name_seed: String,
    pub(crate) addr_seed: String,
    pub(crate) code_seed: String,
    pub(crate) invite_seed: String,
    pub(crate) ticker_started: bool,
    pub(crate) last_state: ConnectionState,
    pub(crate) discovery_port: u16,
    pub(crate) discovered: Vec<piggy_room_client::discovery::DiscoveryPacket>,
    pub(crate) discovery_rx:
        Option<Receiver<std::io::Result<Vec<piggy_room_client::discovery::DiscoveryPacket>>>>,
    pub(crate) discovery_busy: bool,
    pub(crate) discovery_error: Option<String>,
    pub(crate) auto_join: Option<(String, String, String)>,
    pub(crate) auto_join_started: bool,
    pub(crate) instance_label: String,
    pub(crate) pose_tick: u64,
}

impl OnlineUiState {
    pub(crate) fn new(default_name: &str, default_addr: &str) -> Self {
        let mut name_seed =
            std::env::var("PIGGY_ONLINE_NAME").unwrap_or_else(|_| default_name.to_string());
        if let Ok(raw) = std::env::var("PIGGY_ROOM_AUTO")
            && let Some(name) = raw.split('|').nth(2).map(str::trim)
            && !name.is_empty()
        {
            name_seed = name.to_string();
        }
        let addr_seed =
            std::env::var("PIGGY_ONLINE_ADDR").unwrap_or_else(|_| default_addr.to_string());
        let code_seed = std::env::var("PIGGY_ONLINE_CODE").unwrap_or_default();
        let invite_seed = std::env::var("PIGGY_ONLINE_INVITE").unwrap_or_default();
        let mode = if std::env::var("PIGGY_ONLINE_MODE").as_deref() == Ok("server") {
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
            code_input: None,
            invite_input: None,
            name_seed,
            addr_seed,
            code_seed,
            invite_seed,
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
            auto_join: std::env::var("PIGGY_ROOM_AUTO").ok().and_then(|raw| {
                let mut parts = raw.split('|');
                let addr = parts.next()?.trim().to_string();
                let code = parts.next()?.trim().to_string();
                let name = parts.next()?.trim().to_string();
                (!addr.is_empty() && !name.is_empty()).then_some((addr, code, name))
            }),
            auto_join_started: false,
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
        self.notice = Some("正在发现附近房间…".to_string());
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
                self.notice = Some(format!("发现 {count} 个附近服务"));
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

    pub(crate) fn start(&mut self, request: OnlineRequest) -> Result<(), ClientError> {
        let mut addr = request.addr().trim().to_string();
        if addr.is_empty()
            && let OnlineRequest::Invite { text, .. } = &request
            && let Ok(invite) = RoomInvite::parse(text)
        {
            addr = invite.addr.clone();
        }
        if addr.is_empty() {
            let error =
                ClientError::new(ClientErrorCode::InviteInvalid).with_detail("地址不能为空");
            self.notice = Some(error.zh().to_string());
            return Err(error);
        }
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
        let mut client = RoomClient::new(
            ClientConfig {
                handshake_timeout_ms: 3_000,
                connect_timeout_ms: 3_000,
                reconnect_base_ms,
                reconnect_max_ms,
                ..ClientConfig::default()
            },
            Box::new(TcpTransport::new()),
            Arc::new(SystemClock),
        );
        let result = match &request {
            OnlineRequest::Create { addr, name } => client.connect_create(addr, name),
            OnlineRequest::Join { addr, code, name } => client.connect_join(addr, code, name),
            OnlineRequest::Invite { addr, text, name } => {
                if let Ok(invite) = RoomInvite::parse(text) {
                    match (&invite.token, name.is_empty()) {
                        (None, true) => Err(ClientError::new(ClientErrorCode::InviteInvalid)
                            .with_detail("需要名字")),
                        _ => client.connect_invite(&invite, Some(name)),
                    }
                } else if let Ok(invite) = RoomInvite::new(addr, text, None) {
                    client.connect_join(&invite.addr, &invite.code, name)
                } else {
                    Err(ClientError::new(ClientErrorCode::InviteInvalid))
                }
            }
        };
        match result {
            Ok(()) => {
                self.request = Some(request);
                self.client = Some(client);
                self.notice = Some(format!("正在连接 {addr} …"));
                self.event_log.clear();
                self.ticker_started = false;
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
        self.request = None;
        self.ticker_started = false;
        self.last_state = ConnectionState::Disconnected;
        online_log("ui disconnect");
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
            self.event_log.push_back(event_summary(&event));
            while self.event_log.len() > 5 {
                self.event_log.pop_front();
            }
            match event {
                ClientEvent::StateChanged { state } => {
                    self.last_state = state;
                }
                ClientEvent::RoomState { room } => {
                    self.notice = Some(format!("房间更新：{} 人", room.players.len()));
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
                ClientEvent::Chat { .. }
                | ClientEvent::Interaction { .. }
                | ClientEvent::GameUpdated { .. } => {}
                ClientEvent::Escalation { error } => {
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
