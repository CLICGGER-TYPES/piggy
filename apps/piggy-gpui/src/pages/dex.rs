use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_dex(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let section = self.dex_section;
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            if this.dex_detail.is_some() {
                this.dex_detail = None;
            } else if this.dex_section.is_some() {
                this.dex_section = None;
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

        if let Some(detail) = self.dex_detail.clone() {
            let section = detail.section;
            let acquired = self.dex_acquired(section, &detail.key);
            let (label, emoji, description, source, rarity) = match section {
                DexSection::Forms | DexSection::Skins | DexSection::Fish => {
                    let entry = match section {
                        DexSection::Forms => FORMS.iter().find(|entry| entry.key == detail.key),
                        DexSection::Skins => SKINS.iter().find(|entry| entry.key == detail.key),
                        _ => FISH.iter().find(|entry| entry.key == detail.key),
                    };
                    entry
                        .map(|entry| {
                            (
                                entry.label.to_string(),
                                entry.emoji.to_string(),
                                entry.description.to_string(),
                                entry.source.to_string(),
                                entry.rarity.to_string(),
                            )
                        })
                        .unwrap_or_else(|| {
                            (
                                detail.key.clone(),
                                section.emoji().to_string(),
                                String::new(),
                                section.label().to_string(),
                                String::new(),
                            )
                        })
                }
                DexSection::Items => match item_by_key(&detail.key) {
                    Some(item) => {
                        let kind = match item.kind {
                            ItemKind::Food => "食物",
                            ItemKind::Bath => "洗浴",
                            ItemKind::Toy => "玩具",
                            ItemKind::Bait => "鱼饵",
                            ItemKind::Medicine => "药品",
                            ItemKind::Promotion => "晋升",
                        };
                        (
                            item.label.to_string(),
                            item.emoji.to_string(),
                            format!("{kind}类道具，售价 {} 金币。", item.price),
                            kind.to_string(),
                            String::new(),
                        )
                    }
                    None => (
                        detail.key.clone(),
                        "🎒".to_string(),
                        String::new(),
                        "道具".to_string(),
                        String::new(),
                    ),
                },
                DexSection::Souvenirs => {
                    let record = self
                        .view
                        .dex
                        .get("souvenirs")
                        .and_then(|dex| dex.get(&detail.key))
                        .cloned()
                        .unwrap_or(Value::Null);
                    (
                        record
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or(&detail.key)
                            .to_string(),
                        record
                            .get("emoji")
                            .and_then(Value::as_str)
                            .unwrap_or("🧳")
                            .to_string(),
                        record
                            .get("description")
                            .and_then(Value::as_str)
                            .unwrap_or("旅行带回来的纪念品。")
                            .to_string(),
                        "纪念品".to_string(),
                        String::new(),
                    )
                }
            };
            let unlocked = acquired.is_some();
            let count = acquired.unwrap_or(0);
            let title = if unlocked {
                format!("{emoji} {label}")
            } else {
                format!("🔒 未知{}", section.label())
            };
            let description_text = if unlocked {
                if description.is_empty() {
                    "还没有写下这段说明。".to_string()
                } else {
                    description
                }
            } else {
                "尚未解锁，继续玩就能收录。".to_string()
            };

            let info =
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(96.))
                            .rounded(px(22.))
                            .bg(rgb(section.color().hex()))
                            .shadow(vec![theme::tile_shadow(4.)])
                            .opacity(if unlocked { 1. } else { 0.35 })
                            .child(div().text_size(px(48.)).line_height(px(52.)).child(
                                if unlocked {
                                    emoji.clone()
                                } else {
                                    "❔".to_string()
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight(800.))
                            .text_color(rgb(theme::TEXT))
                            .child(title),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(if unlocked { "已收录" } else { "未解锁" })
                            .child(format!("· {source}"))
                            .child(if rarity.is_empty() {
                                "".to_string()
                            } else {
                                format!("· {}", rarity_label(&rarity))
                            }),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_center()
                            .text_size(px(10.5))
                            .line_height(px(17.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(description_text),
                    )
                    .child({
                        let mut facts = div()
                            .w_full()
                            .mt(px(6.))
                            .pt(px(8.))
                            .border_t(px(1.5))
                            .border_color(rgb(0xd4c4a8))
                            .border_dashed()
                            .child(key_value_row("分类", section.label()))
                            .child(key_value_row("获得次数", format!("{count} 次")))
                            .child(key_value_row("来源", source));
                        if !rarity.is_empty() {
                            facts = facts.child(key_value_row("稀有度", rarity_label(&rarity)));
                        }
                        facts
                    });

            let card = div()
                .relative()
                .rounded(px(20.))
                .border(px(1.5))
                .border_color(rgb(0xd4c4a8))
                .bg(rgb(0xf7f3df))
                .overflow_hidden()
                .child(card_dots())
                .child(div().relative().flex().flex_col().p(px(14.)).child(info));

            return content
                .child(app_header(
                    section.emoji(),
                    section.label(),
                    Some(if unlocked { "已收录" } else { "未解锁" }.into()),
                    on_back,
                ))
                .child(card);
        }

        let Some(section) = section else {
            let mut grid = div()
                .grid()
                .grid_cols(3)
                .gap_x(px(8.))
                .gap_y(px(10.))
                .pt(px(4.));
            for candidate in DexSection::ALL {
                let got = self.dex_got(candidate);
                let total = candidate.total(&self.view.dex);
                grid = grid.child(
                    dex_section_tile(candidate, got, total)
                        .id(gpui::SharedString::from(format!(
                            "dex-section-{}",
                            candidate.key()
                        )))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.dex_section = Some(candidate);
                            this.dex_detail = None;
                            this.notice = None;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        })),
                );
            }
            return content
                .child(app_header("📖", "图鉴", None, on_back))
                .child(grid);
        };

        let got = self.dex_got(section);
        let total = self.dex_entries_len(section);
        let mut grid = div().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let mut empty = false;

        match section {
            DexSection::Forms => {
                for entry in FORMS {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Skins => {
                for entry in SKINS {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Fish => {
                for entry in FISH {
                    let key = entry.key;
                    grid = grid.child(
                        dex_entry_tile(entry, self.dex_acquired(section, entry.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Items => {
                for item in ITEMS {
                    let entry = DexEntry {
                        key: item.key,
                        label: item.label,
                        emoji: item.emoji,
                        rarity: "",
                        description: "",
                        source: "",
                    };
                    let key = item.key;
                    grid = grid.child(
                        dex_entry_tile(&entry, self.dex_acquired(section, item.key), section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.to_string(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
            DexSection::Souvenirs => {
                let entries = self
                    .view
                    .dex
                    .get("souvenirs")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                empty = entries.is_empty();
                for (key, record) in entries {
                    let label = record
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or(&key)
                        .to_string();
                    let emoji = record
                        .get("emoji")
                        .and_then(Value::as_str)
                        .unwrap_or("🧳")
                        .to_string();
                    let count = record
                        .get("count")
                        .and_then(Value::as_i64)
                        .unwrap_or(1)
                        .max(1);
                    let entry_key = key.clone();
                    grid = grid.child(
                        dex_live_entry_tile(&emoji, &label, count, section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: entry_key.clone(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                }
            }
        }

        content
            .child(app_header(
                section.emoji(),
                section.label(),
                Some(format!("{got}/{total}").into()),
                on_back,
            ))
            .child(if empty {
                empty_state("这一页还没有收录内容。").into_any_element()
            } else {
                grid.into_any_element()
            })
    }
}
