use crate::*;
use gpui::{PathBuilder, canvas, linear_color_stop, linear_gradient, prelude::*};

const TOMATO: u32 = 0xfc736d;

impl PiggyPanel {
    pub(crate) fn render_pomodoro(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh_pomodoro_day();
        let active = self.pomodoro.active;
        let paused = self.pomodoro.paused.is_some();
        let custom = self.pomodoro_custom.clone();
        let minutes = custom.as_ref().map_or(self.pomodoro.minutes, |field| {
            custom_minutes(field.read(cx).content())
        });
        let total = u64::from(minutes) * 60;
        let remaining = if active {
            self.pomodoro.seconds_left()
        } else {
            total
        };
        let progress = if active {
            (1. - remaining as f32 / total.max(1) as f32).clamp(0., 1.)
        } else {
            1.
        };
        let status = if paused {
            "已暂停"
        } else if active {
            "专注中"
        } else {
            "准备专注"
        };
        let note = if active {
            format!("{minutes} 分钟 · 到点提醒")
        } else {
            format!("完成后休息 {POMODORO_BREAK_MINUTES} 分钟")
        };
        let stats = div()
            .grid()
            .grid_cols(2)
            .gap(px(8.))
            .flex_none()
            .px(px(12.))
            .py(px(9.))
            .mt(px(10.))
            .rounded(px(16.))
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_INPUT))
            .child(pomo_stat(
                "今天完成",
                format!("{} 个", self.pomodoro.done_today),
            ))
            .child(pomo_stat("每个奖励", "+8 🪙 · +6 💗".into()));
        let content = self
            .panel_frame(cx)
            .header(app_header(
                "🍅",
                "番茄钟",
                None,
                cx.listener(Self::back_click),
            ))
            .when_some(self.pomodoro.break_ends_at, |frame, end| {
                let rest = end
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .div_ceil(1000) as u64;
                frame.child(
                    div()
                        .flex_none()
                        .mb(px(8.))
                        .px(px(12.))
                        .py(px(8.))
                        .rounded(px(16.))
                        .border_2()
                        .border_color(rgb(0xcdeee8))
                        .bg(rgb(0xe9faf6))
                        .text_color(rgb(theme::PRIMARY_ACTIVE))
                        .child(emoji_label(
                            format!("☕ 休息 {} · 也可以直接开下一个", clock_text(rest)).into(),
                            10.5,
                        )),
                )
            });
        let mut card = div()
            .flex()
            .flex_col()
            .flex_none()
            .p(px(12.))
            .pb(px(15.))
            .rounded(px(22.))
            .border_2()
            .border_color(rgb(0xf3d0c7))
            .bg(pomo_gradient())
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mb(px(6.))
                    .child(
                        div()
                            .flex()
                            .gap(px(5.))
                            .items_center()
                            .px(px(9.))
                            .py(px(3.))
                            .rounded_full()
                            .bg(rgb(0xfffaf0))
                            .text_color(rgb(0xc94c43))
                            .font_weight(FontWeight::BOLD)
                            .child(div().size(px(6.)).rounded_full().bg(rgb(TOMATO)))
                            .child(status),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_MUTED))
                            .child(note),
                    ),
            )
            .child(pomo_dial(remaining, progress, active, paused));
        if active {
            card = card.child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        pomo_button(
                            "pomodoro-pause",
                            if paused { "继续专注" } else { "暂停" },
                            true,
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_pomodoro_pause(cx))),
                    )
                    .child(
                        pomo_button("pomodoro-cancel", "结束", false)
                            .on_click(cx.listener(|this, _, _, cx| this.cancel_pomodoro(cx))),
                    ),
            );
        } else {
            let mut options = div().flex().gap(px(5.)).mb(px(10.)).flex_none();
            for n in [15, 25, 45] {
                options = options.child(
                    pomo_choice(format!("{n} 分"), custom.is_none() && minutes == n).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.pomodoro_custom = None;
                            this.pomodoro.minutes = n;
                            cx.notify();
                        }),
                    ),
                );
            }
            options = options.child(pomo_choice("自定义".into(), custom.is_some()).on_click(
                cx.listener(|this, _, window, cx| {
                    if this.pomodoro_custom.take().is_none() {
                        let input = cx.new(|cx| TextField::new("30", "分钟", Some(3), cx));
                        cx.observe(&input, |_, _, cx| cx.notify()).detach();
                        window.focus(&input.read(cx).focus_handle(cx));
                        this.pomodoro_custom = Some(input);
                    }
                    cx.notify();
                }),
            ));
            card = card.child(options);
            if let Some(field) = custom {
                card = card.child(self.pomo_custom_editor(field, cx));
            } else {
                card = card.child(div().flex().child(
                    pomo_button("pomodoro-start", "开始专注", true).on_click(
                        cx.listener(move |this, _, _, cx| this.start_pomodoro(minutes, cx)),
                    ),
                ));
            }
        }
        content.child(card).child(stats)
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

