use super::*;

impl PiggyPanel {
    pub(super) fn render_online_room(
        &mut self,
        cx: &mut Context<Self>,
        state: ConnectionState,
    ) -> Div {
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

    pub(super) fn render_online_fatal(&mut self, cx: &mut Context<Self>) -> Div {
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
                let path = crate::pages::skin_art::embedded_path(skin)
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
