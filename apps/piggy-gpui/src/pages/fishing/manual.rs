use crate::*;
use gpui::prelude::*;
use gpui::{Animation, AnimationExt, PathBuilder, Pixels, Point, relative};
use piggy_core::fishing::fight::FightMode;
use std::f32::consts::{FRAC_PI_2, TAU};

impl PiggyPanel {
    pub(crate) fn fishing_manual_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let strength = f32::from(self.view.anim_intensity) / 100.;
        let has_bait = self.selected_fishing_bait().is_some();
        let hungry = self.view.satiety == 0;
        let manual: AnyElement = match self.fishing_phase.clone() {
            FishingPhase::Idle => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child("手动钓鱼"),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .line_height(px(13.))
                                .text_color(rgb(theme::TEXT_2))
                                .child(if hungry {
                                    "饱食为 0，先喂食才能抛竿"
                                } else if has_bait {
                                    "抛竿 → 提竿 → 搏斗"
                                } else {
                                    "没有鱼饵，去商店买一点"
                                }),
                        ),
                )
                .child(if hungry {
                    mini_button("fish-feed", "去喂食", true)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.route = Route::App(AppKey::Status);
                            this.resize_panel(window, cx);
                            cx.notify();
                        }))
                        .into_any_element()
                } else if has_bait {
                    mini_button("fish-cast", "抛竿", true)
                        .on_click(cx.listener(|this, _, window, cx| this.cast_fishing(window, cx)))
                        .into_any_element()
                } else {
                    mini_button("fish-shop", "去商店", false)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_shop_shelf(ShopShelf::Bait);
                            this.resize_panel(window, cx);
                            cx.notify();
                        }))
                        .into_any_element()
                })
                .into_any_element(),
            FishingPhase::Waiting(_) => div()
                .flex()
                .justify_between()
                .items_center()
                .py(px(7.))
                .font_weight(FontWeight::BOLD)
                .child(icon_label("🎣", "已抛竿 · 等鱼咬钩", 12.))
                .when(self.dev.enabled, |row| {
                    row.child(mini_button("fish-dev", "🔧 调试", false).on_click(
                        cx.listener(|this, _, window, cx| this.open_dev_activities(window, cx)),
                    ))
                })
                .into_any_element(),
            FishingPhase::Bite(fish) => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(format!(
                                    "{} {} · {} 咬钩了！",
                                    fish.emoji,
                                    fish.label,
                                    rarity_label(fish.rarity)
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(theme::TEXT_2))
                                .child("快点「提竿」，别让它跑了。"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .gap(px(4.))
                        .child(bobber(strength))
                        .child(mini_button("fish-hook", "提竿", true).on_click(
                            cx.listener(|this, _, window, cx| this.hook_fishing(window, cx)),
                        )),
                )
                .into_any_element(),
            FishingPhase::Fight {
                fish,
                progress,
                pulls,
                ends_at,
                mode,
                misses,
                ..
            } => {
                let left = ends_at.saturating_duration_since(Instant::now()).as_secs();
                let rod = RODS
                    .iter()
                    .find(|rod| u32::from(rod.level) == u32::from(self.view.fishing_rod))
                    .unwrap_or(&RODS[0]);
                let escape =
                    fish_escape_chance(&fish.key, rod, &self.view.fishing_bait, pulls) * 100.;
                let mode_label = match mode {
                    FightMode::Ring => "圆盘 · 点一下",
                    FightMode::Bar => "竖条 · 连点",
                    FightMode::Pull => "拉力 · 拉",
                };
                let action_label = match mode {
                    FightMode::Ring => "点一下",
                    FightMode::Bar => "收线",
                    FightMode::Pull => "拉！",
                };
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .py(px(7.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(px(11.))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(rgb(theme::TEXT))
                                            .truncate()
                                            .child(inline_label(
                                                format!("🎣 {} · {mode_label}", fish.label),
                                                11.,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(9.5))
                                            .text_color(rgb(theme::TEXT_2))
                                            .child(format!("剩 {left}s · 逃脱 {escape:.0}%")),
                                    ),
                            )
                            .child(mini_button("fish-pull", action_label, true).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.pull_fishing(window, cx);
                                }),
                            )),
                    )
                    .child(
                        div()
                            .flex_none()
                            .h(px(74.))
                            .rounded(px(12.))
                            .overflow_hidden()
                            .bg(rgb(0xe0efe8))
                            .child(
                                gpui::img("piggy-fishing/fight-tug")
                                    .size_full()
                                    .object_fit(gpui::ObjectFit::Contain),
                            ),
                    )
                    .child(
                        div()
                            .id("fish-fight-surface")
                            .cursor_pointer()
                            .on_click(
                                cx.listener(|this, _, window, cx| this.pull_fishing(window, cx)),
                            )
                            .child(fight_visual(
                                mode, fish.emoji, progress, misses, escape, strength,
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!("搏斗 {progress}% · 已拉 {pulls} 次")),
                    )
                    .into_any_element()
            }
            FishingPhase::Caught(fish) => div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .py(px(7.))
                .border_b(px(1.5))
                .border_color(rgb(theme::BORDER_LIGHT))
                .border_dashed()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(inline_label(
                                    format!("✅ 钓到「{}」{}", fish.label, fish.emoji),
                                    11.,
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(theme::TEXT_2))
                                .child("鱼已经放进鱼篓。"),
                        ),
                )
                .child(
                    mini_button("fish-again", "再来一竿", false).on_click(cx.listener(
                        |this, _, _, cx| {
                            this.fishing_phase = FishingPhase::Idle;
                            cx.notify();
                        },
                    )),
                )
                .into_any_element(),
        };
        manual
    }
}

