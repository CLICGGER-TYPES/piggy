use crate::*;
use gpui::prelude::*;
use gpui::{Background, img, linear_color_stop, linear_gradient};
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
#[derive(Default)]
pub(crate) struct DexBrowser {
    item_filter: usize,
    last_query: String,
    search: Option<Entity<TextField>>,
    filters: std::collections::HashMap<Grid, usize>,
    pub(super) achievement_progress: bool,
}

pub(crate) struct CollectionEntry {
    pub(super) key: String,
    pub(super) name: String,
    pub(super) emoji: String,
    pub(super) description: String,
    pub(super) note: String,
    pub(super) unlocked: bool,
    pub(super) count: i64,
}

impl CollectionEntry {
    pub(super) fn preview(&self, section: DexSection, current: bool) -> super::hover::Preview {
        if section == DexSection::Skins {
            let status = if current {
                "已解锁 · 使用中".into()
            } else if self.unlocked {
                "已解锁".into()
            } else {
                format!(
                    "未解锁 · 完成{}工作后解锁",
                    self.name.trim_end_matches('猪')
                )
            };
            return super::hover::Preview::new(
                format!("{} {}", self.emoji, self.name),
                vec![
                    self.description.clone(),
                    format!("来源 · {}", self.note),
                    status,
                ],
            );
        }
        if self.unlocked {
            super::hover::Preview::new(
                format!("{} {}", self.emoji, self.name),
                vec![
                    self.description.clone(),
                    format!("{} · 已收集 ×{}", self.note, self.count),
                ],
            )
        } else {
            super::hover::Preview::summary(
                "🔒",
                section.label(),
                format!("{} · 尚未发现", self.note),
            )
        }
    }
}

