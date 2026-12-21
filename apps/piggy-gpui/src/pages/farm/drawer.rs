//! Farm shop, barn and equipment share the same in-window parchment.
use super::{Tab, farm_art};
use crate::*;
use gpui::prelude::*;
use piggy_core::farm::{CROPS, Farm, HELPER_TIERS, TOOLS};

fn line() -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.))
        .flex_none()
}

fn chip(
    id: impl Into<gpui::ElementId>,
    label: impl Into<gpui::SharedString>,
    active: bool,
) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .text_size(px(12.))
        .line_height(px(16.))
        .h(px(25.))
        .min_w(px(24.))
        .px(px(6.))
        .rounded(px(9.))
        .border_1()
        .cursor_pointer()
        .bg(rgb(if active { 0x17b3a3 } else { 0xfff8ee }))
        .border_color(rgb(if active { 0x17b3a3 } else { 0xe6dcc6 }))
        .text_color(rgb(if active { 0xffffff } else { 0x70401c }))
        .hover(|s| s.bg(rgb(if active { 0x22c2b2 } else { 0xffefe2c9 })))
        .child(label.into())
}

fn money(value: i64) -> Div {
    line()
        .child(farm_art("coin.webp", 16.))
        .child(value.to_string())
}

fn counter(count: u32) -> String {
    if count >= 100_000 {
        format!("{}万", count / 10_000)
    } else {
        count.to_string()
    }
}

