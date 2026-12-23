use super::*;

const CART_MS: i64 = 6 * 60 * 60 * 1000;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Descent {
    Search,
    Upgrade(u8),
    Go(u8),
    Bottom,
}

pub(super) fn descent(mine: &Mine) -> Descent {
    if mine.depth >= MAX_DEPTH {
        return Descent::Bottom;
    }
    let next = mine.depth + 1;
    let required = mine::pickaxe_for(next);
    if mine.pickaxe < required {
        Descent::Upgrade(required)
    } else if mine.can_descend() {
        Descent::Go(next)
    } else {
        Descent::Search
    }
}

pub(super) fn combo(mine: &Mine, now: i64) -> u8 {
    if (0..=COMBO_MS).contains(&now.saturating_sub(mine.combo_at_ms)) {
        mine.combo_count
    } else {
        0
    }
}

impl PiggyPanel {
    pub(super) fn mine_header(
        &self,
        mine: &Mine,
        now: i64,
        detached: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let stamina = mine.stamina_at(now);
        let count = combo(mine, now);
        let pick = match mine.pickaxe {
            1 => "木镐",
            2 => "铁镐",
            3 => "精钢镐",
            4 => "钻石镐",
            _ => "星辰镐",
        };
        let badge = |bg, edge| chip(bg, edge).px(px(5.)).whitespace_nowrap();
        let mut status = line()
            .gap(px(4.))
            .h(px(STATUS_HEIGHT))
            .flex_none()
            .child(
                badge(GOLD_BG, GOLD_EDGE)
                    .child(mine_art(pick_icon(mine.pickaxe), 16.))
                    .child(format!("{pick} Lv.{}", mine.pickaxe)),
            )
            .child(format!("体力 {stamina}/{MAX_STAMINA}"))
            .child(meter(f32::from(stamina) / f32::from(MAX_STAMINA), PRIMARY));
        if count > 1 {
            status = status.child(
                badge(CORAL_BG, 0xf7b2a6)
                    .text_color(rgb(CORAL_TEXT))
                    .child(format!("连击 ×{count}  +{}%", (count - 1).min(5) * 10)),
            );
        }
        column()
            .gap(px(HEADER_GAP))
            .flex_none()
            .child(
                line()
                    .gap(px(4.))
                    .h(px(TITLE_HEIGHT))
                    .flex_none()
                    .child(
                        button("mine-exit", false)
                            .size(px(TITLE_HEIGHT))
                            .bg(rgb(BG))
                            .text_size(px(15.))
                            .child(if detached { "×" } else { "<" })
                            .on_click(cx.listener(move |this, event, window, cx| {
                                this.mine_ui = MineUi::default();
                                if detached {
                                    window.remove_window();
                                } else {
                                    this.back_click(event, window, cx);
                                }
                            })),
                    )
                    .child(
                        badge(GOLD_BG, GOLD_EDGE)
                            .h(px(TITLE_HEIGHT))
                            .text_size(px(13.))
                            .font_weight(FontWeight::BOLD)
                            .child("宝石矿场"),
                    )
                    .child(
                        badge(PRIMARY_SOFT, 0x99e1d9)
                            .text_color(rgb(PRIMARY_ACTIVE))
                            .child(format!("B{}F", mine.depth)),
                    )
                    .child(badge(SAND, BORDER).child(format!("最深 B{}F", mine.deepest)))
                    .child(div().flex_1())
                    .child(
                        badge(GOLD_BG, GOLD_EDGE)
                            .child(mine_art("coin.webp", 15.))
                            .min_w_0()
                            .child(div().truncate().child(self.view.coins.to_string())),
                    ),
            )
            .child(status)
    }

