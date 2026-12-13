use crate::*;
use gpui::prelude::*;
use gpui::{Animation, AnimationExt, Focusable, Stateful};
use piggy_core::motion::PetMotionState;
use piggy_room_client::client::{ConnectionState, RoomClient};
use piggy_room_client::error::{ClientError, ClientErrorCode};
use piggy_room_client::event::ClientEvent;
use piggy_room_client::model::{
    Gesture, InteractionKind, PigPose, PlayerSnapshot, RoomInteractEvent, RoomInvite, RoomSnapshot,
    RoundState, SessionInfo,
};

impl PiggyPanel {
    pub(crate) fn ensure_online_ticker(&mut self, cx: &mut Context<Self>) {
        if self.online.ticker_started
            || (self.online.client.is_none() && self.online.discovery_rx.is_none())
        {
            return;
        }
        self.online.ticker_started = true;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(120)).await;
                if !this.update(cx, Self::poll_online).unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn poll_online(&mut self, cx: &mut Context<Self>) -> bool {
        let events = self
            .online
            .client
            .as_mut()
            .map(RoomClient::poll)
            .unwrap_or_default();
        let joined = events.iter().any(|event| {
            matches!(
                event,
                ClientEvent::StateChanged {
                    state: ConnectionState::Joined
                }
            )
        });
        let had_events = !events.is_empty();
        self.apply_online_events(events);
        self.online.select_target(None);

        let state = self.online.state();
        if self.online.leave_requested {
            if state == ConnectionState::Joined {
                let client = self.online.client.as_mut().expect("joined client");
                match client.leave() {
                    Err(error) if error.code == ClientErrorCode::Busy => {}
                    result => {
                        self.online.leave_requested = false;
                        self.online.notice = Some(
                            match result {
                                Ok(()) => "正在离开房间…",
                                Err(ref error) => error.zh(),
                            }
                            .to_owned(),
                        );
                        cx.notify();
                    }
                }
            } else {
                self.online.disconnect();
                self.online.notice = Some("已离开房间".to_owned());
                cx.notify();
            }
        } else if state == ConnectionState::Joined {
            self.online.pose_tick = self.online.pose_tick.wrapping_add(1);
            if joined || self.online.pose_tick.is_multiple_of(16) {
                let pose = self.online_pose(cx);
                if let Some(client) = self.online.client.as_mut() {
                    let _ = client.send_pose(pose);
                    let _ = client.request_state();
                }
            }
        }
        let discovery_changed = self.online.poll_discovery();
        let visuals_expired = self.online.expire_visuals(Instant::now());
        if had_events
            || discovery_changed
            || visuals_expired
            || (state == ConnectionState::Reconnecting && self.route == Route::App(AppKey::Online))
        {
            cx.notify();
        }

        let keep = self.online.discovery_rx.is_some()
            || matches!(
                self.online.state(),
                ConnectionState::Connecting
                    | ConnectionState::Joined
                    | ConnectionState::Reconnecting
            );
        self.online.ticker_started = keep;
        keep
    }

    pub(crate) fn apply_online_events(&mut self, events: Vec<ClientEvent>) {
        if let Some(me) = self
            .online
            .client
            .as_ref()
            .and_then(RoomClient::session_info)
        {
            for event in &events {
                if let ClientEvent::PlayerJoined { player } = event
                    && player.player_id != me.player_id
                    && !self.view.quiet
                {
                    self.react_to_care("visitor", None);
                }
                if let ClientEvent::Interaction { interaction } = event
                    && interaction.target_player_id == me.player_id
                {
                    self.receive_online_interaction(interaction);
                }
            }
        }
        if self.online.apply_events(events) {
            self.online.disconnect();
        }
    }

    fn receive_online_interaction(&mut self, interaction: &RoomInteractEvent) {
        let (motion, effect) = match interaction.kind {
            InteractionKind::Pet => (PetMotionState::Play, sound::Effect::Pet),
            InteractionKind::Feed => (PetMotionState::Eat, sound::Effect::Feed),
            InteractionKind::Gift => (PetMotionState::Play, sound::Effect::LevelUp),
            InteractionKind::Cheer | InteractionKind::Wave => {
                (PetMotionState::Play, sound::Effect::Play)
            }
        };
        let line = format!(
            "{}{}！",
            interaction.from_name,
            online_reaction(interaction.kind).2
        );
        self.play_sound(effect);
        self.pet_reaction(motion, &line, Some(effect));
    }

