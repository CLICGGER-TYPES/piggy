use super::Gear;
use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_fishing(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        if self.fishing_basket_back.is_some() {
            return self.render_fish_basket(cx);
        }
        if matches!(self.fishing_phase, FishingPhase::Idle)
            && let Ok(mode) = std::env::var("PIGGY_FIGHT_TEST_MODE")
        {
            let mode = match mode.as_str() {
                "ring" => piggy_core::fishing::fight::FightMode::Ring,
                "bar" => piggy_core::fishing::fight::FightMode::Bar,
                _ => piggy_core::fishing::fight::FightMode::Pull,
            };
            self.fishing_phase = FishingPhase::Fight {
                fish: FishingPreview {
                    key: "fish_crucian".to_string(),
                    label: "鲫鱼".to_string(),
                    emoji: "🐟",
                    rarity: "common",
                    fight: mode,
                },
                mode,
                misses: 0,
                progress: 20,
                gain: 25,
                decay: 2,
                pulls: 0,
                ends_at: Instant::now() + Duration::from_secs(60),
            };
        }
        let on_back = cx.listener(Self::back_click);
        let manual = self.fishing_manual_panel(cx);
        let mut spots = div().flex_none().flex().flex_col();
        for (index, spot) in SPOTS.iter().enumerate() {
            let current = self.view.fishing_spot == spot.key;
            let owned = self.view.owned_spots.iter().any(|owned| owned == spot.key);
            let spot_control = if current {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if owned {
                mini_button(
                    gpui::SharedString::from(format!("spot-{}", spot.key)),
                    "切换",
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_spot(spot.key, window, cx);
                }))
                .into_any_element()
            } else if self.view.coins >= spot.price {
                mini_button(
                    gpui::SharedString::from(format!("spot-{}", spot.key)),
                    format!("{}🪙", spot.price),
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_spot(spot.key, window, cx);
                }))
                .into_any_element()
            } else {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("金币不足")
                    .into_any_element()
            };
            let color = [TileColor::Blue, TileColor::Teal, TileColor::Yellow][index % 3];
            spots = spots.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(30.))
                            .rounded(px(9.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .child(inline_label(spot.emoji, 16.)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(spot.label),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!("{} 种鱼", spot_kinds(spot.key))),
                    )
                    .child(spot_control),
            );
        }

        let mut rods = div().flex_none().flex().flex_col();
        for rod in RODS {
            let current = self.view.fishing_rod == rod.level;
            let owned = self.view.owned_rods.contains(&rod.level);
            let rod_control = if current {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::PRIMARY))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui::white())
                    .child("使用中")
                    .into_any_element()
            } else if owned {
                mini_button(
                    gpui::SharedString::from(format!("rod-{}", rod.level)),
                    "切换",
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_rod(rod.level, window, cx);
                }))
                .into_any_element()
            } else if self.view.coins >= rod.price {
                mini_button(
                    gpui::SharedString::from(format!("rod-{}", rod.level)),
                    format!("{}🪙", rod.price),
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fishing_rod(rod.level, window, cx);
                }))
                .into_any_element()
            } else {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(2.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child("金币不足")
                    .into_any_element()
            };
            rods = rods.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(30.))
                            .rounded(px(9.))
                            .bg(rgb(TileColor::Brown.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(16.)).child(inline_label(rod.emoji, 16.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(rod.label),
                            )
                            .child(
                                div()
                                    .text_size(px(8.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "难度 {:.2} · 稀有 ×{:.1}",
                                        rod.difficulty, rod.rare
                                    )),
                            ),
                    )
                    .child(rod_control),
            );
        }

        let mut bait_chips = div()
            .flex_none()
            .flex()
            .justify_between()
            .gap(px(4.))
            .mb(px(4.));
        let selected = self.selected_fishing_bait().map(|(key, _)| key);
        for (key, emoji, label) in [
            ("bait_worm", "🪱", "蚯蚓"),
            ("bait_shrimp", "🦐", "鲜虾"),
            ("bait_glow", "✨", "夜光"),
        ] {
            let count = self
                .view
                .inventory
                .iter()
                .find(|(inventory_key, _)| inventory_key == key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            bait_chips = bait_chips.child(
                filter_chip(
                    gpui::SharedString::from(format!("bait-{key}")),
                    emoji,
                    label,
                    Some(count),
                    selected == Some(key),
                )
                .opacity(if count == 0 { 0.55 } else { 1. })
                .when(count > 0, |button| {
                    button.on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_fishing_bait(key, window, cx);
                    }))
                }),
            );
        }
        let mut bait_buy = div().flex().gap(px(4.)).mb(px(4.));
        for (key, emoji) in [
            ("bait_worm", "🪱"),
            ("bait_shrimp", "🦐"),
            ("bait_glow", "✨"),
        ] {
            bait_buy = bait_buy.child(
                mini_button(
                    gpui::SharedString::from(format!("buy-{key}")),
                    format!("{emoji}+5"),
                    false,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.buy_fishing_bait(key, window, cx);
                })),
            );
        }
        let auto = self
            .save
            .as_ref()
            .map(piggy_core::fishing::automation::view)
            .unwrap_or_default();
        let mut gears = segmented_control().mt(px(8.)).flex_none();
        for (gear, id, label) in [
            (Gear::Spots, "spots", "钓点"),
            (Gear::Rods, "rods", "鱼竿"),
            (Gear::Auto, "auto", "自动"),
        ] {
            let open = self.fishing_gear == Some(gear);
            gears = gears.child(segment_button(id, label, open).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.fishing_gear = (!open).then_some(gear);
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            )));
        }
        let idle = matches!(self.fishing_phase, FishingPhase::Idle);
        let content = self.panel_frame(cx);
        content
            .header(app_header(
                "🎣",
                "钓鱼",
                Some(format!("鱼篓 {}/{}", self.view.fish_bag, self.view.fish_bag_cap).into()),
                on_back,
            ))
            .child(
                if fish_over_cap(self.view.fish_bag, self.view.fish_bag_cap) {
                    div()
                        .mb(px(4.))
                        .px(px(7.))
                        .py(px(3.))
                        .rounded(px(8.))
                        .bg(rgb(theme::BG_DISABLED))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(TileColor::Red.hex()))
                        .child(format!(
                            "鱼篓超限 {} 条，先卖鱼再抛竿",
                            self.view.fish_bag - self.view.fish_bag_cap as i64
                        ))
                        .into_any_element()
                } else {
                    div().into_any_element()
                },
            )
            .child(
                div().flex().flex_none().justify_end().mb(px(6.)).child(
                    mini_button(
                        "fishing-basket",
                        format!("🐟 打开鱼篓 · {} 条", self.view.fish_bag),
                        false,
                    )
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_fishing_basket(Route::App(AppKey::Fishing), window, cx);
                    })),
                ),
            )
            .when(
                matches!(self.fishing_phase, FishingPhase::Idle),
                |content| content.child(self.fishing_hero()),
            )
            .child(self.switch_banner(cx))
            .when(idle, |c| c.child(bait_chips).child(bait_buy))
            .child(manual)
            .when(idle, |c| c.child(gears))
            .when(idle && self.fishing_gear == Some(Gear::Auto), |c| {
                c.child(
                    div()
                        .flex_none()
                        .flex_col()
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
                                        .child("自动钓鱼"),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.5))
                                        .line_height(px(13.))
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(if self.view.auto_fish {
                                            if self.view.auto_fish_at > 0 {
                                                format!(
                                                    "下一次收竿 · {}",
                                                    format_clock(
                                                        ((self.view.auto_fish_at - now_ms()).max(0)
                                                            / 1_000)
                                                            as u64
                                                    )
                                                )
                                            } else {
                                                "自动钓鱼中…".to_string()
                                            }
                                        } else {
                                            "开启后按间隔自动收竿，离线也会结算。".to_string()
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_start()
                                .gap(px(5.))
                                .child(div().flex().gap(px(3.)).children(auto.choices.iter().map(
                                    |minutes| {
                                        let minutes = *minutes;
                                        mini_button(
                                            gpui::SharedString::from(format!("auto-{minutes}")),
                                            format!("{minutes} 分"),
                                            self.view.auto_fish_every == minutes * 60_000,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.apply_auto_fish(true, minutes, window, cx);
                                            }),
                                        )
                                    },
                                )))
                                .child(
                                    div()
                                        .text_size(px(8.8))
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(format!(
                                            "等待 {} / {} 条",
                                            auto.stock, auto.capacity
                                        )),
                                )
                                .child(div().flex().gap(px(3.)).flex_wrap().children(
                                    auto.upgrades.iter().map(|upgrade| {
                                        let key = upgrade.key;
                                        mini_button(
                                            gpui::SharedString::from(format!("auto-upgrade-{key}")),
                                            format!("{} {}", upgrade.label, upgrade.price),
                                            false,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, window, cx| {
                                                this.apply_auto_upgrade(key, window, cx);
                                            }),
                                        )
                                    }),
                                ))
                                .when(auto.stock > 0, |row| {
                                    row.child(
                                        mini_button(
                                            "auto-collect",
                                            format!("收取 {} 条", auto.stock),
                                            true,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.apply_collect_auto_fish(window, cx);
                                            }),
                                        ),
                                    )
                                })
                                .child(switch("auto-fish", self.view.auto_fish).on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.apply_auto_fish(!this.view.auto_fish, 30, window, cx);
                                    }),
                                )),
                        ),
                )
            })
            .when(idle && self.fishing_gear == Some(Gear::Spots), |c| {
                c.child(spots)
            })
            .when(idle && self.fishing_gear == Some(Gear::Rods), |c| {
                c.child(rods).child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("好竿咬钩更快、绿区更宽、更耐拉，稀有鱼更多"),
                )
            })
    }

    fn fishing_hero(&self) -> Div {
        let spot = SPOTS
            .iter()
            .find(|spot| spot.key == self.view.fishing_spot)
            .unwrap_or(&SPOTS[0]);
        let kinds = spot_kinds(spot.key);
        div()
            .relative()
            .flex_none()
            .h(px(if self.fishing_gear.is_some() {
                100.
            } else {
                176.
            }))
            .mb(px(9.))
            .rounded(px(18.))
            .overflow_hidden()
            .border_2()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(0xc9e8df))
            .child(
                gpui::img(format!("piggy-fishing/{}", spot.key))
                    .rounded(px(16.))
                    .size_full()
                    .object_fit(gpui::ObjectFit::Cover),
            )
            .when(spot.key == "river", |hero| {
                hero.child(
                    gpui::img("piggy-fishing/deck-pig")
                        .absolute()
                        .bottom(px(7.))
                        .right(px(15.))
                        .size(px(82.))
                        .object_fit(gpui::ObjectFit::Contain),
                )
            })
            .child(
                div()
                    .absolute()
                    .top(px(8.))
                    .left(px(8.))
                    .rounded_full()
                    .px(px(8.))
                    .py(px(4.))
                    .bg(gpui::rgba(0xfffbe7ed))
                    .font_weight(FontWeight::BOLD)
                    .child(icon_label("📍", spot.label, 11.)),
            )
            .when(kinds > 0, |hero| {
                hero.child(
                    div()
                        .absolute()
                        .bottom(px(8.))
                        .left(px(8.))
                        .px(px(8.))
                        .py(px(3.))
                        .rounded_full()
                        .bg(gpui::rgba(0xfffbe7e8))
                        .text_size(px(10.))
                        .child(format!("{kinds} 种鱼")),
                )
            })
    }
}

fn spot_kinds(key: &str) -> usize {
    FISH.iter()
        .filter(|fish| {
            fish.source
                == match key {
                    "river" => "河流",
                    "lake" => "湖泊",
                    "sea" => "海边",
                    _ => "夜钓",
                }
        })
        .count()
}

mod basket;
