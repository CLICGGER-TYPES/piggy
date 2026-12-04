use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_travel(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.recall_confirm = false;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let colors = [
            TileColor::Green,
            TileColor::Pink,
            TileColor::Orange,
            TileColor::Lime,
            TileColor::Blue,
            TileColor::Teal,
            TileColor::Brown,
            TileColor::Red,
            TileColor::Yellow,
        ];
        let astronaut_unlocked = self.dex_acquired(DexSection::Skins, "astronaut").is_some();
        let mut list = div().flex().flex_col();
        for (index, trip) in TRIPS.iter().enumerate() {
            let trip: &'static piggy_core::travel::Trip = trip;
            let color = colors[index % colors.len()];
            let rarity = match best_rarity(trip) {
                "legend" => "🟡传说",
                "rare" => "🔵稀有",
                _ => "⚪普通",
            };
            let right_note = if trip.requires.is_empty() {
                format!("纪念品 {} · 最高 {}", trip.souvenirs.len(), rarity)
            } else {
                format!("需 {}", trip.requires)
            };
            let control = if let Some(reason) = travel_block_reason(
                trip,
                self.view.coins,
                self.view.satiety,
                self.view.health,
                astronaut_unlocked,
                self.view.activity.is_some(),
            ) {
                div()
                    .flex_none()
                    .max_w(px(76.))
                    .truncate()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(reason)
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("travel-{}", trip.key)),
                    "出发",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_travel(trip, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(5.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(34.))
                            .rounded(px(10.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(18.)).child(trip.emoji)),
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
                                    .child(trip.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} 分钟 · {}🪙 · 心情+{}",
                                        trip.minutes, trip.cost, trip.happiness
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("🍚{}", trip.satiety)),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(right_note),
                            ),
                    )
                    .child(control),
            );
        }

        let active_banner: AnyElement = if let Some(activity) = self.view.activity.clone() {
            let left = activity.seconds_left(now_ms());
            let refund = activity.recall_refund(now_ms());
            let mut card = div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .mb(px(6.))
                .px(px(9.))
                .py(px(6.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT));
            let title = if self.recall_confirm {
                format!("召回「{}」？", activity.label)
            } else {
                let status = if left == 0 {
                    "已到时间".to_string()
                } else {
                    format!("{} 后回来", format_clock(left))
                };
                format!(
                    "{} 旅途中 · {} · {}",
                    activity.emoji, activity.label, status
                )
            };
            let mut top = div().flex().items_center().justify_between().child(title);
            if self.recall_confirm {
                top =
                    top.child(
                        div()
                            .flex()
                            .gap(px(4.))
                            .child(mini_button("recall-cancel", "取消", false).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.recall_confirm = false;
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                }),
                            ))
                            .child(mini_button("recall-confirm", "确认召回", true).on_click(
                                cx.listener(|this, _, window, cx| this.recall_travel(window, cx)),
                            )),
                    );
            } else {
                let mut actions = div().flex().gap(px(4.)).child(
                    mini_button("recall-travel", "召回", false).on_click(cx.listener(
                        |this, _, window, cx| {
                            this.recall_confirm = true;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        },
                    )),
                );
                if left == 0 {
                    actions = actions.child(
                        mini_button("settle-travel", "结算", true)
                            .on_click(cx.listener(|this, _, _, cx| this.settle_travel(cx))),
                    );
                }
                top = top.child(actions);
            }
            card = card.child(top);
            if self.recall_confirm {
                card = card.child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "按剩余时间退：+{}🪙 · -{}💗 · +{}🍚",
                            refund.coins, refund.happiness, refund.satiety
                        )),
                );
            }
            card.into_any_element()
        } else {
            div().into_any_element()
        };
        let owned = self
            .view
            .souvenir_list
            .as_array()
            .cloned()
            .unwrap_or_default();
        let souvenirs = owned.len();
        let mut souvenir_rows = div().flex().flex_col();
        if owned.is_empty() {
            souvenir_rows = souvenir_rows.child(
                div()
                    .py(px(3.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("还没有纪念品，先去旅行。"),
            );
        } else {
            for (index, entry) in owned.iter().enumerate() {
                let key = entry
                    .as_str()
                    .or_else(|| entry.get("key").and_then(Value::as_str))
                    .unwrap_or_default();
                let catalog = souvenir_by_key(key);
                let emoji = catalog
                    .map(|(_, souvenir)| souvenir.emoji)
                    .or_else(|| entry.get("emoji").and_then(Value::as_str))
                    .unwrap_or("🧳")
                    .to_string();
                let label = catalog
                    .map(|(_, souvenir)| souvenir.label)
                    .or_else(|| entry.get("label").and_then(Value::as_str))
                    .unwrap_or(key)
                    .to_string();
                let rarity = catalog
                    .map(|(_, souvenir)| souvenir.rarity)
                    .or_else(|| entry.get("rarity").and_then(Value::as_str))
                    .unwrap_or("common");
                let price = catalog.map(|(_, souvenir)| souvenir.price).unwrap_or(0);
                souvenir_rows = souvenir_rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.))
                        .py(px(3.))
                        .border_b(px(1.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .border_dashed()
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(14.))
                                .child(gpui::SharedString::from(emoji)),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(10.))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(rgb(theme::TEXT))
                                        .child(gpui::SharedString::from(label)),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(theme::TEXT_2))
                                        .child(rarity_label(rarity)),
                                ),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("sell-souvenir-{index}")),
                                format!("卖掉 +{price}🪙"),
                                true,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.sell_souvenir(index, window, cx);
                                },
                            )),
                        ),
                );
            }
        }
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🧳",
                "旅行",
                Some(format!("{} 地点", TRIPS.len()).into()),
                on_back,
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .items_center()
                    .mb(px(6.))
                    .px(px(9.))
                    .py(px(7.))
                    .rounded(px(12.))
                    .border_2()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG_CONTENT))
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(format!("🪙 {}", self.view.coins))
                    .child(format!("💗 {}", self.view.happiness))
                    .child(format!("🍚 {}", self.view.satiety))
                    .child(format!("🧳 {souvenirs}")),
            )
            .child(active_banner)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("出发会写回金币 / 心情 / 饱食 / 纪念品；纪念品可卖掉换金币。"),
            )
            .child(section_title("纪念品", None))
            .child(souvenir_rows)
            .child(div().mt(px(6.)).child(section_title("目的地", None)))
            .child(list)
    }
}
