use crate::*;
use gpui::prelude::*;
use gpui::{Background, ScrollHandle, img, linear_color_stop, linear_gradient};
use piggy_core::travel::{TRIPS, souvenir_by_key};

const DEFAULT_LOOK: DexEntry = DexEntry {
    key: "default",
    label: "默认小猪",
    emoji: "🐷",
    rarity: "",
    description: "熟悉的小猪。",
    source: "随版本收录",
};

const ITEM_FILTERS: [&str; 7] = ["已发现", "全部", "食物", "洗浴", "玩具", "药品", "晋升"];
const MUSEUM_COLORS: [u32; 4] = [0xe9f0e0, 0xe5eff3, 0xf1e8ed, 0xf3eddd];

#[derive(Default)]
pub(crate) struct DexBrowser {
    item_filter: usize,
    search: Option<Entity<TextField>>,
    list_scroll: ScrollHandle,
    detail_scroll: ScrollHandle,
    pub(super) achievement_filter: usize,
    pub(super) achievement_progress: bool,
}

pub(super) struct CollectionEntry {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) emoji: String,
    pub(super) description: String,
    pub(super) note: String,
    pub(super) unlocked: bool,
    pub(super) count: i64,
}

impl PiggyPanel {
    pub(crate) fn render_dex(&mut self, cx: &mut Context<Self>) -> gpui::Stateful<Div> {
        let Some(section) = self.dex_section else {
            let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
            let grid = DexSection::ALL.into_iter().fold(
                div()
                    .flex_none()
                    .grid()
                    .grid_cols(3)
                    .gap(px(10.))
                    .pt(px(4.)),
                |grid, candidate| {
                    let (got, total) = self.dex_progress(candidate);
                    grid.child(
                        dex_section_tile(candidate, got, total)
                            .id(gpui::SharedString::from(format!(
                                "dex-section-{}",
                                candidate.key()
                            )))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dex_section = Some(candidate);
                                this.dex_detail = None;
                                this.dex_browser
                                    .list_scroll
                                    .set_offset(point(px(0.), px(0.)));
                                this.notice = None;
                                this.resize_panel(window, cx);
                                cx.notify();
                            })),
                    )
                },
            );
            return panel_content()
                .child(app_header("📖", "图鉴", None, on_back))
                .child(grid);
        };

        let detail = self.dex_detail.clone();
        let scroll = if detail.is_some() {
            &self.dex_browser.detail_scroll
        } else {
            &self.dex_browser.list_scroll
        };
        let content = panel_content().track_scroll(scroll);
        if section == DexSection::Achievements {
            return self.render_achievements(content, detail.as_ref(), cx);
        }
        if let Some(detail) = detail {
            return self.render_dex_detail(content, &detail, cx);
        }
        let (got, total) = self.dex_progress(section);
        let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
        let content = content.child(app_header(
            section.emoji(),
            section.label(),
            Some(format!("{got}/{total}").into()),
            on_back,
        ));
        if section == DexSection::Items {
            return self.render_item_catalogue(content, cx);
        }
        let mut grid = div().flex_none().grid().grid_cols(3).gap(px(8.)).pt(px(4.));
        let entries = self.collection_entries(section);
        let card_width = (self.panel_width() - 2. * theme::CONTENT_PAD_X - 4. - 16.) / 3.;
        for (index, entry) in entries.into_iter().enumerate() {
            let body = if matches!(section, DexSection::Forms | DexSection::Skins) {
                look_card(
                    section,
                    &entry,
                    index,
                    card_width,
                    f32::from(self.view.anim_intensity) / 100.,
                )
            } else {
                museum_card(section, &entry, index)
            };
            grid = grid.child(
                body.id(gpui::SharedString::from(format!(
                    "dex-{}-{}",
                    section.key(),
                    entry.key
                )))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_dex_entry(section, &entry.key, window, cx);
                })),
            );
        }
        content.child(grid)
    }

    pub(super) fn reset_achievement_scroll(&self) {
        self.dex_browser
            .list_scroll
            .set_offset(point(px(0.), px(0.)));
    }

    pub(super) fn dex_back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dex_detail.take().is_none() && self.dex_section.take().is_none() {
            self.route = Route::Home;
        }
        self.notice = None;
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(super) fn open_dex_entry(
        &mut self,
        section: DexSection,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dex_detail = Some(DexDetail {
            section,
            key: key.into(),
        });
        self.dex_browser
            .detail_scroll
            .set_offset(point(px(0.), px(0.)));
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(super) fn dex_progress(&self, section: DexSection) -> (usize, usize) {
        match section {
            DexSection::Achievements | DexSection::Items => {
                (self.dex_got(section), self.dex_entries_len(section))
            }
            _ => {
                let entries = self.collection_entries(section);
                (
                    entries.iter().filter(|entry| entry.unlocked).count(),
                    entries.len(),
                )
            }
        }
    }

    pub(super) fn collection_entries(&self, section: DexSection) -> Vec<CollectionEntry> {
        let from_catalogue = |entry: &DexEntry| {
            let count = self.dex_acquired(section, entry.key).unwrap_or(0);
            let available = section == DexSection::Skins && entry.source != "职业解锁";
            CollectionEntry {
                key: entry.key.into(),
                name: entry.label.into(),
                emoji: entry.emoji.into(),
                description: entry.description.into(),
                note: if section == DexSection::Fish {
                    rarity_label(entry.rarity)
                } else {
                    entry.source
                }
                .into(),
                unlocked: count > 0 || available,
                count: count.max(i64::from(available)),
            }
        };
        match section {
            DexSection::Forms => FORMS.iter().map(from_catalogue).collect(),
            DexSection::Fish => FISH.iter().map(from_catalogue).collect(),
            DexSection::Skins => std::iter::once(&DEFAULT_LOOK)
                .chain(SKINS)
                .map(from_catalogue)
                .chain(self.view.custom_skins.iter().map(|entry| CollectionEntry {
                    key: entry.key.clone(),
                    name: entry.label.clone(),
                    emoji: entry.emoji.clone(),
                    description: entry.description.clone(),
                    note: format!("玩家 · {}", entry.author),
                    unlocked: true,
                    count: 1,
                }))
                .collect(),
            DexSection::Souvenirs => {
                let mut entries: Vec<_> = TRIPS
                    .iter()
                    .flat_map(|trip| trip.souvenirs)
                    .map(|item| {
                        let count = self.dex_acquired(section, item.key).unwrap_or(0);
                        CollectionEntry {
                            key: item.key.into(),
                            name: item.label.into(),
                            emoji: item.emoji.into(),
                            description: item.story.into(),
                            note: rarity_label(item.rarity).into(),
                            unlocked: count > 0,
                            count,
                        }
                    })
                    .collect();
                if let Some(records) = self.view.dex.get(section.key()).and_then(Value::as_object) {
                    entries.extend(
                        records
                            .iter()
                            .filter(|(key, _)| souvenir_by_key(key).is_none())
                            .map(|(key, record)| CollectionEntry {
                                key: key.clone(),
                                name: record["label"].as_str().unwrap_or(key).into(),
                                emoji: record["emoji"].as_str().unwrap_or("🧳").into(),
                                description: record["description"]
                                    .as_str()
                                    .unwrap_or("从远方带回来的记忆。")
                                    .into(),
                                note: "旅行".into(),
                                unlocked: true,
                                count: record["count"].as_i64().unwrap_or(1).max(1),
                            }),
                    );
                }
                entries
            }
            _ => Vec::new(),
        }
    }

    fn render_item_catalogue(
        &mut self,
        content: gpui::Stateful<Div>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let search = self
            .dex_browser
            .search
            .get_or_insert_with(|| {
                let input = cx.new(|cx| TextField::new("", "搜索已发现的道具", Some(40), cx));
                cx.observe(&input, |this, _, cx| {
                    if this.dex_section == Some(DexSection::Items) {
                        cx.notify();
                    }
                })
                .detach();
                input
            })
            .clone();
        let query = search.read(cx).content().trim().to_lowercase();
        let active = self.dex_browser.item_filter;
        let filters = ITEM_FILTERS.into_iter().enumerate().fold(
            div()
                .id("catalogue-filters")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(2.))
                .overflow_x_scroll()
                .mb(px(8.))
                .min_h(px(28.)),
            |row, (index, label)| {
                row.child(
                    filter_chip(
                        ("catalogue-filter", index),
                        "",
                        label,
                        None,
                        active == index,
                    )
                    .flex_none()
                    .px(px(4.))
                    .when(active == index, |button| {
                        button.bg(rgb(0xe59768)).border_color(rgb(0xd98758))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.dex_browser.item_filter = index;
                        this.dex_browser
                            .list_scroll
                            .set_offset(point(px(0.), px(0.)));
                        cx.notify();
                    })),
                )
            },
        );
        let mut rows = div().flex().flex_col().flex_none().gap(px(5.));
        let mut count = 0;
        for item in ITEMS.iter().filter(|item| item.kind != ItemKind::Dress) {
            let acquired = self.dex_acquired(DexSection::Items, item.key);
            let kind = item_kind_label(item.kind);
            let unlocked = acquired.is_some();
            if (active == 0 && !unlocked) || (active > 1 && ITEM_FILTERS[active] != kind) {
                continue;
            }
            let label = if unlocked { item.label } else { "未知道具" };
            let searchable = if unlocked {
                label.to_lowercase()
            } else {
                format!("未知{kind} 未知道具")
            };
            if !searchable.contains(&query) {
                continue;
            }
            count += 1;
            rows = rows.child(
                div()
                    .id(gpui::SharedString::from(format!(
                        "catalogue-item-{}",
                        item.key
                    )))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(if unlocked {
                        theme::BG_CONTENT
                    } else {
                        0xefede6
                    }))
                    .cursor_pointer()
                    .hover(|style| style.border_color(rgb(theme::BORDER)))
                    .child(if unlocked {
                        emoji_span(item.emoji, 20.).into_any_element()
                    } else {
                        div()
                            .w(px(20.))
                            .text_center()
                            .text_size(px(16.))
                            .text_color(rgb(theme::TEXT_2))
                            .child("◆")
                            .into_any_element()
                    })
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .text_color(rgb(if unlocked {
                                theme::TEXT_BODY
                            } else {
                                theme::TEXT_2
                            }))
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .truncate()
                                    .child(label),
                            )
                            .child(div().text_size(px(9.)).child(kind)),
                    )
                    .child(emoji_label(
                        acquired
                            .map_or_else(|| "🔒".into(), |quantity| format!("×{quantity}"))
                            .into(),
                        10.,
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_dex_entry(DexSection::Items, item.key, window, cx);
                    })),
            );
        }
        content
            .child(div().flex_none().child(search))
            .child(filters)
            .child(if count == 0 {
                empty_state("没有符合条件的道具。")
            } else {
                rows
            })
    }
}

