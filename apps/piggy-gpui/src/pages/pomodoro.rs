use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_pomodoro(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_pomodoro_day();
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

impl PiggyPanel {
    pub(crate) fn refresh_pomodoro_day(&mut self) {
        let today = current_day_key(now_ms());
        if self.pomodoro.day != today {
            self.pomodoro.day = today;
            self.pomodoro.done_today = 0;
        }
    }

    pub(crate) fn settle_pomodoro(&mut self, cx: &mut Context<Self>) {
        self.refresh_pomodoro_day();
        if !self.pomodoro.mark_settled() {
            return;
        }
        self.pomodoro.active = false;
        self.pomodoro.ends_at = None;
        self.pomodoro.ends_at_ms = None;
        self.pomodoro.work_expired = false;
        let break_seconds = pomodoro_break_seconds();
        let break_end_ms = now_ms() + (break_seconds as i64) * 1000;
        self.pomodoro.break_ends_at = Some(Instant::now() + Duration::from_secs(break_seconds));
        self.pomodoro.break_ends_at_ms = Some(break_end_ms);
        let (coins, happiness) = pomodoro_reward(self.view.coins, self.view.happiness);
        let change = PendingChange::Pomodoro { coins, happiness };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_pomodoro_work(save, None, 0, 0);
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("happiness".to_string(), Value::from(happiness));
                pig.insert(
                    "pomodoroDone".to_string(),
                    Value::from(self.pomodoro.done_today),
                );
                pig.insert(
                    "pomodoroDay".to_string(),
                    Value::from(self.pomodoro.day.clone()),
                );
                pig.insert(
                    "pomodoroRestEndsAtMs".to_string(),
                    Value::from(break_end_ms),
                );
                pig.insert(
                    "pomodoroRestRemainingSecs".to_string(),
                    Value::from(break_seconds),
                );
            }
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => "🍅 完成一个番茄：+8 🪙 · +6 💗（已保存）".to_string(),
            Ok(_) => "🍅 完成一个番茄：+8 🪙 · +6 💗（未找到可写入的存档）".to_string(),
            Err(error) => format!("番茄结算保存失败，可点重试：{error}"),
        });
        let minutes = self.pomodoro.minutes;
        self.notify_event(
            notify::EVENT_POMODORO_DONE,
            "🍅 番茄完成",
            &format!("专注 {minutes} 分钟，+8 金币 · +6 心情。"),
            cx,
        );
        cx.notify();
    }

    pub(crate) fn persist_pomodoro_clock(&mut self, candidate: NativeSave) -> Result<(), String> {
        match self.write_candidate(&candidate) {
            Ok(_) => {
                self.save = Some(candidate);
                Ok(())
            }
            Err(error) => {
                self.retry_save = Some(PendingSave {
                    candidate,
                    change: PendingChange::PomodoroClock,
                });
                Err(error)
            }
        }
    }

    pub(crate) fn start_pomodoro(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.refresh_pomodoro_day();
        self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
        let seconds = pomodoro_work_seconds(minutes);
        let end_ms = now_ms() + (seconds as i64) * 1000;
        self.pomodoro.active = true;
        self.pomodoro.minutes = minutes;
        self.pomodoro.settled = false;
        self.pomodoro.work_expired = false;
        self.pomodoro.break_ends_at = None;
        self.pomodoro.break_ends_at_ms = None;
        self.pomodoro.ends_at_ms = Some(end_ms);
        self.pomodoro.ends_at = Some(Instant::now() + Duration::from_secs(seconds));
        self.notice = None;
        if let Some(mut save) = self.save.clone() {
            set_pomodoro_work(&mut save, Some(end_ms), minutes, seconds);
            if let Err(error) = self.persist_pomodoro_clock(save) {
                self.notice = Some(format!("番茄计时保存失败：{error}"));
            }
        }
        self.start_pomodoro_work_ticker(cx);
        cx.notify();
    }

    fn start_pomodoro_work_ticker(&mut self, cx: &mut Context<Self>) {
        let generation = self.pomodoro.generation;
        if self.pomodoro_ticker_generation == Some(generation) {
            return;
        }
        self.pomodoro_ticker_generation = Some(generation);
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.pomodoro.generation != generation {
                            return false;
                        }
                        state.refresh_pomodoro_day();
                        let now = Instant::now();
                        if state.pomodoro.active {
                            let done = state
                                .pomodoro
                                .ends_at
                                .map(|end| now >= end)
                                .unwrap_or(false);
                            if done {
                                state.pomodoro.active = false;
                                state.pomodoro.ends_at = None;
                                state.pomodoro.ends_at_ms = None;
                                state.settle_pomodoro(cx);
                                cx.notify();
                                true
                            } else {
                                cx.notify();
                                true
                            }
                        } else if let Some(end) = state.pomodoro.break_ends_at {
                            if now >= end {
                                state.pomodoro.break_ends_at = None;
                                state.pomodoro.break_ends_at_ms = None;
                                state.pomodoro_ticker_generation = None;
                                state.notify_event(
                                    notify::EVENT_POMODORO_REST_DONE,
                                    "☕ 休息结束",
                                    "休息结束，可以开始下一轮了。",
                                    cx,
                                );
                                cx.notify();
                                false
                            } else {
                                cx.notify();
                                true
                            }
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn ensure_pomodoro_state(&mut self, cx: &mut Context<Self>) {
        if self.pomodoro.work_expired {
            self.pomodoro.work_expired = false;
            self.settle_pomodoro(cx);
            self.start_pomodoro_rest_ticker(cx);
            return;
        }
        if self.pomodoro.active {
            self.start_pomodoro_work_ticker(cx);
        } else {
            self.start_pomodoro_rest_ticker(cx);
        }
    }

    pub(crate) fn cancel_pomodoro(&mut self, cx: &mut Context<Self>) {
        self.pomodoro.active = false;
        self.pomodoro.ends_at = None;
        self.pomodoro.ends_at_ms = None;
        self.pomodoro.work_expired = false;
        self.pomodoro.break_ends_at = None;
        self.pomodoro.break_ends_at_ms = None;
        self.pomodoro_ticker_generation = None;
        self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
        if let Some(mut save) = self.save.clone() {
            set_pomodoro_work(&mut save, None, 0, 0);
            clear_pomodoro_rest(&mut save);
            if let Err(error) = self.persist_pomodoro_clock(save) {
                self.notice = Some(format!("取消番茄保存失败：{error}"));
            }
        }
        cx.notify();
    }

    pub(crate) fn start_pomodoro_rest_ticker(&mut self, cx: &mut Context<Self>) {
        if self.pomodoro_ticker_generation == Some(self.pomodoro.generation)
            || self.pomodoro.break_ends_at.is_none()
        {
            return;
        }
        let generation = self.pomodoro.generation;
        self.pomodoro_ticker_generation = Some(generation);
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.pomodoro.generation != generation {
                            return false;
                        }
                        state.refresh_pomodoro_day();
                        let Some(end) = state.pomodoro.break_ends_at else {
                            state.pomodoro_ticker_generation = None;
                            return false;
                        };
                        if Instant::now() >= end {
                            state.pomodoro.break_ends_at = None;
                            state.pomodoro.break_ends_at_ms = None;
                            state.pomodoro_ticker_generation = None;
                            state.notify_event(
                                notify::EVENT_POMODORO_REST_DONE,
                                "☕ 休息结束",
                                "休息结束，可以开始下一轮了。",
                                cx,
                            );
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }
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
