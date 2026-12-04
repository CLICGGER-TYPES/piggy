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
                    "第 {}/{} 天 · 今天还没签",
                    self.view.sign_in_day, self.view.sign_in_cycle
                ),
            ))
            .child(actions)
    }
}
