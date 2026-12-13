use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_shop_pick(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        if let Some(pick) = self.shop_pick.as_ref()
            && let Some(item) = item_by_key(&pick.key)
        {
            let quantity = pick.quantity;
            let total = item.price * i64::from(quantity);
            Some(
                div()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.))
                    .px(px(7.))
                    .py(px(6.))
                    .mb(px(8.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .text_size(px(10.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(
                        div()
                            .w_full()
                            .min_w_0()
                            .truncate()
                            .child(inline_label(format!("{} {}", item.emoji, item.label), 10.5)),
                    )
                    .child(
                        mini_button("shop-qty-minus", "-", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(pick) = this.shop_pick.as_mut() {
                                    pick.quantity = pick.quantity.saturating_sub(1).max(1);
                                }
                                cx.notify();
                            },
                        )),
                    )
                    .child(piggy_ui::juice::value(
                        "shop-quantity",
                        quantity.to_string(),
                        div().child(quantity.to_string()),
                    ))
                    .child(
                        mini_button("shop-qty-plus", "+", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                if let Some(pick) = this.shop_pick.as_mut() {
                                    pick.quantity = (pick.quantity + 1).min(99);
                                }
                                cx.notify();
                            },
                        )),
                    )
                    .child(piggy_ui::juice::value(
                        "shop-total",
                        total.to_string(),
                        div().child(inline_label(format!("{total} 🪙"), 10.5)),
                    ))
                    .child(
                        mini_button("shop-qty-buy", "买", true).on_click(cx.listener(
                            move |this, _, window, cx| {
                                let Some(pick) = this.shop_pick.clone() else {
                                    return;
                                };
                                this.notice = Some(this.buy_item(&pick.key, pick.quantity));
                                this.shop_pick = None;
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        mini_button("shop-qty-cancel", "算了", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.shop_pick = None;
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    ),
            )
        } else {
            None
        }
    }
}
