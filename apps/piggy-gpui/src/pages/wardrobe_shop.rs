use super::catalog_ui::{GRID_HEIGHT, PAGE_SIZE, catalog_grid, catalog_tile, pagination, segment};
use super::wardrobe_ui::{SLOTS, part_thumbnail};
use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::{WardrobePartMeta, WardrobeSource};

fn draw_wardrobe_with_bytes(
    catalog: &piggy_core::wardrobe::WardrobeCatalog,
    state: &mut piggy_core::wardrobe::WardrobeState,
    coins: &mut i64,
    count: u8,
    bytes: &[u8],
    mut observe: impl FnMut(u64),
) -> Result<Vec<piggy_core::wardrobe::WardrobeBlindBoxResult>, String> {
    if bytes.len() != usize::from(count) * 16 {
        return Err("随机源没有提供完整的抽取随机数，交易未执行。".into());
    }
    let mut samples = bytes.chunks_exact(8);
    catalog
        .draw_wardrobe_blindbox(state, coins, count, |_| {
            let value = u64::from_le_bytes(
                samples
                    .next()
                    .expect("draw count has two random samples per item")
                    .try_into()
                    .expect("each sample has eight bytes"),
            );
            observe(value);
            value
        })
        .map_err(|error| error.to_string())
}

const PRODUCT_GAP: f32 = 6.;
const PRODUCTS_HEIGHT: f32 = 26. + PRODUCT_GAP + GRID_HEIGHT;
const PURCHASE_HEIGHT: f32 = 44.;
// Frame, shared shop categories, two product rows, pager and purchase card.
pub(crate) const HEIGHT: f32 =
    65. + 33. + PRODUCTS_HEIGHT + 2. * PRODUCT_GAP + 22. + PURCHASE_HEIGHT;

impl PiggyPanel {
    pub(crate) fn save_wardrobe_trade(
        &mut self,
        state: piggy_core::wardrobe::WardrobeState,
        coins: i64,
    ) -> Result<(), String> {
        let Some(mut save) = self.save.clone() else {
            return Err("当前没有可写入的存档，交易未完成。".into());
        };
        super::wardrobe_ui::write_wardrobe(&mut save, &state)?;
        save.owner["coins"] = serde_json::Value::from(coins);
        let view = PanelView::from_native(&save);
        self.save_change(save, PendingChange::View(view))
            .map(|_| ())
    }

    fn trade_part(&mut self, id: &str, cx: &mut Context<Self>) {
        let catalog = crate::pages::skins::catalog();
        let mut state = self.view.wardrobe.clone();
        let mut coins = self.view.coins;
        match catalog.buy_wardrobe_part(&mut state, &mut coins, id) {
            Ok(purchase) => match self.save_wardrobe_trade(state, coins) {
                Ok(()) => {
                    self.notice = Some(format!(
                        "已购买，花费 {} 金币；点按已有商品即可去试穿。",
                        purchase.cost
                    ))
                }
                Err(error) => self.notice = Some(format!("保存失败，交易未提交：{error}")),
            },
            Err(error) => self.notice = Some(error.to_string()),
        }
        cx.notify();
    }

    fn trade_bundle(&mut self, id: &str, cx: &mut Context<Self>) {
        let catalog = crate::pages::skins::catalog();
        let mut state = self.view.wardrobe.clone();
        let mut coins = self.view.coins;
        match catalog.buy_wardrobe_bundle(&mut state, &mut coins, id) {
            Ok(purchase) => match self.save_wardrobe_trade(state, coins) {
                Ok(()) => {
                    self.notice = Some(format!(
                        "礼盒已解锁 {} 件，花费 {} 金币。",
                        purchase.part_ids.len(),
                        purchase.cost
                    ))
                }
                Err(error) => self.notice = Some(format!("保存失败，交易未提交：{error}")),
            },
            Err(error) => self.notice = Some(error.to_string()),
        }
        cx.notify();
    }
    fn wear_shop_part(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut slots = self.view.wardrobe.equipped.clone();
        if let Some(part) = crate::pages::skins::catalog().parts.get(id) {
            slots.insert(part.slot, id.to_owned());
            self.apply_wardrobe_slots(&slots, cx);
            if self.notice.is_some() {
                return;
            }
            self.wardrobe_tab = 0;
            self.wardrobe_slot = part.slot;
            self.wardrobe_pick = None;
            self.wardrobe_page = crate::pages::skins::catalog()
                .parts
                .values()
                .filter(|p| p.slot == part.slot)
                .position(|p| p.id == id)
                .unwrap_or_default()
                / PAGE_SIZE;
            self.route = Route::App(AppKey::Skins);
            self.wardrobe_shop_open = false;
            self.wardrobe_shop_return = false;
            self.resize_panel(window, cx);
            cx.notify();
        }
    }

