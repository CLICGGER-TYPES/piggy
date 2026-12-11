use crate::*;
use gpui::prelude::*;

pub(crate) const STAT_STRIP_HEIGHT: f32 = 102.;

impl PiggyPanel {
    pub(crate) fn render_bag(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let shelf = self.bag_shelf;
        let on_back = cx.listener(|this, _, window, cx| {
            if this.bag_shelf != BagShelf::Overview && this.bag_back == Route::Home {
                this.bag_shelf = BagShelf::Overview;
            } else {
                this.route = this.bag_back;
            }
            this.bag_confirm = None;
            this.bag_souvenir = None;
            this.notice = None;
            this.resize_panel(window, cx);
            cx.notify();
        });
        let subtitle = match shelf {
            BagShelf::Overview => None,
            BagShelf::Diary => Some(format!("{} 篇", self.bag_shelf_count(shelf)).into()),
            BagShelf::Souvenir => Some(format!("{} 件", self.bag_shelf_count(shelf)).into()),
            BagShelf::Dress => Some("点一下穿 / 脱".into()),
            _ => Some("点一下就用".into()),
        };
        let mut content =
            panel_content().child(app_header(shelf.emoji(), shelf.label(), subtitle, on_back));
        if shelf == BagShelf::Overview {
            let mut grid = tile_grid();
            for candidate in BagShelf::ALL {
                let count = self.bag_shelf_count(candidate);
                if candidate == BagShelf::Bait && count == 0 {
                    continue;
                }
                grid = grid.child(
                    app_tile(
                        "bag-shelf",
                        candidate.emoji(),
                        candidate.label(),
                        candidate.color(),
                        TileStyle {
                            dim: count == 0,
                            count: Some(count),
                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!(
                        "bag-shelf-{}",
                        candidate.label()
                    )))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.bag_shelf = candidate;
                        this.bag_diary_index = 0;
                        this.bag_confirm = None;
                        this.bag_souvenir = None;
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            if self.view.fish_bag > 0 {
                grid = grid.child(
                    app_tile(
                        "bag-fish",
                        "🐟",
                        "鱼篓",
                        TileColor::Blue,
                        TileStyle {
                            count: Some(self.view.fish_bag),
                            ..Default::default()
                        },
                    )
                    .id("bag-fish")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_fishing_basket(Route::App(AppKey::Bag), window, cx);
                    })),
                );
            }
            return content.child(grid).into_any_element();
        }
        if shelf == BagShelf::Diary {
            let entries = self.bag_diary();
            if entries.is_empty() {
                return content
                    .child(empty_state("日记还空着。"))
                    .into_any_element();
            }
            let selected = self.bag_diary_index.min(entries.len() - 1);
            let mut books = tile_grid();
            let mut page = None;
            for (index, entry) in entries.iter().rev().enumerate() {
                let (date, text) = entry
                    .split_once(" · ")
                    .filter(|(date, _)| date.len() == 10 && date.as_bytes()[4] == b'-')
                    .unwrap_or(("往事", entry));
                if index == selected {
                    page = Some((date, text));
                }
                books = books.child(
                    app_tile(
                        "diary-entry",
                        "📔",
                        date.get(5..).unwrap_or(date).to_owned(),
                        TileColor::Brown,
                        TileStyle {
                            small: true,
                            selected: index == selected,
                            ..Default::default()
                        },
                    )
                    .id(("bag-diary", index))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.bag_diary_index = index;
                        cx.notify();
                    })),
                );
            }
            return content
                .child(books)
                .when_some(page, |content, (date, text)| {
                    content.child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .mt(px(8.))
                            .p(px(9.))
                            .rounded(px(11.))
                            .border_2()
                            .border_color(rgb(theme::BORDER_LIGHT))
                            .bg(rgb(theme::BG_CONTENT))
                            .line_height(px(16.))
                            .child(div().font_weight(FontWeight::BOLD).child(date.to_owned()))
                            .child(text.to_owned()),
                    )
                })
                .into_any_element();
        }
        if shelf == BagShelf::Souvenir {
            return self.render_bag_souvenirs(content, cx);
        }

        if shelf.shows_stats() {
            content = content.child(bag_stat_strip(&self.view));
        }

        let mut grid = tile_grid();
        let mut count = 0;
        for (key, quantity) in &self.view.inventory {
            if *quantity <= 0 {
                continue;
            }
            let Some(item) = item_by_key(key) else {
                continue;
            };
            if !shelf.contains(item.kind) {
                continue;
            }
            count += 1;
            let key = key.clone();
            if shelf == BagShelf::Dress {
                let worn = self.view.worn.iter().any(|entry| entry == &key);
                grid = grid.child(
                    bag_item_tile(
                        item.emoji,
                        if worn {
                            format!("✓ {}", item.label)
                        } else {
                            item.label.to_string()
                        },
                        *quantity,
                        shelf.color(),
                    )
                    .id(gpui::SharedString::from(format!("bag-item-{key}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_dress_toggle(&key, window, cx);
                    })),
                );
                continue;
            }
            grid = grid.child(
                bag_item_tile(item.emoji, item.label, *quantity, shelf.color())
                    .id(gpui::SharedString::from(format!("bag-item-{key}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.notice = None;
                        if item.kind == ItemKind::Bait {
                            this.notice =
                                Some(format!("{} {}要在钓鱼页用。", item.emoji, item.label));
                            this.bag_confirm = None;
                        } else {
                            this.bag_confirm = Some(key.clone());
                            this.bag_confirm_qty = 1;
                            this.bag_hold_direction = 0;
                        }
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );
        }

        if let Some(key) = self.bag_confirm.clone()
            && let Some(item) = item_by_key(&key)
        {
            let available = self
                .view
                .inventory
                .iter()
                .find(|(inventory_key, _)| inventory_key == &key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            let max_qty = if item.default { 1 } else { available.max(1) };
            let qty = self.bag_confirm_qty.clamp(1, max_qty);
            let mut effects = Vec::new();
            if item.satiety != 0 {
                effects.push(format!("饱食 {:+}", i64::from(item.satiety) * qty));
            }
            if item.happiness != 0 {
                effects.push(format!("心情 {:+}", i64::from(item.happiness) * qty));
            }
            if item.cleanliness != 0 {
                effects.push(format!("清洁 {:+}", i64::from(item.cleanliness) * qty));
            }
            if item.kind == ItemKind::Medicine {
                effects.push("对症的药吃了病就好，吃错药会加重。".to_string());
            } else {
                let label = piggy_core::items::use_label(item);
                if label != "使用" {
                    effects.push(label.to_string());
                }
            }
            if effects.is_empty() {
                effects.push("这个物品没有数值效果。".to_string());
            }
            let needed = self.view.needed_cure.as_deref() == Some(key.as_str());
            let confirm = mini_button("bag-confirm-use", "确认使用", true).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    if item.kind == ItemKind::Medicine {
                        this.apply_use_medicine(&key, window, cx);
                        return;
                    }
                    if item.kind == ItemKind::Promotion {
                        if let Some(form) = piggy_core::life::form_for_item(&key) {
                            this.apply_crown(form.key, window, cx);
                        }
                        return;
                    }
                    if item.kind == ItemKind::Revive {
                        this.apply_revive(window, cx);
                        return;
                    }
                    let message = this.use_bag_items(&key, qty);
                    this.notice = Some(message);
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            ));
            let cancel = mini_button("bag-confirm-cancel", "取消", false).on_click(cx.listener(
                |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            ));
            let minus = mini_button("bag-qty-minus", "-", false)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.start_bag_hold(-1, cx)),
                )
                .on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                )
                .on_mouse_up_out(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                );
            let plus = mini_button("bag-qty-plus", "+", false)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.start_bag_hold(1, cx)),
                )
                .on_mouse_up(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                )
                .on_mouse_up_out(
                    gpui::MouseButton::Left,
                    cx.listener(|this, _, _, cx| this.stop_bag_hold(cx)),
                );
            let all = mini_button("bag-qty-all", "全部", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.bag_confirm_qty = max_qty;
                    cx.notify();
                },
            ));
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .p(px(8.))
                    .mb(px(6.))
                    .rounded(px(12.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.5))
                    .border_color(rgb(theme::PRIMARY))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(format!(
                                "{} {}（可用 {}）{}",
                                item.emoji,
                                item.label,
                                available,
                                if needed { " · 需要" } else { "" }
                            ))
                            .child("使用前确认"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_2))
                            .child(effects.join(" · ")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.))
                            .child(minus)
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("×{qty}")),
                            )
                            .child(plus)
                            .child(all),
                    )
                    .child(div().flex().gap(px(6.)).child(confirm).child(cancel)),
            );
        }

        let mut header_extra = div().flex().flex_col().gap(px(3.));
        if let Some(cure) = self.view.needed_cure.as_deref()
            && item_by_key(cure)
                .map(|item| shelf.contains(item.kind))
                .unwrap_or(false)
        {
            header_extra = header_extra.child(
                div()
                    .px(px(7.))
                    .py(px(3.))
                    .rounded(px(8.))
                    .bg(rgb(theme::PRIMARY_SOFT))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::PRIMARY))
                    .child("当前疾病需要这一格里的药"),
            );
        }
        content
            .child(header_extra)
            .child(if count == 0 {
                let mut empty = div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .gap(px(8.))
                    .child(empty_state("这个货架是空的。"));
                if let Some(target_shelf) = shelf.shop_shelf() {
                    empty = empty.child(
                        button("bag-empty-shop", "🛒", "去商店买一点")
                            .w_full()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.route = Route::App(AppKey::Shop);
                                this.shop_shelf = Some(target_shelf);
                                this.shop_ext = None;
                                this.shop_pick = None;
                                this.bag_back = Route::Home;
                                this.bag_confirm = None;
                                this.notice = None;
                                this.resize_panel(window, cx);
                                cx.notify();
                            })),
                    );
                }
                empty.into_any_element()
            } else {
                grid.into_any_element()
            })
            .into_any_element()
    }

    fn render_bag_souvenirs(
        &mut self,
        content: gpui::Stateful<gpui::Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let list = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut grid = tile_grid();
        for (index, entry) in list.iter().enumerate() {
            let emoji = entry
                .get("emoji")
                .and_then(Value::as_str)
                .unwrap_or("🎁")
                .to_string();
            let label = entry
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or("纪念品")
                .to_string();
            grid = grid.child(
                bag_item_tile(emoji, label, 1, TileColor::Blue)
                    .id(gpui::SharedString::from(format!("bag-souvenir-{index}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.bag_souvenir = Some(index);
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );
        }
        let mut detail = div().flex().flex_col();
        if let Some(index) = self.bag_souvenir
            && let Some(entry) = list.get(index)
        {
            let label = entry
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or("纪念品");
            let emoji = entry.get("emoji").and_then(Value::as_str).unwrap_or("🎁");
            let from = entry.get("fromLabel").and_then(Value::as_str).unwrap_or("");
            let story = entry
                .get("story")
                .and_then(Value::as_str)
                .unwrap_or("从远方带回来的记忆。");
            let price = entry.get("price").and_then(Value::as_i64).unwrap_or(0);
            let sell = mini_button("bag-souvenir-sell", format!("卖掉 +{price}🪙"), true).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.bag_souvenir = None;
                    this.sell_souvenir(index, window, cx);
                }),
            );
            detail = detail.child(
                div()
                    .mt(px(6.))
                    .p(px(8.))
                    .rounded(px(12.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::BOLD)
                            .child(format!("{emoji} {label}")),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(rgb(theme::TEXT_2))
                            .child(if from.is_empty() {
                                "旅行带回来的纪念品".to_string()
                            } else {
                                format!("来自 {from}")
                            }),
                    )
                    .child(
                        div()
                            .mt(px(3.))
                            .text_size(px(10.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(format!("「{story}」")),
                    )
                    .child(div().mt(px(5.)).child(sell)),
            );
        }
        content
            .child(if list.is_empty() {
                empty_state("收藏册还空着。").into_any_element()
            } else {
                grid.into_any_element()
            })
            .child(detail)
            .into_any_element()
    }
}

fn bag_stat_strip(view: &PanelView) -> Div {
    let ratio = f32::from(view.health) * 100. / f32::from(view.max_health.max(1));
    let mut grid = div().grid().grid_cols(2).gap_x(px(12.));
    for (label, value, percent, color) in [
        (
            "🍚 饱食",
            format!("{}%", view.satiety),
            f32::from(view.satiety),
            MeterColor::Warning,
        ),
        (
            "❤️ 心情",
            format!("{}%", view.happiness),
            f32::from(view.happiness),
            MeterColor::Mood,
        ),
        (
            "🫧 清洁",
            format!("{}%", view.cleanliness),
            f32::from(view.cleanliness),
            MeterColor::Clean,
        ),
        (
            "💚 健康",
            format!("{}/{}", view.health, view.max_health),
            ratio,
            MeterColor::Health,
        ),
    ] {
        grid = grid.child(labelled_bar(label, value, percent, color));
    }
    div()
        .flex_none()
        .h(px(STAT_STRIP_HEIGHT - 6.))
        .mb(px(6.))
        .px(px(8.))
        .pt(px(4.))
        .rounded(px(12.))
        .border_1()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_CONTENT))
        .child(grid)
        .child(emoji_label(
            format!("⚖️ 体重 {:.1} kg", f64::from(view.weight_g) / 1000.).into(),
            11.,
        ))
}
