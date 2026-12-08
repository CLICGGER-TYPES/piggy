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

        if self.dex_detail.is_some() {
            return self.render_dex_detail(cx);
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
                let total = self.dex_entries_len(candidate);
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
            DexSection::Achievements => {
                let mut groups = div().flex().flex_col().gap(px(3.));
                let mut seen: Vec<&'static str> = Vec::new();
                for entry in &self.view.achievements {
                    if seen.contains(&entry.def.group) {
                        continue;
                    }
                    seen.push(entry.def.group);
                    groups = groups.child(
                        div()
                            .text_size(px(10.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::TEXT_2))
                            .child(format!(
                                "{} {}",
                                entry.def.group,
                                self.view
                                    .achievements
                                    .iter()
                                    .filter(|v| v.def.group == entry.def.group && v.acquired)
                                    .count()
                            )),
                    );
                    let mut row = div().grid().grid_cols(4).gap(px(4.));
                    for item in self
                        .view
                        .achievements
                        .iter()
                        .filter(|v| v.def.group == entry.def.group)
                    {
                        let acquired = item.acquired.then_some(item.progress.max(1));
                        let key = item.def.key;
                        let fake = DexEntry {
                            key,
                            label: item.def.label,
                            emoji: item.def.emoji,
                            rarity: "",
                            description: item.def.description,
                            source: item.def.group,
                        };
                        row = row.child(
                            dex_entry_tile(&fake, acquired, section)
                                .id(gpui::SharedString::from(format!(
                                    "dex-entry-{}-{key}",
                                    section.key()
                                )))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.dex_detail = Some(DexDetail {
                                        section,
                                        key: key.to_string(),
                                    });
                                    window.resize(size(
                                        px(this.panel_width()),
                                        px(this.height_for()),
                                    ));
                                    cx.notify();
                                })),
                        );
                    }
                    groups = groups.child(row);
                }
                grid = groups;
            }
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
                for entry in &self.view.custom_skins {
                    let key = entry.key.clone();
                    let label = entry.label.clone();
                    let emoji = entry.emoji.clone();
                    let description = entry.description.clone();
                    grid = grid.child(
                        dex_live_entry_tile(&emoji, &label, 1, section)
                            .id(gpui::SharedString::from(format!(
                                "dex-entry-{}-{key}",
                                section.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_detail = Some(DexDetail {
                                    section,
                                    key: key.clone(),
                                });
                                window.resize(size(px(this.panel_width()), px(this.height_for())));
                                cx.notify();
                            })),
                    );
                    let _ = description;
                }
            }
            DexSection::Fish => {
                for entry in FISH.iter() {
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
                for item in ITEMS.iter().filter(|item| item.kind != ItemKind::Dress) {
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
