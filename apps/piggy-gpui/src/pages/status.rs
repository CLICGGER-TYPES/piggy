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
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content().child(app_header("📋", "状态", None, on_back));
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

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
                            .child("📦 纸盒里传来窸窸窣窣的声音"),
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
                        .text_size(px(12.))
                        .font_weight(FontWeight(800.))
                        .child(format!("🪦 {} 走了", self.view.name)),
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
                        .child(format!(
                            "{} {}（第 {}/4 期）",
                            illness.emoji, illness.name, illness.stage
                        )),
                )
                .child(
                    div()
                        .mt(px(3.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "需要「{} {}」——吃错药会加重",
                            illness.cure_emoji, illness.cure_label
                        )),
                );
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
                            .child(text),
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
            let count = shelf.map_or(0, |shelf| self.bag_shelf_count(shelf));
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
                    this.bag_shelf = shelf;
                    this.bag_back = Route::App(AppKey::Status);
                    this.bag_confirm = None;
                    this.bag_souvenir = None;
                    this.route = Route::App(AppKey::Bag);
                    this.notice = None;
                } else {
                    this.apply_pet(window, cx);
                }
                window.resize(size(px(this.panel_width()), px(this.height_for())));
                cx.notify();
            })));
        }

        let signin = if self.view.daily.can_sign_in {
            div().child(
                div()
                    .id("daily-sign-in")
                    .px(px(5.))
                    .rounded_full()
                    .text_color(rgb(0x087e73))
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
                    .child("去签到")
                    .on_click(cx.listener(|this, _, window, cx| this.apply_sign_in(window, cx))),
            )
        } else {
            div().child(format!(
                "第 {}/{} 天",
                self.view.sign_in_day, self.view.sign_in_cycle
            ))
        };
        let level = div()
            .flex()
            .items_center()
            .gap(px(3.))
            .child(format!("Lv.{}", progress.level))
            .child(emoji_span(emoji, 11.))
            .child(if progress.maxed {
                format!("{title} · 满级")
            } else {
                format!("{title} · 还差 {} 成长", progress.to_next)
            });
        let age = if self.view.age_days == 0 {
            "今天刚到家".to_string()
        } else {
            format!("已经陪伴 {} 天", self.view.age_days)
        };

        let mut profile_actions = div().grid().grid_cols(3).gap(px(7.)).mt(px(10.)).pb(px(4.));
        profile_actions =
            profile_actions
                .child(
                    mini_button("status-owner", "✏️ 称呼", true)
                        .h(px(32.))
                        .rounded(px(16.))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.card_edit = None;
                            this.start_owner_edit(window, cx);
                        })),
                )
                .child(
                    mini_button("status-name", "✏️ 名字", true)
                        .h(px(32.))
                        .rounded(px(16.))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.owner_edit = None;
                            this.start_card_edit(CardField::Name, window, cx);
                        })),
                )
                .child(
                    mini_button(
                        "status-quiet",
                        if self.view.quiet {
                            "🔕 免打扰"
                        } else {
                            "🔔 免打扰"
                        },
                        true,
                    )
                    .h(px(32.))
                    .rounded(px(16.))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.apply_quiet(!this.view.quiet, window, cx)
                    })),
                );
        let editor = if self.owner_edit.is_some() {
            Some(div().mt(px(8.)).child(self.owner_editor(cx)))
        } else if self.card_edit.is_some() {
            Some(self.render_card_editor(None, cx))
        } else {
            None
        };

        let extra_rewards =
            self.view.daily.unclaimed > 0 || (self.view.birthday_today && !self.view.cake_taken);
        let memories = self.view.memories.iter().rev().take(3);
        content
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
            .child(status_row(
                "⚖️",
                format!("体重 {:.1} kg", f64::from(self.view.weight_g) / 1000.),
                icon_label("🪙", self.view.coins.to_string(), 11.),
            ))
            .child(status_row("📅", "签到", signin))
            .child(status_row("⭐", "等级", level))
            .child(status_row("🏠", "陪伴", div().child(age)))
            .when(extra_rewards, |content| {
                content.child(self.daily_rewards(cx))
            })
            .children(self.status_hints().into_iter().map(|hint| {
                div()
                    .h(px(16.))
                    .text_size(px(9.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child(hint)
            }))
            .when_some(self.offline_status_text(), |content, text| {
                content.child(
                    div()
                        .h(px(20.))
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_2))
                        .child(text),
                )
            })
            .child(actions)
            .child(profile_actions)
            .when_some(editor, |content, edit| content.child(edit))
            .when(!self.view.memories.is_empty(), |content| {
                content.child(
                    div()
                        .mt(px(8.))
                        .pt(px(5.))
                        .border_t(px(2.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .text_size(px(10.))
                        .line_height(px(15.))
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
        if let Some(activity) = &self.view.activity {
            return Some(format!("{} 在外面：{}", activity.emoji, activity.label));
        }
        if let Some(activity) = &self.view.study_activity {
            return Some(format!("📚 在上课：{}", activity.subject_key));
        }
        if let Some(activity) = &self.view.work_activity {
            return Some(format!("💼 在打工：{}", activity.job_key));
        }
        if let Some(activity) = &self.view.interest_activity {
            return Some(format!("🎯 在学兴趣：{}", activity.interest_key));
        }
        None
    }
}
