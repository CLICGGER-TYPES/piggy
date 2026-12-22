use super::*;
use mine::{BOMB_CAP, BOMB_PRICE, CHECKPOINTS, FOSSILS, OreStack};
use std::sync::{Arc, OnceLock};

fn mineral_name(key: &str) -> String {
    let label = mine::ore_label(key);
    if matches!(key, "coal" | "iron" | "copper" | "silver" | "gold") {
        format!("{label}矿")
    } else {
        label.into()
    }
}

pub(super) fn selected<'a>(mine: &'a Mine, key: Option<&str>) -> Option<&'a OreStack> {
    mine.ores
        .iter()
        .find(|o| Some(o.key.as_str()) == key)
        .or_else(|| mine.ores.first())
}

pub(super) fn duplicates(mine: &Mine) -> i64 {
    mine.fossils
        .iter()
        .map(|f| i64::from(f.amount.saturating_sub(1)) * mine::fossil_unit_price(&f.key))
        .sum()
}

fn fossil_count(mine: &Mine, key: &str) -> u32 {
    mine.fossils
        .iter()
        .find(|f| f.key == key)
        .map_or(0, |f| f.amount)
}

// RenderImage stores BGRA. Preserve only the alpha channel of each original
// specimen so the locked catalog reveals its outline but none of its colors.
pub(super) fn silhouette(index: usize) -> Option<Arc<gpui::RenderImage>> {
    static CACHE: [OnceLock<Option<Arc<gpui::RenderImage>>>; FOSSILS.len()] =
        [const { OnceLock::new() }; FOSSILS.len()];
    CACHE[index]
        .get_or_init(|| {
            let (key, _) = FOSSILS[index];
            let image = crate::pages::ext_art::load(&format!("mine/fossil-{key}.webp"))?;
            let size = image.size(0);
            let mut bytes = image.as_bytes(0)?.to_vec();
            for pixel in bytes.chunks_exact_mut(4) {
                pixel[..3].copy_from_slice(&[0x2b, 0x3b, 0x4e]);
            }
            let rgba =
                image::RgbaImage::from_raw(size.width.0 as u32, size.height.0 as u32, bytes)?;
            Some(Arc::new(gpui::RenderImage::new(vec![image::Frame::new(
                rgba,
            )])))
        })
        .clone()
}

