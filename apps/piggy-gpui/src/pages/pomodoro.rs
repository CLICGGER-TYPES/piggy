use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_pomodoro(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_pomodoro_day();
        if !self.pomodoro.active && self.pomodoro.break_ends_at.is_some() {
            self.start_pomodoro_rest_ticker(cx);
        }
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let active = self.pomodoro.active;
        let on_break = !active && self.pomodoro.break_ends_at.is_some();
        let seconds_left = self
            .pomodoro
            .ends_at
            .map(|end| {
                let millis = end.saturating_duration_since(Instant::now()).as_millis();
                millis.div_ceil(1000) as u64
            })
            .unwrap_or(0);
        let break_left = self
            .pomodoro
            .break_ends_at
            .map(|end| {
                let millis = end.saturating_duration_since(Instant::now()).as_millis();
                millis.div_ceil(1000) as u64
            })
            .unwrap_or(0);

        let mut hero = div().flex().flex_col().items_center().gap(px(6.));
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        let mut options = div().grid().grid_cols(2).gap(px(8.)).w_full().mt(px(8.));
        for minutes in [15u32, 25, 45, 60] {
            options = options.child(
                pomodoro_option(minutes, minutes == 25)
                    .id(gpui::SharedString::from(format!("pomo-{minutes}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.start_pomodoro(minutes, cx);
                    })),
            );
        }

        if active {
            hero = hero
                .child(div().text_size(px(44.)).line_height(px(48.)).child("🍅"))
                .child(
                    div()
                        .text_size(px(34.))
                        .line_height(px(38.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(clock_text(seconds_left)),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!("{} 分钟 · 到点提醒", self.pomodoro.minutes)),
                )
                .child(
                    button("pomodoro-cancel", "⏹", "放弃这一个")
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_pomodoro(cx))),
                );
            content = content.child(app_header("🍅", "番茄钟", Some("专注中".into()), on_back));
        } else if on_break {
            hero = hero
                .child(div().text_size(px(38.)).line_height(px(42.)).child("☕"))
                .child(
                    div()
                        .text_size(px(34.))
                        .line_height(px(38.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(clock_text(break_left)),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "休息 {} 分钟 · 也可以直接开下一个",
                            POMODORO_BREAK_MINUTES
                        )),
                )
                .child(options);
            content = content.child(app_header("🍅", "番茄钟", Some("休息中".into()), on_back));
        } else {
            hero = hero
                .child(div().text_size(px(38.)).line_height(px(42.)).child("🍅"))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child("专注多久？"),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child("挑个时长，我陪你"),
                )
                .child(options);
            content = content.child(app_header("🍅", "番茄钟", None, on_back));
        }

        content
            .child(hero)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mt(px(10.))
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!("今天完成 {} 个", self.pomodoro.done_today)),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child("+8 🪙 · +6 💗"),
                    ),
            )
            .child(
                div()
                    .mt(px(8.))
                    .text_center()
                    .text_size(px(9.5))
                    .line_height(px(14.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("到点会结算金币/心情；休息 5 分钟，可直接开下一个。"),
            )
    }
}

fn clock_text(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn pomodoro_option(minutes: u32, featured: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .py(px(8.))
        .rounded(px(12.))
        .border_2()
        .border_color(if featured {
            rgb(theme::PRIMARY_ACTIVE)
        } else {
            rgb(theme::BORDER_LIGHT)
        })
        .bg(if featured {
            rgb(theme::PRIMARY)
        } else {
            rgb(theme::BG_INPUT)
        })
        .text_color(if featured {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT))
        })
        .cursor_pointer()
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight(800.))
                .child(minutes.to_string()),
        )
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(FontWeight::SEMIBOLD)
                .child("分钟"),
        )
}

#[cfg(test)]
mod tests {
    use super::clock_text;

    #[test]
    fn pomodoro_clock_formats_minutes_and_seconds() {
        assert_eq!(clock_text(0), "00:00");
        assert_eq!(clock_text(65), "01:05");
        assert_eq!(clock_text(25 * 60), "25:00");
    }
}
