//! Use the same settled projection for the plot grid and all shop tabs.
use super::game_ui::{card, note, row};
use crate::*;
use gpui::prelude::*;
use piggy_core::farm::{
    CROPS, FERTILIZERS, Farm, HELPER_TIERS, PLOT_PRICE, PestKind, TOOLS, raining,
};

#[derive(Clone, Copy, Default, PartialEq)]
enum Tab {
    #[default]
    Plots,
    Seeds,
    Barn,
    Tools,
}

#[derive(Default)]
pub(crate) struct FarmUi {
    tab: Tab,
    seed: usize,
    fertilizing: Option<usize>,
}

impl FarmUi {
    pub(crate) fn tab_index(&self) -> usize {
        self.tab as usize
    }
}

fn countdown(ms: i64) -> String {
    let seconds = (ms.max(0) as u64).div_ceil(1000);
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

impl PiggyPanel {
    pub(crate) fn render_farm(&self, cx: &mut Context<Self>) -> PanelFrame {
        let frame = self.panel_frame(cx).header(app_header(
            "🌾",
            "小农场",
            Some(format!("{} 金币", self.view.coins).into()),
            cx.listener(Self::back_click),
        ));
        let Some(save) = &self.save else {
            return frame.child(empty_state("没有可用的存档"));
        };
        let now = now_ms();
        let mut farm = save.farm.clone();
        farm.settle_helper(now);
        let mut tabs = segmented_control().flex_none();
        for (tab, id, label) in [
            (Tab::Plots, "plots", "田地"),
            (Tab::Seeds, "seeds", "种子铺"),
            (Tab::Barn, "barn", "仓库"),
            (Tab::Tools, "tools", "农具"),
        ] {
            tabs = tabs.child(segment_button(id, label, self.farm_ui.tab == tab).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.farm_ui.tab = tab;
                    this.farm_ui.fertilizing = None;
                    this.resize_panel(window, cx);
                    cx.notify();
                }),
            ));
        }
        let content = match self.farm_ui.tab {
            Tab::Plots => self.fields(&farm, now, cx),
            Tab::Seeds => self.seed_store(&farm, cx),
            Tab::Barn => self.barn(&farm, cx),
            Tab::Tools => self.farm_tools(&farm, cx),
        };
        let goal = u64::from(farm.level) * 100;
        frame.child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(7.))
                .child(labelled_bar(
                    format!("农场 Lv.{}", farm.level),
                    format!("{} / {goal} 经验", farm.exp),
                    100. * farm.exp as f32 / goal as f32,
                    MeterColor::Health,
                ))
                .child(tabs)
                .child(content),
        )
    }

    fn fields(&self, farm: &Farm, now: i64, cx: &mut Context<Self>) -> Div {
        let seed = &CROPS[self.farm_ui.seed];
        let mut fields = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                row()
                    .child(icon_label(
                        if raining(now) { "🌧️" } else { "☀️" },
                        farm.summary(now),
                        14.,
                    ))
                    .child(note(format!("已开垦 {} / 18", farm.unlocked))),
            )
            .child(
                row()
                    .child(icon_label(
                        seed.emoji,
                        format!("{}种子 ×{}", seed.label, farm.seeds[self.farm_ui.seed]),
                        14.,
                    ))
                    .child(
                        mini_button("choose-seed", "换种子", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.farm_ui.tab = Tab::Seeds;
                                cx.notify();
                            },
                        )),
                    ),
            );
        if !farm.tools.is_empty() {
            let mut quick = div().grid().grid_cols(2).gap(px(5.));
            for (key, _, action, _) in TOOLS {
                if !farm.tools.iter().any(|owned| owned == key) {
                    continue;
                }
                quick = quick.child(mini_button(key, action, false).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.play_action(cx, |save, now| {
                            let n = match key {
                                "planter" => save.farm.batch_plant(seed.key, now)?,
                                "sprayer" => save.farm.batch_water(now)?,
                                "sickle" => save.farm.batch_harvest(now)?,
                                _ => save.farm.batch_clear(false)?,
                            };
                            Ok(format!("{action} · {n} 块地"))
                        });
                    },
                )));
            }
            fields = fields.child(quick);
        }
        let mut plots = div().flex_none().grid().grid_cols(3).gap(px(5.));
        for i in 0..18 {
            let view = farm.view(i, now);
            let locked = i >= farm.unlocked;
            let ready = view.as_ref().is_some_and(|v| v.ripe);
            let withered = view.as_ref().is_some_and(|v| v.withered);
            let care = view
                .as_ref()
                .is_some_and(|v| !v.pests.is_empty() && !v.ripe);
            let planted = farm.plots[i]
                .as_ref()
                .and_then(|p| CROPS.iter().find(|crop| crop.key == p.crop));
            let (glyph, label, detail, prompt, progress) = if locked {
                (
                    "🔒",
                    "荒地",
                    format!("{PLOT_PRICE} 金币"),
                    if i == farm.unlocked {
                        "开垦"
                    } else {
                        "待解锁"
                    },
                    0.,
                )
            } else if let (Some(c), Some(v)) = (planted, view.as_ref()) {
                let progress =
                    (1. - v.remaining_ms as f32 / (c.hours * 3_600_000) as f32).clamp(0., 1.);
                let stage = if withered {
                    "清理枯株"
                } else if ready {
                    "可收获"
                } else if v.pests.contains(&PestKind::Dry) {
                    "浇水"
                } else if care {
                    "除草驱虫"
                } else {
                    "湿润 · 施肥"
                };
                let detail = if withered {
                    "已收完".into()
                } else if ready {
                    format!("产量 ×{}", v.yield_n)
                } else {
                    countdown(v.remaining_ms)
                };
                (
                    if withered { "🥀" } else { c.emoji },
                    c.label,
                    detail,
                    stage,
                    progress,
                )
            } else {
                ("🌱", "空地", format!("第 {} 块", i + 1), "播种", 0.)
            };
            let enabled = i <= farm.unlocked;
            let bg = if locked {
                theme::BG_DISABLED
            } else if ready {
                0xffea9f
            } else if care {
                0xffe0c1
            } else if planted.is_some() {
                0xe5f0d8
            } else {
                0xf7e9cf
            };
            let tile = div()
                .id(("plot", i))
                .min_w_0()
                .flex()
                .flex_col()
                .items_center()
                .py(px(6.))
                .gap(px(2.))
                .rounded(px(12.))
                .bg(rgb(bg))
                .border_1()
                .border_color(rgb(if ready { 0xd89e38 } else { theme::BORDER_LIGHT }))
                .text_size(px(11.))
                .text_color(rgb(theme::TEXT))
                .child(emoji_span(glyph, 19.))
                .child(div().font_weight(FontWeight::BOLD).child(label))
                .child(note(detail))
                .child(
                    div()
                        .w(px(53.))
                        .h(px(4.))
                        .rounded(px(2.))
                        .bg(rgb(0xded2b8))
                        .child(
                            div()
                                .h_full()
                                .w(px(53. * progress))
                                .rounded(px(2.))
                                .bg(rgb(if ready { 0xd69225 } else { 0x7aae67 })),
                        ),
                )
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(if ready { 0x955519 } else { 0x466842 }))
                        .child(prompt),
                )
                .when(!enabled, |tile| tile.opacity(0.65))
                .when(enabled, |tile| {
                    tile.cursor_pointer()
                        .hover(|s| s.border_color(rgb(theme::PRIMARY)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.fertilizing = None;
                            if locked {
                                this.play_with_wallet(cx, |save, _, coins| {
                                    if save.farm.unlocked != i {
                                        return Err("请按顺序开垦".into());
                                    }
                                    save.farm.unlock_plot(coins)?;
                                    Ok(format!("第 {} 块地已开垦", i + 1))
                                });
                            } else if planted.is_some() && !withered && !ready && !care {
                                this.farm_ui.fertilizing = Some(i);
                                this.reset_scroll();
                                cx.notify();
                            } else {
                                this.play_action(cx, |save, at| {
                                    let farm = &mut save.farm;
                                    if withered {
                                        farm.clear_plot(i, false)?;
                                        Ok("已清理枯株".into())
                                    } else if ready {
                                        let (_, n) = farm.harvest_plot(i, at)?;
                                        Ok(format!("{label} ×{n} 已入仓"))
                                    } else if care {
                                        let n = farm.care_plot(i, at, None)?;
                                        Ok(format!("照料完成，经验 +{}", n * 2))
                                    } else {
                                        farm.plant(i, seed.key, at)?;
                                        Ok(format!("播下了{}", seed.label))
                                    }
                                });
                            }
                        }))
                });
            plots = plots.child(tile);
        }
        if let Some(i) = self.farm_ui.fertilizing {
            let mut editor = card().child(row().child(format!("第 {} 块地 · 施肥", i + 1)).child(
                mini_button("cancel-feed-crop", "收起", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.farm_ui.fertilizing = None;
                        cx.notify();
                    },
                )),
            ));
            for (grade, (label, cost, ms)) in FERTILIZERS.into_iter().enumerate() {
                editor = editor.child(
                    row()
                        .child(format!("{label} · 加快 {} 小时", ms as f64 / 3_600_000.))
                        .child(
                            mini_button(
                                ("fertilize", grade),
                                format!("{cost} 金币"),
                                self.view.coins >= cost,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.farm_ui.fertilizing = None;
                                    this.play_with_wallet(cx, |save, at, coins| {
                                        save.farm.fertilize(i, grade, at, coins)
                                    });
                                },
                            )),
                        ),
                );
            }
            fields = fields.child(editor);
        }
        fields.child(plots)
    }

    fn seed_store(&self, farm: &Farm, cx: &mut Context<Self>) -> Div {
        let mut list = div().flex_none().flex().flex_col().gap(px(6.));
        let mut crops: Vec<_> = CROPS.iter().enumerate().collect();
        crops.sort_by_key(|(_, crop)| crop.level);
        for (index, crop) in crops {
            let owned = farm.seeds[index];
            let mut item = card()
                .child(
                    row()
                        .child(icon_label(crop.emoji, crop.label, 15.))
                        .child(note(format!("每粒 {} 金币 · 余 {owned}", crop.seed))),
                )
                .child(note(format!(
                    "{} 小时 × {} 季 · 每个卖 {} 金币 · 经验 +{}",
                    crop.hours, crop.seasons, crop.sell, crop.exp
                )));
            if crop.level > farm.level {
                item = item
                    .child(note(format!("农场 Lv.{} 解锁", crop.level)))
                    .opacity(0.72);
            } else {
                let mut buy = row().child(
                    mini_button(("plant-this", index), "选种", self.farm_ui.seed == index)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.seed = index;
                            this.farm_ui.tab = Tab::Plots;
                            this.farm_ui.fertilizing = None;
                            cx.notify();
                        })),
                );
                for count in [1u32, 5] {
                    let price = crop.seed * i64::from(count);
                    buy = buy.child(
                        mini_button(
                            ("buy-seeds", index * 10 + count as usize),
                            format!("{count} 粒 · {price}"),
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.farm_ui.seed = index;
                            this.play_with_wallet(cx, |save, _, coins| {
                                save.farm.buy_seed(crop.key, count, coins)?;
                                Ok(format!("买入{}种子 ×{count}", crop.label))
                            });
                        })),
                    );
                }
                item = item.child(buy);
            }
            list = list.child(item);
        }
        list
    }

    fn barn(&self, farm: &Farm, cx: &mut Context<Self>) -> Div {
        let value = farm.barn_value();
        let mut barn = card()
            .child(note(format!("累计采收 {} 次", farm.harvests)))
            .child(
                row()
                    .child(format!("收成共值 {value} 金币"))
                    .when(value > 0, |r| {
                        r.child(mini_button("farm-sell-all", "一键出售", true).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.play_with_wallet(cx, |save, _, coins| {
                                    let income = save.farm.sell_all(coins);
                                    Ok(format!("出售收成，获得 {income} 金币"))
                                });
                            }),
                        ))
                    }),
            );
        if value == 0 {
            barn = barn.child(empty_state("收获的作物会放在这里"));
        }
        for (crop, &n) in CROPS.iter().zip(&farm.harvest).filter(|(_, n)| **n > 0) {
            barn = barn.child(
                row()
                    .child(icon_label(crop.emoji, format!("{} ×{n}", crop.label), 14.))
                    .child(note(format!("{} 金币", crop.sell * i64::from(n)))),
            );
        }
        if farm.helper.hired {
            let count: u64 = farm.helper.stock.iter().map(|&n| u64::from(n)).sum();
            barn = barn
                .child(
                    row()
                        .mt(px(8.))
                        .child(icon_label("🐷", "帮工仓库", 15.))
                        .child(
                            mini_button("farm-collect", format!("收取 {count} 份"), count > 0)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.play_action(cx, |save, now| {
                                        Ok(format!(
                                            "{} 份收成已入仓",
                                            save.farm.collect_helper(now)?
                                        ))
                                    });
                                })),
                        ),
                )
                .child(labelled_bar(
                    "工作时间",
                    format!("{} / 6 小时", countdown(farm.helper.used_ms)),
                    farm.helper.used_ms as f32 / 216_000.,
                    MeterColor::Warning,
                ))
                .child(note(if farm.helper.used_ms >= 21_600_000 {
                    "仓库已满，收取后继续工作。"
                } else if farm.helper.pending.is_none() {
                    "请在帮工负责的田地播种，或补充同种种子。"
                } else {
                    "帮工正在照料作物。"
                }));
        }
        barn
    }

    fn farm_tools(&self, farm: &Farm, cx: &mut Context<Self>) -> Div {
        let mut tools = card().child(note("购买农具后，田地上方会出现批量操作按钮。"));
        for (key, title, action, cost) in TOOLS {
            let owned = farm.tools.iter().any(|k| k == key);
            tools = tools.child(
                row()
                    .child(format!("{title} · {action}"))
                    .when(owned, |r| r.child(note("已拥有")))
                    .when(!owned, |r| {
                        r.child(mini_button(key, format!("{cost} 金币"), false).on_click(
                            cx.listener(move |this, _, _, cx| {
                                this.play_with_wallet(cx, |save, _, coins| {
                                    save.farm.buy_tool(key, coins)?;
                                    Ok(format!("已解锁{action}"))
                                });
                            }),
                        ))
                    }),
            );
        }
        let helper = &farm.helper;
        let tier = if helper.hired {
            usize::from(helper.level) + 1
        } else {
            0
        };
        tools = tools
            .child(icon_label("🐷", "农场帮工", 15.).mt(px(8.)))
            .child(note(
                "帮工按地块轮流采收并用同种种子补种。最多工作 6 小时，在仓库收取。",
            ));
        if tier > 0 {
            tools = tools.child(format!("目前照料前 {} 块已开垦的地", farm.managed_plots()));
        }
        if let Some(&(price, plots)) = HELPER_TIERS.get(tier) {
            let verb = if tier == 0 { "雇用" } else { "升级" };
            tools = tools.child(
                mini_button(
                    "hire-farmer",
                    format!("{verb} · 最多 {plots} 块地 · {price} 金币"),
                    self.view.coins >= price,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.play_with_wallet(cx, |save, now, coins| {
                        save.farm.hire_helper(coins, now)?;
                        Ok(format!("帮工已{verb}"))
                    });
                })),
            );
        }
        tools
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_countdown_uses_milliseconds_and_full_hours() {
        assert_eq!(countdown(14 * 3_600_000), "14:00:00");
        assert_eq!(countdown(1), "00:00:01");
        assert_eq!(countdown(-1), "00:00:00");
    }
}