    fn online_pose(&self, cx: &App) -> PigPose {
        let typed = online_text(&self.online.name_input, cx);
        let name = if !typed.is_empty() {
            typed
        } else if !self.online.name_seed.trim().is_empty() {
            self.online.name_seed.trim().to_owned()
        } else {
            self.view.name.clone()
        };
        let action = if self.view.dead {
            "grave"
        } else if !self.view.hatched {
            "box"
        } else if self.view.activity.is_some()
            || self.view.study_activity.is_some()
            || self.view.work_activity.is_some()
            || self.view.interest_activity.is_some()
        {
            "out"
        } else {
            "idle"
        };
        let salt = self
            .online
            .instance_label
            .bytes()
            .map(u16::from)
            .fold(0, u16::wrapping_add);
        PigPose {
            name,
            skin: self.view.current_skin.clone(),
            action: action.to_owned(),
            x: 150 + (salt % 3) * 55,
            y: 300,
            at_ms: now_ms(),
            version: 1,
        }
    }

    pub(crate) fn pet_online_visitor(&mut self, visitor_id: &str, cx: &mut Context<Self>) {
        if self
            .online
            .last_desktop_pet
            .is_some_and(|at| at.elapsed() < Duration::from_millis(1500))
        {
            return;
        }
        if self.send_online_interaction(visitor_id, InteractionKind::Pet) {
            self.online.last_desktop_pet = Some(Instant::now());
            self.play_sound(sound::Effect::Pet);
        }
        cx.notify();
    }

    fn send_online_interaction(&mut self, target: &str, kind: InteractionKind) -> bool {
        let item = match kind {
            InteractionKind::Feed => Some("小饼干"),
            InteractionKind::Gift => Some("小红花"),
            _ => None,
        };
        let sent = self.online_command(|client| {
            client.send_interact(target, online_reaction(kind).0, None, item)
        });
        if sent {
            self.online.show_reaction(target, kind);
        }
        sent
    }

    fn online_command(
        &mut self,
        send: impl FnOnce(&mut RoomClient) -> Result<(), ClientError>,
    ) -> bool {
        let result = self
            .online
            .client
            .as_mut()
            .ok_or_else(|| ClientError::new(ClientErrorCode::Network))
            .and_then(send);
        if let Err(error) = result {
            self.online.notice = Some(error.zh().to_owned());
            return false;
        }
        true
    }

    fn send_online_text(&mut self, text: &str) -> bool {
        !text.is_empty() && self.online_command(|client| client.send_chat(Some(text), None))
    }

    pub(crate) fn handle_room_command(&mut self, message: piggy_core::extension_ipc::Message) {
        use piggy_core::extension_ipc::{CHAT_LIMIT, Message};
        match message {
            Message::SendRoomChat { text } => {
                let text = text.trim();
                if text.is_empty()
                    || text.chars().count() > CHAT_LIMIT
                    || text.chars().any(char::is_control)
                {
                    return;
                }
                if self.online.joined_session().is_some() {
                    // The server echoes our message with its sequence number.
                    // Only the shared event handler inserts it in the log.
                    self.send_online_text(text);
                } else {
                    self.online.speak_locally(&self.view.name, text.to_owned());
                }
            }
            Message::SendRoomInteract {
                target_player_id,
                action,
            } => {
                let kind = match action.as_str() {
                    "wave" => InteractionKind::Wave,
                    "pet" => InteractionKind::Pet,
                    "cheer" => InteractionKind::Cheer,
                    _ => return,
                };
                if self
                    .online
                    .desktop_visitors()
                    .iter()
                    .any(|v| v.player_id == target_player_id)
                {
                    self.send_online_interaction(&target_player_id, kind);
                }
            }
            _ => {}
        }
    }

    fn submit_online_chat(&mut self, cx: &mut Context<Self>) {
        let text = online_text(&self.online.chat_input, cx);
        if self.send_online_text(&text)
            && let Some(input) = &self.online.chat_input
        {
            input.update(cx, |field, cx| field.set_content("", cx));
        }
        cx.notify();
    }

