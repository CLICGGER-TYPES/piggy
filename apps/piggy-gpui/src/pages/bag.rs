use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_bag(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let shelf = self.bag_shelf;
        let back_route = self.bag_back;
        let on_back = cx.listener(move |this, _, window, cx| {
            this.route = back_route;
            this.notice = None;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });

        let mut chips = div().flex().flex_wrap().gap(px(5.)).mb(px(8.));
        for candidate in BagShelf::ALL {
            let count = self
                .view
                .inventory
                .iter()
                .filter(|(key, _)| item_by_key(key).map(|item| item.kind) == Some(candidate.kind()))
                .map(|(_, count)| *count)
                .sum::<i64>();
            let id = gpui::SharedString::from(format!("bag-shelf-{}", candidate.label()));
            chips = chips.child(
                filter_chip(
                    id,
                    candidate.emoji(),
                    candidate.label(),
                    Some(count),
                    candidate == shelf,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.bag_shelf = candidate;
                    this.notice = None;
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                })),
            );
        }

        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut count = 0;
        for (key, quantity) in &self.view.inventory {
            let Some(item) = item_by_key(key) else {
                continue;
            };
            if item.kind != shelf.kind() {
                continue;
            }
            count += 1;
            let key = key.clone();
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
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
            );
        }

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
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
            } else if effects.is_empty() {
                effects.push("这个物品没有数值效果。".to_string());
            }
            let confirm = mini_button("bag-confirm-use", "确认使用", true).on_click(cx.listener(
                move |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    if item.kind == ItemKind::Medicine {
                        this.apply_use_medicine(&key, window, cx);
                        return;
                    }
                    let message = this.use_bag_items(&key, qty);
                    this.notice = Some(message);
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
                    cx.notify();
                },
            ));
            let cancel = mini_button("bag-confirm-cancel", "取消", false).on_click(cx.listener(
                |this, _, window, cx| {
                    this.bag_confirm = None;
                    this.bag_confirm_qty = 1;
                    window.resize(size(px(this.panel_width()), px(this.height_for())));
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
            .child(app_header(
                shelf.emoji(),
                shelf.label(),
                Some("点一下确认使用".into()),
                on_back,
            ))
            .child(chips)
            .child(if count == 0 {
                empty_state("这个货架是空的。").into_any_element()
            } else {
                grid.into_any_element()
            })
    }
}