pub(super) fn item_kind_label(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Food => "食物",
        ItemKind::Bath => "洗浴",
        ItemKind::Toy => "玩具",
        ItemKind::Medicine | ItemKind::Body | ItemKind::Revive => "药品",
        ItemKind::Promotion => "晋升",
        ItemKind::Bait => "鱼饵",
        ItemKind::Dress => "装扮",
    }
}

pub(super) fn collection_art(
    section: DexSection,
    entry: &CollectionEntry,
    edge: f32,
) -> AnyElement {
    let static_path = match section {
        DexSection::Skins => Some(format!("piggy-skin/{}", entry.key)),
        DexSection::Forms => Some(format!("piggy-skin/{}/idle", entry.key)),
        DexSection::Fish => Some(format!("piggy-fish/{}", entry.key)),
        _ => None,
    };
    let path = if section == DexSection::Skins {
        crate::desktop_pet::custom_skin_path(&entry.key).map(gpui::ImageSource::from)
    } else {
        None
    }
    .or_else(|| {
        static_path.map(|path| {
            gpui::ImageSource::from(if entry.unlocked {
                path
            } else {
                format!("silhouette/{path}")
            })
        })
    });
    if let Some(path) = path {
        return img(path)
            .size(px(edge))
            .object_fit(gpui::ObjectFit::Contain)
            .opacity(if entry.unlocked {
                1.
            } else if section == DexSection::Fish {
                0.32
            } else {
                0.35
            })
            .into_any_element();
    }
    emoji_span(entry.emoji.clone(), edge * 0.7)
        .opacity(if entry.unlocked { 1. } else { 0.45 })
        .into_any_element()
}