impl PiggyPanel {
    pub(crate) fn render_dex(&mut self, cx: &mut Context<Self>) -> PanelFrame {
        let Some(section) = self.dex_section else {
            let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
            let grid = DexSection::ALL
                .into_iter()
                .fold(Tiles::default(), |grid, candidate| {
                    let (got, total) = self.dex_progress(candidate);
                    grid.child(
                        app_tile(
                            candidate.key(),
                            candidate.emoji(),
                            candidate.label(),
                            candidate.color(),
                            TileStyle {
                                note: Some(if total == 0 {
                                    "等待收录".into()
                                } else {
                                    format!("{got}/{total}").into()
                                }),
                                ..Default::default()
                            },
                        )
                        .id(gpui::SharedString::from(format!(
                            "dex-section-{}",
                            candidate.key()
                        )))
                        .tooltip(
                            super::hover::Preview::summary(
                                candidate.emoji(),
                                candidate.label(),
                                format!("已收集 {got}/{total} · 点选查看图鉴"),
                            )
                            .tooltip(),
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.dex_section = Some(candidate);
                                this.dex_detail = None;
                                this.reset_scroll();
                                this.notice = None;
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    )
                });
            return self
                .panel_frame(cx)
                .header(app_header("📖", "图鉴", None, on_back))
                .child(self.paged_tiles(Grid::Dex(None), grid, cx));
        };

        let detail = self.dex_detail.clone();
        let content = self.panel_frame(cx);
        if section == DexSection::Achievements {
            return self.render_achievements(content, detail.as_ref(), cx);
        }
        if let Some(detail) = detail {
            return self.render_dex_detail(content, &detail, cx);
        }
        let (got, total) = self.dex_progress(section);
        let on_back = cx.listener(|this, _, window, cx| this.dex_back(window, cx));
        let content = content.header(app_header(
            section.emoji(),
            section.label(),
            Some(format!("{got}/{total}").into()),
            on_back,
        ));
        if section == DexSection::Items {
            return self.render_item_catalogue(content, cx);
        }
        let key = Grid::Dex(Some(section));
        let content = content.child(self.catalogue_filters(key, &["全部", "已发现", "未发现"], cx));
        let active = self.catalogue_filter(key);
        let entries = self
            .collection_entries(section)
            .into_iter()
            .filter(|entry| active == 0 || entry.unlocked == (active == 1))
            .collect::<Vec<_>>();
        if entries.is_empty() {
            return content.child(super::grid::empty_tiles("没有符合条件的藏品"));
        }
        let mut grid = Tiles::default();
        for entry in entries {
            let in_use = section == DexSection::Skins && self.skin_in_use(&entry.key);
            let tile = collection_tile(section, &entry, in_use);
            grid = grid.child(
                tile.id(gpui::SharedString::from(format!(
                    "dex-{}-{}",
                    section.key(),
                    entry.key
                )))
                .tooltip(entry.preview(section, in_use).tooltip())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_dex_entry(section, &entry.key, window, cx)
                })),
            );
        }
        content.child(self.paged_tiles(key, grid, cx))
    }

    pub(super) fn catalogue_filter(&self, key: Grid) -> usize {
        self.dex_browser.filters.get(&key).copied().unwrap_or(0)
    }

    fn select_catalogue_filter(&mut self, key: Grid, index: usize) -> bool {
        if self.catalogue_filter(key) == index {
            return false;
        }
        if key == Grid::Extensions {
            self.clear_extension_selection();
            self.notice = None;
        }
        self.dex_browser.filters.insert(key, index);
        self.pager.reset(key);
        self.reset_scroll();
        true
    }

    pub(super) fn catalogue_filters(
        &self,
        key: Grid,
        labels: &[&'static str],
        cx: &mut Context<Self>,
    ) -> Div {
        let active = self.catalogue_filter(key);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(5.))
            .mb(px(10.))
            .children(labels.iter().enumerate().map(|(index, &label)| {
                catalogue_chip(index, label, index == active).on_click(cx.listener(
                    move |this, _, window, cx| {
                        if this.select_catalogue_filter(key, index) {
                            this.resize_panel(window, cx);
                            cx.notify();
                        }
                    },
                ))
            }))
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
        self.reset_scroll();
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

    pub(crate) fn collection_entries(&self, section: DexSection) -> Vec<CollectionEntry> {
        let from_catalogue = |entry: &DexEntry| {
            let count = self.dex_acquired(section, entry.key).unwrap_or(0);
            let available = section == DexSection::Skins && self.skin_unlocked(entry.key);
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
                    description: if entry.scenes.len() > 1 {
                        format!("{} · {} 个动作", entry.description, entry.scenes.len())
                    } else {
                        entry.description.clone()
                    },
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

    fn render_item_catalogue(&mut self, content: PanelFrame, cx: &mut Context<Self>) -> PanelFrame {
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
        let key = Grid::Dex(Some(DexSection::Items));
        if query != self.dex_browser.last_query {
            self.pager.reset(key);
            self.reset_scroll();
            self.dex_browser.last_query.clone_from(&query);
        }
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
                    catalogue_chip(index, label, active == index)
                        .px(px(4.))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.dex_browser.item_filter == index {
                                return;
                            }
                            this.dex_browser.item_filter = index;
                            this.pager.reset(key);
                            this.reset_scroll();
                            cx.notify();
                        })),
                )
            },
        );
        let mut rows = Tiles::default();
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
            let art = emoji_span(if unlocked { item.emoji } else { "❔" }, 21.).into_any_element();
            rows = rows.child(
                catalogue_tile(
                    DexSection::Items,
                    label,
                    unlocked,
                    acquired.filter(|&n| n > 1).map(|n| format!("×{n}")),
                    kind,
                    art,
                )
                .id(gpui::SharedString::from(format!(
                    "catalogue-item-{}",
                    item.key
                )))
                .tooltip(
                    super::hover::Preview::summary(
                        if unlocked { item.emoji } else { "❔" },
                        label,
                        match acquired {
                            Some(n) => format!("{kind} · 已收集 ×{n}"),
                            None => format!("{kind} · 尚未发现"),
                        },
                    )
                    .tooltip(),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_dex_entry(DexSection::Items, item.key, window, cx)
                })),
            );
        }
        content
            .child(div().flex_none().child(search))
            .child(filters)
            .child(if count == 0 {
                super::grid::empty_tiles("没有符合条件的道具。")
            } else {
                self.paged_tiles(key, rows, cx)
            })
    }
}

