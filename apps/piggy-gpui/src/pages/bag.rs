use crate::*;
use gpui::prelude::*;

pub(crate) const STAT_STRIP_HEIGHT: f32 = 102.;

impl PiggyPanel {
    pub(crate) fn render_bag(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let shelf = self.bag_shelf;
        let on_back = cx.listener(Self::back_click);
        let subtitle = match shelf {
            BagShelf::Overview => None,
            BagShelf::Diary => Some(format!("{} 篇", self.bag_shelf_count(shelf)).into()),
            BagShelf::Souvenir => Some(format!("{} 件", self.bag_shelf_count(shelf)).into()),
            BagShelf::Wallet => Some(format!("🪙 {}", self.view.coins).into()),
            _ => Some("点一下就用".into()),
        };
        let mut content = self.panel_frame(cx).header(app_header(
            shelf.emoji(),
            shelf.label(),
            subtitle,
            on_back,
        ));
        if shelf == BagShelf::Overview {
            let mut grid = Tiles::default();
            for candidate in self.bag_categories() {
                grid = grid.child(
                    app_tile(
                        "bag-shelf",
                        candidate.emoji(),
                        candidate.label(),
                        candidate.color(),
                        self.bag_category_style(candidate),
                    )
                    .id(gpui::SharedString::from(format!(
                        "bag-shelf-{}",
                        candidate.label()
                    )))
                    .tooltip(self.bag_preview(candidate).tooltip())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if candidate == BagShelf::Fish {
                            this.open_fishing_basket(Route::App(AppKey::Bag), window, cx);
                            return;
                        }
                        this.bag_shelf = candidate;
                        this.reveal_bag_cure(candidate);
                        this.bag_diary_index = None;
                        this.bag_confirm = None;
                        this.bag_souvenir = None;
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            return content
                .child(self.paged_tiles(Grid::Bag(shelf), grid, cx))
                .into_any_element();
        }
        if shelf == BagShelf::Diary {
            return self.render_diary(content, cx);
        }
        if shelf == BagShelf::Wallet {
            for wallet in self.wallets() {
                let key = wallet.extension;
                content = content.child(
                    div()
                        .flex_none()
                        .mb(px(8.))
                        .p(px(10.))
                        .rounded(px(12.))
                        .bg(rgb(theme::BG_INPUT))
                        .border_2()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .child(emoji_label(
                            format!(
                                "{} {}  {}",
                                wallet.currency_emoji, wallet.balance, wallet.currency_label
                            )
                            .into(),
                            14.,
                        ))
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("spend-{key}")),
                                format!("去{}货架", wallet.label),
                                false,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.shop_ext = Some(key.into());
                                    this.shop_shelf = None;
                                    this.shop_pick = None;
                                    this.route = Route::App(AppKey::Shop);
                                    this.resize_panel(window, cx);
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
            return content.into_any_element();
        }
        if shelf == BagShelf::Souvenir {
            return self.render_bag_souvenirs(content, cx);
        }

        if shelf.shows_stats() {
            content = content.child(bag_stat_strip(&self.view));
        }

        let mut grid = Tiles::default();
        let mut count = 0;
        for (item, quantity) in self.bag_items(shelf) {
            count += 1;
            let key = item.key;
            let hungry = item.kind == ItemKind::Toy && self.view.satiety == 0;
            let tag = self.view.needed_cure.as_deref() == Some(key);
            let preview = self.view.item_preview(item, false);
            grid = grid.child(
                app_tile(
                    key,
                    item.emoji,
                    item.label,
                    shelf.color(),
                    TileStyle {
                        small: true,
                        dim: hungry,
                        quantity: Some(if item.default {
                            "免费".into()
                        } else {
                            format!("×{quantity}").into()
                        }),
                        badge: tag.then_some("需要"),
                        note: if hungry {
                            Some("太饿了，先吃点东西".into())
                        } else {
                            matches!(item.kind, ItemKind::Body | ItemKind::Promotion)
                                .then(|| piggy_core::items::use_label(item).into())
                        },
                        ..Default::default()
                    },
                )
                .id(gpui::SharedString::from(format!("bag-item-{key}")))
                .tooltip(preview.tooltip())
                .when(!hungry, |tile| {
                    tile.on_click(
                        cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                            this.bag_confirm = None;
                            this.notice = None;
                            if event.modifiers().shift
                                && quantity > 1
                                && matches!(
                                    item.kind,
                                    ItemKind::Food | ItemKind::Bath | ItemKind::Toy
                                )
                            {
                                this.bag_confirm = Some(key.into());
                                this.bag_confirm_qty = 1;
                                this.bag_hold_direction = 0;
                            } else {
                                match item.kind {
                                    ItemKind::Medicine => {
                                        return this.apply_use_medicine(key, window, cx);
                                    }
                                    ItemKind::Promotion => {
                                        if let Some(form) = piggy_core::life::form_for_item(key) {
                                            return this.apply_crown(form.key, window, cx);
                                        }
                                    }
                                    ItemKind::Revive => return this.apply_revive(window, cx),
                                    _ => this.notice = Some(this.use_bag_item(key)),
                                }
                            }
                            this.resize_panel(window, cx);
                            cx.notify();
                        }),
                    )
                }),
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
            if effects.is_empty() {
                effects.push("这个物品没有数值效果。".to_string());
            }
            let confirm = mini_button("bag-confirm-use", "确认使用", true).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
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
                    .flex_none()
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
                                "{} {}（可用 {}）",
                                item.emoji, item.label, available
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

        content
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
                                this.open_shop_shelf(target_shelf);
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
                self.paged_tiles(Grid::Bag(shelf), grid, cx)
                    .into_any_element()
            })
            .into_any_element()
    }

    fn render_bag_souvenirs(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> AnyElement {
        let list = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        let mut grid = Tiles::default();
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
            let preview = super::hover::Preview::summary(
                &emoji,
                &label,
                entry["story"].as_str().unwrap_or("点选查看旅行纪念品"),
            );
            grid = grid.child(
                app_tile(
                    "souvenir",
                    emoji,
                    label,
                    TileColor::Blue,
                    TileStyle {
                        selected: self.bag_souvenir == Some(index),
                        small: true,
                        note: entry["rarity"].as_str().map(|r| rarity_label(r).into()),
                        ..Default::default()
                    },
                )
                .id(gpui::SharedString::from(format!("bag-souvenir-{index}")))
                .tooltip(preview.tooltip())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.bag_souvenir = (this.bag_souvenir != Some(index)).then_some(index);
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
            let price = entry
                .get("price")
                .and_then(Value::as_i64)
                .or_else(|| {
                    entry["key"]
                        .as_str()
                        .and_then(souvenir_by_key)
                        .map(|(_, s)| s.price)
                })
                .unwrap_or(0);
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
                    .when(price > 0, |card| card.child(div().mt(px(5.)).child(sell))),
            );
        }
        content
            .child(if list.is_empty() {
                empty_state("收藏册还空着。").into_any_element()
            } else {
                self.paged_tiles(Grid::Bag(BagShelf::Souvenir), grid, cx)
                    .into_any_element()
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

pub(crate) struct DiaryEntry {
    day: String,
    body: String,
    notes: Vec<String>,
}

impl PiggyPanel {
    pub(crate) fn reveal_bag_cure(&mut self, shelf: BagShelf) {
        let index = self
            .bag_items(shelf)
            .position(|(item, _)| self.view.needed_cure.as_deref() == Some(item.key));
        if let Some(index) = index {
            self.pager.reveal(Grid::Bag(shelf), index);
        }
    }

    fn bag_preview(&self, shelf: BagShelf) -> super::hover::Preview {
        let count = self.bag_shelf_count(shelf);
        if let Some(shop) = shelf.shop_shelf() {
            return shop.preview(&self.view, Some(count));
        }
        let copy = match shelf {
            BagShelf::Diary => format!("{count} 篇 · 翻看日记和每天的照料记录"),
            BagShelf::Souvenir => format!("{count} 件 · 查看旅行故事或卖出纪念品"),
            BagShelf::Fish => format!("{count} 条 · 可以喂给小猪或卖掉换金币"),
            BagShelf::Wallet => format!("{count} 种扩展货币 · 查看各自的余额"),
            _ => unreachable!("only non-item categories"),
        };
        super::hover::Preview::summary(shelf.emoji(), shelf.label(), copy)
    }

    fn bag_category_style(&self, shelf: BagShelf) -> TileStyle {
        let count = self.bag_shelf_count(shelf);
        let needed = shelf
            .shop_shelf()
            .is_some_and(|s| s.needs_cure(&self.view, true));
        TileStyle {
            dim: count == 0 && !self.bag_items(shelf).any(|(item, _)| item.default),
            count: (count > 0).then_some(count),
            badge: needed.then_some("需要"),
            ..Default::default()
        }
    }

    pub(crate) fn bag_items(
        &self,
        shelf: BagShelf,
    ) -> impl Iterator<Item = (&'static piggy_core::items::Item, i64)> + '_ {
        ITEMS
            .iter()
            .filter(move |item| shelf.contains(item.kind))
            .filter_map(|item| {
                let n = self.view.owned_count(item.key);
                (item.default || n > 0).then_some((item, n))
            })
    }

    pub(crate) fn wallets(&self) -> impl Iterator<Item = &piggy_core::extensions::ExtShelfView> {
        self.view
            .ext_shelves
            .iter()
            .filter(|s| s.currency_label != "金币")
    }

    pub(crate) fn bag_categories(&self) -> impl Iterator<Item = BagShelf> {
        BagShelf::ALL
            .into_iter()
            .filter(|s| {
                !matches!(s, BagShelf::Fish | BagShelf::Bait)
                    || self.view.extension_enabled("fishing")
            })
            .chain(self.wallets().next().map(|_| BagShelf::Wallet))
    }

    pub(crate) fn bag_diary(&self) -> Vec<DiaryEntry> {
        let mut entries: Vec<_> = self
            .save
            .as_ref()
            .and_then(|s| s.pig["diary"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let body = row
                    .as_str()
                    .or_else(|| row["body"].as_str())
                    .or_else(|| row["text"].as_str())
                    .unwrap_or_default();
                let notes: Vec<_> = row["careNotes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .filter(|line| !line.is_empty())
                    .map(String::from)
                    .collect();
                (!body.is_empty() || !notes.is_empty()).then(|| DiaryEntry {
                    day: row["day"].as_str().unwrap_or("往事").into(),
                    body: body.into(),
                    notes,
                })
            })
            .collect();
        entries.sort_by(|a, b| b.day.cmp(&a.day));
        entries
    }

    fn render_diary(&self, content: PanelFrame, cx: &mut Context<Self>) -> AnyElement {
        let entries = self.bag_diary();
        if entries.is_empty() {
            return content.child(empty_state("还没有日记")).into_any_element();
        }
        let mut grid = Tiles::default();
        for (index, entry) in entries.iter().enumerate() {
            let selected = self.bag_diary_index == Some(index);
            grid = grid.child(
                app_tile(
                    "diary-entry",
                    "📔",
                    entry.day.get(5..).unwrap_or(&entry.day).to_owned(),
                    TileColor::Brown,
                    TileStyle {
                        small: true,
                        selected,
                        ..Default::default()
                    },
                )
                .id(("bag-diary", index))
                .tooltip(
                    super::hover::Preview::summary(
                        "📔",
                        &entry.day,
                        format!("照料记录 {} 条 · 点选翻开这一页", entry.notes.len()),
                    )
                    .tooltip(),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.bag_diary_index = (!selected).then_some(index);
                    this.resize_panel(window, cx);
                    cx.notify();
                })),
            );
        }
        let mut content = content.child(self.paged_tiles(Grid::Bag(BagShelf::Diary), grid, cx));
        if let Some(entry) = self.bag_diary_index.and_then(|i| entries.get(i)) {
            let day = entry.day.clone();
            let open = self.diary_care.contains(&day);
            let mut card = div()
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
                .child(div().font_weight(FontWeight::BOLD).child(day.clone()))
                .child(if entry.body.is_empty() {
                    "这页只有照料记录。".to_owned()
                } else {
                    entry.body.clone()
                });
            if !entry.notes.is_empty() {
                card = card.child(
                    mini_button(
                        "diary-care",
                        format!(
                            "照料记录（{} 条） {}",
                            entry.notes.len(),
                            if open { "▴" } else { "▾" }
                        ),
                        false,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.diary_care.remove(&day) {
                            this.diary_care.insert(day.clone());
                        }
                        cx.notify();
                    })),
                );
                if open {
                    card = card.children(entry.notes.iter().cloned().map(|line| div().child(line)));
                }
            }
            content = content.child(card);
        }
        content.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_shelves_are_still_reachable_and_only_the_free_ball_is_lit() {
        let mut panel = PiggyPanel::new();
        panel.save = None;
        panel.view.inventory.clear();
        panel.view.fish_bag = 0;
        panel.view.souvenir_list = json!([]);
        panel.view.ext_shelves.clear();
        let shelves = panel.bag_categories().collect::<Vec<_>>();
        assert_eq!(
            shelves
                .iter()
                .copied()
                .map(BagShelf::label)
                .collect::<Vec<_>>(),
            ["食物", "洗浴", "玩具", "药品", "晋升", "日记", "纪念品"]
        );
        for shelf in shelves {
            let style = panel.bag_category_style(shelf);
            assert_eq!(style.count, None);
            assert_eq!(style.dim, shelf != BagShelf::Toy);
            if let Some(shop) = shelf.shop_shelf() {
                assert_eq!((shelf.label(), shelf.emoji()), (shop.label(), shop.emoji()));
                assert!(shop.items().next().is_some());
                panel.open_shop_shelf(shop);
                assert_eq!(panel.shop_shelf, Some(shop));
                assert_eq!(panel.route, Route::App(AppKey::Shop));
            }
        }
        let (ball, n) = panel.bag_items(BagShelf::Toy).next().unwrap();
        assert!(ball.default);
        assert_eq!(n, 0);
        panel.view.hatched = true;
        panel.view.dead = false;
        panel.view.satiety = 0;
        panel.view.happiness = 30;
        assert!(panel.use_bag_item(ball.key).contains("太饿"));
        assert_eq!(panel.view.happiness, 30);
        panel.view.satiety = 100;
        panel.use_bag_item(ball.key);
        assert_eq!(panel.view.happiness, 42);
        assert!(panel.view.inventory.is_empty());
    }

    #[test]
    fn prescribed_medication_has_a_tag_only_when_owned_in_bag() {
        let mut panel = PiggyPanel::new();
        let promotion = ShopShelf::Promotion.items().next().unwrap();
        panel.view.inventory = vec![
            ("soul".into(), 2),
            ("body-fat".into(), 3),
            (promotion.key.into(), 1),
            ("scarf".into(), 8),
        ];
        panel.view.needed_cure = Some("banlangen".into());
        assert!(ShopShelf::Medicine.needs_cure(&panel.view, false));
        assert_eq!(panel.bag_category_style(BagShelf::Medicine).badge, None);
        panel.view.inventory.push(("banlangen".into(), 1));
        let style = panel.bag_category_style(BagShelf::Medicine);
        assert_eq!(style.count, Some(6));
        assert_eq!(style.badge, Some("需要"));
        assert_eq!(panel.bag_shelf_count(BagShelf::Promotion), 1);
        for item in ITEMS.iter() {
            let shelves = BagShelf::ALL
                .into_iter()
                .filter(|s| s.contains(item.kind))
                .count();
            assert_eq!(
                shelves,
                usize::from(item.kind != ItemKind::Dress),
                "{}",
                item.key
            );
        }
    }

    #[test]
    fn old_extension_data_survives_without_exposing_unreleased_shortcuts() {
        let mut save = NativeSave::empty();
        for key in ["piggybank", "farm"] {
            piggy_core::extensions::install(&mut save, key).unwrap();
        }
        save.pig["fishing"] = json!({"bag":[{"key":"tuna"}],"rod":"basic"});
        save.pig["autoFish"] = json!(true);
        save.pig["autoFishAt"] = json!(1);
        let mut old = serde_json::to_value(&save).unwrap();
        for key in ["voice_on", "work_events_on"] {
            old.as_object_mut().unwrap().remove(key);
        }
        let mut loaded: NativeSave = serde_json::from_value(old).unwrap();
        let mut panel = PiggyPanel::new();
        panel.view = PanelView::from_native(&loaded);
        assert!(panel.view.voice_on && panel.view.work_events_on);
        assert_eq!(
            panel
                .view
                .ext_catalog
                .iter()
                .map(|e| e.key)
                .collect::<Vec<_>>(),
            ["pomodoro"]
        );
        assert!(panel.home_apps().any(|app| app == AppKey::Pomodoro));
        assert!(!panel.home_apps().any(|app| app == AppKey::Fishing));
        assert!(
            !panel
                .bag_categories()
                .any(|s| matches!(s, BagShelf::Fish | BagShelf::Wallet | BagShelf::Bait))
        );
        assert!(panel.view.ext_shelves.is_empty());
        settle_offline_with_fishing(&mut loaded, 10_000, panel.view.extension_enabled("fishing"));
        let roundtrip: NativeSave =
            serde_json::from_slice(&serde_json::to_vec(&loaded).unwrap()).unwrap();
        assert_eq!(save.pig["fishing"], roundtrip.pig["fishing"]);
        assert_eq!(save.pig["autoFishAt"], roundtrip.pig["autoFishAt"]);
        assert_eq!(save.owner["extData"], roundtrip.owner["extData"]);
        assert_eq!(save.owner["extVersions"], roundtrip.owner["extVersions"]);
        assert_eq!(save.owner["extensions"], roundtrip.owner["extensions"]);
    }

    #[test]
    fn diary_sorts_dates_and_keeps_care_only_pages_separate() {
        let mut save = NativeSave::empty();
        save.pig["diary"] = json!([
            {"day":"2026-01-02","text":"旧日记"},
            {"day":"2026-01-03","body":"","text":"不要重复","careNotes":["洗澡",null,""]},
            {"day":"2026-01-01","body":""}
        ]);
        let mut panel = PiggyPanel::new();
        panel.save = Some(save);
        let entries = panel.bag_diary();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].day, "2026-01-03");
        assert!(entries[0].body.is_empty());
        assert_eq!(entries[0].notes, ["洗澡"]);
        assert_eq!(entries[1].body, "旧日记");
        panel.route = Route::App(AppKey::Bag);
        panel.bag_shelf = BagShelf::Diary;
        panel.bag_diary_index = Some(0);
        assert!(panel.back_one_level());
        assert_eq!(panel.bag_shelf, BagShelf::Diary);
        assert_eq!(panel.bag_diary_index, None);
    }
}