fn bobber(strength: f32) -> AnyElement {
    let float = div()
        .relative()
        .w(px(38.))
        .h(px(29.))
        .rounded_full()
        .bg(rgb(0xb8dfd8))
        .flex()
        .justify_center()
        .items_center();
    let glyph = emoji_span("🛟", 19.).relative();
    if strength == 0. {
        float.child(glyph).into_any_element()
    } else {
        float
            .child(glyph.with_animation(
                "bite-bobber",
                Animation::new(Duration::from_millis(360)).repeat(),
                move |glyph, phase| {
                    let bounce = (phase * TAU).sin() * strength;
                    glyph.top(px(-3. * bounce)).text_size(px(19. + bounce))
                },
            ))
            .into_any_element()
    }
}

fn fight_visual(
    mode: FightMode,
    fish: &'static str,
    progress: u8,
    misses: u8,
    escape: f64,
    strength: f32,
) -> AnyElement {
    let stage = div()
        .relative()
        .rounded(px(17.))
        .border_2()
        .border_color(rgb(0xc9ddd1))
        .bg(rgb(0xeaf5ec))
        .h(px(131.))
        .overflow_hidden();
    let paint = move |stage: Div, phase: f32| {
        let phase = if strength == 0. { 0.18 } else { phase };
        let p = f32::from(progress) / 100.;
        match mode {
            FightMode::Ring => stage
                .flex()
                .items_center()
                .justify_center()
                .child(ring(phase, progress, misses)),
            FightMode::Bar => stage
                .flex()
                .items_center()
                .justify_center()
                .child(vertical(fish, p, phase, strength)),
            FightMode::Pull => stage.flex().items_center().justify_center().child(tug(
                fish,
                p,
                phase,
                strength,
                escape as f32,
            )),
        }
    };
    if strength == 0. {
        paint(stage, 0.).into_any_element()
    } else {
        let period = match mode {
            FightMode::Ring => 1500,
            FightMode::Bar => 2200,
            FightMode::Pull => 930,
        };
        stage
            .with_animation(
                ("fishing-stage", mode as usize),
                Animation::new(Duration::from_millis(period)).repeat(),
                paint,
            )
            .into_any_element()
    }
}

fn arc(
    center: Point<Pixels>,
    radius: f32,
    start: f32,
    sweep: f32,
    width: f32,
) -> Option<gpui::Path<Pixels>> {
    let mut path = PathBuilder::stroke(px(width));
    for index in 0..=40 {
        let angle = start + sweep * index as f32 / 40.;
        let position = center + point(px(radius * angle.cos()), px(radius * angle.sin()));
        if index == 0 {
            path.move_to(position);
        } else {
            path.line_to(position);
        }
    }
    path.build().ok()
}

