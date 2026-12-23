use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_status(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = level_progress(self.view.xp);
        let (title, emoji) = piggy_core::growth::title_for(progress.level);
        let on_back = cx.listener(|this, _, window, cx| {
            this.route = Route::Home;
            this.owner_edit = None;
            this.card_edit = None;
            this.notice = None;
            this.resize_panel(window, cx);
            cx.notify();
        });

        let mut content = self
            .panel_frame(cx)
            .header(app_header("📋", "状态", None, on_back));

        if !self.view.hatched {
            content = content.child(
                div()
                    .mb(px(6.))
                    .p(px(8.))
                    .rounded(px(10.))
                    .bg(rgb(theme::BG_INPUT))
                    .border_2()
                    .border_color(rgb(0xd4c4a8))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight(700.))
                            .child(inline_label("📦 纸盒里传来窸窸窣窣的声音", 11.)),
                    )
                    .child(div().mt(px(5.)).child(
                        mini_button("status-hatch", "戳一下", true).on_click(
                            cx.listener(|this, _, window, cx| this.poke_from_panel(window, cx)),
                        ),
                    )),
            );
        } else if self.view.dead {
            let soul = self
                .save
                .as_ref()
                .map(|s| crate::panel::life_actions::item_count(s, "soul"))
                .unwrap_or(0);
            let mut banner = div()
                .mb(px(6.))
                .p(px(8.))
                .rounded(px(10.))
                .bg(rgb(theme::BG_INPUT))
                .border_2()
                .border_color(rgb(0xd4c4a8))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(self.pig_portrait(42.))
                        .text_size(px(12.))
                        .font_weight(FontWeight(800.))
                        .child(inline_label(format!("{} 走了", self.view.name), 12.)),
                )
                .child(
                    div()
                        .mt(px(3.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("用还魂丹可以救回来，也可以领养一只新的"),
                );
            let mut row = div().flex().gap(px(6.)).mt(px(6.));
            if soul > 0 {
                row = row.child(
                    mini_button("status-revive", format!("✨ 还魂丹 ×{soul}"), true)
                        .on_click(cx.listener(|this, _, window, cx| this.apply_revive(window, cx))),
                );
            }
            row = row.child(
                mini_button("status-adopt", "📦 领养新猪", false)
                    .on_click(cx.listener(|this, _, window, cx| this.apply_adopt(window, cx))),
            );
            banner = banner.child(row);
            content = content.child(banner);
        } else if let Some(illness) = self.view.illness {
            let fee = self.save.as_ref().and_then(piggy_core::life::doctor_fee);
            let mut banner = div()
                .mb(px(6.))
                .p(px(8.))
                .rounded(px(10.))
                .bg(rgb(theme::BG_INPUT))
                .border_2()
                .border_color(rgb(0xd4c4a8))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(800.))
                        .child(inline_label(
                            format!(
                                "{} {}（第 {}/4 期）",
                                illness.emoji, illness.name, illness.stage
                            ),
                            12.,
                        )),
                )
                .child(
                    div()
                        .mt(px(3.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(inline_label(
                            format!(
                                "需要「{} {}」——吃错药会加重",
                                illness.cure_emoji, illness.cure_label
                            ),
                            10.,
                        )),
                );
            if let Some(item) = item_by_key(illness.cure_key) {
                let owned = self.view.owned_count(item.key) > 0;
                if !owned && item.price > self.view.coins {
                    banner = banner.child(div().mt(px(3.)).text_size(px(10.)).child(format!(
                        "还差 {} 金币买「{}」",
                        item.price - self.view.coins,
                        item.label
                    )));
                }
                banner = banner.child(
                    mini_button(
                        "status-cure",
                        if owned {
                            "去背包用药"
                        } else {
                            "去商店买药"
                        },
                        false,
                    )
                    .mt(px(5.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if owned {
                            this.open_care_shelf(BagShelf::Medicine);
                        } else {
                            this.open_shop_shelf(ShopShelf::Medicine);
                        }
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            if let Some(fee) = fee {
                banner = banner.child(
                    div().mt(px(6.)).child(
                        mini_button("status-doctor", format!("🏥 看医生（{fee} 🪙）"), true)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.apply_doctor(window, cx)),
                            ),
                    ),
                );
            }
            content = content.child(banner);
        } else if let Some(text) = self.activity_banner() {
            content = content.child(
                div()
                    .mb(px(6.))
                    .p(px(8.))
                    .rounded(px(10.))
                    .bg(rgb(theme::BG_INPUT))
                    .border_2()
                    .border_color(rgb(0xd4c4a8))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight(700.))
                            .child(inline_label(text, 11.)),
                    )
                    .child(
                        button("status-calloff", "↩️", "叫它回来")
                            .mt(px(5.))
                            .w_full()
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.call_off_current();
                                this.resize_panel(window, cx);
                                cx.notify();
                            })),
                    ),
            );
        }

        let mut actions = action_area();
        for (id, icon, label, shelf) in [
            ("care-feed", "🍎", "喂食", Some(BagShelf::Food)),
            ("care-bathe", "🛁", "洗澡", Some(BagShelf::Bath)),
            ("care-play", "🎾", "玩耍", Some(BagShelf::Toy)),
            ("care-pet", "❤️", "摸摸", None),
        ] {
            let mut care = button(id, icon, label);
            let count = shelf.map_or(0, |shelf| self.bag_items(shelf).count());
            if let Some(reason) = self.care_block(shelf) {
                actions = actions.child(
                    care.opacity(0.55)
                        .cursor_default()
                        .child(div().text_size(px(9.)).child(reason)),
                );
                continue;
            }
            if count > 0 {
                care = care.child(
                    div()
                        .px(px(5.))
                        .rounded_full()
                        .bg(rgb(theme::BG_CONTENT))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(count.to_string()),
                );
            }
            actions = actions.child(care.on_click(cx.listener(move |this, _, window, cx| {
                if this.view.dead || !this.view.hatched {
                    this.notice = Some("猪猪现在不能互动".into());
                } else if let Some(shelf) = shelf {
                    this.open_care_shelf(shelf);
                } else {
                    this.apply_pet(window, cx);
                }
                this.resize_panel(window, cx);
                cx.notify();
            })));
        }

        let signin_base = format!(
            "第 {}/{} 天{}",
            self.view.sign_in_day,
            self.view.sign_in_cycle,
            if self.view.daily.unclaimed > 0 {
                format!(" · 🎁 {}", self.view.daily.unclaimed)
            } else {
                String::new()
            }
        );
        let signin = if self.view.daily.can_sign_in {
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(emoji_label(signin_base.into(), 11.))
                .child(
                    div()
                        .id("daily-sign-in")
                        .px(px(5.))
                        .rounded_full()
                        .text_color(rgb(0x087e73))
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
                        .child("去签到")
                        .on_click(
                            cx.listener(|this, _, window, cx| this.apply_sign_in(window, cx)),
                        ),
                )
        } else {
            div().child(emoji_label(signin_base.into(), 11.))
        };
        let body_label = match self.view.body_class.as_str() {
            "fat" => "胖胖",
            "round" => "圆润",
            _ => "正常",
        };
        let weight_text = format!(
            "{:.1} kg · {}{}",
            f64::from(self.view.weight_g) / 1000.,
            body_label,
            if self.view.body_locked {
                " · 已锁定"
            } else {
                ""
            }
        );

        let extra_rewards =
            self.view.daily.unclaimed > 0 || (self.view.birthday_today && !self.view.cake_taken);
        let memories = self.view.memories.iter().rev().take(1);
        let offline_summary = self.offline_report.as_ref().and_then(|report| {
            let minutes = report.elapsed_minutes();
            if minutes <= 0 {
                return None;
            }
            let span = if minutes >= 60 {
                format!("{}h{}m", minutes / 60, minutes % 60)
            } else {
                format!("{minutes}m")
            };
            let care = if report.care_summary.is_empty() {
                "自动照顾完成"
            } else {
                report.care_summary.as_str()
            };
            Some(format!("⏱ 离线 {span} · {care}"))
        });
        // Keep the helper available for callers and tests while the visual card
        // uses the compact meter treatment instead of repeating these hints.
        let _status_hints = self.status_hints();
        let _legacy_offline_text = self.offline_status_text();
        content
            .child(labelled_bar(
                format!("⭐ Lv.{} {emoji}{title}", progress.level),
                if progress.maxed {
                    "满级".to_string()
                } else {
                    format!("还差 {} 成长", progress.to_next)
                },
                f32::from(progress.percent),
                MeterColor::Warning,
            ))
            .child(labelled_bar(
                "🍚 饱食",
                format!("{}%", self.view.satiety),
                f32::from(self.view.satiety),
                MeterColor::Warning,
            ))
            .child(labelled_bar(
                "❤️ 心情",
                format!("{}%", self.view.happiness),
                f32::from(self.view.happiness),
                MeterColor::Mood,
            ))
            .child(labelled_bar(
                "🫧 清洁",
                format!("{}%", self.view.cleanliness),
                f32::from(self.view.cleanliness),
                MeterColor::Clean,
            ))
            .child(labelled_bar(
                "💚 健康",
                format!("{}/{}", self.view.health, self.view.max_health),
                f32::from(self.view.health) * 100. / f32::from(self.view.max_health.max(1)),
                MeterColor::Health,
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(16.))
                    .flex_shrink_0()
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(icon_label("🧠", format!("智力 {}", self.view.intel), 10.5))
                    .child(icon_label("✨", format!("魅力 {}", self.view.charm), 10.5))
                    .child(icon_label("💪", format!("武力 {}", self.view.strong), 10.5)),
            )
            .child(status_row("⚖️", "体重", div().child(weight_text)))
            .child(status_row("📅", "签到", signin))
            .when(extra_rewards, |content| {
                content.child(self.daily_rewards(cx))
            })
            .when_some(offline_summary, |content, text| {
                content.child(
                    div()
                        .h(px(24.))
                        .w_full()
                        .px(px(8.))
                        .rounded_full()
                        .bg(rgb(0xfff3de))
                        .border_1()
                        .border_color(rgb(0xe7dac0))
                        .flex()
                        .items_center()
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_2))
                        .truncate()
                        .child(inline_label(text, 9.5)),
                )
            })
            .child(actions.mt(px(2.)))
            .when(!self.view.memories.is_empty(), |content| {
                content.child(
                    div()
                        .mt(px(6.))
                        .pt(px(4.))
                        .border_t(px(2.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .text_size(px(10.))
                        .h(px(20.))
                        .truncate()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .children(memories.map(|memory| div().truncate().child(memory.clone()))),
                )
            })
    }

    fn daily_rewards(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap(px(6.))
            .mt(px(4.))
            .when(self.view.daily.unclaimed > 0, |row| {
                row.child(
                    mini_button(
                        "daily-gift",
                        format!("🎁 礼包 {}", self.view.daily.unclaimed),
                        true,
                    )
                    .on_click(cx.listener(|this, _, window, cx| this.apply_open_gift(window, cx))),
                )
            })
            .when(self.view.birthday_today && !self.view.cake_taken, |row| {
                row.child(
                    mini_button("daily-cake", "🎂 生日", true)
                        .on_click(cx.listener(|this, _, window, cx| this.apply_cake(window, cx))),
                )
            })
    }
}

