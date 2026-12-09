use crate::*;
use gpui::prelude::*;
use piggy_room_client::client::ConnectionState;
use piggy_room_client::model::{PlayerSnapshot, RoomSnapshot, SessionInfo};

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
                let keep = this
                    .update(cx, |state, cx| {
                        let events = state
                            .online
                            .client
                            .as_mut()
                            .map(|client| client.poll())
                            .unwrap_or_default();
                        let had_events = !events.is_empty();
                        let drop_client = state.online.apply_events(events);
                        if drop_client {
                            state.online.client = None;
                        }
                        state.online.pose_tick = state.online.pose_tick.wrapping_add(1);
                        let display_name = state.online_display_name(cx);
                        if state.online.state() == ConnectionState::Joined
                            && state.online.pose_tick % 16 == 0
                            && let Some(client) = state.online.client.as_mut()
                        {
                            let action = if state.view.activity.is_some()
                                || state.view.study_activity.is_some()
                                || state.view.work_activity.is_some()
                                || state.view.interest_activity.is_some()
                            {
                                "out"
                            } else if state.view.dead {
                                "grave"
                            } else if !state.view.hatched {
                                "box"
                            } else {
                                "idle"
                            };
                            let salt = state
                                .online
                                .instance_label
                                .bytes()
                                .fold(0u16, |acc, byte| acc.wrapping_add(u16::from(byte)));
                            let x = 150 + (salt % 3) * 55;
                            let pose = piggy_room_client::model::PigPose {
                                name: display_name.clone(),
                                skin: state.view.current_skin.clone(),
                                action: action.to_string(),
                                x,
                                y: 300,
                                at_ms: now_ms(),
                                version: 1,
                            };
                            let _ = client.send_pose(pose);
                            let _ = client.request_state();
                        }
                        let discovery_changed = state.online.poll_discovery();
                        if state.online.client.is_none() && state.online.discovery_rx.is_none() {
                            state.online.ticker_started = false;
                            if state.route == Route::App(AppKey::Online)
                                && (had_events || discovery_changed)
                            {
                                cx.notify();
                            }
                            return false;
                        }
                        if state.route == Route::App(AppKey::Online)
                            && (had_events
                                || discovery_changed
                                || state.online.state() == ConnectionState::Reconnecting)
                        {
                            cx.notify();
                        }
                        state.online.client.is_some() || state.online.discovery_rx.is_some()
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    fn online_display_name(&self, cx: &App) -> String {
        let typed = online_text(&self.online.name_input, cx);
        if !typed.is_empty() {
            return typed;
        }
        let seeded = self.online.name_seed.trim();
        if !seeded.is_empty() {
            return seeded.to_string();
        }
        self.view.name.clone()
    }

    fn online_form_values(&self, cx: &App) -> (String, String, String, String) {
        (
            online_text(&self.online.name_input, cx),
            online_text(&self.online.addr_input, cx),
            online_text(&self.online.code_input, cx),
            online_text(&self.online.invite_input, cx),
        )
    }

    pub(crate) fn render_online(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.online.name_input.is_none() {
            let seed = self.online.name_seed.clone();
            self.online.name_input =
                Some(cx.new(|cx| TextField::new(seed, "猪猪名字", Some(12), cx)));
        }
        if self.online.addr_input.is_none() {
            let seed = self.online.addr_seed.clone();
            self.online.addr_input =
                Some(cx.new(|cx| TextField::new(seed, "主机:端口", Some(64), cx)));
        }
        if self.online.code_input.is_none() {
            let seed = self.online.code_seed.clone();
            self.online.code_input =
                Some(cx.new(|cx| TextField::new(seed, "6 位房间码", Some(12), cx)));
        }
        if self.online.invite_input.is_none() {
            let seed = self.online.invite_seed.clone();
            self.online.invite_input =
                Some(cx.new(|cx| TextField::new(seed, "piggy-room://主机/房间码", Some(160), cx)));
        }
        if !self.online.auto_join_started
            && let Some((addr, code, name)) = self.online.auto_join.clone()
        {
            self.online.auto_join_started = true;
            let request = if code.trim().is_empty() {
                OnlineRequest::Create { addr, name }
            } else {
                OnlineRequest::Join { addr, code, name }
            };
            let _ = self.online.start(request);
        }
        self.ensure_online_ticker(cx);

        let want = size(px(self.panel_width()), px(self.height_for()));
        if window.bounds().size != want {
            window.resize(want);
        }

        let state = self.online.state();
        let on_back = cx.listener(|this, _, window, cx| {
            this.online.disconnect();
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content().child(app_header(
            "🌐",
            "联机",
            Some(online_status_label(state).into()),
            on_back,
        ));
        if let Some(message) = self.online.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content = content.child(status_pill(state));

        match state {
            ConnectionState::Disconnected => {
                content = content.child(self.render_online_entry(cx));
            }
            ConnectionState::Connecting => {
                let addr = self
                    .online
                    .request
                    .as_ref()
                    .map(|request| request.addr().to_string())
                    .unwrap_or_default();
                content = content
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.))
                            .p(px(10.))
                            .rounded(px(theme::RADIUS_SM))
                            .border_2()
                            .border_color(rgb(theme::BORDER_LIGHT))
                            .bg(rgb(theme::BG_CONTENT))
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child("正在连接…"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_BODY))
                                    .child(addr),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(rgb(theme::TEXT_MUTED))
                                    .child("握手最长 3 秒；可取消"),
                            ),
                    )
                    .child(
                        button("online-cancel", "⏹", "取消连接").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.online.disconnect();
                                this.online.notice = Some("已取消连接".to_string());
                                cx.notify();
                            },
                        )),
                    );
            }
            ConnectionState::Joined | ConnectionState::Reconnecting => {
                content = content.child(self.render_online_room(cx, state));
            }
            ConnectionState::Fatal => {
                content = content.child(self.render_online_fatal(cx));
            }
        }

        if !self.online.event_log.is_empty()
            && matches!(
                state,
                ConnectionState::Joined | ConnectionState::Reconnecting
            )
        {
            let mut feed = div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .mt(px(8.))
                .p(px(8.))
                .rounded(px(theme::RADIUS_SM))
                .bg(rgb(theme::BG_CONTENT));
            for line in self.online.event_log.iter().rev().take(3).rev() {
                feed = feed.child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(line.clone()),
                );
            }
            content = content
                .child(section_title("最近事件", None).mt(px(10.)))
                .child(feed);
        }

        content
    }

    fn render_online_entry(&mut self, cx: &mut Context<Self>) -> Div {
        let mode = self.online.mode;
        let local_selected = mode == OnlineMode::Local;
        let server_selected = mode == OnlineMode::Server;
        let name_input = self.online.name_input.clone().expect("name input");
        let addr_input = self.online.addr_input.clone().expect("addr input");
        let code_input = self.online.code_input.clone().expect("code input");
        let invite_input = self.online.invite_input.clone().expect("invite input");

        let tabs = segmented_control()
            .child(
                segment_button(
                    "online-mode-local",
                    OnlineMode::Local.label(),
                    local_selected,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.online.mode = OnlineMode::Local;
                    this.online.notice = None;
                    cx.notify();
                })),
            )
            .child(
                segment_button(
                    "online-mode-server",
                    OnlineMode::Server.label(),
                    server_selected,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.online.mode = OnlineMode::Server;
                    this.online.notice = None;
                    cx.notify();
                })),
            );

        let create =
            button("online-create", "➕", "创建房间").on_click(cx.listener(|this, _, _, cx| {
                let (name, addr, _code, _invite) = this.online_form_values(cx);
                if name.trim().is_empty() {
                    this.online.notice = Some("请先填写名字".to_string());
                    cx.notify();
                    return;
                }
                let request = OnlineRequest::Create { addr, name };
                let _ = this.online.start(request);
                this.ensure_online_ticker(cx);
                cx.notify();
            }));

        let join =
            button("online-join", "🔗", "加入房间").on_click(cx.listener(|this, _, _, cx| {
                let (name, addr, code, invite_text) = this.online_form_values(cx);
                if name.trim().is_empty() {
                    this.online.notice = Some("请先填写名字".to_string());
                    cx.notify();
                    return;
                }
                let request = match this.online.mode {
                    OnlineMode::Local => {
                        if code.trim().is_empty() {
                            this.online.notice = Some("请填写房间码".to_string());
                            cx.notify();
                            return;
                        }
                        OnlineRequest::Join { addr, code, name }
                    }
                    OnlineMode::Server => {
                        if !invite_text.trim().is_empty() {
                            OnlineRequest::Invite {
                                addr,
                                text: invite_text,
                                name,
                            }
                        } else if !code.trim().is_empty() {
                            OnlineRequest::Join { addr, code, name }
                        } else {
                            this.online.notice = Some("请填写房间码或粘贴邀请串".to_string());
                            cx.notify();
                            return;
                        }
                    }
                };
                let _ = this.online.start(request);
                this.ensure_online_ticker(cx);
                cx.notify();
            }));

        let mut form = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(tabs)
            .child(
                div()
                    .mt(px(4.))
                    .mb(px(8.))
                    .text_size(px(9.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child(mode.hint()),
            )
            .child(online_field("名字", "最多 12 个字", name_input))
            .child(online_field(
                "地址",
                if local_selected {
                    "局域网主机地址，例如 127.0.0.1:47824"
                } else {
                    "自建服务器地址，例如 room.example.com:47824"
                },
                addr_input,
            ))
            .child(online_field("房间码", "6 位房间码，加入时使用", code_input));

        if server_selected {
            form = form.child(online_field(
                "邀请串",
                "可粘贴 piggy-room://地址/房间码（可带 token）",
                invite_input,
            ));
        }

        let discover = mini_button("online-discovery", "🔎 发现附近房间", false).on_click(
            cx.listener(|this, _, _, cx| {
                this.online.start_discovery();
                this.ensure_online_ticker(cx);
                cx.notify();
            }),
        );
        let mut discovery = div()
            .flex()
            .items_center()
            .justify_between()
            .mb(px(4.))
            .child(discover);
        if self.online.discovery_busy {
            discovery = discovery.child(
                div()
                    .text_size(px(9.5))
                    .text_color(rgb(theme::TEXT_MUTED))
                    .child("正在发现…"),
            );
        }
        form = form.child(discovery);
        if let Some(error) = &self.online.discovery_error {
            form = form.child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.))
                    .text_color(rgb(0xc0392b))
                    .child(format!("发现失败：{error}")),
            );
        }
        let discovered = self.online.discovered.clone();
        if !discovered.is_empty() {
            let mut list = div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .mb(px(6.))
                .p(px(6.))
                .rounded(px(theme::RADIUS_SM))
                .bg(rgb(theme::BG_CONTENT));
            for packet in discovered.iter().take(3) {
                let addr = format!("{}:{}", packet.addr, packet.port);
                let code = packet.rooms.first().map(|room| room.code.clone());
                let rooms = if packet.rooms.is_empty() {
                    "暂无房间，可创建".to_string()
                } else {
                    packet
                        .rooms
                        .iter()
                        .map(|room| {
                            format!("{} ({}/{})", room.code, room.players, room.max_players)
                        })
                        .collect::<Vec<_>>()
                        .join(" · ")
                };
                let label = format!("{addr}  {rooms}");
                let instance = packet.instance.clone();
                let click_addr = addr.clone();
                list = list.child(
                    div()
                        .id(gpui::SharedString::from(format!(
                            "online-discovery-{instance}"
                        )))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(4.))
                        .px(px(6.))
                        .py(px(4.))
                        .rounded(px(theme::RADIUS_SM))
                        .border_2()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .bg(rgb(theme::BG_INPUT))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
                        .child(
                            div()
                                .text_size(px(9.))
                                .text_color(rgb(theme::TEXT_BODY))
                                .child(label),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(input) = this.online.addr_input.as_ref() {
                                input.update(cx, |field, cx| {
                                    field.set_content(click_addr.clone(), cx)
                                });
                            }
                            if let Some(code) = code.as_ref()
                                && let Some(input) = this.online.code_input.as_ref()
                            {
                                input.update(cx, |field, cx| field.set_content(code.clone(), cx));
                            }
                            this.online.notice = Some(format!("已填入 {click_addr}"));
                            cx.notify();
                        })),
                );
            }
            form = form.child(list);
        }

        form.child(action_area().child(create).child(join))
    }

    fn render_online_room(&mut self, cx: &mut Context<Self>, state: ConnectionState) -> Div {
        let room = self
            .online
            .client
            .as_ref()
            .and_then(|client| client.room().cloned());
        let session = self
            .online
            .client
            .as_ref()
            .and_then(|client| client.session_info());
        let invite_text = self
            .online
            .client
            .as_ref()
            .and_then(|client| client.room_invite())
            .map(|invite| invite.render())
            .unwrap_or_default();

        let mut view = div().flex().flex_col().gap(px(2.));
        if state == ConnectionState::Reconnecting {
            let attempt = self.online.retry_attempt();
            let seconds = self.online.retry_seconds();
            view = view
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .p(px(9.))
                        .mb(px(6.))
                        .rounded(px(theme::RADIUS_SM))
                        .border_2()
                        .border_color(rgb(0xd97706))
                        .bg(rgb(0xfff1d6))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(0x8a4b00))
                                .child(format!("重连中 · 第 {attempt} 次 · {seconds} 秒后重试")),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(theme::TEXT_BODY))
                                .child("网络恢复后会自动用凭证回到原座位"),
                        ),
                )
                .child(div().flex().gap(px(6.)).mb(px(6.)).child(
                    mini_button("online-retry-now", "立即重试", true).on_click(cx.listener(
                        |this, _, _, cx| {
                            if let Some(client) = this.online.client.as_mut() {
                                client.retry_now();
                            }
                            cx.notify();
                        },
                    )),
                ));
        }

        if let Some(room) = room {
            view = view.child(section_title(
                "房间",
                Some(format!("{} 人", room.players.len()).into()),
            ));
            view = view.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .mb(px(7.))
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(room.code.clone()),
                    )
                    .child(
                        mini_button("online-copy-invite", "复制邀请串", false).on_click(
                            cx.listener(|this, _, _, cx| {
                                if let Some(client) = this.online.client.as_ref()
                                    && let Some(invite) = client.room_invite()
                                {
                                    let text = invite.render();
                                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                        text.clone(),
                                    ));
                                    this.online.notice = Some(format!("邀请串已复制：{text}"));
                                } else {
                                    this.online.notice = Some("邀请串不可用".to_string());
                                }
                                cx.notify();
                            }),
                        ),
                    ),
            );
            if !invite_text.is_empty() {
                view = view.child(
                    div()
                        .mb(px(7.))
                        .px(px(7.))
                        .py(px(4.))
                        .rounded(px(theme::RADIUS_SM))
                        .bg(rgb(theme::BG_INPUT))
                        .text_size(px(9.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(invite_text),
                );
            }
            view = view
                .child(section_title("房间桌面", Some("远端猪".into())))
                .child(self.room_cast(&room, session.as_ref()))
                .child(self.online_roster(&room, session.as_ref()));
        } else {
            view = view.child(empty_state("还没有房间快照，等待服务器同步…"));
        }

        let me_connected = state == ConnectionState::Joined;
        let leave =
            button("online-leave", "🚪", "离开房间").on_click(cx.listener(|this, _, _, cx| {
                if let Some(client) = this.online.client.as_mut() {
                    let _ = client.leave();
                    this.online.notice = Some("正在离开房间…".to_string());
                }
                cx.notify();
            }));
        let disconnect =
            button("online-disconnect", "✂", "断开连接").on_click(cx.listener(|this, _, _, cx| {
                this.online.disconnect();
                this.online.notice = Some("已断开连接".to_string());
                cx.notify();
            }));
        view = view
            .child(online_meta_row(
                "状态",
                if me_connected {
                    "已联机"
                } else {
                    "重连中"
                },
            ))
            .child(online_meta_row(
                "我的座位",
                session
                    .as_ref()
                    .map(|session| format!("{} 号（{}）", session.seat, role_label(&session.role)))
                    .unwrap_or_else(|| "—".to_string()),
            ))
            .child(action_area().child(leave).child(disconnect));
        view
    }

    fn render_online_fatal(&mut self, cx: &mut Context<Self>) -> Div {
        let error = self.online.error().cloned();
        let title = error.as_ref().map(|error| error.zh()).unwrap_or("连接失败");
        let detail = "可以重试，或返回入口换一个房间".to_string();
        let retry =
            button("online-fatal-retry", "↻", "重试").on_click(cx.listener(|this, _, _, cx| {
                let _ = this.online.retry();
                this.ensure_online_ticker(cx);
                cx.notify();
            }));
        let entry = button("online-fatal-entry", "↩", "返回入口").on_click(cx.listener(
            |this, _, _, cx| {
                this.online.reset_to_entry();
                cx.notify();
            },
        ));
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .p(px(10.))
                    .rounded(px(theme::RADIUS_SM))
                    .border_2()
                    .border_color(rgb(0xc0392b))
                    .bg(rgb(0xfdecea))
                    .child(
                        div()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0x8f1f15))
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(px(3.))
                            .text_size(px(9.5))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(detail),
                    ),
            )
            .child(action_area().child(retry).child(entry))
    }

    fn room_cast(&self, room: &RoomSnapshot, session: Option<&SessionInfo>) -> Div {
        let my_id = session.map(|session| session.player_id.as_str());
        let mut players: Vec<&piggy_room_client::model::PlayerSnapshot> =
            room.players.iter().collect();
        players.sort_by_key(|player| (player.seat, player.joined_at_ms));
        let count = players.len().max(1) as f32;

        let mut stage = div()
            .relative()
            .w_full()
            .h(px(132.))
            .mb(px(6.))
            .rounded(px(theme::RADIUS_SM))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(0xeef6ee))
            .overflow_hidden();

        for (index, player) in players.iter().enumerate() {
            let is_me = my_id == Some(player.player_id.as_str());
            let pose = player.pig.clone().or_else(|| {
                is_me.then(|| piggy_room_client::model::PigPose {
                    name: self.view.name.clone(),
                    skin: self.view.current_skin.clone(),
                    action: "idle".to_string(),
                    x: 180 + u16::from(player.seat) * 420,
                    y: 300,
                    at_ms: now_ms(),
                    version: 1,
                })
            });
            let Some(pose) = pose else {
                continue;
            };

            // Slot layout: one pig centred, two or three evenly spaced. The
            // remote pose x/y is intentionally ignored here so pigs never
            // overlap when both clients report the same seat.
            let center = 131. + (index as f32 - (count - 1.) / 2.) * 84.;
            let left = center - 30.;
            let inner: AnyElement = if let Some(path) = super::skin_art::embedded_path(&pose.skin) {
                gpui::img(path)
                    .size(px(46.))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                let emoji = SKINS
                    .iter()
                    .find(|skin| skin.key == pose.skin)
                    .map(|skin| skin.emoji)
                    .unwrap_or(if is_me { "🐷" } else { "🐖" });
                div().text_size(px(24.)).child(emoji).into_any_element()
            };

            stage = stage.child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(16.))
                    .w(px(60.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(3.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(56.))
                            .rounded(px(28.))
                            .border_2()
                            .border_color(rgb(if is_me {
                                theme::PRIMARY_ACTIVE
                            } else {
                                theme::BORDER_LIGHT
                            }))
                            .bg(rgb(if is_me {
                                theme::PRIMARY_SOFT
                            } else {
                                theme::BG_INPUT
                            }))
                            .shadow(vec![theme::soft_shadow()])
                            .child(inner),
                    )
                    .child(
                        div()
                            .max_w(px(58.))
                            .truncate()
                            .px(px(4.))
                            .rounded(px(6.))
                            .bg(rgb(0xffffffee))
                            .text_size(px(8.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(format!(
                                "{}{}",
                                pose.name,
                                if is_me { "（我）" } else { "" }
                            )),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .mb(px(6.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("房间桌面 · 同房可见")
                    .child(format!("{} · {}", self.online.instance_label, room.code)),
            )
            .child(stage)
    }

    fn online_roster(&self, room: &RoomSnapshot, session: Option<&SessionInfo>) -> Div {
        let my_id = session.map(|session| session.player_id.as_str());
        let mut roster = div().flex().flex_col().gap(px(4.));
        for player in &room.players {
            roster = roster.child(player_row(player, my_id == Some(player.player_id.as_str())));
        }
        roster
    }
}

fn online_text(input: &Option<Entity<TextField>>, cx: &App) -> String {
    input
        .as_ref()
        .map(|input| input.read(cx).content().trim().to_string())
        .unwrap_or_default()
}

fn online_field(label: &'static str, hint: &'static str, input: Entity<TextField>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .mb(px(7.))
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(label),
        )
        .child(input)
        .child(
            div()
                .text_size(px(9.))
                .text_color(rgb(theme::TEXT_MUTED))
                .child(hint),
        )
}

fn status_pill(state: ConnectionState) -> Div {
    let color = online_status_color(state);
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .mb(px(8.))
        .child(div().size(px(7.)).rounded(px(4.)).bg(rgb(color)))
        .child(
            div()
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(color))
                .child(online_status_label(state)),
        )
}

fn player_row(player: &PlayerSnapshot, is_me: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .px(px(7.))
        .py(px(5.))
        .rounded(px(theme::RADIUS_SM))
        .border_2()
        .border_color(rgb(if is_me {
            theme::PRIMARY_ACTIVE
        } else {
            theme::BORDER_LIGHT
        }))
        .bg(rgb(if is_me {
            theme::PRIMARY_SOFT
        } else {
            theme::BG_INPUT
        }))
        .child(
            div()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .size(px(22.))
                .rounded(px(11.))
                .bg(rgb(theme::BG_CONTENT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(format!("{}", player.seat)),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.))
                .flex_1()
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT))
                        .child(format!(
                            "{}{}",
                            player.name,
                            if is_me { "（我）" } else { "" }
                        )),
                )
                .child(
                    div()
                        .text_size(px(9.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!(
                            "{} · 座位 {} · {}",
                            player_role_label(player),
                            player.seat,
                            if player.connected { "在线" } else { "离线" }
                        )),
                ),
        )
        .child(
            div()
                .size(px(7.))
                .rounded(px(4.))
                .bg(rgb(if player.connected {
                    theme::PRIMARY_ACTIVE
                } else {
                    theme::TEXT_DISABLED
                })),
        )
}

fn role_label(role: &str) -> &'static str {
    if role == "host" { "房主" } else { "来宾" }
}

fn online_meta_row(label: &'static str, value: impl Into<gpui::SharedString>) -> Div {
    div()
        .flex()
        .justify_between()
        .my(px(2.))
        .text_size(px(10.))
        .child(
            div()
                .text_color(rgb(theme::TEXT_2))
                .font_weight(FontWeight::SEMIBOLD)
                .child(label),
        )
        .child(
            div()
                .text_color(rgb(theme::TEXT))
                .font_weight(FontWeight::BOLD)
                .child(value.into()),
        )
}