impl PiggyPanel {
    pub(super) fn farm_drawer(&self, farm: &Farm, big: bool, cx: &mut Context<Self>) -> AnyElement {
        let (w, h, pad) = if big {
            (720., 500., 28.)
        } else {
            (280., 408., 18.)
        };
        let tab = self.farm_ui.tab;
        let mut tabs = line();
        for (i, (key, title)) in [
            (Tab::Seeds, "种子商店"),
            (Tab::Barn, "仓库"),
            (Tab::Tools, "农具帮手"),
        ]
        .into_iter()
        .enumerate()
        {
            tabs = tabs.child(
                chip(("farm-category", i), title, key == tab).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.farm_ui.tab = key;
                        this.farm_ui.drawer_page = 0;
                        this.notice = None;
                        cx.notify()
                    },
                )),
            );
        }
        let close = div()
            .id("drawer-close")
            .cursor_pointer()
            .child(farm_art("btn-close.webp", 27.))
            .on_click(cx.listener(|this, _, _, cx| {
                this.farm_ui.tab = Tab::Plots;
                this.farm_ui.drawer_page = 0;
                this.notice = None;
                cx.notify()
            }));
        let mut right = line();
        if big {
            right = right.child(money(self.view.coins));
        }
        right = right.child(close);
        let header = line().w_full().justify_between().child(tabs).child(right);
        let body = if tab == Tab::Tools {
            self.tool_cards(farm, big, cx)
        } else {
            self.crop_cards(farm, big, cx)
        };
        let frame = div()
            .relative()
            .w(px(w))
            .h(px(h))
            .flex_none()
            .rounded(px(28.))
            .bg(rgb(0xfcf8ee))
            .border_1()
            .border_color(rgb(0xe6dcc6))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .px(px(pad))
                    .py(px(if big { 20. } else { 22. }))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(if big { 10. } else { 7. }))
                    .text_size(px(if big { 14. } else { 12. }))
                    .line_height(px(17.))
                    .text_color(rgb(0x603717))
                    .child(header)
                    .child(body)
                    .child(
                        line()
                            .w_full()
                            .justify_center()
                            .text_size(px(11.))
                            .text_color(rgb(0x865529))
                            .when(!big, |d| d.child(money(self.view.coins)))
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .child(self.notice.clone().unwrap_or_default()),
                            ),
                    ),
            );
        div()
            .absolute()
            .inset_0()
            .id("farm-drawer")
            .occlude()
            .bg(gpui::rgba(0x261b1266))
            .flex()
            .items_center()
            .justify_center()
            .child(frame)
            .into_any_element()
    }

    fn crop_cards(&self, farm: &Farm, big: bool, cx: &mut Context<Self>) -> Div {
        let seeds = self.farm_ui.tab == Tab::Seeds;
        let cols = if big { 4 } else { 2 };
        let page_size = cols * 2;
        let mut items: Vec<_> = (0..CROPS.len())
            .filter(|&i| seeds || farm.harvest[i] > 0)
            .collect();
        items.sort_by_key(|&i| CROPS[i].level);
        let pages = items.len().div_ceil(page_size).max(1);
        let page = self.farm_ui.drawer_page.min(pages - 1);
        let qty = self.farm_ui.quantity.clamp(1, 999);
        let mut controls = line().w_full().justify_between();
        if seeds {
            let step = line()
                .child("数量")
                .child(
                    chip("less", "−", false).on_click(cx.listener(move |this, _, _, cx| {
                        this.farm_ui.quantity = (qty - 1).max(1);
                        cx.notify();
                    })),
                )
                .child(div().min_w(px(20.)).text_center().child(qty.to_string()))
                .child(
                    chip("more", "+", false).on_click(cx.listener(move |this, _, _, cx| {
                        this.farm_ui.quantity = (qty + 1).min(999);
                        cx.notify();
                    })),
                );
            controls = controls.child(step);
        } else {
            controls = controls
                .child(chip("sell-all", "一键出售", true).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.play_farm_with_wallet(cx, |save, _, coins| {
                            let n = save.farm.sell_all(coins);
                            Ok(format!("出售全部，获得 {n} 金币"))
                        })
                    },
                )))
                .child(money(farm.barn_value()));
        }
        let nav = line()
            .child(
                chip("prev", "‹", false).on_click(cx.listener(move |this, _, _, cx| {
                    this.farm_ui.drawer_page = (page + pages - 1) % pages;
                    cx.notify();
                })),
            )
            .child(format!("{}/{}", page + 1, pages))
            .child(
                chip("next", "›", false).on_click(cx.listener(move |this, _, _, cx| {
                    this.farm_ui.drawer_page = (page + 1) % pages;
                    cx.notify();
                })),
            );
        controls = controls.child(nav);
        let mut body = div()
            .flex()
            .flex_col()
            .gap(px(if big { 8. } else { 6. }))
            .flex_none()
            .w_full()
            .child(controls);
        if items.is_empty() {
            return body.child(
                div()
                    .mt(px(66.))
                    .text_center()
                    .child("收获的作物会放在这里"),
            );
        }
        let (w, h) = if big { (160., 150.) } else { (119., 121.) };
        for group in items[page * page_size..].chunks(cols).take(2) {
            let mut row = line()
                .w_full()
                .justify_center()
                .gap(px(if big { 8. } else { 5. }));
            for &i in group {
                let c = &CROPS[i];
                let count = if seeds {
                    farm.seeds[i]
                } else {
                    farm.harvest[i]
                };
                let icon = farm_art(
                    &format!("produce-{}.webp", c.key),
                    if big { 48. } else { 34. },
                );
                let locked = seeds && c.level > farm.level;
                let price = if seeds {
                    c.seed * i64::from(qty)
                } else {
                    c.sell
                };
                let detail = if seeds {
                    format!("{}小时 · Lv.{}", c.hours, c.level)
                } else {
                    format!("每个 {} 金币", c.sell)
                };
                let mut action = line().justify_center();
                if locked {
                    action = action.child(format!("等级 {} 解锁", c.level));
                } else if seeds {
                    action = action
                        .child(
                            chip(("select", i), "选种", self.farm_ui.seed == i).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.farm_ui.seed = i;
                                    this.farm_ui.hand = super::Hand::Seed(i);
                                    this.farm_ui.tab = Tab::Plots;
                                    this.farm_ui.confirm = None;
                                    this.farm_ui.drawer_page = 0;
                                    this.notice = Some(format!("已选{}种子", c.label));
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            chip(("buy", i), format!("买 {price}"), self.view.coins >= price)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.farm_ui.seed = i;
                                    this.farm_ui.hand = super::Hand::Seed(i);
                                    this.play_farm_with_wallet(cx, |save, _, coins| {
                                        save.farm.buy_seed(c.key, qty, coins)?;
                                        Ok(format!("买入{}种子 ×{qty}", c.label))
                                    })
                                })),
                        );
                } else {
                    action = action.child(chip(("sell", i), "卖一个", true).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.play_farm_with_wallet(cx, |save, _, coins| {
                                save.farm.sell_one(i, coins)?;
                                Ok(format!("售出{}，获得 {} 金币", c.label, c.sell))
                            })
                        },
                    )));
                }
                let card = div()
                    .relative()
                    .w(px(w))
                    .h(px(h))
                    .flex_none()
                    .rounded(px(16.))
                    .bg(rgb(0xfffdf7))
                    .border_1()
                    .border_color(rgb(0xe6dcc6))
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(if big { 4. } else { 2. }))
                            .child(icon)
                            .child(format!("{} ×{}", c.label, counter(count)))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(0x946235))
                                    .child(detail),
                            )
                            .child(action),
                    );
                row = row.child(card);
            }
            body = body.child(row);
        }
        body
    }
    fn tool_cards(&self, farm: &Farm, big: bool, cx: &mut Context<Self>) -> Div {
        let mut body =
            div()
                .flex()
                .flex_col()
                .w_full()
                .flex_none()
                .gap(px(if big { 9. } else { 4. }));
        for (key, title, effect, price) in TOOLS {
            let owned = farm.tools.iter().any(|s| s == key);
            let row = line()
                .w_full()
                .justify_between()
                .bg(gpui::rgba(0xf7dab688))
                .rounded(px(if big { 12. } else { 8. }))
                .px(px(if big { 12. } else { 6. }))
                .py(px(if big { 7. } else { 3. }))
                .child(
                    line()
                        .child(farm_art(
                            &format!("tool-{key}.webp"),
                            if big { 42. } else { 32. },
                        ))
                        .child(title),
                )
                .child(div().text_size(px(11.)).child(effect));
            body = body.child(if owned {
                row.child("已拥有")
            } else {
                row.child(
                    chip(key, format!("买 {price}"), self.view.coins >= price).on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.play_farm_with_wallet(cx, |save, _, coins| {
                                save.farm.buy_tool(key, coins)?;
                                Ok(format!("已购买{title}"))
                            })
                        }),
                    ),
                )
            });
        }
        let helper = &farm.helper;
        let tier = if helper.hired {
            usize::from(helper.level) + 1
        } else {
            0
        };
        let mut hire = line().w_full().justify_between().child(
            line()
                .child(farm_art("tab-icon-helper.webp", 30.))
                .child("帮手"),
        );
        if let Some(&(cost, plots)) = HELPER_TIERS.get(tier) {
            let verb = if tier == 0 { "雇用" } else { "升级" };
            hire = hire.child(format!("管理{plots}块地")).child(
                chip(
                    "farm-hire",
                    format!("{verb} {cost}"),
                    self.view.coins >= cost,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.play_farm_with_wallet(cx, |save, now, coins| {
                        save.farm.hire_helper(coins, now)?;
                        Ok("帮手已就位".into())
                    })
                })),
            );
        } else {
            hire = hire.child("已满级");
        }
        body = body.child(hire);
        if helper.hired {
            let stock: u64 = helper.stock.iter().copied().map(u64::from).sum();
            body = body
                .child(
                    line()
                        .w_full()
                        .justify_between()
                        .child(format!("照料 {} 块地", farm.managed_plots()))
                        .child(
                            chip("farm-collect", format!("收取 {stock} 份"), stock > 0).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.play_farm_with_wallet(cx, |save, now, _| {
                                        Ok(format!(
                                            "{} 份收成已入仓",
                                            save.farm.collect_helper(now)?
                                        ))
                                    })
                                }),
                            ),
                        ),
                )
                .child(format!(
                    "工作时间 {} / 6 小时",
                    super::countdown(helper.used_ms)
                ));
        } else {
            body = body.child("帮手最多积攒 6 小时的收成");
        }
        body
    }
}
