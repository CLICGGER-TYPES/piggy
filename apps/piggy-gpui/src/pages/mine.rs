//! Native mine. Only presentation choices live here. The run, drops and
//! clocks belong to the save so changing tabs or closing the panel is free.
use super::game_ui::{card, note, row};
use crate::*;
use gpui::prelude::*;
use piggy_core::mine::{self, CellKind, MAX_DEPTH, MAX_STAMINA, Mine, STAMINA_REGEN_MS};

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Shaft,
    Bag,
    Gear,
    Lift,
}

#[derive(Default)]
pub(crate) struct MineUi {
    tab: Tab,
    restart: Option<u8>,
    bombing: bool,
}

impl MineUi {
    pub(crate) fn tab_index(&self) -> usize {
        self.tab as usize
    }
}

fn stamina_label(mine: &Mine, now: i64) -> String {
    let energy = mine.stamina_at(now);
    if energy == MAX_STAMINA {
        return format!("{energy} / {MAX_STAMINA}  已满");
    }
    let elapsed = now.saturating_sub(mine.stamina_at_ms).max(0);
    let secs = (STAMINA_REGEN_MS - elapsed % STAMINA_REGEN_MS + 999) / 1000;
    format!("{energy} / {MAX_STAMINA}  ·  {secs} 秒后 +1")
}

