//! The scrollable shelves keep focus and actions outside the scroll region.
use super::controls::{bar, box_panel, count, money, pill};
use super::*;
use piggy_core::farm::{FERTILIZERS, HELPER_TIERS, TOOLS};

mod tools;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Category {
    #[default]
    Vegetable,
    Fruit,
    Fertilizer,
}

impl Category {
    pub(super) fn for_crop(i: usize) -> Self {
        match CROPS[i].key {
            "apple" | "grape" | "peach" | "watermelon" | "banana" | "pineapple" | "pomelo"
            | "strawberry" | "orange" | "pomegranate" | "coconut" | "blueberry" | "melon" => {
                Self::Fruit
            }
            _ => Self::Vegetable,
        }
    }

    fn items(self) -> Vec<usize> {
        if self == Self::Fertilizer {
            return (0..FERTILIZERS.len()).collect();
        }
        let mut items = (0..CROPS.len())
            .filter(|&i| Self::for_crop(i) == self)
            .collect::<Vec<_>>();
        items.sort_by_key(|&i| CROPS[i].level);
        items
    }
}

#[derive(Clone, Copy)]
enum Shelf {
    Barn,
    Shop(Category),
}

impl Shelf {
    fn items(self, farm: &Farm) -> Vec<usize> {
        match self {
            Self::Barn => (0..CROPS.len()).filter(|&i| farm.harvest[i] != 0).collect(),
            Self::Shop(cat) => cat.items(),
        }
    }

    fn current(self, ui: &FarmUi, items: &[usize]) -> Option<usize> {
        let idx = match self {
            Self::Barn => ui.barn,
            Self::Shop(_) => ui.focus,
        };
        if items.contains(&idx) {
            Some(idx)
        } else {
            items.first().copied()
        }
    }

    fn icon(self, i: usize) -> String {
        match self {
            Self::Shop(Category::Fertilizer) => format!("fert-{}.webp", i + 1),
            _ => format!("produce-{}.webp", CROPS[i].key),
        }
    }
    fn scroll_id(self) -> &'static str {
        match self {
            Self::Barn => "farm-barn",
            Self::Shop(Category::Fruit) => "farm-fruits",
            Self::Shop(Category::Vegetable) => "farm-vegetables",
            Self::Shop(Category::Fertilizer) => "farm-fertilizers",
        }
    }

    fn tile(self, farm: &Farm, i: usize, active: bool, big: bool) -> gpui::Stateful<Div> {
        let (name, price, n, locked) = match self {
            Self::Shop(Category::Fertilizer) => (FERTILIZERS[i].0, FERTILIZERS[i].1, 0, false),
            Self::Shop(_) => (
                CROPS[i].label,
                CROPS[i].seed,
                farm.seeds[i],
                farm.level < CROPS[i].level,
            ),
            Self::Barn => (CROPS[i].label, CROPS[i].sell, farm.harvest[i], false),
        };
        // Show whole rows on first open, keeping the action bar out of the scroll view.
        let (w, h, edge) = match (big, self) {
            (true, _) => (86., 103., 46.),
            (false, Self::Shop(_)) => (77., 93., 39.),
            (false, Self::Barn) => (77., 85., 35.),
        };
        let mut tile = div()
            .id(("farm-sku", i))
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(w))
            .h(px(h))
            .rounded(px(13.))
            .border_2()
            .font_weight(gpui::FontWeight::BOLD)
            .text_size(px(12.))
            .line_height(px(16.))
            .bg(rgb(if active {
                theme::PRIMARY_SOFT
            } else {
                theme::BG
            }))
            .cursor_pointer()
            .border_color(rgb(if active {
                theme::PRIMARY
            } else {
                theme::BORDER
            }))
            .hover(|s| s.border_color(rgb(theme::PRIMARY_HOVER)))
            .child(farm_art(&self.icon(i), edge))
            .child(name)
            .child(money(price).text_size(px(11.)))
            .when(locked, |s| s.opacity(0.55));
        if n > 0 || locked {
            let badge = if locked {
                CROPS[i].level.to_string()
            } else {
                format!("×{}", count(n))
            };
            tile = tile.child(
                div()
                    .absolute()
                    .top(px(3.))
                    .right(px(3.))
                    .text_size(px(9.))
                    .line_height(px(12.))
                    .px(px(4.))
                    .rounded_full()
                    .bg(rgb(theme::SAND))
                    .border_1()
                    .border_color(rgb(theme::BORDER))
                    .flex()
                    .items_center()
                    .gap(px(2.))
                    .when(locked, |b| b.child(farm_art("redraw-lock.webp", 10.)))
                    .child(badge),
            );
        }
        tile
    }
}