fn status_row(icon: &'static str, label: impl Into<gpui::SharedString>, value: Div) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .h(px(19.))
        .flex_shrink_0()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(icon_label(icon, label, 11.))
        .child(
            value
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT)),
        )
}

impl PiggyPanel {
    pub(crate) fn activity_banner(&self) -> Option<String> {
        let now = now_ms();
        let left = self
            .view
            .activity
            .as_ref()
            .map(|a| a.seconds_left(now))
            .or_else(|| {
                self.view
                    .study_activity
                    .as_ref()
                    .map(|a| a.seconds_left(now))
            })
            .or_else(|| {
                self.view
                    .work_activity
                    .as_ref()
                    .map(|a| a.seconds_left(now))
            })
            .or_else(|| {
                self.view
                    .interest_activity
                    .as_ref()
                    .map(|a| a.seconds_left(now))
            })?;
        Some(format!(
            "{} · 还有 {}",
            self.current_activity_label(),
            format_clock(left)
        ))
    }

    pub(crate) fn care_block(&self, shelf: Option<BagShelf>) -> Option<&'static str> {
        if self.view.dead || !self.view.hatched {
            Some("—")
        } else if self.has_activity() && shelf.is_none() {
            Some("不在家")
        } else if shelf == Some(BagShelf::Toy) && self.view.satiety == 0 {
            Some("太饿了")
        } else {
            None
        }
    }

    pub(crate) fn open_care_shelf(&mut self, shelf: BagShelf) {
        self.bag_shelf = shelf;
        self.bag_back = Route::App(AppKey::Status);
        self.bag_confirm = None;
        self.bag_diary_index = None;
        self.bag_souvenir = None;
        self.route = Route::App(AppKey::Bag);
        self.notice = None;
        self.pager.reset(Grid::Bag(shelf));
        self.reveal_bag_cure(shelf);
    }
}
