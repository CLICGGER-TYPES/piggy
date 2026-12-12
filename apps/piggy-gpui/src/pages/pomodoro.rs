use crate::*;
use gpui::{PathBuilder, canvas, linear_color_stop, linear_gradient, prelude::*};

impl PiggyPanel {
    pub(crate) fn render_pomodoro(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_pomodoro_day();
        let on_back = cx.listener(Self::back_click);
        let seconds = |end: Instant| {
            end.saturating_duration_since(Instant::now())
                .as_millis()
                .div_ceil(1000) as u64
        };
        let done = self.pomodoro.done_today;
        let stats = div()
            .grid()
            .grid_cols(2)
            .gap(px(8.))
            .flex_none()
            .px(px(12.))
            .py(px(10.))
            .rounded(px(16.))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_INPUT))
            .child(pomo_stat("今天完成", format!("{done} 个")))
            .child(pomo_stat("每个完成", "+8 🪙 · +6 💗".into()));
        let content = panel_content().child(app_header("🍅", "番茄钟", None, on_back));
        if self.pomodoro.active {
            let remaining = self.pomodoro.ends_at.map_or(0, seconds);
            return content
                .child(pomo_focus(self.pomodoro.minutes, remaining))
                .child(stats)
                .child(
                    mini_button("pomodoro-cancel", "放弃这一个", false)
                        .mt(px(8.))
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_pomodoro(cx))),
                );
        }
        let content = content
            .when_some(self.pomodoro.break_ends_at, |content, end| {
                content.child(
                    div()
                        .flex_none()
                        .mb(px(10.))
                        .px(px(12.))
                        .py(px(9.))
                        .rounded(px(16.))
                        .border_2()
                        .border_color(rgb(0xcdeee8))
                        .bg(rgb(0xe9faf6))
                        .text_color(rgb(0x0e8378))
                        .child(emoji_label(
                            format!("☕ 休息 {} · 也可以直接开下一个", clock_text(seconds(end)))
                                .into(),
                            10.5,
                        )),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(9.))
                    .mb(px(10.))
                    .p(px(11.))
                    .rounded(px(20.))
                    .border_2()
                    .border_color(rgb(0xf3d9cf))
                    .bg(pomo_gradient())
                    .child(
                        div()
                            .size(px(43.))
                            .flex_none()
                            .rounded_full()
                            .bg(rgb(0xfffaf0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .shadow(vec![theme::tile_shadow(3.)])
                            .child(emoji_span("🍅", 26.)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight(800.))
                                    .child("专注多久？"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("挑个时长，我陪你"),
                            ),
                    )
                    .child(
                        div()
                            .flex_none()
                            .px(px(7.))
                            .py(px(4.))
                            .rounded_full()
                            .bg(rgb(0xe6f9f6))
                            .text_size(px(9.5))
                            .text_color(rgb(0x0e9c90))
                            .child(emoji_label(
                                format!("☕ 休息 {POMODORO_BREAK_MINUTES} 分钟").into(),
                                9.5,
                            )),
                    ),
            );
        let custom = self.pomodoro_custom.clone();
        let options = [15u32, 25, 45].into_iter().fold(
            div()
                .grid()
                .grid_cols(3)
                .gap(px(8.))
                .flex_none()
                .mb(px(10.)),
            |options, minutes| {
                options.child(
                    pomodoro_option(minutes)
                        .id(gpui::SharedString::from(format!("pomo-{minutes}")))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.start_pomodoro(minutes, cx)),
                        ),
                )
            },
        );
        content
            .when(custom.is_none(), |content| content.child(options))
            .child(
                div()
                    .id("pomodoro-custom")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .mb(px(8.))
                    .px(px(12.))
                    .py(px(7.))
                    .rounded(px(14.))
                    .border_2()
                    .border_dashed()
                    .border_color(rgb(0xe3cbbd))
                    .text_color(rgb(theme::TEXT_2))
                    .cursor_pointer()
                    .child("自定义时长")
                    .child(if custom.is_some() {
                        "收起"
                    } else {
                        "1–180 分钟"
                    })
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.pomodoro_custom.take().is_none() {
                            let input = cx.new(|cx| TextField::new("30", "分钟", Some(3), cx));
                            cx.observe(&input, |_, _, cx| cx.notify()).detach();
                            window.focus(&input.read(cx).focus_handle(cx));
                            this.pomodoro_custom = Some(input);
                        }
                        cx.notify();
                    })),
            )
            .when_some(custom, |content, input| {
                content.child(self.pomo_custom_editor(input, cx))
            })
            .child(stats)
            .child(
                div()
                    .flex_none()
                    .mt(px(7.))
                    .text_center()
                    .text_size(px(9.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child("到点会提醒你休息，期间不打扰。"),
            )
    }

    fn pomo_custom_editor(&self, input: Entity<TextField>, cx: &mut Context<Self>) -> Div {
        let minutes = custom_minutes(input.read(cx).content());
        let controls = [(-5, "−"), (5, "＋")].map(|(delta, label)| {
            let input = input.clone();
            mini_button(("pomodoro-step", delta as u64), label, false).on_click(move |_, _, cx| {
                input.update(cx, |input, cx| {
                    let minutes = input.content().parse::<i32>().unwrap_or(30);
                    input.set_content((minutes + delta).clamp(1, 180).to_string(), cx);
                });
            })
        });
        let [minus, plus] = controls;
        let keyboard = input.clone();
        div()
            .flex()
            .flex_col()
            .flex_none()
            .p(px(8.))
            .mb(px(8.))
            .gap(px(6.))
            .rounded(px(14.))
            .border_2()
            .border_color(rgb(0xf3d9cf))
            .bg(rgb(0xfff8f2))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .on_key_down(cx.listener(
                        move |this, event: &gpui::KeyDownEvent, window, cx| {
                            let field = keyboard.read(cx);
                            if event.keystroke.key == "enter"
                                && !event.is_held
                                && field.focus_handle(cx).is_focused(window)
                                && !field.is_composing()
                            {
                                let minutes = custom_minutes(field.content());
                                cx.stop_propagation();
                                this.pomodoro_custom = None;
                                this.start_pomodoro(minutes, cx);
                            }
                        },
                    ))
                    .child(minus)
                    .child(div().flex_1().min_w_0().child(input.clone()))
                    .child("分钟")
                    .child(plus),
            )
            .child(
                mini_button(
                    "pomodoro-custom-start",
                    format!("开始 {minutes} 分钟"),
                    true,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    let minutes = custom_minutes(input.read(cx).content());
                    this.pomodoro_custom = None;
                    this.start_pomodoro(minutes, cx);
                })),
            )
    }
}

