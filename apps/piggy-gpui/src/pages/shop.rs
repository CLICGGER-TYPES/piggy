use super::hover::Preview;
use crate::*;
use gpui::prelude::*;
use piggy_core::items::Item;

impl ShopShelf {
    pub(crate) fn items(self) -> impl Iterator<Item = &'static Item> {
        ITEMS
            .iter()
            .filter(move |item| self.contains(item.kind) && item.price > 0)
    }

    pub(crate) fn needs_cure(self, view: &PanelView, in_bag: bool) -> bool {
        view.needed_cure
            .as_deref()
            .and_then(item_by_key)
            .is_some_and(|item| {
                self.contains(item.kind) && (!in_bag || view.owned_count(item.key) > 0)
            })
    }
}

impl PiggyPanel {
    pub(crate) fn shop_tabs(&self, cx: &mut Context<Self>) -> Div {
        let mut tabs = div().mb(px(7.)).grid().grid_cols(4).gap(px(4.));
        for (index, label) in ["日用", "服饰", "礼盒", "盲盒"].iter().enumerate() {
            let active = if index == 0 {
                !self.wardrobe_shop_open
            } else {
                self.wardrobe_shop_open && self.wardrobe_shop_page == (index - 1) as u8
            };
            tabs = tabs.child(
                crate::pages::catalog_ui::segment(format!("shop-nav-{index}"), *label, active)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if active && this.shop_shelf.is_none() && this.shop_ext.is_none() {
                            return;
                        }
                        this.shop_shelf = None;
                        this.shop_ext = None;
                        this.shop_pick = None;
                        this.notice = None;
                        this.wardrobe_shop_open = index != 0;
                        this.wardrobe_shop_page = index.saturating_sub(1) as u8;
                        this.wardrobe_shop_pick = None;
                        this.wardrobe_shop_pager = 0;
                        this.wardrobe_shop_filter = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
            );
        }
        tabs
    }

    pub(crate) fn open_shop_shelf(&mut self, shelf: ShopShelf) {
        self.route = Route::App(AppKey::Shop);
        self.wardrobe_shop_open = false;
        self.wardrobe_shop_return = false;
        self.shop_shelf = Some(shelf);
        self.shop_ext = None;
        self.shop_pick = None;
        self.notice = None;
        let idx = shelf
            .items()
            .position(|item| self.view.needed_cure.as_deref() == Some(item.key))
            .unwrap_or(0);
        self.pager.reveal(Grid::Shop(Some(shelf)), idx);
    }

