use super::*;

const SIX_HOURS: i64 = 6 * 3_600_000;

fn stock_value(f: &Farm) -> i64 {
    f.helper
        .stock
        .iter()
        .zip(CROPS)
        .map(|(n, c)| i64::from(*n) * c.sell)
        .sum()
}

fn target(f: &Farm, i: usize) -> Option<usize> {
    let key = f.plots[i]
        .as_ref()
        .map(|p| p.crop.as_str())
        .or(f.helper.targets[i].as_deref())?;
    CROPS.iter().position(|c| c.key == key)
}

impl PiggyPanel {
    pub(super) fn tool_cards(&self, farm: &Farm, big: bool, cx: &mut Context<Self>) -> AnyElement {
        let w = if big { 132. } else { 118. };
        let h = if big { 108. } else { 89. };
        let mut list = div()
            .size_full()
            .id("farm-tools")
            .flex()
            .flex_col()
            .gap(px(7.))
            .text_color(rgb(theme::TEXT))
            .text_size(px(12.))
            .overflow_y_scroll();
        for (r, tools) in TOOLS.chunks(2).enumerate() {
            let mut pair = row().gap(px(7.));
            for (col, &(key, name, action, cost)) in tools.iter().enumerate() {
                let i = r * 2 + col;
                let owned = farm.tools.iter().any(|k| k == key);
                let card = box_panel()
                    .w(px(w))
                    .h(px(h))
                    .bg(rgb(theme::BG))
                    .justify_center()
                    .gap(px(4.))
                    .items_center()
                    .child(
                        row()
                            .child(farm_art(
                                &format!("tool-{key}.webp"),
                                if big { 39. } else { 30. },
                            ))
                            .child(
                                div().flex().flex_col().child(name).child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(rgb(theme::TEXT_MUTED))
                                        .child(action),
                                ),
                            ),
                    )
                    .child(
                        pill(("tool-purchase", i), 28., !owned)
                            .w(px(w - 16.))
                            .when(owned, |b| b.child("已购 · 使用"))
                            .when(!owned, |b| {
                                b.child("购买")
                                    .child(farm_art("coin.webp", 14.))
                                    .child(cost.to_string())
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if owned {
                                    this.run_tool(i, big, cx)
                                } else {
                                    this.play_farm_with_wallet(cx, |s, _, coins| {
                                        s.farm.buy_tool(key, coins)?;
                                        Ok(format!("已购买{name}"))
                                    })
                                }
                            })),
                    );
                pair = pair.child(card);
            }
            list = list.child(pair);
        }
        let helper = &farm.helper;
        let tier = if helper.hired {
            usize::from(helper.level) + 1
        } else {
            0
        };
        let used = helper.used_ms.clamp(0, SIX_HOURS);
        let managed = farm.managed_plots();
        let mut header = row().justify_start().child(self.pig_portrait(33.)).child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .child(format!("农夫猪 · Lv.{tier}"))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(if let Some(&(_, capacity)) = HELPER_TIERS.get(tier) {
                            format!("托管 {managed} → {capacity} 块")
                        } else {
                            format!("托管 {managed} 块地")
                        }),
                ),
        );
        if let Some(&(cost, capacity)) = HELPER_TIERS.get(tier) {
            header = header.child(
                pill("hire-helper", 33., true)
                    .px(px(7.))
                    .child(if helper.hired { "升级" } else { "雇佣" })
                    .child(farm_art("coin.webp", 13.))
                    .child(cost.to_string())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.play_farm_with_wallet(cx, |s, now, coins| {
                            s.farm.hire_helper(coins, now)?;
                            Ok(format!("可托管 {capacity} 块地"))
                        })
                    })),
            );
        } else {
            header = header.child("已满级");
        }
        let mut panel = box_panel()
            .p(px(9.))
            .flex_none()
            .gap(px(6.))
            .child(header)
            .child(
                row()
                    .justify_between()
                    .child(format!("{}h{}m / 6h", used / 3_600_000, used / 60_000 % 60))
                    .child(row().child("产值").child(money(stock_value(farm)))),
            )
            .child(bar(used as f32 / SIX_HOURS as f32));
        if helper.hired {
            let n: u64 = helper.stock.iter().map(|n| u64::from(*n)).sum();
            panel = panel.child(
                pill("collect-helper", 29., n > 0)
                    .child(format!("收入仓库 · {n} 份"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.play_farm_action(cx, |s, now| {
                            Ok(format!("已入库 {} 份", s.farm.collect_helper(now)?))
                        })
                    })),
            );
        }
        list = list.child(panel);
        if managed > 0 {
            let seed = self.farm_ui.seed;
            list = list.child(
                row().justify_between().child("托管目标").child(
                    pill("helper-change", 28., false)
                        .px(px(8.))
                        .child(format!("选种 · {}", CROPS[seed].label))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.choose_seed(seed);
                            this.show_store(Tab::Seeds, big, cx);
                        })),
                ),
            );
            for pair in (0..managed).collect::<Vec<_>>().chunks(2) {
                let mut line = row().justify_start().gap(px(7.));
                for &i in pair {
                    let slot = target(farm, i);
                    let occupied = farm.plots[i].is_some();
                    let active = slot == Some(seed);
                    line = line.child(
                        pill(("farm-target", i), 34., false)
                            .w(px(w))
                            .child(format!("{}.", i + 1))
                            .when_some(slot, |b, k| {
                                b.child(farm_art(&format!("produce-{}.webp", CROPS[k].key), 19.))
                                    .child(CROPS[k].label)
                            })
                            .when(slot.is_none(), |b| b.child("设为").child(CROPS[seed].label))
                            .when(occupied, |b| b.cursor_default().bg(rgb(theme::BG_DISABLED)))
                            .when(!occupied, |b| {
                                b.child(if active { "×" } else { "↻" })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.play_farm_action(cx, |s, _| {
                                            let f = &mut s.farm;
                                            if i >= f.managed_plots() || f.plots[i].is_some() {
                                                return Err("地块已有作物".into());
                                            }
                                            f.helper.targets[i] =
                                                (!active).then(|| CROPS[seed].key.to_owned());
                                            Ok(if active {
                                                "已取消目标".to_owned()
                                            } else {
                                                format!("第 {} 块 · {}", i + 1, CROPS[seed].label)
                                            })
                                        })
                                    }))
                            }),
                    );
                }
                list = list.child(line);
            }
        }
        list.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_targets_and_value_follow_actual_crops() {
        let mut f = Farm::default();
        f.normalize();
        f.helper.targets[1] = Some("apple".into());
        assert_eq!(target(&f, 1), Some(1));
        f.plant(1, "radish", 0).unwrap();
        assert_eq!(target(&f, 1), Some(0));
        f.helper.stock[1] = 2;
        assert_eq!(stock_value(&f), CROPS[1].sell * 2);
    }
}