    fn start_online_from_form(&mut self, create: bool, cx: &mut Context<Self>) {
        let name = if self.online.name_input.is_some() {
            online_text(&self.online.name_input, cx)
        } else {
            self.online.name_seed.clone()
        };
        let text = online_text(&self.online.invite_input, cx);
        if name.is_empty()
            && (create || !RoomInvite::parse(&text).is_ok_and(|invite| invite.token.is_some()))
        {
            self.online.notice = Some("请在可选设置中填写名字".into());
            cx.notify();
            return;
        }
        if self.online.password_input.is_some() {
            self.online.password_seed = online_text(&self.online.password_input, cx);
        }
        if self.online.addr_input.is_some() {
            self.online.addr_seed = online_text(&self.online.addr_input, cx);
            self.online.access_key_seed = online_text(&self.online.access_key_input, cx);
            self.online.ca_path_seed = online_text(&self.online.ca_path_input, cx);
        }
        if !create {
            match self.online.smart_join(&text, name) {
                Ok(request) => {
                    let _ = self.online.start(request);
                }
                Err(message) => self.online.notice = Some(message.into()),
            }
        } else if self.online.mode == OnlineMode::Local {
            let _ = self.online.host_local(name);
        } else {
            let addr = self.online.addr_seed.clone();
            let _ = self.online.start(OnlineRequest::Create { addr, name });
        }
        self.reset_scroll();
        self.ensure_online_ticker(cx);
        cx.notify();
    }