fn pomo_button(id: &'static str, label: &'static str, primary: bool) -> gpui::Stateful<Div> {
    let edge = if primary { 0xdf5750 } else { 0xeacfc2 };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .flex_1()
        .h(px(33.))
        .rounded_full()
        .cursor_pointer()
        .bg(rgb(if primary { TOMATO } else { 0xfffaf0 }))
        .text_color(rgb(if primary { 0xffffff } else { 0x9e5347 }))
        .font_weight(FontWeight(800.))
        .text_size(px(12.))
        .shadow(vec![gpui::BoxShadow {
            color: rgb(edge).into(),
            blur_radius: px(0.6),
            ..theme::tile_shadow(3.)
        }])
        .hover(move |s| s.bg(rgb(if primary { 0xf86860 } else { 0xffffff })))
        .child(label)
}

fn pomo_choice(label: String, selected: bool) -> gpui::Stateful<Div> {
    div()
        .id(gpui::SharedString::from(label.clone()))
        .flex()
        .items_center()
        .justify_center()
        .flex_1()
        .h(px(27.))
        .rounded_full()
        .border_1()
        .border_color(rgb(if selected { TOMATO } else { 0xf3d9cf }))
        .text_color(rgb(if selected { 0xc94c43 } else { theme::TEXT_BODY }))
        .bg(rgb(if selected { 0xffddd4 } else { 0xfffaf0 }))
        .font_weight(FontWeight::BOLD)
        .cursor_pointer()
        .hover(|s| s.border_color(rgb(TOMATO)))
        .child(label)
}