fn catalogue_chip(index: usize, label: &'static str, active: bool) -> gpui::Stateful<Div> {
    filter_chip(("catalogue-filter", index), "", label, None, active)
        .flex_none()
        .when(active, |b| b.bg(rgb(0xe59768)).border_color(rgb(0xd98758)))
}

pub(super) fn collection_tile(section: DexSection, entry: &CollectionEntry, current: bool) -> Div {
    let badge = if current {
        Some("使用中".to_owned())
    } else if entry.unlocked && entry.count > 1 {
        Some(format!("×{}", entry.count))
    } else {
        None
    };
    catalogue_tile(
        section,
        &entry.name,
        entry.unlocked,
        badge,
        &entry.note,
        collection_art(section, entry, 39.),
    )
}

pub(super) fn catalogue_tile(
    section: DexSection,
    name: &str,
    unlocked: bool,
    badge: Option<String>,
    note: &str,
    art: AnyElement,
) -> Div {
    app_tile(
        section.key(),
        "",
        name.to_owned(),
        section.color(),
        TileStyle {
            small: true,
            art: Some(art),
            locked: !unlocked,
            note: Some(note.to_owned().into()),
            quantity: badge.map(Into::into),
            ..Default::default()
        },
    )
}

pub(super) fn item_kind_label(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Food => "食物",
        ItemKind::Bath => "洗浴",
        ItemKind::Toy => "玩具",
        ItemKind::Medicine | ItemKind::Body | ItemKind::Revive => "药品",
        ItemKind::Promotion => "晋升",
        ItemKind::Bait => "鱼饵",
        ItemKind::Dress => "道具",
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
    .or_else(|| static_path.map(gpui::ImageSource::from));
    if let Some(path) = path {
        return img(path)
            .size(px(edge))
            .object_fit(gpui::ObjectFit::Contain)
            .grayscale(!entry.unlocked)
            .into_any_element();
    }
    emoji_span(entry.emoji.clone(), edge * 0.7).into_any_element()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reselecting_a_catalogue_filter_preserves_page_and_scroll() {
        let mut panel = PiggyPanel::new();
        for key in [
            Grid::Dex(Some(DexSection::Skins)),
            Grid::Dex(Some(DexSection::Achievements)),
            Grid::Extensions,
        ] {
            panel.route = Route::App(if let Grid::Dex(section) = key {
                panel.dex_section = section;
                AppKey::Dex
            } else {
                AppKey::Extensions
            });
            let size = panel.panel_size();
            panel.pager.reveal(key, HOME_PAGE_SIZE);
            panel.panel_scroll.set_offset(point(px(0.), px(-12.)));
            assert!(!panel.select_catalogue_filter(key, 0));
            assert_eq!(panel.pager.page(key, 2), 1);
            assert_eq!(panel.panel_scroll.offset().y, px(-12.));
            assert!(panel.select_catalogue_filter(key, 1));
            assert_eq!(panel.pager.page(key, 2), 0);
            assert_eq!(panel.panel_scroll.offset().y, px(0.));
            assert_eq!(panel.panel_size(), size);
        }
    }

    #[test]
    fn legacy_skin_acquisition_count_is_normalized_for_all_catalogue_views() {
        let mut panel = PiggyPanel::new();
        panel.view.dex = serde_json::json!({
            "skins": {
                "mint": {"firstAt": 123, "count": 11, "future": "preserved"},
                "chef": {"firstAt": 456, "count": 2}
            },
            "items": {"apple": {"firstAt": 50, "count": 7}}
        });

        let entries = panel.collection_entries(DexSection::Skins);
        assert_eq!(
            entries
                .iter()
                .find(|entry| entry.key == "mint")
                .unwrap()
                .count,
            1
        );
        assert_eq!(
            entries
                .iter()
                .find(|entry| entry.key == "chef")
                .unwrap()
                .count,
            1
        );
        assert_eq!(panel.dex_got(DexSection::Skins), 2);
        assert_eq!(panel.dex_acquired(DexSection::Items, "apple"), Some(7));
        assert_eq!(panel.view.dex["skins"]["mint"]["count"], 11);
        assert_eq!(panel.view.dex["skins"]["mint"]["future"], "preserved");
    }
}
