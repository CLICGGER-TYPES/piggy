use super::*;

impl PiggyPanel {
    pub(super) fn ore_bag(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let fossils = self.mine_ui.bag_shelf == BagShelf::Fossils;
        let mut bag =
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .text_size(px(12.))
                .text_color(rgb(0x603819))
                .child(
                    row()
                        .child(
                            mini_button("mine-gear-tab", "装备", false).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.mine_ui.drawer = MineDrawer::Gear;
                                    cx.notify();
                                },
                            )),
                        )
                        .child(mini_button("mine-tab-ores", "矿石", !fossils).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.mine_ui.bag_shelf = BagShelf::Ores;
                                cx.notify();
                            }),
                        ))
                        .child(
                            mini_button("mine-tab-fossils", "化石图鉴", fossils).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.mine_ui.bag_shelf = BagShelf::Fossils;
                                    cx.notify();
                                }),
                            ),
                        ),
                );
        if fossils {
            let sale = mine
                .fossils
                .iter()
                .map(|f| {
                    u64::from(f.amount.saturating_sub(1)) * mine::fossil_unit_price(&f.key) as u64
                })
                .sum::<u64>();
            bag = bag.child(row().child(note("每种保留一件")).when(sale > 0, |row| {
                row.child(
                    mini_button("mine-sell-fossils", format!("出售多余 · {sale}"), true)
                        .on_click(cx.listener(|this, _, _, cx| this.sell_excess_fossils(cx))),
                )
            }));
            if mine.fossils.is_empty() {
                bag = bag.child(empty_state("还没有化石，继续向下挖掘探索图鉴。"));
            }
            for fossil in &mine.fossils {
                bag = bag.child(
                    row()
                        .child(mine_art(&format!("fossil-{}.webp", fossil.key), 28.))
                        .child(key_value_row(
                            mine::fossil_label(&fossil.key),
                            format!(
                                "× {} · 多余每件 {} 金币",
                                fossil.amount,
                                mine::fossil_unit_price(&fossil.key)
                            ),
                        )),
                );
            }
        } else {
            bag = bag.child(
                row()
                    .child(format!("总价值 {} 金币", mine.bag_value()))
                    .when(mine.bag_value() > 0, |row| {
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
                        .h(px(30.))
                        .flex_none()
                        .child(mine_art(&format!("ore-{key}.webp"), 28.))
                        .child(format!("{} ×{}", mine::ore_label(&key), ore.amount))
                        .child(note(format!("单价 {}", ore.price)))
                        .child(mini_button(("sell-ore", index), "出售", false).on_click(
                            cx.listener(move |this, _, _, cx| this.sell_ore(Some(&key), cx)),
                        )),
                );
            }
        }
        bag.child(note(format!(
            "挥镐 {} 次 · 采矿 {} 块 · 最深 {} 层",
            mine.digs, mine.ore_count, mine.deepest
        )))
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

    fn sell_excess_fossils(&mut self, cx: &mut Context<Self>) {
        self.play_with_wallet(cx, |save, _, coins| {
            let income = save.mine.sell_excess_fossils();
            if income == 0 {
                return Err("没有多余化石可出售".into());
            }
            *coins = coins.checked_add(income).ok_or("金币已达上限")?;
            Ok(format!("售出多余化石，获得 {income} 金币；图鉴各保留一件"))
        });
    }

    pub(super) fn lift(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let mut lift = card()
            .child(
                row()
                    .child(
                        row()
                            .child(mine_art("tool-lift.webp", 22.))
                            .child("矿井电梯"),
                    )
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
    pub(super) fn mine_gear(&self, mine: &Mine, now: i64, cx: &mut Context<Self>) -> Div {
        let mut preview = mine.clone();
        preview.settle_helper(now);
        let helper = &preview.helper;
        let mut gear = card()
            .child(
                row()
                    .child(
                        row()
                            .child(mine_art(pick_icon(mine.pickaxe), 23.))
                            .child(format!("镐 Lv.{}", mine.pickaxe)),
                    )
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
                        .child(row().child(self.pig_portrait(24.)).child("雇小矿工猪"))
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
                    .child(mine_art("tool-cart.webp", 25.))
                    .child(format!("矿车 Lv.{}", helper.cart))
                    .child(self.mine_upgrade(mine, "helper-cart", cx)),
            )
            .child(note("矿车加快采集速度。"))
            .child(
                row()
                    .child(mine_art("tool-lamp.webp", 25.))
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
