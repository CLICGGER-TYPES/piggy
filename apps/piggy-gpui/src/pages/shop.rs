use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_shop(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let shelf = self.shop_shelf;
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.shop_pick = None;
            if this.shop_shelf.is_some() {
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
                        match candidate {
                            ShopShelf::Food => "shop-shelf-food",
                            ShopShelf::Bath => "shop-shelf-bath",
                            ShopShelf::Toy => "shop-shelf-toy",
                            ShopShelf::Bait => "shop-shelf-bait",
                            ShopShelf::Medicine => "shop-shelf-medicine",
                            ShopShelf::Promotion => "shop-shelf-promotion",
                        },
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
            return content
                .child(app_header(
                    "🛒",
                    "商店",
                    Some(format!("🪙 {}", self.view.coins).into()),
                    on_back,
                ))
                .child(grid);
        };

        let pick_bar = self.render_shop_pick(cx);

        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut count = 0;
        for item in ITEMS
            .iter()
            .filter(|item| item.kind == shelf.kind() && item.price > 0)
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
            grid = grid.child(
                shop_item_tile(item, owned, shelf.color())
                    .id(gpui::SharedString::from(format!("shop-buy-{key}")))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if kind == ItemKind::Promotion && owned > 0 {
                            this.notice = Some(format!("{} 已拥有。", item.label));
                            this.shop_pick = None;
                        } else {
                            this.shop_pick = Some(ShopPick {
                                key: key.to_string(),
                                quantity: 1,
                            });
                            this.notice = None;
                        }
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
    }
}