impl PiggyPanel {
    pub(crate) fn render_mine(&self, cx: &mut Context<Self>) -> PanelFrame {
        let frame = self.panel_frame(cx).header(app_header(
            "⛏️",
            "矿洞挖矿",
            Some(format!("{} 金币", self.view.coins).into()),
            cx.listener(Self::back_click),
        ));
        let Some(save) = &self.save else {
            return frame.child(empty_state("没有可用的存档"));
        };
        let mine = &save.mine;
        let now = now_ms();
        let mut tabs = segmented_control().flex_none();
        for (tab, id, label) in [
            (Tab::Shaft, "mine-shaft", "矿层"),
            (Tab::Bag, "mine-bag", "矿袋"),
            (Tab::Gear, "mine-gear", "装备"),
            (Tab::Lift, "mine-lift", "电梯"),
        ] {
            tabs = tabs.child(segment_button(id, label, tab == self.mine_ui.tab).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.mine_ui = MineUi {
                        tab,
                        ..Default::default()
                    };
                    this.resize_panel(window, cx);
                    cx.notify();
                }),
            ));
        }
        let body = match self.mine_ui.tab {
            Tab::Shaft => self.shaft(mine, cx),
            Tab::Bag => self.ore_bag(mine, cx),
            Tab::Gear => self.mine_gear(mine, now, cx),
            Tab::Lift => self.lift(mine, cx),
        };
        frame.child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(labelled_bar(
                    format!("第 {} 层 · 体力", mine.depth),
                    stamina_label(mine, now),
                    100. * f32::from(mine.stamina_at(now)) / f32::from(MAX_STAMINA),
                    MeterColor::Warning,
                ))
                .child(tabs)
                .child(body),
        )
    }

    fn shaft(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let mut board = div()
            .grid()
            .grid_cols(6)
            .gap(px(3.))
            .p(px(6.))
            .rounded(px(13.))
            .bg(rgb(0x76513b))
            .flex_none();
        for (index, cell) in mine.cells.iter().enumerate() {
            let reachable = mine.can_dig(index);
            let (surface, edge, glyph) = if cell.revealed {
                let glyph = match cell.kind {
                    CellKind::Ladder => Some("🪜"),
                    CellKind::Ore => Some("💎"),
                    CellKind::Chest => Some("🧰"),
                    CellKind::Fossil => Some("🦴"),
                    _ if index == 0 => Some("🐷"),
                    _ => None,
                };
                (0xf1dfbd, 0xdbbd93, glyph)
            } else if reachable {
                (0xffce84, 0xffe9a9, Some("🪨"))
            } else {
                (0x9b7459, 0x896047, None)
            };
            let tile = div()
                .id(("dig", index))
                .min_w_0()
                .h(px(31.))
                .flex()
                .justify_center()
                .items_center()
                .rounded(px(7.))
                .border_1()
                .border_color(rgb(edge))
                .bg(rgb(surface))
                .when_some(glyph, |tile, glyph| tile.child(emoji_span(glyph, 17.)))
                .when(
                    reachable && mine.remaining_hits(index) < mine.hits_needed(index),
                    |tile| {
                        tile.child(
                            div()
                                .text_size(px(10.))
                                .font_weight(FontWeight::BOLD)
                                .child(mine.remaining_hits(index).to_string()),
                        )
                    },
                )
                .when(!cell.revealed && !reachable, |tile| {
                    tile.child(div().rounded(px(2.)).w(px(10.)).h(px(3.)).bg(rgb(0xaf8769)))
                })
                .when(reachable, |tile| {
                    tile.cursor_pointer()
                        .hover(|s| s.bg(rgb(0xffefab)))
                        .active(|s| s.bg(rgb(0xf0b664)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let blast = std::mem::take(&mut this.mine_ui.bombing);
                            this.play_with_wallet(cx, |save, now, coins| {
                                if blast {
                                    save.mine.blast(index, now, coins)
                                } else {
                                    save.mine.dig(index, now, coins)
                                }
                            });
                        }))
                });
            board = board.child(tile);
        }
        let ladder = mine
            .cells
            .iter()
            .any(|c| c.revealed && c.kind == CellKind::Ladder);
        let footer = if mine.depth == MAX_DEPTH {
            note("已到最深处 · 可乘电梯重新出发")
        } else if ladder && !mine.can_descend() {
            note("找到梯子了！请在装备页升级矿镐再下层。")
        } else if ladder {
            row().child(note("找到梯子了！")).child(
                mini_button(
                    "mine-descend",
                    format!("下到第 {} 层", mine.depth + 1),
                    true,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.play_action(cx, |save, _| {
                        save.mine.descend()?;
                        Ok(format!("已进入第 {} 层", save.mine.depth))
                    });
                })),
            )
        } else {
            note("点亮色岩块向外挖，找到梯子后可下层。")
        };
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                row()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(px(12.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(mine.last_event.clone()),
                    )
                    .child(note(format!("矿袋 {} 金币", mine.bag_value()))),
            )
            .child(board)
            .when(mine.bombs > 0, |area| {
                area.child(
                    mini_button(
                        "aim-bomb",
                        if self.mine_ui.bombing {
                            "选择亮色岩块炸开周围 3 × 3 格 · 取消".to_owned()
                        } else {
                            format!("使用炸弹 · 剩余 {} 颗", mine.bombs)
                        },
                        self.mine_ui.bombing,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mine_ui.bombing = !this.mine_ui.bombing;
                        cx.notify();
                    })),
                )
            })
            .child(footer)
    }

    fn ore_bag(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let mut bag = card().child(
            row()
                .child(format!("总价值 {} 金币", mine.bag_value()))
                .when(!mine.ores.is_empty(), |row| {
                    row.child(
                        mini_button("mine-sell-all", "一键出售", true)
                            .on_click(cx.listener(|this, _, _, cx| this.sell_ore(None, cx))),
                    )
                }),
        );
        if mine.ores.is_empty() {
            bag = bag.child(empty_state("矿袋空空，去矿层挖几块矿石吧"));
        }
        for (index, ore) in mine.ores.iter().enumerate() {
            let key = ore.key.clone();
            bag = bag.child(
                row()
                    .py(px(3.))
                    .child(
                        div()
                            .child(format!("{} × {}", mine::ore_label(&key), ore.amount))
                            .child(note(format!("每块 {} 金币", ore.price))),
                    )
                    .child(mini_button(("sell-ore", index), "出售", false).on_click(
                        cx.listener(move |this, _, _, cx| this.sell_ore(Some(&key), cx)),
                    )),
            );
        }
        bag = bag.child(note(format!(
            "挥镐 {} 次 · 采矿 {} 块 · 最深 {} 层",
            mine.digs, mine.ore_count, mine.deepest
        )));
        if !mine.fossils.is_empty() {
            bag = bag.child(icon_label("🦴", "化石收藏", 15.));
            for fossil in &mine.fossils {
                bag = bag.child(key_value_row(
                    mine::fossil_label(&fossil.key),
                    format!("× {}", fossil.amount),
                ));
            }
        }
        bag
    }

    fn sell_ore(&mut self, key: Option<&str>, cx: &mut Context<Self>) {
        self.play_with_wallet(cx, |save, _, coins| {
            let income = save.mine.sell(key);
            if income == 0 {
                return Err("没有可出售的矿石".into());
            }
            *coins = coins.checked_add(income).ok_or("金币已达上限")?;
            Ok(format!("出售矿石，获得 {income} 金币"))
        });
    }

    fn lift(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let mut lift = card()
            .child(
                row()
                    .child(icon_label("🛗", "矿井电梯", 14.))
                    .child(note(format!("最深第 {} 层", mine.deepest))),
            )
            .child(note(
                "可从抵达过的站点开启新一趟探险。矿袋和装备保留，岩层会重新生成。",
            ));
        let unlocked = mine.checkpoints();
        for floor in mine::CHECKPOINTS {
            lift = lift.child(
                row()
                    .child(format!("第 {floor} 层"))
                    .when(!unlocked.contains(&floor), |row| {
                        row.child(note("尚未抵达"))
                    })
                    .when(unlocked.contains(&floor), |row| {
                        row.child(
                            mini_button(("restart-mine", usize::from(floor)), "从这里出发", false)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.mine_ui.restart = Some(floor);
                                    cx.notify();
                                })),
                        )
                    }),
            );
        }
        if let Some(start) = self.mine_ui.restart {
            lift =
                lift.child(format!("放弃本层进度，从第 {start} 层重新开始？"))
                    .child(
                        row()
                            .child(mini_button("keep-run", "取消", false).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.mine_ui.restart = None;
                                    cx.notify();
                                },
                            )))
                            .child(mini_button("restart-run", "重新开始", true).on_click(
                                cx.listener(move |this, _, window, cx| {
                                    this.play_action(cx, |save, _| {
                                        save.mine.new_run(start)?;
                                        Ok(format!("从第 {start} 层重新出发"))
                                    });
                                    this.mine_ui = MineUi::default();
                                    this.resize_panel(window, cx);
                                }),
                            )),
                    );
        }
        lift
    }
}