fn pomo_dial(remaining: u64, progress: f32, active: bool, paused: bool) -> Div {
    const EDGE: f32 = 154.;
    const STROKE: f32 = 10.;
    let label = if paused {
        "休息一会儿"
    } else if active {
        "剩余时间"
    } else {
        "专注时长"
    };
    let subtitle = if paused {
        "准备好了就继续"
    } else if active {
        "这段时间我不吵你"
    } else {
        "挑个时长，我陪你"
    };
    div()
        .flex_none()
        .mx_auto()
        .mb(px(16.))
        .relative()
        .size(px(EDGE))
        .rounded_full()
        .bg(rgb(0xf3e2d8))
        .shadow(vec![gpui::BoxShadow {
            color: gpui::rgba(0xfc736d1a).into(),
            blur_radius: px(0.6),
            ..theme::tile_shadow(6.)
        }])
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let center = bounds.center();
                    let radius = (EDGE - STROKE) / 2.;
                    let at = |fraction: f32| {
                        let angle = std::f32::consts::TAU * fraction - std::f32::consts::FRAC_PI_2;
                        center + point(px(radius * angle.cos()), px(radius * angle.sin()))
                    };
                    // Split at the half-way point: an SVG arc with coincident ends is empty.
                    let mut path = PathBuilder::stroke(px(STROKE));
                    path.move_to(at(0.));
                    let radii = point(px(radius), px(radius));
                    if progress > 0.5 {
                        path.arc_to(radii, px(0.), false, true, at(0.5));
                    }
                    path.arc_to(radii, px(0.), false, true, at(progress));
                    if progress > 0.
                        && let Ok(arc) = path.build()
                    {
                        window.paint_path(arc, rgb(TOMATO));
                    }
                    for end in [0., progress] {
                        window.paint_quad(
                            gpui::fill(
                                Bounds::centered_at(at(end), size(px(STROKE), px(STROKE))),
                                rgb(TOMATO),
                            )
                            .corner_radii(px(STROKE / 2.)),
                        );
                    }
                },
            )
            .absolute()
            .inset_0(),
        )
        .child(
            div()
                .absolute()
                .inset(px(STROKE))
                .rounded_full()
                .bg(rgb(0xfffaf0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(2.))
                .child(emoji_span("🍅", 22.))
                .child(
                    div()
                        .text_size(px(10.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0xc94c43))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(29.))
                        .line_height(px(34.))
                        .font_family(if cfg!(windows) {
                            "Segoe UI"
                        } else {
                            "DejaVu Sans"
                        })
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(clock_text(remaining)),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(subtitle),
                ),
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
        self.pomodoro.paused = None;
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
        self.pomodoro.paused = None;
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
            save_focus(&mut save, &self.pomodoro);
            if let Err(error) = self.persist_pomodoro_clock(save) {
                self.notice = Some(format!("番茄计时保存失败：{error}"));
            }
        }
        self.start_pomodoro_work_ticker(cx);
        cx.notify();
    }

    fn toggle_pomodoro_pause(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if let Some(left) = self.pomodoro.paused.take() {
            self.pomodoro.ends_at = Some(now + left);
            self.pomodoro.ends_at_ms = Some(now_ms() + left.as_millis() as i64);
        } else if let Some(end) = self.pomodoro.ends_at
            && end > now
        {
            self.pomodoro.paused = Some(end - now);
            self.pomodoro.ends_at = None;
            self.pomodoro.ends_at_ms = None;
        } else {
            return;
        }
        self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
        if let Some(mut save) = self.save.clone() {
            save_focus(&mut save, &self.pomodoro);
            if let Err(error) = self.persist_pomodoro_clock(save) {
                self.notice = Some(format!("番茄计时保存失败：{error}"));
            }
        }
        self.ensure_pomodoro_state(cx);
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
        if self.pomodoro.paused.is_some() {
            return;
        }
        if self.pomodoro.active {
            self.start_pomodoro_work_ticker(cx);
        } else {
            self.start_pomodoro_rest_ticker(cx);
        }
    }

    pub(crate) fn cancel_pomodoro(&mut self, cx: &mut Context<Self>) {
        self.pomodoro.paused = None;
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

fn save_focus(save: &mut NativeSave, state: &PomodoroState) {
    set_pomodoro_work(save, state.ends_at_ms, state.minutes, state.seconds_left());
    if let Some(left) = state.paused {
        clear_pomodoro_rest(save);
        save.pig["pomodoroWorkMinutes"] = Value::from(state.minutes);
        save.pig["pomodoroPausedMs"] = Value::from(left.as_millis().max(1) as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paused_clock_is_frozen_across_restart_and_cleared_by_resume_or_cancel() {
        let mut save = NativeSave::empty();
        let left = Duration::from_millis(485_100);
        let clock = PomodoroState {
            active: true,
            paused: Some(left),
            ..Default::default()
        };
        save_focus(&mut save, &clock);
        for now in [1_000, 999_000_000] {
            let loaded = pomodoro_from_save(Some(&save), now);
            assert!(loaded.active && !loaded.work_expired && loaded.ends_at.is_none());
            assert_eq!(loaded.paused, Some(left));
            assert_eq!(loaded.seconds_left(), 486);
            let progress =
                desktop_visuals::activity_progress(&PanelView::demo(), &loaded, now).unwrap();
            assert_eq!(progress.time(), "08:06");
        }
        set_pomodoro_work(&mut save, Some(3_000), 25, 2);
        let resumed = pomodoro_from_save(Some(&save), 1_000);
        assert!(resumed.paused.is_none() && resumed.ends_at.is_some());
        save_focus(&mut save, &clock);
        set_pomodoro_work(&mut save, None, 0, 0);
        assert!(!pomodoro_from_save(Some(&save), 1_000).active);
    }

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
