use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_shop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let shelf = self.shop_shelf;
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.shop_pick = None;
            if this.shop_ext.is_some() {
                this.shop_ext = None;
            } else if this.shop_shelf.is_some() {
                this.shop_shelf = None;
            } else {
                this.route = Route::Home;
            }
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }

        if let Some(ext) = self.shop_ext.clone() {
            return self.render_ext_shelf(&ext, content, cx);
        }
        let Some(shelf) = shelf else {
            let mut grid = div()
                .grid()
                .grid_cols(3)
                .gap_x(px(8.))
                .gap_y(px(10.))
                .pt(px(4.));
            for candidate in ShopShelf::ALL {
                grid = grid.child(
                    tile(
                        "shop-shelf",
                        candidate.emoji(),
                        candidate.label(),
                        candidate.color(),
                    )
                    .id(gpui::SharedString::from(format!(
                        "shop-shelf-{}",
                        candidate.label()
                    )))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.shop_shelf = Some(candidate);
                        this.shop_pick = None;
                        this.notice = None;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
                );
            }
            for shelf in self.view.ext_shelves.clone() {
                let key = shelf.extension.to_string();
                grid = grid.child(
                    tile(shelf.extension, shelf.emoji, shelf.label, TileColor::Orange)
                        .id(gpui::SharedString::from(format!("shop-ext-{key}")))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.shop_ext = Some(key.clone());
                            this.shop_shelf = None;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        })),
                );
            }
            let mut extras = div().flex().justify_center().gap(px(9.)).mt(px(3.));
            for (shelf, label) in [
                (ShopShelf::Bait, "🪱 鱼饵"),
                (ShopShelf::Promotion, "👑 晋升"),
            ] {
                extras = extras.child(mini_button(shelf.label(), label, false).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.shop_shelf = Some(shelf);
                        this.notice = None;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    }),
                ));
            }
            return content
                .child(app_header(
                    "🛒",
                    "商店",
                    Some(format!("🪙 {}", self.view.coins).into()),
                    on_back,
                ))
                .child(grid)
                .child(extras)
                .into_any_element();
        };

        let pick_bar = self.render_shop_pick(cx);

        let mut grid = tile_grid();
        let mut count = 0;
        let level = piggy_core::growth::level_for(self.view.xp);
        for item in ITEMS
            .iter()
            .filter(|item| shelf.contains(item.kind) && item.price > 0)
        {
            count += 1;
            let owned = self
                .view
                .inventory
                .iter()
                .find(|(key, _)| key == item.key)
                .map(|(_, count)| *count)
                .unwrap_or(0);
            let key = item.key;
            let kind = item.kind;
            let dress_level = piggy_core::items::dress_level(key);
            let locked = kind == ItemKind::Dress && i64::from(level) < dress_level;
            let note = if kind == ItemKind::Dress && owned > 0 {
                "已拥有".to_string()
            } else if locked {
                format!("🔒 Lv.{dress_level}")
            } else {
                format!("{} 🪙", item.price)
            };
            let needed = self.view.needed_cure.as_deref() == Some(key);
            grid = grid.child(
                shop_item_tile(item, owned, shelf.color(), &note, needed)
                    .id(gpui::SharedString::from(format!("shop-buy-{key}")))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if (kind == ItemKind::Promotion || kind == ItemKind::Dress) && owned > 0 {
                            this.notice = Some(format!("{} 已拥有。", item.label));
                            this.shop_pick = None;
                        } else if kind == ItemKind::Dress && locked {
                            this.notice = Some(format!(
                                "{} 需要 Lv.{dress_level}，现在 Lv.{level}。",
                                item.label
                            ));
                            this.shop_pick = None;
                        } else {
                            this.shop_pick = Some(ShopPick {
                                key: key.to_string(),
                                quantity: 1,
                            });
                            this.notice = None;
                        }
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
            );
        }

        content
            .child(app_header(
                shelf.emoji(),
                shelf.label(),
                Some(format!("🪙 {}", self.view.coins).into()),
                on_back,
            ))
            .child(if let Some(bar) = pick_bar { bar } else { div() })
            .child(if count == 0 {
                empty_state("这个货架还空着。").into_any_element()
            } else {
                grid.into_any_element()
            })
            .into_any_element()
    }

    fn render_ext_shelf(
        &mut self,
        key: &str,
        content: gpui::Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(shelf) = self
            .view
            .ext_shelves
            .iter()
            .find(|shelf| shelf.extension == key)
            .cloned()
        else {
            self.shop_ext = None;
            return empty_state("扩展货架不可用。").into_any_element();
        };
        let on_back = cx.listener(|this, _, window, cx| {
            this.shop_ext = None;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let mut grid = tile_grid();
        for item in shelf.items {
            let item_key = item.key;
            let extension = shelf.extension;
            grid = grid.child(
                tile(item_key, item.emoji, item.label, TileColor::Orange)
                    .id(gpui::SharedString::from(format!("shop-ext-buy-{item_key}")))
                    .child(
                        div()
                            .text_size(px(9.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!("{} {}", item.price, shelf.currency_emoji)),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_ext_buy(extension, item_key, window, cx);
                    })),
            );
        }
        content
            .child(app_header(
                shelf.emoji,
                shelf.label,
                Some(
                    format!(
                        "{} {} · {}",
                        shelf.currency_emoji, shelf.balance, shelf.currency_label
                    )
                    .into(),
                ),
                on_back,
            ))
            .child(grid)
            .into_any_element()
    }
}
