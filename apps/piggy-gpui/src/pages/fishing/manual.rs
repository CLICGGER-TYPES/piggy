use crate::*;
use gpui::prelude::*;
use gpui::relative;

impl PiggyPanel {
    pub(crate) fn fishing_manual_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let has_bait = self.selected_fishing_bait().is_some();
        let bait_note = ["bait_worm", "bait_shrimp", "bait_glow"]
            .into_iter()
            .filter_map(|key| {
                let item = item_by_key(key)?;
                let count = self
                    .view
                    .inventory
                    .iter()
                    .find(|(inventory_key, _)| inventory_key == key)
                    .map(|(_, count)| *count)
                    .unwrap_or(0);
                Some(format!("{}{}", item.emoji, count))
            })
            .collect::<Vec<_>>()
            .join(" ");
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
                                .child(format!("抛竿 → 提竿 → 搏斗 · 鱼饵 {bait_note}")),
                        ),
                )
                .child(if has_bait {
                    mini_button("fish-cast", "抛竿", true)
                        .on_click(cx.listener(|this, _, window, cx| this.cast_fishing(window, cx)))
                        .into_any_element()
                } else {
                    div()
                        .flex_none()
                        .px(px(6.))
                        .py(px(3.))
                        .rounded(px(50.))
                        .bg(rgb(theme::BG_DISABLED))
                        .text_size(px(9.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT_DISABLED))
                        .child("没鱼饵")
                        .into_any_element()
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
                    mini_button("fish-hook", "提竿", true)
                        .on_click(cx.listener(|this, _, window, cx| this.hook_fishing(window, cx))),
                )
                .into_any_element(),
            FishingPhase::Fight {
                fish,
                progress,
                pulls,
                ends_at,
                mode,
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
                    piggy_core::fishing::fight::FightMode::Ring => "圆盘 · 点一下",
                    piggy_core::fishing::fight::FightMode::Bar => "竖条 · 连点",
                    piggy_core::fishing::fight::FightMode::Pull => "拉力 · 拉",
                };
                let action_label = match mode {
                    piggy_core::fishing::fight::FightMode::Ring => "点一下",
                    piggy_core::fishing::fight::FightMode::Bar => "按住",
                    piggy_core::fishing::fight::FightMode::Pull => "拉！",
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
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!(
                                        "🎣 {} · {mode_label} · 剩 {left}s · 逃脱 {escape:.0}%",
                                        fish.label
                                    )),
                            )
                            .child(mini_button("fish-pull", action_label, true).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.pull_fishing(window, cx);
                                }),
                            )),
                    )
                    .child(fight_visual(mode, progress, pulls))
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
                                .child(format!("✅ 钓到「{}」{}", fish.label, fish.emoji)),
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

fn fight_visual(mode: piggy_core::fishing::fight::FightMode, progress: u8, pulls: u32) -> Div {
    use piggy_core::fishing::fight::FightMode;
    use std::f32::consts::{FRAC_PI_2, TAU};

    let p = f32::from(progress).clamp(0., 100.) / 100.;
    let label = |text: &'static str| {
        div()
            .text_size(px(11.5))
            .font_weight(FontWeight::BOLD)
            .text_color(rgb(theme::TEXT))
            .child(text)
    };
    let hint = |text: &str| {
        div()
            .text_size(px(9.5))
            .text_color(rgb(theme::TEXT_2))
            .child(text.to_string())
    };

    match mode {
        FightMode::Ring => {
            let angle = p * TAU - FRAC_PI_2;
            let dot_left = 38. + 30. * angle.cos() - 6.;
            let dot_top = 38. + 30. * angle.sin() - 6.;
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .relative()
                        .size(px(76.))
                        .rounded(px(38.))
                        .bg(rgb(theme::BG_DISABLED))
                        .child(
                            div()
                                .absolute()
                                .inset(px(7.))
                                .rounded(px(31.))
                                .bg(rgb(0xf3ead6))
                                .border_2()
                                .border_color(rgb(theme::BORDER_LIGHT)),
                        )
                        .child(
                            div()
                                .absolute()
                                .left(px(dot_left))
                                .top(px(dot_top))
                                .size(px(12.))
                                .rounded(px(6.))
                                .bg(rgb(0x11a89b))
                                .shadow(vec![theme::soft_shadow()]),
                        )
                        .child(
                            div()
                                .absolute()
                                .inset(px(0.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(13.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(format!("{progress}%")),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(label("圆盘"))
                        .child(hint("指针绕一圈")),
                )
        }
        FightMode::Bar => div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .w(px(22.))
                    .h(px(84.))
                    .rounded(px(11.))
                    .bg(rgb(theme::BG_DISABLED))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .bottom(px(0.))
                            .left(px(0.))
                            .w_full()
                            .h(relative(p))
                            .bg(rgb(0xf5c31c)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(label("竖条"))
                    .child(hint("连点顶水位")),
            ),
        FightMode::Pull => div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(div().text_size(px(22.)).child("🐟"))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .h(px(16.))
                    .rounded(px(8.))
                    .bg(rgb(theme::BG_DISABLED))
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top(px(0.))
                            .h_full()
                            .w(relative(p))
                            .bg(rgb(0xe07a5f)),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(2.))
                            .top(px(0.))
                            .h_full()
                            .flex()
                            .items_center()
                            .text_size(px(10.))
                            .child("💪"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(label("拉扯"))
                    .child(hint(&format!("已拉 {pulls} 次"))),
            ),
    }
}