    fn draw_blindbox(&mut self, count: u8, cx: &mut Context<Self>) {
        let catalog = crate::pages::skins::catalog();
        let mut state = self.view.wardrobe.clone();
        let mut coins = self.view.coins;
        let mut random = vec![0u8; usize::from(count) * 16];
        let result = getrandom::getrandom(&mut random)
            .map_err(|error| format!("随机源不可用，未扣币：{error}"))
            .and_then(|()| {
                draw_wardrobe_with_bytes(catalog, &mut state, &mut coins, count, &random, |_| {})
            });
        match result {
            Ok(results) => match self.save_wardrobe_trade(state, coins) {
                Ok(()) => {
                    let fresh = results.iter().filter(|r| r.is_new).count();
                    self.notice = Some(format!(
                        "抽取完成：新增 {fresh} 件，返还 {} 金币。",
                        results.iter().map(|r| r.refund_coins).sum::<i64>()
                    ));
                    self.wardrobe_shop_results = results;
                }
                Err(error) => self.notice = Some(format!("保存失败，抽取未提交：{error}")),
            },
            Err(error) => self.notice = Some(error.to_string()),
        }
        cx.notify();
    }

    fn wardrobe_item_card(
        &self,
        part: &'static WardrobePartMeta,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let id = &part.id;
        let owned = self.view.wardrobe.unlocked_parts.contains(id);
        let badge = if owned {
            Some(("已有".to_owned(), true))
        } else {
            Some((format!("{}🪙", part.price), false))
        };
        catalog_tile(
            format!("wardrobe-item-{id}"),
            part_thumbnail(part),
            &part.label,
            self.wardrobe_shop_pick.as_deref() == Some(id.as_str()),
            badge,
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.wardrobe_shop_pick = Some(id.clone());
            cx.notify();
        }))
    }

    pub(crate) fn render_wardrobe_shop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let coins = Some(format!("🪙 {}", self.view.coins).into());
        // Keep the pager aligned across product filters and bundle pages.
        let mut content = div().flex().flex_col().gap(px(PRODUCT_GAP));
        let catalog = crate::pages::skins::catalog();
        if self.wardrobe_shop_page == 0 {
            let mut filters = div().grid().grid_cols(7).gap(px(2.));
            for (slot, label) in std::iter::once((None, "全部"))
                .chain(SLOTS.map(|(slot, label)| (Some(slot), label)))
            {
                filters = filters.child(
                    segment(
                        format!("wardrobe-shop-filter-{slot:?}"),
                        label,
                        self.wardrobe_shop_filter == slot,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.wardrobe_shop_filter == slot {
                            return;
                        }
                        this.wardrobe_shop_filter = slot;
                        this.wardrobe_shop_pick = None;
                        this.notice = None;
                        this.wardrobe_shop_pager = 0;
                        cx.notify();
                    })),
                );
            }
            content = content.child(filters);
            let parts = catalog
                .parts
                .values()
                .filter(|p| p.source == WardrobeSource::Shop)
                .filter(|p| self.wardrobe_shop_filter.is_none_or(|slot| p.slot == slot))
                .collect::<Vec<_>>();
            let pages = parts.len().div_ceil(PAGE_SIZE).max(1);
            let page = self.wardrobe_shop_pager.min(pages - 1);
            let mut grid = catalog_grid();
            for part in parts.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE) {
                grid = grid.child(self.wardrobe_item_card(part, cx));
            }
            content = content.child(grid).child(pagination(
                page,
                pages,
                |this, next| {
                    this.wardrobe_shop_pager = next;
                    this.wardrobe_shop_pick = None;
                    this.notice = None;
                },
                cx,
            ));
            if let Some(part) = self
                .wardrobe_shop_pick
                .as_ref()
                .and_then(|id| catalog.parts.get(id))
            {
                let id = part.id.clone();
                let owned = self.view.wardrobe.unlocked_parts.contains(&id);

                let rarity = super::catalog_ui::rarity_label(part.rarity);
                let button_label = if owned {
                    "立即穿戴".to_owned()
                } else {
                    format!("购买 {} 🪙", part.price)
                };
                let selected = div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .h(px(PURCHASE_HEIGHT))
                    .px(px(7.))
                    .rounded(px(10.))
                    .bg(rgb(0xfff4e6))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .truncate()
                                    .child(part.label.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(rgb(theme::TEXT_MUTED))
                                    .child(format!("{rarity} · {} 🪙", part.price)),
                            ),
                    )
                    .child(
                        mini_button("wardrobe-shop-selected-action", button_label, true).on_click(
                            cx.listener(move |this, _, window, cx| {
                                if owned {
                                    this.wear_shop_part(&id, window, cx);
                                } else {
                                    this.trade_part(&id, cx);
                                }
                            }),
                        ),
                    );
                content = content.child(selected);
            }
        }
        if self.wardrobe_shop_page == 1 {
            let bundles = catalog.wardrobe_bundles(&self.view.wardrobe);
            if !bundles.is_empty() {
                let pages = bundles.len().div_ceil(2).max(1);
                let page = self.wardrobe_shop_pager.min(pages - 1);
                let mut offers = div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .min_h(px(PRODUCTS_HEIGHT));
                for offer in bundles.iter().skip(page * 2).take(2) {
                    let complete = offer.owned_count == offer.part_ids.len();
                    let id = offer.id.clone();
                    let mut row = div()
                        .flex()
                        .flex_col()
                        .gap(px(5.))
                        .p(px(7.))
                        .rounded(px(9.))
                        .bg(rgb(0xfff4e6));
                    let heading = div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .truncate()
                                .child(offer.label.clone()),
                        )
                        .child(
                            div()
                                .px(px(5.))
                                .rounded_full()
                                .bg(rgb(0xffe7c2))
                                .text_size(px(9.))
                                .child("8折"),
                        )
                        .child(
                            div()
                                .text_size(px(9.))
                                .text_color(rgb(theme::TEXT_MUTED))
                                .whitespace_nowrap()
                                .child(format!(
                                    "已拥 {}/{}",
                                    offer.owned_count,
                                    offer.part_ids.len()
                                )),
                        );
                    row = row.child(heading);
                    let mut contents = div().flex().items_center().gap(px(4.));
                    for part_id in offer.part_ids.iter().take(4) {
                        if let Some(part) = catalog.parts.get(part_id) {
                            contents = contents.child(
                                div()
                                    .w(px(28.))
                                    .h(px(28.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(5.))
                                    .bg(rgb(0xffead2))
                                    .child(
                                        part_thumbnail(part)
                                            .map(|image| {
                                                gpui::img(image)
                                                    .size(px(28.))
                                                    .object_fit(gpui::ObjectFit::Contain)
                                                    .into_any_element()
                                            })
                                            .unwrap_or_else(|| {
                                                div()
                                                    .text_size(px(8.))
                                                    .child(part.label.clone())
                                                    .into_any_element()
                                            }),
                                    ),
                            );
                        }
                    }
                    let purchase = if complete {
                        mini_button(
                            gpui::SharedString::from(format!("bundle-{}", offer.id)),
                            "已集齐",
                            false,
                        )
                    } else {
                        mini_button(
                            gpui::SharedString::from(format!("bundle-{}", offer.id)),
                            format!("购买 {} 🪙", offer.price),
                            true,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.trade_bundle(&id, cx);
                        }))
                    };
                    row = row.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(4.))
                            .child(contents)
                            .child(purchase),
                    );
                    offers = offers.child(row);
                }
                content = content.child(offers).child(pagination(
                    page,
                    pages,
                    |this, next| {
                        this.wardrobe_shop_pager = next;
                        this.wardrobe_shop_pick = None;
                        this.notice = None;
                    },
                    cx,
                ));
            }
        }
        if self.wardrobe_shop_page == 2 {
            let pool = catalog
                .parts
                .values()
                .filter(|p| matches!(p.source, WardrobeSource::Shop | WardrobeSource::BlindBox))
                .collect::<Vec<_>>();
            let total = pool.len();
            let owned = pool
                .iter()
                .filter(|p| self.view.wardrobe.unlocked_parts.contains(&p.id))
                .count();
            content = content.child(
                div()
                    .p(px(8.))
                    .rounded(px(12.))
                    .bg(rgb(0xfff4e6))
                    .text_color(rgb(theme::TEXT))
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .text_size(px(12.))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(format!("已解锁 {owned} / {total} 件")),
                    )
                    .child(if owned == total {
                        "已集齐 · 重复部件返还金币".to_owned()
                    } else {
                        format!(
                            "再抽 {} 次必出新件",
                            5 - self.view.wardrobe.blindbox_draws % 5
                        )
                    })
                    .child(
                        div()
                            .text_size(px(10.))
                            .child("普通69% · 稀有24% · 史诗6% · 限定1%"),
                    ),
            );
            content = content.child(
                div()
                    .grid()
                    .grid_cols(2)
                    .gap(px(6.))
                    .child(
                        mini_button("blindbox-one", "单抽 120 🪙", true)
                            .on_click(cx.listener(|this, _, _, cx| this.draw_blindbox(1, cx))),
                    )
                    .child(
                        mini_button("blindbox-five", "五连 540 🪙", true)
                            .on_click(cx.listener(|this, _, _, cx| this.draw_blindbox(5, cx))),
                    ),
            );
            if !self.wardrobe_shop_results.is_empty() {
                let mut results = catalog_grid();
                for (index, result) in self.wardrobe_shop_results.iter().take(5).enumerate() {
                    let id = result.part_id.clone();
                    let Some(part) = catalog.parts.get(&id) else {
                        continue;
                    };
                    let badge = if result.is_new {
                        "NEW".to_owned()
                    } else {
                        format!("+{}🪙", result.refund_coins)
                    };
                    let tile =
                        catalog_tile(
                            format!("blindbox-result-{index}"),
                            part_thumbnail(part),
                            &part.label,
                            false,
                            Some((badge, result.is_new)),
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| this.wear_shop_part(&id, window, cx),
                        ));
                    results = results.child(tile);
                }
                content = content.child(results);
            }
        }
        let back = cx.listener(Self::back_click);
        let title = match self.wardrobe_shop_page {
            1 => "主题礼盒",
            2 => "服饰盲盒",
            _ => "服饰商城",
        };
        self.panel_frame(cx)
            .header(app_header("👗", title, coins, back))
            .child(self.shop_tabs(cx))
            .child(content)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_draw_random_adapter_consumes_ten_independent_samples() {
        let catalog = crate::pages::skins::catalog();
        let mut state = piggy_core::wardrobe::WardrobeState::default();
        let mut coins = 2_000;
        let bytes = (1u64..=10).flat_map(u64::to_le_bytes).collect::<Vec<_>>();
        let mut observed = Vec::new();
        let results =
            draw_wardrobe_with_bytes(catalog, &mut state, &mut coins, 5, &bytes, |sample| {
                observed.push(sample)
            })
            .unwrap();

        assert_eq!(observed, (1u64..=10).collect::<Vec<_>>());
        assert_eq!(results.len(), 5);
        assert!(coins < 2_000);
    }
}