impl PiggyPanel {
    pub(super) fn farm_drawer(&self, farm: &Farm, big: bool, cx: &mut Context<Self>) -> AnyElement {
        let shelf = match self.farm_ui.tab {
            Tab::Tools => return self.tool_cards(farm, big, cx),
            Tab::Barn => Shelf::Barn,
            Tab::Seeds => Shelf::Shop(self.farm_ui.category),
            Tab::Plots => {
                return self
                    .plot_details(farm, now_ms(), big, cx)
                    .into_any_element();
            }
        };
        let items = shelf.items(farm);
        let Some(focus) = shelf.current(&self.farm_ui, &items) else {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .child(farm_art("tool-seedbag.webp", 60.))
                .child("仓库空空")
                .child(
                    pill("back-to-plot", 32., true)
                        .px(px(20.))
                        .child("去种植")
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.show_store(Tab::Plots, big, cx)),
                        ),
                )
                .into_any_element();
        };
        let mut body = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(if big { 8. } else { 6. }))
            .text_color(rgb(theme::TEXT))
            .text_size(px(12.));
        if let Shelf::Shop(category) = shelf {
            let mut tabs = row().w_full().gap(px(5.));
            for (cat, name, icon) in [
                (Category::Vegetable, "蔬菜", "produce-carrot.webp"),
                (Category::Fruit, "水果", "produce-apple.webp"),
                (Category::Fertilizer, "肥料", "fert-1.webp"),
            ] {
                tabs = tabs.child(
                    pill(("farm-category", cat as usize), 30., false)
                        .flex_1()
                        .rounded(px(11.))
                        .bg(rgb(theme::BG))
                        .when(category == cat, |s| {
                            s.bg(rgb(theme::PRIMARY_SOFT))
                                .text_color(rgb(theme::PRIMARY_ACTIVE))
                                .border_color(rgb(theme::PRIMARY))
                        })
                        .child(farm_art(icon, 17.))
                        .child(name)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.category = cat;
                            this.farm_ui.focus = cat.items()[0];
                            this.notice = None;
                            cx.notify()
                        })),
                );
            }
            body = body.child(tabs);
        }
        let mut grid = div()
            .id(shelf.scroll_id())
            .min_h_0()
            .flex_1()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.))
            .overflow_y_scroll();
        for slots in items.chunks(3) {
            let mut line = row().justify_start().gap(px(6.));
            for &i in slots {
                let plantable = matches!(shelf, Shelf::Shop(Category::Fruit | Category::Vegetable))
                    && farm.level >= CROPS[i].level
                    && farm.seeds[i] > 0;
                line = line.child(shelf.tile(farm, i, i == focus, big).on_click(cx.listener(
                    move |this, _, _, cx| {
                        match shelf {
                            Shelf::Barn => this.farm_ui.barn = i,
                            Shelf::Shop(_) if plantable => this.farm_ui.choose_seed(i),
                            Shelf::Shop(_) => this.farm_ui.focus = i,
                        }
                        this.notice = None;
                        cx.notify();
                    },
                )));
            }
            grid = grid.child(line);
        }
        body.child(grid)
            .child(self.focus_strip(farm, shelf, focus, big, cx))
            .into_any_element()
    }

    fn focus_strip(
        &self,
        farm: &Farm,
        shelf: Shelf,
        i: usize,
        big: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let h = if big { 34. } else { 31. };
        let card = box_panel()
            .h(px(if big { 101. } else { 94. }))
            .flex_none()
            .p(px(7.))
            .justify_between();
        let icon = farm_art(&shelf.icon(i), if big { 36. } else { 31. });
        let head = row().justify_start().gap(px(6.)).child(icon);
        let info = div()
            .flex()
            .flex_col()
            .flex_1()
            .text_size(px(13.))
            .line_height(px(18.));
        let spec = row()
            .text_size(px(11.))
            .text_color(rgb(theme::TEXT_MUTED))
            .justify_start();
        match shelf {
            Shelf::Barn => {
                let crop = &CROPS[i];
                let n = farm.harvest[i];
                card.child(
                    head.child(info.child(format!("{} ×{}", crop.label, count(n))).child(
                        spec.child(format!(
                            "{} / 个 · 共 {}",
                            crop.sell,
                            crop.sell * i64::from(n)
                        )),
                    ))
                    .child(
                        pill("sell-stack", 27., false)
                            .px(px(7.))
                            .child("卖此项")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.play_farm_with_wallet(cx, |s, _, coins| {
                                    let gain = s.farm.sell_stack(i, coins)?;
                                    Ok(format!("已售{} · +{gain} 金币", crop.label))
                                })
                            })),
                    ),
                )
                .child(
                    pill("sell-barn", h, true)
                        .child(farm_art("coin.webp", 15.))
                        .child(format!("一键全卖 (+{})", farm.barn_value()))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.play_farm_with_wallet(cx, |s, _, coins| {
                                Ok(format!("已售出 · +{} 金币", s.farm.sell_all(coins)))
                            })
                        })),
                )
            }
            Shelf::Shop(Category::Fertilizer) => {
                let (name, cost, boost) = FERTILIZERS[i];
                let target = self.farm_ui.selected;
                let can_apply = farm
                    .view(target, now_ms())
                    .is_some_and(|v| !v.ripe && !v.withered);
                card.child(
                    head.child(
                        info.child(name)
                            .child(spec.child(format!("生长加速 {}h", boost as f32 / 3_600_000.))),
                    )
                    .child(money(cost)),
                )
                .child(
                    pill("apply-fert", h, true)
                        .child(if can_apply {
                            format!("施用于第 {} 块地 · {cost} 金币", target + 1)
                        } else {
                            "去选择生长期作物".to_owned()
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if can_apply {
                                this.apply_fertilizer(i, big, cx)
                            } else {
                                this.show_store(Tab::Plots, big, cx)
                            }
                        })),
                )
            }
            Shelf::Shop(_) => {
                let crop = &CROPS[i];
                let locked = farm.level < crop.level;
                let n = farm.seeds[i];
                let summary = info
                    .child(
                        row().justify_start().child(crop.label).child(
                            div()
                                .px(px(5.))
                                .rounded_full()
                                .bg(rgb(theme::PRIMARY_SOFT))
                                .text_color(rgb(theme::PRIMARY_ACTIVE))
                                .text_size(px(10.))
                                .child(format!("有 ×{}", count(n))),
                        ),
                    )
                    .child(
                        spec.child(format!("{}h", crop.hours))
                            .child(farm_art("tool-seedbag.webp", 12.))
                            .child(crop.yield_n.to_string())
                            .child(farm_art("coin.webp", 12.))
                            .child(format!("卖{}", crop.sell)),
                    );
                let header = head.child(summary).when(n > 0 && !locked, |ui| {
                    ui.child(
                        pill("select-seed", 26., false)
                            .px(px(6.))
                            .child("选种")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.farm_ui.choose_seed(i);
                                this.show_store(Tab::Plots, big, cx)
                            })),
                    )
                });
                let mut buys = row().h(px(h));
                if locked {
                    buys = buys
                        .child(farm_art("redraw-lock.webp", 16.))
                        .child(format!("农场 Lv.{} 解锁", crop.level));
                } else {
                    for qty in [1usize, 5] {
                        let one = qty == 1;
                        buys = buys.child(
                            pill(("seed-buy", qty), h, one)
                                .w(px(if big {
                                    if one { 140. } else { 109. }
                                } else if one {
                                    127.
                                } else {
                                    94.
                                }))
                                .child(format!("买 ×{qty}"))
                                .when(one, |ui| {
                                    ui.child(farm_art("coin.webp", 14.))
                                        .child(crop.seed.to_string())
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.play_farm_with_wallet(cx, |s, _, coins| {
                                        s.farm.buy_seed(crop.key, qty as u32, coins)?;
                                        Ok(format!("{}种子 +{qty}", crop.label))
                                    });
                                    if this.save.as_ref().is_some_and(|s| s.farm.seeds[i] > n) {
                                        this.farm_ui.choose_seed(i);
                                    }
                                })),
                        );
                    }
                }
                card.child(header).child(buys)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn produce_and_fertilizer_shelves_are_complete_and_disjoint() {
        let fruit = Category::Fruit.items();
        let veg = Category::Vegetable.items();
        assert_eq!(CROPS.len(), 29);
        assert_eq!(fruit.len(), 13);
        assert_eq!(veg.len(), 16);
        let mut all = [fruit, veg].concat();
        all.sort_unstable();
        assert_eq!(all, (0..29).collect::<Vec<_>>());
        assert_eq!(Category::Fertilizer.items(), [0, 1, 2]);
        for i in all {
            let cat = Category::for_crop(i);
            assert!(matches!(cat, Category::Fruit | Category::Vegetable));
            let path = Shelf::Shop(cat).icon(i);
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../assets/extensions/farm")
                    .join(path)
                    .is_file()
            );
        }
    }

    #[test]
    fn barn_focus_follows_stock_after_sale() {
        let mut f = Farm::default();
        let ui = FarmUi {
            barn: 1,
            ..Default::default()
        };
        f.harvest[0] = 3;
        f.harvest[1] = 2;
        let focus = |f: &Farm| Shelf::Barn.current(&ui, &Shelf::Barn.items(f));
        assert_eq!(focus(&f), Some(1));
        let mut coins = 0;
        f.sell_stack(1, &mut coins).unwrap();
        assert_eq!(focus(&f), Some(0));
        f.sell_all(&mut coins);
        assert_eq!(focus(&f), None);
    }
}