    pub(crate) fn render_online(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.online.state();
        let on_back = cx.listener(|this, _, window, cx| {
            if this.back_one_level() {
                this.resize_panel(window, cx);
                cx.notify();
            }
        });
        let mut content = self
            .panel_frame(cx)
            .header(app_header(
                "🌐",
                "联机",
                (state == ConnectionState::Disconnected).then(|| {
                    if self.online.show_join {
                        "加入房间"
                    } else {
                        "大厅"
                    }
                    .into()
                }),
                on_back,
            ))
            .when(state != ConnectionState::Disconnected, |frame| {
                frame.child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(px(5.))
                        .mb(px(7.))
                        .child(
                            div()
                                .size(px(6.))
                                .rounded_full()
                                .bg(rgb(online_status_color(state))),
                        )
                        .child(online_caption(online_status_label(state))),
                )
            });
        if let Some(message) = self.online.notice.clone() {
            content = content.child(div().flex_none().child(self.notice_block(message, cx)));
        }
        match state {
            ConnectionState::Disconnected => content.child(self.render_online_entry(cx)),
            ConnectionState::Connecting => content.child(
                button("online-cancel", "⏹", "取消连接").on_click(cx.listener(|this, _, _, cx| {
                    this.online.disconnect();
                    this.online.notice = Some("已取消连接".to_owned());
                    cx.notify();
                })),
            ),
            ConnectionState::Joined | ConnectionState::Reconnecting => {
                content.child(self.render_online_room(cx, state))
            }
            ConnectionState::Fatal => content.child(self.render_online_fatal(cx)),
        }
    }

    fn render_online_entry(&mut self, cx: &mut Context<Self>) -> Div {
        if self.online.name_input.is_none() && std::env::var_os("PIGGY_ONLINE_NAME").is_none() {
            self.online.name_seed.clone_from(&self.view.name);
        }
        let join = self.online.show_join;
        let advanced = self.online.show_security_opts;
        let mut view = div().flex().flex_col().flex_none().gap(px(10.));
        if join {
            let input = entry_input(
                &mut self.online.invite_input,
                &self.online.invite_seed,
                "粘贴邀请码、输入 IP:端口 或房间号",
                None,
                cx,
            );
            view =
                view.child(self.online_discovery(cx)).child(
                    online_card()
                        .child(section_title("通过邀请加入", None))
                        .child(input)
                        .child(
                            mini_button("online-connect", "🚪 加入房间", true)
                                .h(px(32.))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_online_from_form(false, cx)
                                })),
                        ),
                );
        } else {
            let hero = div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.))
                .flex_none()
                .rounded(px(18.))
                .border_2()
                .border_color(rgb(theme::BORDER_LIGHT))
                .bg(gpui::linear_gradient(
                    180.,
                    gpui::linear_color_stop(rgb(0xfffaf0), 0.),
                    gpui::linear_color_stop(rgb(0xeef6df), 1.),
                ))
                .py(px(14.))
                .child(
                    gpui::img("piggy-room/lobby")
                        .w(px(220.))
                        .h(px(106.))
                        .object_fit(gpui::ObjectFit::Contain),
                )
                .child(online_caption("邀请朋友的小猪来桌面串门吧！"));
            let actions = div()
                .grid()
                .grid_cols(2)
                .gap(px(10.))
                .child(
                    mini_button("online-create", "🏠 创建房间", true)
                        .h(px(39.))
                        .text_size(px(13.))
                        .on_click(
                            cx.listener(|this, _, _, cx| this.start_online_from_form(true, cx)),
                        ),
                )
                .child(
                    mini_button("online-join", "🚪 加入房间", false)
                        .h(px(39.))
                        .text_size(px(13.))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.reset_scroll();
                            this.online.show_join = true;
                            this.online.show_security_opts = false;
                            this.online.start_discovery();
                            this.ensure_online_ticker(cx);
                            cx.notify();
                        })),
                );
            view = view
                .when(!advanced, |v| {
                    v.child(piggy_ui::juice::entrance("lobby-hero", 0, hero))
                })
                .child(actions);
        }
        // Juice scales identified pointer targets. Keep the pointer on its
        // own transparent layer so the text only changes color on hover.
        view = view.child(
            div()
                .id("online-security")
                .relative()
                .w_full()
                .h(px(25.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(10.5))
                .text_color(rgb(0x218d80))
                .hover(|s| s.text_color(rgb(theme::PRIMARY_ACTIVE)))
                .child(emoji_label(
                    if advanced {
                        "收起设置  ⌃"
                    } else {
                        "⚙️ 使用公网服务器 / 房间密码（可选）"
                    }
                    .into(),
                    11.,
                ))
                .child(div().absolute().inset_0().cursor_pointer())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.online.show_security_opts = !this.online.show_security_opts;
                    this.reset_scroll();
                    cx.notify();
                })),
        );
        if !advanced {
            return view;
        }
        let mode = self.online.mode;
        let name = entry_input(
            &mut self.online.name_input,
            &self.online.name_seed,
            "猪猪名字",
            Some(12),
            cx,
        );
        let password = entry_input(
            &mut self.online.password_input,
            &self.online.password_seed,
            "留空则无需密码",
            Some(32),
            cx,
        );
        let tabs =
            segmented_control().children([OnlineMode::Local, OnlineMode::Server].map(|choice| {
                segment_button(
                    ("online-mode", usize::from(choice == OnlineMode::Server)),
                    choice.label(),
                    mode == choice,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.online.mode = choice;
                    this.online.notice = None;
                    cx.notify();
                }))
            }));
        let mut options = online_card()
            .child(tabs)
            .child(online_caption(mode.hint()))
            .child(online_field("名字", name))
            .child(online_field("房间密码", password));
        if !join {
            let capacity = segmented_control().children((2..=4).map(|count| {
                segment_button(
                    ("online-capacity", usize::from(count)),
                    format!("{count} 人"),
                    self.online.max_players == count,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.online.max_players = count;
                    cx.notify();
                }))
            }));
            options = options.child(online_field("建房人数", capacity));
        }
        if mode == OnlineMode::Server {
            let addr = entry_input(
                &mut self.online.addr_input,
                &self.online.addr_seed,
                "主机:端口",
                None,
                cx,
            );
            let key = entry_input(
                &mut self.online.access_key_input,
                &self.online.access_key_seed,
                "服务器要求时填写",
                None,
                cx,
            );
            let ca = entry_input(
                &mut self.online.ca_path_input,
                &self.online.ca_path_seed,
                "本机的 CA 证书 PEM 文件",
                None,
                cx,
            );
            options = options
                .child(online_field("自建公网服务器", addr))
                .child(
                    mini_button("online-tls", "🔒 TLS 加密", self.online.tls_enabled).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.online.tls_enabled = !this.online.tls_enabled;
                            cx.notify();
                        }),
                    ),
                )
                .child(online_field("接入密钥", key))
                .child(online_field("自签 CA 路径", ca));
        }
        view.child(options)
    }

    fn online_discovery(&self, cx: &mut Context<Self>) -> Div {
        let mut list = online_card().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(section_title("附近局域网房间", None))
                .child(
                    mini_button(
                        "online-discovery",
                        if self.online.discovery_busy {
                            "…"
                        } else {
                            "↻"
                        },
                        false,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.online.start_discovery();
                        this.ensure_online_ticker(cx);
                        cx.notify();
                    })),
                ),
        );
        if self
            .online
            .discovered
            .iter()
            .all(|packet| packet.rooms.is_empty())
        {
            list = list.child(online_caption(if self.online.discovery_busy {
                "正在寻找附近的小猪…"
            } else if self.online.discovery_error.is_some() {
                "无法扫描，可直接粘贴邀请码。"
            } else {
                "暂时没找到房间，确认连着同一个网络再刷新。"
            }));
        }
        for (index, packet) in self.online.discovered.iter().enumerate() {
            for room in &packet.rooms {
                let text = packet_invite(packet, &room.code);
                let title = if room.room_name.is_empty() {
                    room.code.clone()
                } else {
                    room.room_name.clone()
                };
                let lock = if room.has_password { "🔒 " } else { "" };
                list = list.child(
                    div()
                        .id(gpui::SharedString::from(format!(
                            "found-{index}-{}",
                            room.code
                        )))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(6.))
                        .cursor_pointer()
                        .rounded(px(11.))
                        .p(px(7.))
                        .bg(rgb(0xe7f5e8))
                        .hover(|s| s.bg(rgb(0xd7efdb)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().truncate().font_weight(FontWeight::BOLD).child(title))
                                .child(online_caption(format!(
                                    "{lock}{} · {}/{} 人",
                                    room.code, room.players, room.max_players
                                ))),
                        )
                        .child(online_chip("加入  ›"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(input) = &this.online.invite_input {
                                input.update(cx, |field, cx| field.set_content(text.clone(), cx));
                            }
                            this.start_online_from_form(false, cx);
                        })),
                );
            }
        }
        list
    }
}

