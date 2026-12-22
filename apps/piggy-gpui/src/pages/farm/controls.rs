use super::drawer::Category;
use super::*;
use piggy_core::farm::{PlotView, TOOLS};

pub(super) fn box_panel() -> Div {
    div()
        .flex()
        .flex_col()
        .bg(rgb(theme::SAND))
        .border_2()
        .border_color(rgb(theme::BORDER))
        .text_color(rgb(theme::TEXT))
        .text_size(px(12.))
        .font_weight(gpui::FontWeight::BOLD)
        .rounded(px(15.))
}

pub(super) fn pill(id: impl Into<gpui::ElementId>, h: f32, primary: bool) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .h(px(h))
        .gap(px(3.))
        .border_2()
        .rounded(px(h / 2.))
        .font_weight(gpui::FontWeight::BOLD)
        .text_size(px(12.))
        .line_height(px(16.))
        .whitespace_nowrap()
        .cursor_pointer()
        .when(primary, |b| {
            b.bg(rgb(theme::PRIMARY))
                .border_color(rgb(theme::PRIMARY_ACTIVE))
                .border_b(px(4.))
                .text_color(rgb(0xffffff))
                .hover(|s| s.bg(rgb(theme::PRIMARY_HOVER)))
        })
        .when(!primary, |b| {
            b.bg(rgb(theme::BG_CONTENT))
                .border_color(rgb(theme::BORDER))
                .text_color(rgb(theme::TEXT))
                .hover(|s| s.bg(rgb(theme::PRIMARY_SOFT)))
        })
}

pub(super) fn bar(ratio: f32) -> Div {
    div()
        .w_full()
        .h(px(7.))
        .flex_none()
        .bg(rgb(theme::BORDER))
        .rounded_full()
        .child(
            div()
                .h_full()
                .w(gpui::relative(ratio.clamp(0., 1.)))
                .rounded_full()
                .bg(rgb(0x78b82b)),
        )
}

pub(super) fn money(n: i64) -> Div {
    row()
        .gap(px(2.))
        .rounded_full()
        .px(px(6.))
        .bg(rgb(0xfff6cd))
        .text_color(rgb(0x795206))
        .child(farm_art("coin.webp", 12.))
        .child(n.to_string())
}

pub(super) fn count(n: u32) -> String {
    if n >= 10000 {
        format!("{}万", n / 10000)
    } else {
        n.to_string()
    }
}

fn stage(v: &PlotView) -> &'static str {
    match v.stage {
        0 => "种子",
        1 => "幼苗",
        2 => "成苗",
        3 | 4 => "开花",
        5 => "成熟",
        _ => "枯萎",
    }
}

fn primary_action(v: &PlotView) -> Option<(&'static str, &'static str)> {
    if v.withered {
        Some(("清枯", "tool-rake.webp"))
    } else if v.ripe {
        Some(("收获", "tool-sickle.webp"))
    } else if v.pests.len() > 1 {
        Some(("照料", "tool-gloves.webp"))
    } else {
        v.pests.first().map(|p| match p {
            PestKind::Dry => ("浇水", "tool-can.webp"),
            PestKind::Weed => ("除草", "tool-weedkiller.webp"),
            PestKind::Bug => ("除虫", "tool-pesticide.webp"),
        })
    }
}

fn growing_info(farm: &Farm, i: usize, now: i64) -> Option<(usize, PlotView)> {
    let plot = farm.plots.get(i)?.as_ref()?;
    let crop = CROPS.iter().position(|c| c.key == plot.crop)?;
    Some((crop, farm.view(i, now)?))
}

