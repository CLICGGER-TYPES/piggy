use super::*;

impl PiggyPanel {
    pub(crate) fn open_fishing_basket(
        &mut self,
        previous: Route,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.fishing_basket_back = Some(previous);
        self.route = Route::App(AppKey::Fishing);
        self.notice = None;
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(super) fn render_fish_basket(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let on_back = cx.listener(|this, _, window, cx| {
            this.back_one_level();
            this.resize_panel(window, cx);
            cx.notify();
        });
        let fish_entries = self.view.fish_list.as_array().cloned().unwrap_or_default();
        let total: i64 = fish_entries
            .iter()
            .enumerate()
            .map(|(index, entry)| fish_entry_measure(entry, index as u64).1)
            .sum();
        let mut fish_rows = div().flex_none().flex().flex_col();
        if fish_entries.is_empty() {
            fish_rows = fish_rows.child(
                div()
                    .py(px(3.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("鱼篓还是空的"),
            );
        } else {
            for (index, entry) in fish_entries.iter().enumerate() {
                let icon = entry
                    .get("key")
                    .and_then(Value::as_str)
                    .filter(|key| FISH.iter().any(|species| species.key == *key))
                    .map_or_else(
                        || {
                            emoji_span(
                                entry
                                    .get("emoji")
                                    .and_then(Value::as_str)
                                    .unwrap_or("🐟")
                                    .to_owned(),
                                18.,
                            )
                            .into_any_element()
                        },
                        |key| {
                            gpui::img(format!("piggy-fish/{key}"))
                                .size(px(32.))
                                .object_fit(gpui::ObjectFit::Contain)
                                .into_any_element()
                        },
                    );
                let label = entry
                    .get("label")
                    .and_then(Value::as_str)
                    .unwrap_or("鱼")
                    .to_string();
                let rarity = entry
                    .get("rarity")
                    .and_then(Value::as_str)
                    .unwrap_or("common");
                let (size_cm, price) = fish_entry_measure(entry, index as u64);
                let (satiety_gain, _) = fish_feed_gain(price);
                let size = entry["sizeCm"].as_f64().unwrap_or(size_cm as f64);
                let max = entry["maxCm"]
                    .as_f64()
                    .or_else(|| {
                        piggy_core::fishing::fish_spec(entry["key"].as_str()?)
                            .map(|s| f64::from(s.max_cm))
                    })
                    .unwrap_or_default();
                let big = if max > 0. && size >= max * 0.85 {
                    " · 大个的！"
                } else {
                    ""
                };
                let stars = match rarity {
                    "legend" => "★★★★",
                    "rare" => "★★★☆",
                    "uncommon" => "★★☆☆",
                    _ => "★☆☆☆",
                };
                fish_rows = fish_rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .py(px(4.))
                        .border_b(px(1.))
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .border_dashed()
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("fish-select-{index}")),
                                if self.fish_selected.contains(&index) {
                                    "☑"
                                } else {
                                    "☐"
                                },
                                self.fish_selected.contains(&index),
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    if let Some(position) =
                                        this.fish_selected.iter().position(|value| *value == index)
                                    {
                                        this.fish_selected.remove(position);
                                    } else {
                                        this.fish_selected.push(index);
                                    }
                                    this.resize_panel(window, cx);
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            div()
                                .id(gpui::SharedString::from(format!("fish-detail-{index}")))
                                .flex_none()
                                .cursor_pointer()
                                .text_size(px(15.))
                                .child(icon)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.selected_fish = Some(index);
                                    cx.notify();
                                })),
                        )
                        .child(
                            div()
                                .id(gpui::SharedString::from(format!("fish-name-{index}")))
                                .flex()
                                .flex_1()
                                .min_w_0()
                                .flex_col()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.selected_fish = Some(index);
                                    cx.notify();
                                }))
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
                                        .child(format!("{stars}  {size:.1} cm{big}")),
                                ),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("sell-fish-{index}")),
                                format!("卖 +{price}"),
                                false,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.sell_caught_fish(index, window, cx);
                                },
                            )),
                        )
                        .child(
                            mini_button(
                                gpui::SharedString::from(format!("feed-fish-{index}")),
                                format!("喂 +{satiety_gain}"),
                                true,
                            )
                            .on_click(cx.listener(
                                move |this, _, window, cx| {
                                    this.feed_caught_fish(index, window, cx);
                                },
                            )),
                        ),
                );
            }
        }
        let fish_detail: AnyElement = match self.selected_fish {
            Some(index) => self
                .view
                .fish_list
                .as_array()
                .and_then(|fish| fish.get(index))
                .map(|entry| {
                    let label = entry.get("label").and_then(Value::as_str).unwrap_or("鱼");
                    let emoji = entry.get("emoji").and_then(Value::as_str).unwrap_or("🐟");
                    let rarity = entry
                        .get("rarity")
                        .and_then(Value::as_str)
                        .unwrap_or("common");
                    let (size, price) = fish_entry_measure(entry, index as u64);
                    let size = entry["sizeCm"].as_f64().unwrap_or(size as f64);
                    let caught = entry
                        .get("caughtAt")
                        .and_then(Value::as_i64)
                        .map(format_caught_at)
                        .unwrap_or_else(|| "—".to_string());
                    div()
                        .mb(px(6.))
                        .px(px(9.))
                        .py(px(7.))
                        .rounded(px(12.))
                        .border_2()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .bg(rgb(theme::BG_CONTENT))
                        .text_size(px(9.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_BODY))
                        .child(format!(
                            "📋 {emoji} {label} · {} · {size:.1} cm · 值{price}🪙 · 钓于 {caught}",
                            rarity_label(rarity)
                        ))
                        .into_any_element()
                })
                .unwrap_or_else(|| div().into_any_element()),
            None => div().into_any_element(),
        };
        let mut rarity_chips = div().flex().gap(px(4.)).flex_wrap();
        for (rarity, label) in [
            ("common", "普通"),
            ("uncommon", "少见"),
            ("rare", "稀有"),
            ("legend", "传说"),
        ] {
            let indices: Vec<usize> = fish_entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    entry
                        .get("rarity")
                        .and_then(Value::as_str)
                        .unwrap_or("common")
                        == rarity
                })
                .map(|(index, _)| index)
                .collect();
            if indices.is_empty() {
                continue;
            }
            let selected = indices
                .iter()
                .all(|index| self.fish_selected.contains(index));
            rarity_chips = rarity_chips.child(
                mini_button(
                    gpui::SharedString::from(format!("fish-rarity-{rarity}")),
                    format!("{label} {}", indices.len()),
                    selected,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    if !this.fish_selected.is_empty()
                        && this
                            .fish_selected
                            .iter()
                            .all(|index| indices.contains(index))
                        && !indices.is_empty()
                    {
                        this.fish_selected.clear();
                    } else {
                        this.fish_selected = indices.clone();
                    }
                    this.resize_panel(window, cx);
                    cx.notify();
                })),
            );
        }
        let valid_selected: Vec<usize> = self
            .fish_selected
            .iter()
            .copied()
            .filter(|index| *index < fish_entries.len())
            .collect();
        let selected_total: i64 = valid_selected
            .iter()
            .map(|index| fish_entry_measure(&fish_entries[*index], *index as u64).1)
            .sum();
        let mut selection_tools = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .mb(px(4.))
            .child(rarity_chips);
        if !valid_selected.is_empty() {
            let selected_count = valid_selected.len();
            let selected_indices = valid_selected.clone();
            let sell_selected = mini_button("sell-selected-fish", "卖出选中", true).on_click(
                cx.listener(move |this, _, window, cx| {
                    this.fish_sell_confirm = Some(selected_indices.clone());
                    this.resize_panel(window, cx);
                    cx.notify();
                }),
            );
            let clear = mini_button("clear-fish-selection", "清空", false).on_click(cx.listener(
                |this, _, window, cx| {
                    this.fish_selected.clear();
                    this.resize_panel(window, cx);
                    cx.notify();
                },
            ));
            selection_tools = selection_tools.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(inline_label(
                                format!("已选 {} 条 · {}🪙", selected_count, selected_total),
                                9.5,
                            )),
                    )
                    .child(sell_selected)
                    .child(clear),
            );
        }
        let undo_bar =
            if let Some(undo) = self
                .fish_sale_undo
                .last()
                .filter(|undo| fish_undo_available(undo.at, now_ms()))
            {
                let count = undo.count;
                let coins = undo.coins;
                let remaining =
                    ((FISH_UNDO_MS - (now_ms().saturating_sub(undo.at))).max(0) + 999) / 1000;
                let stack_len = self.fish_sale_undo.len();
                let mut label = format!("已卖 {count} 条 +{coins}🪙 · 剩余 {remaining}s");
                if stack_len > 1 {
                    label.push_str(&format!(" · 可撤销 {stack_len} 笔"));
                }
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .p(px(7.))
                    .mb(px(4.))
                    .rounded(px(10.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.))
                    .border_color(rgb(theme::BORDER))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(label),
                    )
                    .child(mini_button("undo-fish-sale", "撤销", false).on_click(
                        cx.listener(|this, _, window, cx| this.undo_fish_sale(window, cx)),
                    ))
                    .into_any_element()
            } else {
                div().into_any_element()
            };
        self.panel_frame(cx)
            .header(app_header(
                "🐟",
                "鱼篓",
                Some(if fish_entries.is_empty() {
                    "0 条".into()
                } else {
                    format!("{} 条 · 🪙 {total}", fish_entries.len()).into()
                }),
                on_back,
            ))
            .child(selection_tools)
            .child(undo_bar)
            .child(if fish_entries.is_empty() {
                div().into_any_element()
            } else {
                let all_indices: Vec<usize> = (0..fish_entries.len()).collect();
                let batch = mini_button("sell-all-fish", format!("全部卖出 {total}🪙"), false)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.fish_sell_confirm = Some(all_indices.clone());
                        this.resize_panel(window, cx);
                        cx.notify();
                    }));
                div()
                    .flex()
                    .justify_end()
                    .mb(px(4.))
                    .child(batch)
                    .into_any_element()
            })
            .child(if let Some(indices) = self.fish_sell_confirm.clone() {
                let valid: Vec<usize> = indices
                    .into_iter()
                    .filter(|index| *index < fish_entries.len())
                    .collect();
                let count = valid.len();
                let total: i64 = valid
                    .iter()
                    .map(|index| fish_entry_measure(&fish_entries[*index], *index as u64).1)
                    .sum();
                let confirm = mini_button("confirm-sell-all-fish", "确认卖出", true).on_click(
                    cx.listener(move |this, _, window, cx| {
                        this.sell_selected_fish(valid.clone(), window, cx);
                    }),
                );
                let cancel = mini_button("cancel-sell-all-fish", "取消", false).on_click(
                    cx.listener(|this, _, window, cx| {
                        this.fish_sell_confirm = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    }),
                );
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(6.))
                    .p(px(8.))
                    .mb(px(6.))
                    .rounded(px(12.))
                    .bg(rgb(theme::BG_INPUT))
                    .border(px(1.5))
                    .border_color(rgb(theme::PRIMARY))
                    .child(
                        div()
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT))
                            .child(inline_label(
                                format!("卖出 {count} 条鱼，共 {total}🪙"),
                                10.,
                            )),
                    )
                    .child(div().flex().gap(px(4.)).child(confirm).child(cancel))
                    .into_any_element()
            } else {
                div().into_any_element()
            })
            .child(fish_detail)
            .child(fish_rows)
    }
}