impl PiggyPanel {
    fn mine_gear(&self, mine: &Mine, now: i64, cx: &mut Context<Self>) -> Div {
        let mut preview = mine.clone();
        preview.settle_helper(now);
        let helper = &preview.helper;
        let mut gear = card()
            .child(
                row()
                    .child(icon_label("⛏️", format!("矿镐 Lv.{}", mine.pickaxe), 15.))
                    .child(self.mine_upgrade(mine, "pickaxe", cx)),
            )
            .child(note(
                "升到 2、3、4 级可进入第 6、11、16 层。最高级能一次敲开岩块。",
            ));
        if !helper.hired {
            return gear
                .child(
                    row()
                        .mt(px(6.))
                        .child(icon_label("🐷", "雇小矿工猪", 15.))
                        .child(self.mine_upgrade(mine, "helper-hire", cx)),
                )
                .child(note(
                    "离线也会挖矿。矿车最多积攒 6 小时的产出，收取后继续工作。",
                ));
        }
        let count: u64 = helper.stock.iter().map(|ore| u64::from(ore.amount)).sum();
        gear = gear
            .child(
                row()
                    .mt(px(6.))
                    .child(icon_label(
                        "🐷",
                        format!("矿工猪 · 第 {} 层", helper.floor),
                        15.,
                    ))
                    .child(
                        mini_button("collect-mine", format!("收取 {count} 块"), count > 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.play_action(cx, |save, now| {
                                    save.mine.settle_helper(now);
                                    let count = save.mine.collect_helper();
                                    if count == 0 {
                                        return Err("矿车里还没有矿石".into());
                                    }
                                    Ok(format!("{count} 块矿石已放入矿袋"))
                                });
                            })),
                    ),
            )
            .child(labelled_bar(
                "矿车",
                format!("{} / 360 分钟", helper.used_ms / 60_000),
                helper.used_ms as f32 / 216_000.,
                MeterColor::Clean,
            ));
        let mut floors = row().child(note("工作层"));
        for floor in preview.helper_stops() {
            floors = floors.child(
                mini_button(
                    ("helper-floor", usize::from(floor)),
                    floor.to_string(),
                    floor == helper.floor,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.play_action(cx, |save, now| {
                        save.mine.settle_helper(now);
                        save.mine.set_helper_floor(floor)?;
                        Ok(format!("矿工猪已前往第 {floor} 层"))
                    });
                })),
            );
        }
        gear.child(floors)
            .child(
                row()
                    .child(format!("矿车 Lv.{}", helper.cart))
                    .child(self.mine_upgrade(mine, "helper-cart", cx)),
            )
            .child(note("矿车加快采集速度。"))
            .child(
                row()
                    .child(format!("头灯 Lv.{}", helper.lamp))
                    .child(self.mine_upgrade(mine, "helper-lamp", cx)),
            )
            .child(note("头灯可让矿工猪前往更深的电梯站。"))
    }

    fn mine_upgrade(&self, mine: &Mine, kind: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let Some(cost) = mine.upgrade_cost(kind) else {
            return note("已满级").into_any_element();
        };
        mini_button(kind, format!("{cost} 金币"), self.view.coins >= cost)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.play_with_wallet(cx, |save, now, coins| {
                    save.mine.settle_helper(now);
                    let message = save.mine.upgrade(kind, coins)?;
                    save.mine.settle_helper(now);
                    Ok(message)
                });
            }))
            .into_any_element()
    }
}