    pub(crate) fn render_shop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.wardrobe_shop_open {
            return self.render_wardrobe_shop(cx);
        }
        let on_back = cx.listener(Self::back_click);
        let content = self.panel_frame(cx);
        if let Some(ext) = self.shop_ext.as_deref() {
            if let Some(shelf) = self.view.ext_shelves.iter().find(|s| s.extension == ext) {
                let mut grid = Tiles::default();
                let extension = shelf.extension;
                for item in shelf.items {
                    let preview = Preview::new(
                        format!("{} {}", item.emoji, item.label),
                        vec![
                            format!(
                                "{} {} · 余额 {}",
                                item.price, shelf.currency_label, shelf.balance
                            ),
                            item.blurb.into(),
                            if item.price > shelf.balance {
                                format!(
                                    "余额还差 {} {}",
                                    item.price - shelf.balance,
                                    shelf.currency_label
                                )
                            } else {
                                format!(
                                    "放入扩展背包 · 买后剩 {} {}",
                                    shelf.balance - item.price,
                                    shelf.currency_label
                                )
                            },
                        ],
                    );
                    grid = grid.child(
                        app_tile(
                            item.key,
                            item.emoji,
                            item.label,
                            TileColor::Orange,
                            TileStyle {
                                small: true,
                                dim: item.price > shelf.balance,
                                note: Some(
                                    format!("{} {}", item.price, shelf.currency_emoji).into(),
                                ),
                                ..Default::default()
                            },
                        )
                        .id(gpui::SharedString::from(format!(
                            "shop-ext-buy-{}",
                            item.key
                        )))
                        .tooltip(preview.tooltip())
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.apply_ext_buy(extension, item.key, window, cx)
                            },
                        )),
                    );
                }
                return content
                    .header(app_header(
                        shelf.emoji,
                        shelf.label,
                        Some(format!("{} {}", shelf.currency_emoji, shelf.balance).into()),
                        on_back,
                    ))
                    .child(self.shop_tabs(cx))
                    .child(
                        div()
                            .flex_none()
                            .mb(px(10.))
                            .text_color(rgb(theme::TEXT_2))
                            .child(inline_label(
                                format!(
                                    "用{}买 · {} 余额 {}",
                                    shelf.currency_label, shelf.currency_emoji, shelf.balance
                                ),
                                11.,
                            )),
                    )
                    .child(if shelf.items.is_empty() {
                        super::grid::empty_tiles("这个货架还空着。")
                    } else {
                        self.paged_tiles(Grid::ExtensionShelf(extension), grid, cx)
                    })
                    .into_any_element();
            }
            self.shop_ext = None;
        }

        let coins = Some(format!("🪙 {}", self.view.coins).into());
        let mut grid = Tiles::default();
        let Some(shelf) = self.shop_shelf else {
            for candidate in ShopShelf::ALL
                .into_iter()
                .filter(|shelf| *shelf != ShopShelf::Bait || self.view.extension_enabled("fishing"))
                .filter(|shelf| shelf.items().next().is_some())
            {
                grid = grid.child(
                    app_tile(
                        "shop-shelf",
                        candidate.emoji(),
                        candidate.label(),
                        candidate.color(),
                        TileStyle {
                            badge: candidate.needs_cure(&self.view, false).then_some("需要"),
                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!(
                        "shop-shelf-{}",
                        candidate.label()
                    )))
                    .tooltip(candidate.preview(&self.view, None).tooltip())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if candidate.needs_cure(&this.view, false) {
                            this.open_shop_shelf(candidate);
                        } else {
                            this.shop_shelf = Some(candidate);
                        }
                        this.shop_pick = None;
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            for shelf in &self.view.ext_shelves {
                let key = shelf.extension;
                grid = grid.child(
                    app_tile(
                        key,
                        shelf.emoji,
                        shelf.label,
                        TileColor::Orange,
                        TileStyle {
                            note: (shelf.currency_label != "金币")
                                .then(|| shelf.currency_label.into()),
                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!("shop-ext-{key}")))
                    .tooltip(
                        Preview::summary(
                            shelf.emoji,
                            shelf.label,
                            format!(
                                "在售 {} 种 · 余额 {} {}",
                                shelf.items.len(),
                                shelf.balance,
                                shelf.currency_label
                            ),
                        )
                        .tooltip(),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.shop_ext = Some(key.into());
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            return content
                .header(app_header("🛒", "商店", coins, on_back))
                .child(self.shop_tabs(cx))
                .child(self.paged_tiles(Grid::Shop(None), grid, cx))
                .into_any_element();
        };

        for item in shelf.items() {
            let count = self.view.owned_count(item.key);
            let owned = item.kind == ItemKind::Promotion && count > 0;
            let needed = self.view.needed_cure.as_deref() == Some(item.key);
            let preview = self.view.item_preview(item, true);
            grid = grid.child(
                app_tile(
                    item.key,
                    item.emoji,
                    item.label,
                    shelf.color(),
                    TileStyle {
                        small: true,
                        dim: owned || self.view.coins < item.price,
                        quantity: (count > 0).then(|| format!("×{count}").into()),
                        note: Some(if owned {
                            "已拥有".into()
                        } else {
                            format!("{} 🪙", item.price).into()
                        }),
                        badge: needed.then_some("需要"),
                        ..Default::default()
                    },
                )
                .id(gpui::SharedString::from(format!("shop-buy-{}", item.key)))
                .tooltip(preview.tooltip())
                .when(!owned, |tile| {
                    tile.on_click(
                        cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                            if event.modifiers().shift && item.kind != ItemKind::Promotion {
                                this.panel_scroll.scroll_to_bottom();
                                this.shop_pick = Some(ShopPick {
                                    key: item.key.into(),
                                    quantity: 1,
                                });
                                this.notice = None;
                            } else {
                                this.shop_pick = None;
                                this.notice = Some(this.buy_item(item.key, 1));
                            }
                            this.resize_panel(window, cx);
                            cx.notify();
                        }),
                    )
                }),
            );
        }
        content
            .header(app_header(shelf.emoji(), shelf.label(), coins, on_back))
            .child(self.shop_tabs(cx))
            .child(self.paged_tiles(Grid::Shop(Some(shelf)), grid, cx))
            .children(self.render_shop_pick(cx))
            .into_any_element()
    }
}