fn ring(phase: f32, progress: u8, misses: u8) -> Div {
    div()
        .relative()
        .size(px(119.))
        .child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let center = bounds.center();
                    let start = -FRAC_PI_2;
                    let zone = start + TAU * (0.16 + 0.17 * f32::from(misses));
                    for (angle, sweep, color) in [
                        (start, TAU, 0xd5e5d9),
                        (zone, TAU * 0.24, 0x67be9c),
                        (zone + TAU * 0.025, TAU * 0.06, 0xf3bf57),
                    ] {
                        if let Some(path) = arc(center, 48., angle, sweep, 9.) {
                            window.paint_path(path, rgb(color));
                        }
                    }
                    let angle = start + phase * TAU;
                    let along = |r| center + point(px(r * angle.cos()), px(r * angle.sin()));
                    let mut needle = PathBuilder::stroke(px(3.));
                    needle.move_to(along(24.));
                    needle.line_to(along(54.));
                    if let Ok(path) = needle.build() {
                        window.paint_path(path, rgb(0x4c7063));
                    }
                },
            )
            .size_full(),
        )
        .child(
            div()
                .absolute()
                .inset(px(34.))
                .rounded_full()
                .bg(rgb(0xfdfaf0))
                .flex()
                .items_center()
                .justify_center()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x326b58))
                .text_size(px(17.))
                .child(format!("{progress}%")),
        )
}

fn vertical(fish: &'static str, progress: f32, phase: f32, strength: f32) -> Div {
    let wave = (phase * TAU).sin() * strength;
    let swimmer =
        (0.48 + 0.26 * wave + 0.09 * (phase * TAU * 2.).sin() * strength).clamp(0.09, 0.91);
    let zone = (0.72 - progress * 0.6 + 0.14 * wave).clamp(0.02, 0.72);
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .relative()
                .w(px(65.))
                .h(px(112.))
                .rounded(px(14.))
                .overflow_hidden()
                .bg(rgb(0xbddad5))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(relative(zone))
                        .h(relative(0.27))
                        .rounded(px(11.))
                        .border_2()
                        .border_color(rgb(0x51a588))
                        .bg(rgb(0x83cf9d)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(20.))
                        .top(px(swimmer * 90.))
                        .child(emoji_span(fish, 23.)),
                ),
        )
        .child(
            div()
                .relative()
                .w(px(9.))
                .h(px(109.))
                .rounded_full()
                .overflow_hidden()
                .bg(rgb(0xcddece))
                .child(
                    div()
                        .absolute()
                        .bottom_0()
                        .w_full()
                        .h(relative(progress))
                        .bg(rgb(0x36a783)),
                ),
        )
}

fn tug(fish: &'static str, progress: f32, phase: f32, strength: f32, escape: f32) -> Div {
    let surge = (phase * TAU).sin() * strength;
    let tension = (0.28 + 0.42 * progress + escape / 400. + 0.13 * surge).clamp(0.02, 0.98);
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .w(px(182.))
        .child(
            div()
                .relative()
                .w_full()
                .h(px(53.))
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            let mut line = PathBuilder::stroke(px(1.6));
                            let at = |x, y| bounds.origin + point(px(x), px(y));
                            line.move_to(at(25., 17.));
                            line.cubic_bezier_to(
                                at(153. + 9. * surge, 39. - 5. * surge),
                                at(92., 63. - 45. * tension),
                                at(124., 57. - 31. * tension),
                            );
                            if let Ok(path) = line.build() {
                                window.paint_path(path, rgb(0x579181));
                            }
                        },
                    )
                    .size_full(),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(9.))
                        .top(px(11. - 4. * surge))
                        .child(emoji_span("🎣", 26.)),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(147. + 9. * surge))
                        .top(px(26. - 5. * surge))
                        .child(emoji_span(fish, 25.)),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(13.))
                .rounded_full()
                .overflow_hidden()
                .bg(rgb(0xe9d5a6))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(0.3))
                        .right(relative(0.14))
                        .bg(rgb(0x8ac5a3)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(relative(0.14))
                        .bg(rgb(0xe18a81)),
                )
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(relative(tension))
                        .w(px(3.))
                        .bg(rgb(0x406355)),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(6.))
                .rounded_full()
                .overflow_hidden()
                .bg(rgb(0xd1dfce))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .bottom_0()
                        .h_full()
                        .w(relative(progress))
                        .bg(rgb(0x36a783)),
                ),
        )
}