fn entry_input(
    input: &mut Option<Entity<TextField>>,
    seed: &str,
    hint: &'static str,
    max: Option<usize>,
    cx: &mut Context<PiggyPanel>,
) -> Entity<TextField> {
    input
        .get_or_insert_with(|| cx.new(|cx| TextField::new(seed.to_owned(), hint, max, cx)))
        .clone()
}

fn online_text(input: &Option<Entity<TextField>>, cx: &App) -> String {
    input
        .as_ref()
        .map(|input| input.read(cx).content().trim().to_owned())
        .unwrap_or_default()
}

fn online_field(label: &'static str, input: impl IntoElement) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(label),
        )
        .child(input)
}

fn online_card() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(6.))
        .p(px(7.))
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_CONTENT))
        .text_size(px(11.))
        .text_color(rgb(theme::TEXT))
}

fn online_caption(line: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(10.))
        .text_color(rgb(theme::TEXT_BODY))
        .child(emoji_label(line.into(), 10.))
}

fn online_chip(line: impl Into<gpui::SharedString>) -> Div {
    div()
        .px(px(6.))
        .py(px(2.))
        .rounded_full()
        .bg(rgb(theme::BG_INPUT))
        .text_color(rgb(theme::TEXT_2))
        .font_weight(FontWeight::SEMIBOLD)
        .child(emoji_label(line.into(), 9.5))
}

fn stage_caption(line: String, lines: usize) -> Div {
    div()
        .max_w_full()
        .px(px(3.))
        .rounded(px(5.))
        .bg(rgb(theme::BG_INPUT))
        .text_size(px(9.))
        .text_color(rgb(theme::TEXT))
        .child(emoji_label(line.into(), 9.).line_clamp(lines))
}

fn room_button(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    enabled: bool,
    primary: bool,
) -> Stateful<Div> {
    if enabled {
        mini_button(id, label, primary).px(px(6.))
    } else {
        mini_button(id, label, false)
            .px(px(6.))
            .opacity(0.55)
            .cursor_default()
    }
}

fn connected_count(room: &RoomSnapshot) -> usize {
    room.players
        .iter()
        .filter(|player| player.connected)
        .count()
}

fn seated_players(room: &RoomSnapshot) -> Vec<&PlayerSnapshot> {
    let mut players: Vec<_> = room.players.iter().collect();
    players.sort_unstable_by_key(|player| player.seat);
    players
}

fn gesture_emoji(gesture: Gesture) -> &'static str {
    match gesture {
        Gesture::Rock => "✊️",
        Gesture::Paper => "✋️",
        Gesture::Scissors => "✌️",
    }
}

mod room;
