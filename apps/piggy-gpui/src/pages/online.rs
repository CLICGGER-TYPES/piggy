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

    fn render_online_room(&mut self, cx: &mut Context<Self>, state: ConnectionState) -> Div {
        let joined = state == ConnectionState::Joined;
        let mut view = div().flex().flex_col().flex_none().gap(px(9.));
        if state == ConnectionState::Reconnecting {
            let seconds = self.online.retry_seconds();
            let attempt = self.online.retry_attempt();
            view = view.child(
                online_card()
                    .child(format!("重连中 · 第 {attempt} 次 · {seconds} 秒后重试"))
                    .child(online_caption("网络恢复后会自动回到原座位"))
                    .child(div().child(
                        mini_button("online-retry-now", "立即重试", true).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(client) = this.online.client.as_mut() {
                                    client.retry_now();
                                }
                                cx.notify();
                            },
                        )),
                    )),
            );
        }
        let room = self
            .online
            .client
            .as_ref()
            .and_then(RoomClient::room)
            .cloned();
        let session = self
            .online
            .client
            .as_ref()
            .and_then(RoomClient::session_info);
        if let Some(room) = room {
            let me = session.as_ref().map(|me| me.player_id.as_str());
            view = view
                .child(piggy_ui::juice::entrance(
                    "room-header",
                    0,
                    self.online_room_header(&room, cx),
                ))
                .child(piggy_ui::juice::entrance(
                    "room-cast",
                    1,
                    self.room_cast(&room, me, cx),
                ))
                .child(piggy_ui::juice::entrance(
                    "room-interact",
                    2,
                    self.online_interactions(&room, joined, cx),
                ))
                .child(piggy_ui::juice::entrance(
                    "room-game",
                    3,
                    self.online_game(&room, joined, cx),
                ))
                .child(piggy_ui::juice::entrance(
                    "room-members",
                    4,
                    self.online_roster(&room, session.as_ref(), cx),
                ));
        }
        view = view.child(
            action_area()
                .child(
                    button("online-leave", "🚪", "离开房间").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.online.leave_requested = true;
                            this.online.notice = Some("正在离开房间…".to_owned());
                            cx.notify();
                        },
                    )),
                )
                .child(
                    button("online-disconnect", "✂", "断开连接").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.online.disconnect();
                            this.online.notice = Some("已断开连接".to_owned());
                            cx.notify();
                        },
                    )),
                ),
        );
        if !self.online.event_log.is_empty() {
            view = view.child(
                online_card()
                    .child(section_title("最近事件", None))
                    .children(
                        self.online
                            .event_log
                            .iter()
                            .rev()
                            .map(|line| online_caption(line.clone())),
                    ),
            );
        }
        view
    }

    fn online_room_header(&mut self, room: &RoomSnapshot, cx: &mut Context<Self>) -> Div {
        let invite = self.online.share_invite();
        let local = self.online.host.is_some();
        let tls = invite.as_ref().is_some_and(|invite| invite.tls);
        let mut card = online_card()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .child(room.code.clone()),
                    )
                    .when_some(invite.clone(), |row, invite| {
                        row.child(
                            mini_button("online-copy-invite", "复制邀请码", true).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        invite.render(),
                                    ));
                                    this.online.notice = Some(
                                        if invite.password.is_some() {
                                            "已复制邀请码（含房间密码）"
                                        } else {
                                            "已复制邀请码"
                                        }
                                        .into(),
                                    );
                                    cx.notify();
                                }),
                            ),
                        )
                    }),
            )
            .when_some(invite, |card, invite| {
                card.child(online_caption(format!(
                    "{} · {}",
                    if local {
                        "局域网"
                    } else if tls {
                        "TLS"
                    } else {
                        "地址"
                    },
                    invite.addr
                )))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .items_center()
                    .child(piggy_ui::juice::value(
                        "room-occupancy",
                        connected_count(room).to_string(),
                        online_chip(format!("{}/{} 人", connected_count(room), room.max_players)),
                    ))
                    .when(!local && room.has_password, |row| {
                        row.child(online_chip("🔑 密码"))
                    })
                    .when(local, |row| {
                        row.child(
                            mini_button(
                                "room-password",
                                if room.has_password {
                                    "🔒 修改密码"
                                } else {
                                    "设置密码"
                                },
                                false,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.online.edit_password = !this.online.edit_password;
                                cx.notify();
                            })),
                        )
                    }),
            );
        if self
            .online
            .host
            .as_ref()
            .is_some_and(|h| h.discovery_addr().is_none())
        {
            card = card.child(online_caption("扫描端口被占用，请分享邀请码。"));
        }
        if local && self.online.edit_password {
            let password = entry_input(
                &mut self.online.password_input,
                &self.online.password_seed,
                "留空并保存可关闭密码",
                Some(32),
                cx,
            );
            let code = room.code.clone();
            card = card.child(password).child(
                mini_button("room-save-password", "保存密码", true).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let password = online_text(&this.online.password_input, cx);
                        if let Some(host) = &this.online.host
                            && host.set_password(&code, Some(&password)).is_ok()
                        {
                            this.online.password_seed = password;
                            this.online.edit_password = false;
                            this.online.notice = Some("房间密码已更新，请重新分享邀请码".into());
                            if let Some(client) = this.online.client.as_mut() {
                                let _ = client.request_state();
                            }
                        } else {
                            this.online.notice = Some("密码未能保存，请重试".into());
                        }
                        cx.notify();
                    },
                )),
            );
        }
        let can_open = matches!(
            self.runtime_3d.stage(),
            runtime_3d::Stage::Closed | runtime_3d::Stage::Failed
        );
        card.child(
            mini_button(
                "room-house",
                if can_open {
                    "🏡 一起打开我的家园"
                } else {
                    "🏡 我的家园已启动"
                },
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                if matches!(
                    this.runtime_3d.stage(),
                    runtime_3d::Stage::Closed | runtime_3d::Stage::Failed
                ) {
                    this.toggle_3d(cx);
                }
            })),
        )
    }

    fn render_online_fatal(&mut self, cx: &mut Context<Self>) -> Div {
        let mut card = online_card();
        if self.online.password_prompt {
            card = card.child(entry_input(
                &mut self.online.password_input,
                "",
                "请输入房间密码",
                Some(32),
                cx,
            ));
        }
        card.when(self.online.notice.is_none(), |card| {
            card.child(self.online.error().map_or("连接失败", |error| error.zh()))
        })
        .child(online_caption("可以重试，或返回入口换一个房间"))
        .child(
            action_area()
                .child(
                    button("online-fatal-retry", "↻", "重试").on_click(cx.listener(
                        |this, _, _, cx| {
                            if this.online.password_prompt {
                                this.online.password_seed =
                                    online_text(&this.online.password_input, cx);
                            }
                            let _ = this.online.retry();
                            this.ensure_online_ticker(cx);
                            cx.notify();
                        },
                    )),
                )
                .child(
                    button("online-fatal-entry", "↩", "返回入口").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.online.reset_to_entry();
                            cx.notify();
                        },
                    )),
                ),
        )
    }

    fn room_cast(&self, room: &RoomSnapshot, me: Option<&str>, cx: &mut Context<Self>) -> Div {
        let now = Instant::now();
        let mut stage = div().flex().justify_center().gap(px(2.)).w_full();
        for player in seated_players(room).into_iter().take(4) {
            let id = &player.player_id;
            let is_me = Some(id.as_str()) == me;
            let selected = self.online.selected_target.as_ref() == Some(id);
            let skin = if is_me {
                &self.view.current_skin
            } else {
                player
                    .pig
                    .as_ref()
                    .map_or("default", |pig| pig.skin.as_str())
            };
            let action = player.pig.as_ref().map_or("idle", |pig| &pig.action);
            let art = |edge: f32| -> AnyElement {
                if action == "box" || action == "grave" {
                    return emoji_span(if action == "box" { "📦" } else { "🪦" }, edge - 7.)
                        .into_any_element();
                }
                let path = super::skin_art::embedded_path(skin)
                    .unwrap_or_else(|| "piggy-skin/default".into());
                gpui::img(path)
                    .size(px(edge))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            };
            let portrait = div()
                .size(px(46.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(rgb(if selected {
                    theme::TileColor::Peach.hex()
                } else {
                    theme::BORDER_LIGHT
                }))
                .bg(rgb(if selected { 0xffecd1 } else { theme::BG_INPUT }))
                .opacity(if !player.connected || action == "out" {
                    0.55
                } else {
                    1.
                })
                .child(art(39.));
            let portrait = if let Some((_, started)) = self.online.reactions.get(id)
                && now.duration_since(*started) < Duration::from_millis(500)
                && self.view.anim_intensity > 0
            {
                portrait
                    .with_animation(
                        gpui::SharedString::from(format!("room-reaction-{id}-{started:?}")),
                        Animation::new(Duration::from_millis(500)),
                        |sprite, phase| {
                            sprite
                                .relative()
                                .top(px(-(phase * std::f32::consts::PI).sin() * 6.))
                        },
                    )
                    .into_any_element()
            } else {
                portrait.into_any_element()
            };
            let slot = div()
                .id(gpui::SharedString::from(format!("room-pig-{id}")))
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .items_center()
                .child(
                    div()
                        .h(px(29.))
                        .w_full()
                        .overflow_hidden()
                        .flex()
                        .items_end()
                        .justify_center()
                        .when_some(self.online.bubble(id, now), |space, line| {
                            space.child(stage_caption(line.to_owned(), 2))
                        }),
                )
                .child(portrait)
                .child(stage_caption(
                    if is_me {
                        "我".to_owned()
                    } else {
                        online_player_name(player).to_owned()
                    },
                    1,
                ))
                .child(
                    div()
                        .h(px(16.))
                        .w_full()
                        .flex()
                        .justify_center()
                        .overflow_hidden()
                        .when_some(self.online.reaction(id, now), |line, (reaction, _)| {
                            line.child(stage_caption(reaction.to_owned(), 1))
                        }),
                );
            stage = stage.child(self.online_target_click(slot, player, is_me, cx));
        }
        online_card()
            .child(section_title("房间桌面", None))
            .child(stage)
    }

    fn online_interactions(
        &mut self,
        room: &RoomSnapshot,
        joined: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let input = entry_input(&mut self.online.chat_input, "", "说点什么…", Some(80), cx);
        let target = self
            .online
            .selected_target
            .as_deref()
            .and_then(|id| room.player(id));
        let mut card = online_card().child(section_title("互动区", None));
        if let Some(target) = target {
            card = card.child(
                div()
                    .flex()
                    .child(online_chip(format!("对象：{}", online_player_name(target)))),
            );
        } else {
            card = card.child(online_caption("等待小伙伴加入"));
        }
        let controls = div().grid().grid_cols(2).gap(px(5.)).children(
            [
                (InteractionKind::Pet, "🤚 摸摸"),
                (InteractionKind::Feed, "🍎 投喂"),
                (InteractionKind::Gift, "🎁 送礼"),
                (InteractionKind::Wave, "👋 挥手"),
            ]
            .map(|(kind, label)| {
                let target = target
                    .filter(|_| joined)
                    .map(|target| target.player_id.clone());
                room_button(
                    ("online-action", kind as usize),
                    label,
                    target.is_some(),
                    false,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(target) = &target {
                        this.send_online_interaction(target, kind);
                        cx.notify();
                    }
                }))
            }),
        );
        let emotes = div().grid().grid_cols(8).gap(px(3.)).children(
            ["👋", "❤️", "😆", "😴", "🎉", "🍖", "✨", "💢"]
                .into_iter()
                .enumerate()
                .map(|(index, emote)| {
                    room_button(("online-emote", index), emote, joined, false)
                        .px(px(0.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if joined {
                                this.online_command(|client| client.send_chat(None, Some(emote)));
                                cx.notify();
                            }
                        }))
                }),
        );
        card.child(controls)
            .child(emotes)
            .child(
                div()
                    .id("online-chat-history")
                    .max_h(px(102.))
                    .overflow_y_scroll()
                    .when(!self.online.chat_log.is_empty(), |list| {
                        list.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .p(px(5.))
                                .rounded(px(theme::RADIUS_SM))
                                .bg(rgb(theme::BG_INPUT))
                                .children(self.online.chat_log.iter().rev().take(5).rev().map(
                                    |message| {
                                        online_caption(format!(
                                            "{}：{}",
                                            message.from_name,
                                            chat_line(message)
                                        ))
                                    },
                                )),
                        )
                    }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                        if event.keystroke.key == "enter"
                            && !event.is_held
                            && this.online.state() == ConnectionState::Joined
                            && this.online.chat_input.as_ref().is_some_and(|input| {
                                let field = input.read(cx);
                                field.focus_handle(cx).is_focused(window) && !field.is_composing()
                            })
                        {
                            cx.stop_propagation();
                            this.submit_online_chat(cx);
                        }
                    }))
                    .child(div().flex_1().min_w_0().child(input))
                    .child(
                        room_button("online-chat-send", "发送", joined, true).on_click(
                            cx.listener(move |this, _, _, cx| {
                                if joined {
                                    this.submit_online_chat(cx);
                                }
                            }),
                        ),
                    ),
            )
    }

    fn online_game(&self, room: &RoomSnapshot, joined: bool, cx: &mut Context<Self>) -> Div {
        let players = seated_players(room);
        let game = self.online.game.as_ref();
        let count = connected_count(room);
        let mut card = online_card()
            .child(emoji_label("✊️ 石头剪刀布".into(), 11.).font_weight(FontWeight::BOLD));
        if !self.online.scores.is_empty() {
            card = card.child(div().flex().flex_wrap().gap(px(4.)).children(
                players.iter().filter_map(|player| {
                    self.online.scores.get(&player.player_id).map(|score| {
                        online_chip(format!("{} {score} 胜", online_player_name(player)))
                    })
                }),
            ));
        }
        let status = match game {
            None if count < 2 => "再来一位小伙伴就能猜拳".to_owned(),
            None => "点击出拳开始一局".to_owned(),
            Some(game) if game.state == RoundState::Picking => {
                let submitted = players
                    .iter()
                    .filter(|player| player.connected && game.submitted.contains(&player.player_id))
                    .count();
                format!("出拳中 · 已选 {submitted}/{count} 人")
            }
            Some(game) if game.winners.is_empty() => "本局结果：平局".to_owned(),
            Some(game) => {
                let winners = players
                    .iter()
                    .filter(|player| game.winners.contains(&player.player_id))
                    .map(|player| online_player_name(player))
                    .collect::<Vec<_>>()
                    .join("、");
                if winners.is_empty() {
                    format!("本局结果：{}", game.summary)
                } else {
                    format!("本局结果：{winners} 获胜")
                }
            }
        };
        card = card.child(online_caption(status));
        if let Some(choices) = game.and_then(|game| game.choices.as_ref()) {
            card = card.child(div().flex().flex_wrap().gap(px(4.)).children(
                players.iter().filter_map(|player| {
                    choices.get(&player.player_id).map(|gesture| {
                        online_chip(format!(
                            "{} {}",
                            gesture_emoji(*gesture),
                            online_player_name(player)
                        ))
                    })
                }),
            ));
        }
        let can_play = joined && count >= 2;
        card = card.child(
            div().flex().flex_wrap().gap(px(4.)).children(
                [
                    ("rock", "✊️ 石头"),
                    ("paper", "✋️ 布"),
                    ("scissors", "✌️ 剪刀"),
                ]
                .map(|(choice, label)| {
                    room_button(choice, label, can_play, false).on_click(cx.listener(
                        move |this, _, _, cx| {
                            if can_play {
                                this.online_command(|client| client.send_game_move(choice));
                                cx.notify();
                            }
                        },
                    ))
                }),
            ),
        );
        if let Some(game) = game {
            card = card.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .when(game.state == RoundState::Settled, |row| {
                        row.child(
                            room_button("online-game-again", "再来一局", can_play, true).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    if can_play {
                                        this.online_command(RoomClient::send_game_start);
                                        cx.notify();
                                    }
                                }),
                            ),
                        )
                    })
                    .child(
                        room_button("online-game-clear", "重置本局", joined, false).on_click(
                            cx.listener(move |this, _, _, cx| {
                                if joined {
                                    this.online_command(RoomClient::send_game_cancel);
                                    cx.notify();
                                }
                            }),
                        ),
                    ),
            );
        }
        card
    }

    fn online_roster(
        &self,
        room: &RoomSnapshot,
        session: Option<&SessionInfo>,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut roster = online_card().child(section_title("房间成员", None));
        for player in seated_players(room) {
            let is_me = session.is_some_and(|me| me.player_id == player.player_id);
            let selected = self.online.selected_target.as_ref() == Some(&player.player_id);
            let row = div()
                .id(gpui::SharedString::from(format!(
                    "online-member-{}",
                    player.player_id
                )))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(4.))
                .px(px(6.))
                .py(px(4.))
                .rounded(px(theme::RADIUS_SM))
                .bg(rgb(if selected { 0xffecd1 } else { theme::BG_INPUT }))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{}{}",
                            online_player_name(player),
                            if is_me { "（我）" } else { "" }
                        )),
                )
                .child(
                    online_caption(format!(
                        "{} · {} 号 · {}",
                        player_role_label(player),
                        player.seat,
                        if player.connected { "在线" } else { "离线" }
                    ))
                    .flex_none(),
                );
            roster = roster.child(self.online_target_click(row, player, is_me, cx));
        }
        roster
    }

    fn online_target_click(
        &self,
        element: Stateful<Div>,
        player: &PlayerSnapshot,
        is_me: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        if is_me || !player.connected {
            return element;
        }
        let id = player.player_id.clone();
        element
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.online.select_target(Some(&id));
                cx.notify();
            }))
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