impl PiggyPanel {
    pub(super) fn mine_drawer(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let drawer = self.mine_ui.drawer;
        let mut header = line()
            .h(px(28.))
            .flex_none()
            .child(mine_art(drawer.icon(), 20.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_size(px(15.))
                    .child(drawer.name()),
            );
        header = header
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(PRIMARY_ACTIVE))
                    .child(self.mine_ui.message.clone().unwrap_or_default()),
            )
            .child(
                button("mine-close", false)
                    .h(px(26.))
                    .child("× 返回")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mine_ui.open(MineDrawer::None);
                        cx.notify();
                    })),
            );
        let body = match drawer {
            MineDrawer::Bag => self.mine_bag(mine, cx),
            MineDrawer::Gear => self.mine_gear(mine, cx),
            MineDrawer::Lift => self.mine_lift(mine, cx),
            MineDrawer::Album => self.mine_album(mine),
            MineDrawer::None => unreachable!(),
        };
        card()
            .flex_1()
            .min_h_0()
            .border_color(rgb(0xd0c1a6))
            .child(header)
            .child(body)
    }

    fn sell_minerals(&mut self, key: Option<&str>, fossils: bool, cx: &mut Context<Self>) {
        self.mine_action(cx, |mine, _, coins| {
            let amount = if fossils {
                mine.sell_excess_fossils()
            } else {
                mine.sell(key)
            };
            *coins = coins.saturating_add(amount);
            Ok(format!("售出 +{amount} 金币"))
        });
    }

    fn mine_bag(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let active = selected(mine, self.mine_ui.selected_ore.as_deref());
        let mut shelf = column()
            .id("mine-bag-scroll")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll();
        if active.is_none() {
            shelf = shelf
                .justify_center()
                .items_center()
                .child(mine_art("ui-bag.webp", 76.))
                .child(div().text_color(rgb(TEXT_MUTED)).child("矿袋空空"));
        }
        for (row, chunk) in mine.ores.chunks(3).enumerate() {
            let mut cards = div()
                .grid()
                .grid_cols(3)
                .grid_rows(1)
                .gap(px(7.))
                .h(px(96.))
                .flex_none();
            for (col, ore) in chunk.iter().enumerate() {
                let key = ore.key.clone();
                let focus = active.is_some_and(|o| o.key == key);
                cards = cards.child(
                    card()
                        .id(("mine-ore", row * 3 + col))
                        .relative()
                        .p(px(3.))
                        .gap(px(2.))
                        .rounded(px(12.))
                        .cursor_pointer()
                        .items_center()
                        .justify_center()
                        .when(focus, |v| {
                            v.bg(rgb(PRIMARY_SOFT)).border_color(rgb(PRIMARY))
                        })
                        .hover(|s| s.border_color(rgb(PRIMARY)))
                        .child(mine_art(&format!("ore-{key}.webp"), 43.))
                        .child(mineral_name(&key))
                        .child(
                            chip(GOLD_BG, GOLD_BG)
                                .h(px(18.))
                                .child(mine_art("coin.webp", 13.))
                                .child(ore.price.to_string()),
                        )
                        .child(
                            chip(SAND, BORDER)
                                .absolute()
                                .right(px(4.))
                                .top(px(3.))
                                .px(px(4.))
                                .h(px(16.))
                                .text_size(px(10.))
                                .child(format!("×{}", ore.amount)),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.mine_ui.selected_ore = Some(key.clone());
                            this.mine_ui.message = None;
                            cx.notify();
                        })),
                );
            }
            shelf = shelf.child(cards);
        }
        let mut focus = card().bg(rgb(SAND)).flex_none();
        if let Some(ore) = active {
            let key = ore.key.clone();
            focus =
                focus.child(
                    line()
                        .child(mine_art(&format!("ore-{key}.webp"), 36.))
                        .child(
                            column()
                                .gap(px(1.))
                                .flex_1()
                                .child(format!("{} ×{}", mineral_name(&key), ore.amount))
                                .child(div().text_color(rgb(TEXT_MUTED)).child(format!(
                                    "{} 金币/块 · 共 {}",
                                    ore.price,
                                    ore.price * i64::from(ore.amount)
                                ))),
                        )
                        .child(button("mine-sell-item", false).child("卖此项").on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.sell_minerals(Some(&key), false, cx)
                            }),
                        )),
                );
        }
        let total = mine.bag_value();
        let excess = duplicates(mine);
        let mut sales = line();
        sales = if total > 0 {
            sales.child(
                button("mine-sell-all", true)
                    .flex_1()
                    .child(format!("全卖矿石 +{total}"))
                    .on_click(cx.listener(|this, _, _, cx| this.sell_minerals(None, false, cx))),
            )
        } else {
            sales.child(disabled("全卖矿石").flex_1())
        };
        sales = if excess > 0 {
            sales.child(
                button("mine-sell-extra", false)
                    .bg(rgb(GOLD))
                    .border_color(rgb(GOLD_EDGE))
                    .child(format!("卖多余化石 +{excess}"))
                    .on_click(cx.listener(|this, _, _, cx| this.sell_minerals(None, true, cx))),
            )
        } else {
            sales.child(disabled("无多余化石"))
        };
        column()
            .flex_1()
            .min_h_0()
            .child(shelf)
            .child(focus.child(sales))
    }

    fn mine_album(&self, mine: &Mine) -> Div {
        let count = FOSSILS
            .iter()
            .filter(|(key, _)| fossil_count(mine, key) > 0)
            .count();
        let mut grid = div()
            .grid()
            .grid_cols(3)
            .grid_rows(4)
            .gap(px(6.))
            .flex_1()
            .min_h_0();
        for (i, (key, floor)) in FOSSILS.iter().enumerate() {
            let amount = fossil_count(mine, key);
            let art = if amount > 0 {
                mine_art(&format!("fossil-{key}.webp"), 53.)
            } else if let Some(image) = silhouette(i) {
                gpui::img(image)
                    .size(px(53.))
                    .object_fit(gpui::ObjectFit::Contain)
                    .into_any_element()
            } else {
                div().child("？").into_any_element()
            };
            grid = grid.child(
                card()
                    .gap(px(3.))
                    .p(px(3.))
                    .items_center()
                    .justify_center()
                    .when(amount == 0, |v| v.bg(rgb(SAND)))
                    .child(art)
                    .child(if amount > 0 {
                        mine::fossil_label(key)
                    } else {
                        "未发现"
                    })
                    .child(div().text_color(rgb(TEXT_MUTED)).child(if amount > 0 {
                        format!("×{amount} · B{floor}F 起")
                    } else {
                        format!("B{floor}F 起")
                    })),
            );
        }
        column()
            .flex_1()
            .min_h_0()
            .child(
                line()
                    .child(format!("化石 {count}/{}", FOSSILS.len()))
                    .child(meter(count as f32 / FOSSILS.len() as f32, PRIMARY)),
            )
            .child(grid)
    }

    fn mine_lift(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let unlocked = mine.checkpoints();
        let mut stations = column().flex_1().min_h_0();
        for floor in CHECKPOINTS {
            let active = self.mine_ui.restart == Some(floor);
            let available = unlocked.contains(&floor);
            let mut station = card().flex_1().justify_center().when(active, |v| {
                v.bg(rgb(PRIMARY_SOFT)).border_color(rgb(PRIMARY))
            });
            let mut destination = line().child(mine_art("tool-lift.webp", 35.)).child(
                div()
                    .flex_1()
                    .text_size(px(14.))
                    .child(format!("B{floor}F — B{}F", floor + 4)),
            );
            if available {
                destination = destination.child(
                    button(("mine-lift", floor as usize), false)
                        .child("从此层出发")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.mine_ui.restart = Some(floor);
                            cx.notify();
                        })),
                );
            } else {
                destination = destination.child(disabled(format!(
                    "到达 B{floor}F · 镐 Lv.{}",
                    mine::pickaxe_for(floor)
                )));
            }
            station = station.child(destination);
            if active && available {
                station = station.child(
                    line()
                        .child(div().flex_1().child("重置当前棋盘？"))
                        .child(
                            button("mine-keep", false)
                                .child("取消")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.mine_ui.restart = None;
                                    cx.notify();
                                })),
                        )
                        .child(button("mine-restart", true).child("确认出发").on_click(
                            cx.listener(move |this, _, _, cx| {
                                if this.mine_action(cx, |mine, _, _| {
                                    mine.new_run(floor)?;
                                    Ok(mine.last_event.clone())
                                }) {
                                    this.mine_ui.open(MineDrawer::None);
                                }
                            }),
                        )),
                );
            }
            stations = stations.child(station);
        }
        stations
    }

    fn mine_upgrade(&self, mine: &Mine, kind: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let Some(cost) = mine.upgrade_cost(kind) else {
            return disabled(if !mine.helper.hired && kind.starts_with("helper-") {
                "先雇佣矿工猪"
            } else {
                "已满级"
            })
            .into_any_element();
        };
        let action = if kind == "helper-hire" {
            "雇佣"
        } else {
            "升级"
        };
        button(kind, self.view.coins >= cost)
            .child(mine_art("coin.webp", 14.))
            .child(format!("{action} {cost}"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.mine_action(cx, |mine, now, coins| {
                    let message = mine.upgrade(kind, coins)?;
                    mine.settle_helper(now);
                    Ok(message)
                });
            }))
            .into_any_element()
    }

    fn mine_gear(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let h = &mine.helper;
        let mut grid = div().grid().grid_cols(2).grid_rows(2).gap(px(8.)).flex_1();
        for (kind, label, art) in [
            (
                "pickaxe",
                format!("铁镐 Lv.{}", mine.pickaxe),
                mine_art(pick_icon(mine.pickaxe), 45.),
            ),
            (
                "helper-hire",
                "小矿工猪".into(),
                self.pig_portrait(45.).into_any_element(),
            ),
            (
                "helper-cart",
                format!("矿车 Lv.{} · +{}%", h.cart, h.cart * 5),
                mine_art("tool-cart.webp", 45.),
            ),
            (
                "helper-lamp",
                format!("矿灯 Lv.{} · B{}F", h.lamp, h.lamp * 5 + 1),
                mine_art("tool-lamp.webp", 45.),
            ),
        ] {
            let mut upgrade = card()
                .gap(px(6.))
                .items_center()
                .justify_center()
                .child(art)
                .child(label);
            upgrade = if kind == "helper-hire" && h.hired {
                upgrade.child(chip(PRIMARY_SOFT, PRIMARY).child(format!(
                    "驻扎 B{}–{}F",
                    h.floor,
                    h.floor + 4
                )))
            } else {
                upgrade.child(self.mine_upgrade(mine, kind, cx))
            };
            grid = grid.child(upgrade);
        }
        let stops = mine.helper_stops();
        let mut floors = line();
        for floor in CHECKPOINTS {
            let label = format!("B{floor}F");
            floors = if h.hired && stops.contains(&floor) {
                floors.child(
                    button(("mine-stop", floor as usize), false)
                        .flex_1()
                        .when(h.floor == floor, |v| {
                            v.bg(rgb(PRIMARY_SOFT)).border_color(rgb(PRIMARY))
                        })
                        .child(label)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.mine_action(cx, |mine, _, _| {
                                mine.set_helper_floor(floor)?;
                                Ok(format!("矿工猪驻扎 B{floor}F"))
                            });
                        })),
                )
            } else {
                floors.child(disabled(label).flex_1())
            };
        }
        let mut supply = line().child(mine_art("tool-bomb.webp", 32.)).child(
            div()
                .flex_1()
                .child(format!("炸弹 {}/{}", mine.bombs, BOMB_CAP)),
        );
        supply = if mine.bombs < BOMB_CAP {
            supply.child(
                button("mine-buy-bomb", true)
                    .child(format!("买 1 颗 · {BOMB_PRICE} 金币"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mine_action(cx, |mine, _, coins| {
                            mine.buy_bomb(coins)?;
                            Ok(format!("炸弹 +1 · 现有 {} 颗", mine.bombs))
                        });
                    })),
            )
        } else {
            supply.child(disabled("已满"))
        };
        column()
            .flex_1()
            .min_h_0()
            .child(grid)
            .child(card().child("驻扎层").child(floors))
            .child(card().child(supply))
    }
}