    pub(super) fn mine_message(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let slot = line()
            .h(px(MESSAGE_HEIGHT))
            .flex_none()
            .px(px(10.))
            .rounded_full()
            .border_2()
            .justify_between();
        if self.mine_ui.bombing {
            return slot
                .bg(rgb(CORAL_BG))
                .border_color(rgb(CORAL))
                .text_color(rgb(CORAL_TEXT))
                .child(mine_art("tool-bomb.webp", 18.))
                .child(div().flex_1().child("投放炸弹 · 选择高亮岩块（3×3）"))
                .child(
                    button("mine-cancel-bomb", false)
                        .bg(rgb(BG))
                        .h(px(22.))
                        .child("取消")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mine_ui.bombing = false;
                            this.mine_ui.target = None;
                            cx.notify();
                        })),
                );
        }
        let message = self.mine_ui.message.as_ref().unwrap_or(&mine.last_event);
        let icon = (message == &mine.last_event)
            .then(|| reward_icon(mine, mine.stand))
            .flatten();
        let long = message.chars().count() > 19;
        slot.bg(rgb(BG_CONTENT))
            .border_color(rgb(BORDER))
            .when_some(icon, |v, key| {
                v.bg(rgb(GOLD_BG))
                    .border_color(rgb(GOLD_EDGE))
                    .child(mine_art(&key, 18.))
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(message.clone())
                    .id("mine-event")
                    .when(long, |v| {
                        v.tooltip(
                            crate::pages::hover::Preview::summary("⛏", "矿场记录", message.clone())
                                .tooltip(),
                        )
                    }),
            )
            .when(!long, |v| {
                v.child(div().text_color(rgb(TEXT_MUTED)).child(
                    if mine.stamina_at(now_ms()) == 0 {
                        "每分钟恢复 1 体力"
                    } else {
                        "1 体力/次"
                    },
                ))
            })
    }

    pub(super) fn mine_actions(&self, mine: &Mine, cx: &mut Context<Self>) -> Div {
        let bombing = self.mine_ui.bombing;
        let bombs = mine.bombs;
        let burst = button("mine-bomb", false)
            .w(px(89.))
            .h(px(32.))
            .bg(rgb(if bombing { CORAL_BG } else { CORAL }))
            .border_color(rgb(0xdd604d))
            .text_color(rgb(if bombing { CORAL_TEXT } else { BG }))
            .child(mine_art("tool-bomb.webp", 18.))
            .child(if bombing {
                "取消".into()
            } else {
                format!("炸弹 ×{bombs}")
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.mine_ui.toggle_bomb(bombs);
                cx.notify();
            }));
        let action = descent(mine);
        let label = match action {
            Descent::Go(next) => format!("下到 B{next}F"),
            Descent::Upgrade(level) => format!("需铁镐 Lv.{level} · 去升级"),
            Descent::Bottom => "已到最深层 · 乘电梯".to_string(),
            Descent::Search => format!("下到 B{}F · 寻找木梯", mine.depth + 1),
        };
        let next = if action == Descent::Search {
            disabled(label).flex_1().h(px(32.)).into_any_element()
        } else {
            button("mine-descend", true)
                .flex_1()
                .h(px(31.))
                .text_size(px(14.))
                .child(mine_art(
                    match action {
                        Descent::Upgrade(level) => pick_icon(level),
                        Descent::Bottom => "tool-lift.webp",
                        _ => "tile-ladder.webp",
                    },
                    19.,
                ))
                .child(label)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.mine_ui.bombing = false;
                    this.mine_ui.target = None;
                    match action {
                        Descent::Go(_) => {
                            this.mine_action(cx, |mine, _, _| {
                                mine.descend()?;
                                Ok(mine.last_event.clone())
                            });
                        }
                        Descent::Upgrade(_) => this.mine_ui.open(MineDrawer::Gear),
                        Descent::Bottom => this.mine_ui.open(MineDrawer::Lift),
                        Descent::Search => {}
                    }
                    cx.notify();
                }))
                .into_any_element()
        };
        line()
            .flex_none()
            .h(px(ACTION_HEIGHT))
            .gap(px(8.))
            .child(burst)
            .child(next)
    }

    pub(super) fn mine_cart(&self, mine: &Mine, now: i64, cx: &mut Context<Self>) -> Div {
        let mut preview = mine.clone();
        preview.settle_helper(now);
        let cart = &preview.helper;
        let shell = card()
            .h(px(CART_HEIGHT))
            .gap(px(3.))
            .flex_none()
            .py(px(2.))
            .px(px(7.))
            .border_color(rgb(GOLD_EDGE))
            .justify_center();
        let title = line().child(self.pig_portrait(20.)).child("小矿工猪");
        if !cart.hired {
            let cost = mine.upgrade_cost("helper-hire").unwrap_or_default();
            return shell.child(
                line()
                    .justify_between()
                    .child(
                        column().gap(px(3.)).child(title).child(
                            div()
                                .text_color(rgb(TEXT_MUTED))
                                .child("离线矿车 · 最多积攒 6h"),
                        ),
                    )
                    .child(
                        button("mine-hire-link", true)
                            .child(format!("去雇佣 · {cost} 金币"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mine_ui.open(MineDrawer::Gear);
                                cx.notify();
                            })),
                    ),
            );
        }
        let count = cart.stock.iter().map(|o| o.amount).sum::<u32>();
        let minutes = cart.used_ms / 60_000;
        let value = preview.helper_value();
        let mut controls = line().child(meter(cart.used_ms as f32 / CART_MS as f32, GOLD));
        if count > 0 {
            controls = controls
                .child(
                    button("mine-cart-bag", false)
                        .h(px(27.))
                        .child("收进矿袋")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mine_action(cx, |mine, _, _| {
                                Ok(format!("收取 {} 块矿石", mine.collect_helper()))
                            });
                        })),
                )
                .child(
                    button("mine-cart-sell", true)
                        .h(px(26.))
                        .child(format!("直卖 +{value}"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mine_action(cx, |mine, _, coins| {
                                let income = mine.collect_and_sell_helper();
                                *coins = coins.saturating_add(income);
                                Ok(format!("矿车直卖 +{income} 金币"))
                            });
                        })),
                );
        } else {
            controls = controls
                .child(disabled("收进矿袋").h(px(27.)))
                .child(disabled("直卖 +0").h(px(27.)));
        }
        shell
            .child(
                line()
                    .justify_between()
                    .child(title.child(format!("B{}–{}F", cart.floor, cart.floor + 4)))
                    .child(div().text_color(rgb(TEXT_MUTED)).child(format!(
                        "矿车 {}h{}m / 6h · {count} 块",
                        minutes / 60,
                        minutes % 60
                    ))),
            )
            .child(controls)
    }

    pub(super) fn mine_dock(&self, cx: &mut Context<Self>) -> Div {
        let mut dock = line().h(px(DOCK_HEIGHT)).flex_none();
        for drawer in MineDrawer::DOCK {
            let active = drawer == self.mine_ui.drawer;
            dock = dock.child(
                column()
                    .id(("mine-dock", drawer as usize))
                    .gap(px(2.))
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .h_full()
                    .rounded(px(14.))
                    .border_2()
                    .border_color(rgb(if active { PRIMARY } else { BORDER }))
                    .bg(rgb(if active { PRIMARY_SOFT } else { BG }))
                    .text_color(rgb(if active { PRIMARY_ACTIVE } else { TEXT }))
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(PRIMARY_SOFT)))
                    .child(mine_art(drawer.icon(), 20.))
                    .child(drawer.name())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.mine_ui
                            .open(if active { MineDrawer::None } else { drawer });
                        cx.notify();
                    })),
            );
        }
        dock
    }
}
