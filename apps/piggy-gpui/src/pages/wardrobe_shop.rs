use crate::*;
use gpui::prelude::*;
use piggy_core::wardrobe::{WardrobeRarity, WardrobeSlot, WardrobeSource};
use std::collections::BTreeMap;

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

const FILTERS: [&str; 7] = ["全部", "肤色", "服饰", "头饰", "面饰", "手持", "背饰"];

impl PiggyPanel {
    fn wardrobe_filter_matches(&self, slot: WardrobeSlot) -> bool {
        match self.wardrobe_shop_filter {
            1 => slot == WardrobeSlot::Base,
            2 => slot == WardrobeSlot::Outfit,
            3 => slot == WardrobeSlot::Head,
            4 => slot == WardrobeSlot::Face,
            5 => slot == WardrobeSlot::Prop,
            6 => slot == WardrobeSlot::Back,
            _ => true,
        }
    }

    pub(crate) fn save_wardrobe_trade(
        &mut self,
        state: piggy_core::wardrobe::WardrobeState,
        coins: i64,
    ) -> Result<(), String> {
        let Some(mut save) = self.save.clone() else {
            return Err("当前没有可写入的存档，交易未完成。".into());
        };
        save.pig["wardrobe"] = serde_json::to_value(&state).map_err(|e| e.to_string())?;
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
                        "已购买，花费 {} 金币；点按已拥有商品即可去试穿。",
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

    fn part_preview(part_id: &str) -> Option<gpui::AnyElement> {
        let part = crate::pages::skins::catalog().parts.get(part_id)?;
        let mut slots = BTreeMap::from([(WardrobeSlot::Base, "peach".to_owned())]);
        slots.insert(part.slot, part.id.clone());
        crate::pages::wardrobe_ui::wardrobe_thumbnail(&slots).map(|image| {
            gpui::img(image)
                .size(px(62.))
                .object_fit(gpui::ObjectFit::Contain)
                .into_any_element()
        })
    }

    fn wardrobe_item_card(&self, id: String, cx: &mut Context<Self>) -> Div {
        let catalog = crate::pages::skins::catalog();
        let Some(part) = catalog.parts.get(&id) else {
            return div();
        };
        let owned = self.view.wardrobe.unlocked_parts.contains(&id);
        let blindbox = part.source == WardrobeSource::BlindBox;
        let rarity = match part.rarity {
            WardrobeRarity::Common => "普通",
            WardrobeRarity::Rare => "稀有",
            WardrobeRarity::Epic => "史诗",
            WardrobeRarity::Limited => "限定",
        };
        let mut card = div()
            .flex()
            .flex_wrap()
            .gap(px(7.))
            .w(px(220.))
            .min_w(px(160.))
            .max_w_full()
            .p(px(7.))
            .rounded(px(10.))
            .bg(rgb(0xfff8ee))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT));
        card = card.child(
            Self::part_preview(&id)
                .unwrap_or_else(|| div().w(px(62.)).h(px(62.)).into_any_element()),
        );
        card = card.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w(px(90.))
                .gap(px(2.))
                .child(div().text_size(px(12.)).child(part.label.clone()))
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_MUTED))
                        .child(format!("{rarity} · {}", part.theme)),
                ),
        );
        let action = if owned {
            "已拥有 · 去试穿".to_string()
        } else if blindbox {
            "🎲 去盲盒抽取".to_string()
        } else {
            format!("🪙 {} · 购买", part.price)
        };
        let id_click = id.clone();
        let button = mini_button(
            gpui::SharedString::from(format!("wardrobe-item-{id}")),
            action,
            owned,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            if owned {
                this.wear_shop_part(&id_click, window, cx);
            } else if blindbox {
                this.wardrobe_shop_page = 2;
                this.wardrobe_shop_open = true;
                this.wardrobe_shop_return = false;
                this.route = Route::App(AppKey::Shop);
                this.resize_panel(window, cx);
                cx.notify();
            } else {
                this.trade_part(&id_click, cx);
            }
        }));
        card.child(button)
    }

    pub(crate) fn render_wardrobe_shop(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let coins = Some(format!("🪙 {}", self.view.coins).into());
        let mut content = div()
            .id("wardrobe-shop-scroll")
            .max_h(px(340.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .p(px(8.))
            .overflow_y_scroll();
        let page_titles = ["👗 服饰商城", "🎁 主题礼盒", "🎲 服饰盲盒"];
        let mut tabs = div().flex().flex_wrap().gap(px(4.));
        for (index, title) in page_titles.iter().enumerate() {
            tabs = tabs.child(
                mini_button(
                    gpui::SharedString::from(format!("wardrobe-shop-page-{index}")),
                    *title,
                    self.wardrobe_shop_page == index as u8,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.wardrobe_shop_page = index as u8;
                    cx.notify();
                })),
            );
        }
        content = content.child(tabs);
        let catalog = crate::pages::skins::catalog();
        if self.wardrobe_shop_page == 0 {
            let mut filters = div().flex().flex_wrap().gap(px(4.));
            for (index, label) in FILTERS.iter().enumerate() {
                filters = filters.child(
                    mini_button(
                        gpui::SharedString::from(format!("wardrobe-shop-filter-{index}")),
                        *label,
                        self.wardrobe_shop_filter == index as u8,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.wardrobe_shop_filter = index as u8;
                        cx.notify();
                    })),
                );
            }
            content = content.child(filters);
            let mut grid = div().flex().flex_wrap().gap(px(5.));
            for part in catalog
                .parts
                .values()
                .filter(|p| {
                    p.source == WardrobeSource::Shop || p.source == WardrobeSource::BlindBox
                })
                .filter(|p| self.wardrobe_filter_matches(p.slot))
            {
                grid = grid.child(self.wardrobe_item_card(part.id.clone(), cx));
            }
            content = content
                .child(div().text_size(px(14.)).child("👗 服饰商城"))
                .child(grid);
        }
        if self.wardrobe_shop_page == 1 {
            let bundles = catalog.wardrobe_bundles(&self.view.wardrobe);
            if !bundles.is_empty() {
                content = content.child(div().text_size(px(14.)).child("🎁 主题礼盒"));
                for offer in bundles {
                    let complete = offer.owned_count == offer.part_ids.len();
                    let label = if complete {
                        format!("{} · 已集齐", offer.label)
                    } else {
                        format!(
                            "{} · 已拥有 {}/{} · 8折 {}金币",
                            offer.label,
                            offer.owned_count,
                            offer.part_ids.len(),
                            offer.price
                        )
                    };
                    let id = offer.id.clone();
                    let mut row = div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .p(px(7.))
                        .rounded(px(9.))
                        .bg(rgb(0xfff4e6))
                        .child(label);
                    let mut contents = div().flex().flex_wrap().gap(px(3.));
                    for part_id in &offer.part_ids {
                        if let Some(part) = catalog.parts.get(part_id) {
                            contents = contents.child(div().text_size(px(10.)).child(format!(
                                "{}{}",
                                if self.view.wardrobe.unlocked_parts.contains(part_id) {
                                    "✓ "
                                } else {
                                    "🔒 "
                                },
                                part.label
                            )));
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
                            format!("购买礼盒 · {}金币", offer.price),
                            true,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.trade_bundle(&id, cx);
                        }))
                    };
                    row = row.child(contents).child(purchase);
                    content = content.child(row);
                }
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
            let limited_total = pool
                .iter()
                .filter(|p| p.rarity == WardrobeRarity::Limited)
                .count();
            let limited_owned = pool
                .iter()
                .filter(|p| {
                    p.rarity == WardrobeRarity::Limited
                        && self.view.wardrobe.unlocked_parts.contains(&p.id)
                })
                .count();
            content = content.child(div().p(px(8.)).rounded(px(12.)).bg(rgb(0x432f66)).text_color(rgb(0xffffff)).child(format!("🎲 星光服饰盲盒 · 可抽款收集 {owned}/{total} · 限定 {limited_owned}/{limited_total}\n真实概率：普通 69% · 稀有 24% · 史诗 6% · 限定 1%\n保底：每第 5 抽若仍有未拥有款，必出未拥有款；重复返还 40/70/120/180 金币（按稀有度）\n保底进度：{}/5 · 单抽120 · 五连540", self.view.wardrobe.blindbox_draws % 5)));
            content = content.child(
                div()
                    .flex()
                    .gap(px(6.))
                    .child(
                        mini_button("blindbox-one", "抽一次 · 120", true)
                            .on_click(cx.listener(|this, _, _, cx| this.draw_blindbox(1, cx))),
                    )
                    .child(
                        mini_button("blindbox-five", "五连 · 540", true)
                            .on_click(cx.listener(|this, _, _, cx| this.draw_blindbox(5, cx))),
                    ),
            );
            let mut results = div().flex().flex_wrap().gap(px(5.));
            for (index, result) in self.wardrobe_shop_results.iter().enumerate() {
                let label = catalog
                    .parts
                    .get(&result.part_id)
                    .map(|p| p.label.as_str())
                    .unwrap_or("未知服饰");
                let text = if result.is_new {
                    format!("NEW! {label}")
                } else {
                    format!("重复 {label} +{}金币", result.refund_coins)
                };
                let mut tile = div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.))
                    .p(px(4.))
                    .bg(rgb(0xfff8ee))
                    .rounded(px(7.));
                if let Some(image) = Self::part_preview(&result.part_id) {
                    tile = tile.child(image);
                }
                tile = tile.child(div().text_size(px(10.)).child(text));
                if result.is_new {
                    let id = result.part_id.clone();
                    tile = tile.child(
                        mini_button(
                            gpui::SharedString::from(format!("wear-new-{index}")),
                            "立即穿戴",
                            true,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.wear_shop_part(&id, window, cx);
                            },
                        )),
                    );
                }
                results = results.child(tile);
            }
            content = content.child(results);
        }
        let back = cx.listener(|this, event, window, cx| {
            if this.wardrobe_shop_return {
                this.route = Route::App(AppKey::Skins);
                this.wardrobe_shop_open = false;
                this.wardrobe_shop_return = false;
                this.resize_panel(window, cx);
                cx.notify();
                return;
            }
            this.wardrobe_shop_open = false;
            Self::back_click(this, event, window, cx);
            this.resize_panel(window, cx);
            cx.notify();
        });
        let title = match self.wardrobe_shop_page {
            1 => "主题礼盒",
            2 => "服饰盲盒",
            _ => "服饰商城",
        };
        self.panel_frame(cx)
            .header(app_header("👗", title, coins, back))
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