fn custom_minutes(value: &str) -> u32 {
    value.trim().parse::<u32>().unwrap_or(30).clamp(1, 180)
}

fn clock_text(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

fn pomo_gradient() -> gpui::Background {
    linear_gradient(
        135.,
        linear_color_stop(rgb(0xfff8f2), 0.),
        linear_color_stop(rgb(0xffece7), 1.),
    )
}

fn pomo_stat(label: &'static str, value: String) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(
            div()
                .text_size(px(9.5))
                .text_color(rgb(theme::TEXT_2))
                .child(label),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight(800.))
                .child(emoji_label(value.into(), 12.)),
        )
}

fn pomodoro_option(minutes: u32) -> Div {
    let featured = minutes == 25;
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .min_h(px(74.))
        .rounded(px(18.))
        .border_2()
        .border_color(rgb(if featured {
            0xf3b7ad
        } else {
            theme::BORDER_LIGHT
        }))
        .bg(if featured {
            pomo_gradient()
        } else {
            rgb(theme::BG_INPUT).into()
        })
        .shadow(vec![theme::tile_shadow(3.)])
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(0xef9a90)))
        .child(
            div()
                .text_size(px(25.))
                .line_height(px(27.))
                .font_weight(FontWeight(800.))
                .child(minutes.to_string()),
        )
        .child(
            div()
                .text_size(px(10.))
                .text_color(rgb(theme::TEXT_2))
                .child("分钟"),
        )
        .when(featured, |card| {
            card.child(
                div()
                    .absolute()
                    .right(px(5.))
                    .top(px(-6.))
                    .px(px(5.))
                    .py(px(1.))
                    .rounded_full()
                    .bg(rgb(0xfc736d))
                    .text_color(gpui::white())
                    .text_size(px(9.))
                    .child("推荐"),
            )
        })
}

fn pomo_focus(minutes: u32, remaining: u64) -> Div {
    let ratio = (1. - remaining as f32 / (minutes * 60).max(1) as f32).clamp(0., 1.);
    div()
        .flex()
        .flex_col()
        .flex_none()
        .items_center()
        .gap(px(6.))
        .p(px(11.))
        .mb(px(9.))
        .rounded(px(22.))
        .border_2()
        .border_color(rgb(0xf3d0c7))
        .bg(pomo_gradient())
        .child(
            div()
                .flex()
                .w_full()
                .justify_between()
                .items_center()
                .text_size(px(10.))
                .child(
                    div()
                        .bg(rgb(0xfffaf0))
                        .rounded_full()
                        .px(px(8.))
                        .py(px(3.))
                        .text_color(rgb(0xc94c43))
                        .font_weight(FontWeight::BOLD)
                        .child("● 专注中"),
                )
                .child(div().text_color(rgb(theme::TEXT_2)).child("不打扰")),
        )
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .size(px(154.))
                .bg(rgb(0xfffaf0))
                .rounded_full()
                .border(px(10.))
                .border_color(rgb(0xf3e2d8))
                .shadow(vec![theme::tile_shadow(4.)])
                .child(
                    canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            if ratio <= 0. {
                                return;
                            }
                            let center = bounds.center();
                            let at = |step: f32| {
                                let angle =
                                    -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * step;
                                center + point(px(72. * angle.cos()), px(72. * angle.sin()))
                            };
                            let segments = (ratio * 100.).ceil() as u32;
                            let mut path = PathBuilder::stroke(px(10.));
                            path.move_to(at(0.));
                            for step in 1..=segments {
                                path.line_to(at(ratio * step as f32 / segments as f32));
                            }
                            if let Ok(arc) = path.build() {
                                window.paint_path(arc, rgb(0xfc736d));
                            }
                        },
                    )
                    .absolute()
                    .inset(px(-10.)),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(0xc94c43))
                        .child("剩余时间"),
                )
                .child(
                    div()
                        .text_size(px(28.))
                        .font_weight(FontWeight(800.))
                        .child(clock_text(remaining)),
                )
                .child(
                    div()
                        .text_size(px(9.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!("{minutes} 分钟 · 到点提醒")),
                ),
        )
        .child(
            div()
                .text_size(px(9.5))
                .text_color(rgb(theme::TEXT_2))
                .child("这期间我不吵你，到点会提醒你休息。"),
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
    use super::{clock_text, custom_minutes};

    #[test]
    fn custom_start_label_and_action_use_the_same_clamped_minutes() {
        assert_eq!(
            ["0", " 15 ", "180", "181", ""].map(custom_minutes),
            [1, 15, 180, 180, 30]
        );
    }

    #[test]
    fn pomodoro_clock_formats_minutes_and_seconds() {
        assert_eq!(clock_text(0), "00:00");
        assert_eq!(clock_text(65), "01:05");
        assert_eq!(clock_text(25 * 60), "25:00");
    }
}
