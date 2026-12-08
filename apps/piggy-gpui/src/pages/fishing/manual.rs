use crate::*;
use gpui::prelude::*;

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
                    .child(labelled_bar(
                        "搏斗",
                        format!("{progress}%"),
                        f32::from(progress),
                        MeterColor::Warning,
                    ))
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
