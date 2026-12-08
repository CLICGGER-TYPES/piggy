use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_status(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let progress = level_progress(self.view.xp);
        let (title, emoji) = piggy_core::growth::title_for(progress.level);
        let level_label = format!("⭐ Lv.{} {} {}", progress.level, emoji, title);
        let level_value = if progress.maxed {
            "满级".to_string()
        } else {
            format!("还差 {} 成长", progress.to_next)
        };

        let on_back = cx.listener(|this, _, window, cx| {
            this.route = Route::Home;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content = content.child(self.dialogue_bubble(cx));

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
                        mini_button("status-hatch", "拆开纸盒", true).on_click(
                            cx.listener(|this, _, window, cx| this.apply_hatch(window, cx)),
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
        for (action, icon, label) in [
            ("feed", "🍎", "喂食"),
            ("bathe", "🛁", "洗澡"),
            ("play", "🎾", "玩耍"),
            ("pet", "❤️", "摸摸"),
        ] {
            actions = actions.child(
                button(
                    gpui::SharedString::from(format!("care-{action}")),
                    icon,
                    label,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.view.dead || !this.view.hatched {
                        this.notice = Some("猪猪现在不能互动".into());
                        cx.notify();
                        return;
                    }
                    if action == "pet" {
                        this.apply_pet(window, cx);
                        cx.notify();
                        return;
                    } else {
                        this.bag_shelf = match action {
                            "feed" => BagShelf::Food,
                            "bathe" => BagShelf::Bath,
                            _ => BagShelf::Toy,
                        };
                        this.bag_back = Route::App(AppKey::Status);
                        this.route = Route::App(AppKey::Bag);
                        this.notice = None;
                    }
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                })),
            );
        }

        content
            .child(app_header(
                "📋",
                "状态",
                Some(format!("🪙 {}", self.view.coins).into()),
                on_back,
            ))
            .child(labelled_bar(
                level_label,
                level_value,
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
                f32::from(self.view.health) * 100. / f32::from(self.view.max_health),
                MeterColor::Health,
            ))
            .children(self.status_hints().into_iter().map(|hint| {
                div()
                    .mt(px(2.))
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(8.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(TileColor::Orange.hex()))
                    .child(hint)
            }))
            .child(if let Some(text) = self.offline_status_text() {
                div()
                    .mt(px(2.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(text)
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(
                if let Some(history) = status_history_hourly(&self.save, now_ms()) {
                    let rows = [
                        ("饱食", 0usize, TileColor::Yellow, self.view.satiety),
                        ("心情", 1usize, TileColor::Pink, self.view.happiness),
                        ("清洁", 2usize, TileColor::Teal, self.view.cleanliness),
                    ];
                    let mut block = div()
                        .mt(px(4.))
                        .child(section_title("24 小时走势", Some("最新值".into())));
                    for (label, index, color, current) in rows {
                        block = block.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(4.))
                                .child(
                                    div()
                                        .w(px(38.))
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(label),
                                )
                                .child(status_sparkline(&history, index, color))
                                .child(
                                    div()
                                        .w(px(30.))
                                        .text_right()
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child(format!("{current}%")),
                                ),
                        );
                    }
                    block.into_any_element()
                } else {
                    div().into_any_element()
                },
            )
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .mt(px(8.))
                    .mb(px(3.))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("🧠 智力 {}", self.view.intel))
                    .child(format!("✨ 魅力 {}", self.view.charm))
                    .child(format!("💪 武力 {}", self.view.strong)),
            )
            .child(key_value_row(
                "⚖️ 体重",
                format!("{:.1} kg", f64::from(self.view.weight_g) / 1000.),
            ))
            .child(key_value_row(
                "📅 签到",
                format!(
                    "第 {}/{} 天{}",
                    self.view.sign_in_day,
                    self.view.sign_in_cycle,
                    if self.view.daily.can_sign_in {
                        " · 今天还没签"
                    } else {
                        " · 今天已签"
                    }
                ),
            ))
            .child(self.daily_actions(cx))
            .child(actions)
            .child(if self.view.memories.is_empty() {
                div().into_any_element()
            } else {
                let mut block = div()
                    .mt(px(8.))
                    .child(section_title("回忆", Some("最近 3 条".into())));
                for memory in self.view.memories.iter().rev().take(3) {
                    block = block.child(
                        div()
                            .py(px(2.))
                            .text_size(px(10.))
                            .line_height(px(14.))
                            .text_color(rgb(theme::TEXT_2))
                            .child(memory.clone()),
                    );
                }
                block.into_any_element()
            })
    }
}

impl PiggyPanel {
    pub(crate) fn daily_actions(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let mut row = div().flex().items_center().gap(px(6.)).mt(px(4.));
        let mut any = false;
        if self.view.daily.can_sign_in {
            any = true;
            row = row.child(
                mini_button("daily-sign-in", "📅 签到", true)
                    .on_click(cx.listener(|this, _, window, cx| this.apply_sign_in(window, cx))),
            );
        }
        if self.view.daily.unclaimed > 0 {
            any = true;
            row = row.child(
                mini_button(
                    "daily-gift",
                    format!("🎁 礼包 {}", self.view.daily.unclaimed),
                    true,
                )
                .on_click(cx.listener(|this, _, window, cx| this.apply_open_gift(window, cx))),
            );
        }
        if self.view.birthday_today && !self.view.cake_taken {
            any = true;
            row = row.child(
                mini_button("daily-cake", "🎂 生日", true)
                    .on_click(cx.listener(|this, _, window, cx| this.apply_cake(window, cx))),
            );
        }
        if !any {
            return div().into_any_element();
        }
        row.into_any_element()
    }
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