pub(super) fn lock_badge(size: f32) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px(size * 0.32))
        .border_1()
        .border_color(gpui::rgba(0xffffff80))
        .bg(rgb(0x55534d))
        .child(emoji_span("🔒", size * 0.55))
}

pub(super) fn foil(index: usize, acquired: bool) -> Background {
    if !acquired {
        return rgb(0xc9c7c0).into();
    }
    let pairs = [
        (0xf2aeb6, 0xf9dda3),
        (0x9bd9db, 0xb1b0f0),
        (0xc1a9ed, 0xffc5d5),
        (0xe8d391, 0xbbe8cd),
    ];
    let (first, second) = pairs[index % pairs.len()];
    linear_gradient(
        145.,
        linear_color_stop(rgb(first), 0.),
        linear_color_stop(rgb(second), 1.),
    )
}

fn look_card(
    section: DexSection,
    entry: &CollectionEntry,
    index: usize,
    card_width: f32,
    strength: f32,
) -> Div {
    let art_size = card_width * 0.72;
    div()
        .flex()
        .flex_col()
        .items_center()
        .min_w_0()
        .h(px(card_width * 1.25))
        .p(px(4.))
        .rounded(px(14.))
        .bg(foil(index, entry.unlocked))
        .shadow(vec![theme::soft_shadow()])
        .cursor_pointer()
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(3.))
                .rounded(px(10.))
                .overflow_hidden()
                .bg(rgb(if entry.unlocked { 0xfff9f3 } else { 0xe5e4e0 }))
                .when(entry.unlocked, |face| {
                    face.child(piggy_ui::components::holographic_shine(
                        ("dex-card-shine", index),
                        strength,
                    ))
                })
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(art_size))
                        .child(collection_art(section, entry, art_size))
                        .when(!entry.unlocked, |art| {
                            art.child(
                                div()
                                    .absolute()
                                    .inset(px(0.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(lock_badge(20.)),
                            )
                        }),
                )
                .child(
                    div()
                        .px(px(2.))
                        .max_w_full()
                        .truncate()
                        .text_center()
                        .text_size(px(10.))
                        .font_weight(FontWeight(800.))
                        .child(if entry.unlocked {
                            entry.name.clone()
                        } else {
                            format!("未知{}", section.label())
                        }),
                ),
        )
}

fn museum_card(section: DexSection, entry: &CollectionEntry, index: usize) -> Div {
    div()
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .justify_between()
        .gap(px(4.))
        .min_w_0()
        .h(px(84.))
        .p(px(5.))
        .rounded(px(10.))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(MUSEUM_COLORS[index % MUSEUM_COLORS.len()]))
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(theme::BORDER)))
        .child(collection_art(section, entry, 45.))
        .when(!entry.unlocked, |card| {
            card.child(
                div()
                    .absolute()
                    .top(px(3.))
                    .right(px(3.))
                    .child(emoji_span("🔒", 8.)),
            )
        })
        .child(
            div()
                .w_full()
                .flex_none()
                .truncate()
                .text_center()
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(if entry.unlocked {
                    theme::TEXT
                } else {
                    theme::TEXT_2
                }))
                .child(if entry.unlocked {
                    entry.name.clone()
                } else {
                    format!("未知{}", section.label())
                }),
        )
        .when(entry.unlocked, |card| {
            card.child(div().text_size(px(8.)).child(if entry.count > 1 {
                format!("{} · ×{}", entry.note, entry.count)
            } else {
                entry.note.clone()
            }))
        })
}