impl PiggyPanel {
    pub(super) fn toolbar(&self, farm: &Farm, _now: i64, big: bool, cx: &mut Context<Self>) -> Div {
        let h = if big { 36. } else { 34. };
        let mut strip = row()
            .h(px(h))
            .w(px(if big { 532. } else { 264. }))
            .gap(px(if big { 7. } else { 4. }))
            .justify_start();
        for (i, (key, _, _, _)) in TOOLS.into_iter().enumerate() {
            let owned = farm.tools.iter().any(|k| k == key);
            let label = ["补种", "全浇", "全收", "清枯"][i];
            let b = pill(("farm-tool", i), h, owned && i == 1)
                .w(px(if big { 78. } else { 63. }))
                .rounded(px(12.))
                .when(owned && i == 2, |b| {
                    b.bg(rgb(0xf7c622))
                        .border_color(rgb(0xd09a0c))
                        .border_b(px(4.))
                })
                .when(!owned, |b| {
                    b.bg(rgb(theme::BG_DISABLED))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .opacity(0.72)
                })
                .child(farm_art(
                    &format!("tool-{key}.webp"),
                    if big { 20. } else { 16. },
                ))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| this.run_tool(i, big, cx)));
            strip = strip.child(b);
        }
        let seed = self.farm_ui.seed;
        strip.when(big, |s| {
            s.child(div().flex_1()).child(
                pill("toolbar-seed", 30., false)
                    .px(px(10.))
                    .child(farm_art(&format!("produce-{}.webp", CROPS[seed].key), 20.))
                    .child(format!("×{}", count(farm.seeds[seed])))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.farm_ui.choose_seed(seed);
                        this.show_store(Tab::Seeds, big, cx)
                    })),
            )
        })
    }

    pub(super) fn plot_details(
        &self,
        farm: &Farm,
        now: i64,
        big: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let i = self.farm_ui.selected;
        let h = if big { 38. } else { 28. };
        let seed = self.farm_ui.seed;
        let selected = &CROPS[seed];
        let mut card = box_panel()
            .w_full()
            .flex_none()
            .justify_between()
            .p(px(if big { 12. } else { 8. }))
            .h(px(if big { 202. } else { 96. }));
        if i >= farm.unlocked {
            let Some(price) = farm.plot_price() else {
                return card;
            };
            let next = farm.unlocked;
            let ready = self.farm_ui.confirm == Some(next);
            card = card
                .child(
                    row()
                        .child(farm_art("tool-shovel.webp", if big { 60. } else { 28. }))
                        .child(format!("待开垦 · 第 {} 块地", next + 1))
                        .child(money(price)),
                )
                .child(
                    pill("unlock-plot", h, true)
                        .child(if ready { "确认开垦" } else { "开垦" })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.selected = next;
                            this.use_plot(next, big, cx)
                        })),
                );
        } else if let Some((index, v)) = growing_info(farm, i, now) {
            let crop = &CROPS[index];
            let icon = farm_art(
                &format!("produce-{}.webp", crop.key),
                if big { 60. } else { 30. },
            );
            let hint = if v.withered {
                "待清理".to_owned()
            } else if v.ripe {
                format!("产量 ×{}", v.yield_n)
            } else {
                countdown(v.remaining_ms)
            };
            let info = div()
                .flex()
                .flex_col()
                .flex_1()
                .child(
                    row().justify_start().child(crop.label).child(
                        div()
                            .bg(rgb(theme::BG_CONTENT))
                            .px(px(5.))
                            .rounded_full()
                            .text_size(px(10.))
                            .child(stage(&v)),
                    ),
                )
                .child(
                    div()
                        .text_color(rgb(theme::TEXT_MUTED))
                        .text_size(px(11.))
                        .child(hint),
                );
            let mut head = row().child(icon).child(info);
            if let Some((label, tool)) = primary_action(&v) {
                head = head.child(
                    pill("care-plot", h, true)
                        .px(px(9.))
                        .child(farm_art(tool, 16.))
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| this.use_plot(i, big, cx))),
                );
            } else {
                head = head.child(
                    row()
                        .text_size(px(11.))
                        .child(farm_art("seed.webp", 15.))
                        .child(format!("×{}", count(farm.seeds[index]))),
                );
            }
            let confirm = self.farm_ui.hand == Hand::Shovel && self.farm_ui.confirm == Some(i);
            let mut operations = row();
            if confirm {
                operations = operations.child(
                    pill("cancel-shovel", h, false)
                        .flex_1()
                        .child("取消")
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.show_store(Tab::Plots, big, cx)),
                        ),
                );
            } else if !v.withered && !v.ripe {
                operations = operations.child(
                    pill("fertilize", h, false)
                        .flex_1()
                        .child(farm_art("fert-1.webp", 18.))
                        .child("施肥")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.category = Category::Fertilizer;
                            this.farm_ui.focus = 0;
                            this.show_store(Tab::Seeds, big, cx)
                        })),
                );
            }
            if !v.withered {
                operations = operations.child(
                    pill("shovel", h, false)
                        .px(px(10.))
                        .when(confirm, |b| {
                            b.bg(rgb(0xffe4d6)).border_color(rgb(theme::CORAL))
                        })
                        .child(farm_art("tool-shovel.webp", 15.))
                        .child(if confirm { "确认铲除" } else { "铲除" })
                        .on_click(cx.listener(move |this, _, _, cx| this.shovel(i, cx))),
                );
            }
            card = card
                .child(head)
                .child(bar(
                    1. - v.remaining_ms as f32 / (crop.hours * 3_600_000) as f32
                ))
                .when(big, |ui| {
                    ui.child(
                        row()
                            .justify_between()
                            .child(format!("第 {} / {} 季", v.season, v.seasons))
                            .child(format!("种子 ×{}", count(farm.seeds[index])))
                            .child(money(crop.sell)),
                    )
                })
                .child(operations);
        } else {
            let stock = farm.seeds[seed];
            card = card
                .child(
                    row()
                        .child(farm_art(
                            &format!("produce-{}.webp", selected.key),
                            if big { 66. } else { 32. },
                        ))
                        .child(format!("{}种子 ×{}", selected.label, count(stock)))
                        .child(div().text_color(rgb(theme::TEXT_MUTED)).child("空地")),
                )
                .child(
                    row()
                        .child(
                            pill("switch-seed", h, false)
                                .flex_1()
                                .child("选种")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.farm_ui.choose_seed(seed);
                                    this.show_store(Tab::Seeds, big, cx)
                                })),
                        )
                        .child(
                            pill("plant-seed", h, true)
                                .flex_1()
                                .child(if stock > 0 { "播种" } else { "购买种子" })
                                .on_click(
                                    cx.listener(move |this, _, _, cx| this.use_plot(i, big, cx)),
                                ),
                        ),
                );
        }
        if !big {
            return card;
        }
        let mut bag = div()
            .id("plant-seeds")
            .flex()
            .flex_col()
            .gap(px(6.))
            .min_h_0()
            .flex_1()
            .overflow_y_scroll();
        let owned = farm
            .seeds
            .iter()
            .enumerate()
            .take(CROPS.len())
            .filter(|(_, n)| **n > 0)
            .collect::<Vec<_>>();
        for pair in owned.chunks(2) {
            let mut slots = row().justify_start();
            for &(s, n) in pair {
                slots = slots.child(
                    pill(("bag-seed", s), 44., false)
                        .w(px(132.))
                        .when(s == seed, |b| {
                            b.bg(rgb(theme::PRIMARY_SOFT))
                                .border_color(rgb(theme::PRIMARY))
                        })
                        .child(farm_art(&format!("produce-{}.webp", CROPS[s].key), 28.))
                        .child(format!("{} ×{}", CROPS[s].label, count(*n)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.choose_seed(s);
                            this.show_store(Tab::Plots, true, cx);
                        })),
                );
            }
            bag = bag.child(slots);
        }
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(card)
            .child(
                row().justify_between().child("种子袋").child(
                    pill("shop-seeds", 30., false)
                        .px(px(12.))
                        .child("买种子")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.choose_seed(seed);
                            this.show_store(Tab::Seeds, true, cx)
                        })),
                ),
            )
            .child(bag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspector_uses_crops_own_slot_and_rejects_locked_plots() {
        let mut f = Farm::default();
        let apple = CROPS.iter().position(|c| c.key == "apple").unwrap();
        f.seeds[apple] = 2;
        f.plant(1, "apple", 0).unwrap();
        let (slot, v) = growing_info(&f, 1, 1).unwrap();
        assert_eq!(slot, apple);
        assert_eq!(f.seeds[slot], 1);
        assert_eq!(stage(&v), "种子");
        assert!(growing_info(&f, 99, 1).is_none());
    }
}
