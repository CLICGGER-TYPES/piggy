//! Sims 4 style Build/Buy chrome: top build bar, status strip and the
//! bottom docked two-row catalog drawer.
use super::super::catalog::{FurnitureCatalog, PACK_SERIES, series_short_label};
use super::*;
use bevy::{
    input::mouse::AccumulatedMouseScroll, ui::widget::NodeImageMode, window::PrimaryWindow,
};

pub(super) const GRID_COLS: usize = 7;
pub(super) const GRID_ROWS: usize = 2;
pub(super) const PAGE_SIZE: usize = GRID_COLS * GRID_ROWS;
const CARD_WIDTH: f32 = 112.;
const CARD_GAP: f32 = 8.;
const CARD_HEIGHT: f32 = 86.;

pub(super) const UI_CATEGORIES: [(Category, &str); 8] = [
    (Category::All, "全部"),
    (Category::Living, "座椅"),
    (Category::Kitchen, "桌台"),
    (Category::Bedroom, "床柜"),
    (Category::Ceiling, "灯具"),
    (Category::Plants, "绿植"),
    (Category::WallDecor, "墙饰"),
    (Category::Decor, "小物"),
];

pub(super) fn page_count(total: usize) -> usize {
    total.div_ceil(PAGE_SIZE).max(1)
}

pub(super) fn clamp_page(page: usize, pages: usize) -> usize {
    page.min(pages.saturating_sub(1))
}

pub(super) fn page_bounds(total: usize, page: usize) -> (usize, usize, usize) {
    let pages = page_count(total);
    let page = clamp_page(page, pages);
    let start = (page * PAGE_SIZE).min(total);
    let end = (start + PAGE_SIZE).min(total);
    (page, start, end)
}

fn entry_total(
    inventory: Option<&FurnitureCatalog>,
    active: Category,
    series_filter: &str,
) -> usize {
    match inventory {
        Some(catalog) => catalog
            .items()
            .iter()
            .filter(|entry| {
                FurnitureCatalog::category_matches(entry, active)
                    && (series_filter == "all" || entry.series == series_filter)
            })
            .count(),
        None => active.items().len(),
    }
}

fn furniture_name(kind: Kind, inventory: Option<&FurnitureCatalog>) -> String {
    if let Some(id) = kind.glb_id() {
        if let Some(entry) = inventory
            .and_then(|catalog| catalog.items().iter().find(|entry| entry.id.as_str() == id))
        {
            return entry.name.clone();
        }
        return kind.info().0.to_owned();
    }
    kind.info().0.to_owned()
}

pub(super) fn build_status_line(
    game: &Game,
    inventory: Option<&FurnitureCatalog>,
    collapsed: bool,
) -> String {
    if let Some((id, t)) = game.editor.selection {
        let name = furniture_name(t.kind, inventory);
        if id.is_some() {
            format!("正在移动：{name} · 左键确认落位 · R 旋转 · Del 收回 · 右键取消")
        } else {
            format!("正在摆放：{name} · 左键连续摆放 · R 旋转 · 右键取消")
        }
    } else if collapsed {
        "点选家具拎起移动 · 按 C 展开目录".to_owned()
    } else {
        "点选家具拎起移动 · 滚轮在目录上翻页 · C 收起目录".to_owned()
    }
}

#[derive(Component)]
pub struct CatalogPanel;

impl Painter<'_, '_, '_> {
    pub(super) fn build_bar(
        &mut self,
        game: &Game,
        inventory: Option<&FurnitureCatalog>,
        collapsed: bool,
    ) {
        let root = self
            .c
            .spawn((
                Root::BuildBar,
                Node {
                    position_type: PositionType::Absolute,
                    top: px(10),
                    left: percent(50),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(5),
                    ..default()
                },
                UiTransform::from_xy(percent(-50), px(0)),
                GlobalZIndex(12),
            ))
            .id();
        let bar = self
            .c
            .spawn((
                ChildOf(root),
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(7),
                    padding: UiRect::axes(px(10), px(6)),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(rgb(CREAM).with_alpha(0.97)),
                BorderColor::all(rgb(SAND)),
                Button {
                    action: Action::Panel,
                    base: CREAM,
                },
                UiJuice::still(),
                shade(),
            ))
            .id();
        self.button(bar, Action::Build(Edit::Cancel), CREAM, "", "选择/移动");
        self.button(bar, Action::Build(Edit::Rotate), CREAM, "", "旋转 (R)");
        self.button(bar, Action::Build(Edit::Stash), CREAM, "", "收回 (Del)");
        self.button(bar, Action::Build(Edit::Reset), CREAM, "", "重置");
        self.button(bar, Action::Build(Edit::Toggle), TEAL, "", "完成 (Esc)");

        let hint = self
            .c
            .spawn((
                ChildOf(root),
                Node {
                    padding: UiRect::axes(px(14), px(5)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..row()
                },
                BackgroundColor(rgb(CREAM).with_alpha(0.80)),
                BorderColor::all(rgb(SAND).with_alpha(0.75)),
                Button {
                    action: Action::Panel,
                    base: CREAM,
                },
                UiJuice::still(),
            ))
            .id();
        self.text(
            hint,
            &build_status_line(game, inventory, collapsed),
            13.,
            INK,
        );
    }

    pub(super) fn catalog(
        &mut self,
        active: Category,
        _style: Style,
        series_filter: &'static str,
        page: usize,
        collapsed: bool,
        inventory: Option<&FurnitureCatalog>,
    ) {
        let drawer = self
            .c
            .spawn((
                Root::Catalog,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(10),
                    right: px(10),
                    bottom: px(8),
                    ..default()
                },
                GlobalZIndex(9),
            ))
            .id();
        let panel = self.panel(
            drawer,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                width: percent(100),
                padding: UiRect::axes(px(10), px(if collapsed { 5 } else { 8 })),
                row_gap: px(if collapsed { 0 } else { 6 }),
                border_radius: BorderRadius::all(px(if collapsed { 16 } else { 20 })),
                overflow: Overflow::clip(),
                ..default()
            },
            CREAM,
        );
        self.c
            .entity(panel)
            .insert((UiJuice::new(Cue::Catalog, false), CatalogPanel));

        if collapsed {
            let bar = self
                .c
                .spawn((
                    ChildOf(panel),
                    Node {
                        width: percent(100),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    },
                ))
                .id();
            let label = self.c.spawn((ChildOf(bar), row())).id();
            self.text(label, "建造目录", 13., INK);
            self.text(label, "已收起", 12., MUTED);
            let expand = self.button(bar, Action::CatalogToggle, MINT, "", "展开目录");
            self.c
                .entity(expand)
                .insert(UiJuice::new(Cue::Catalog, false));
            return;
        }

        let entries = inventory.map(|catalog| {
            catalog
                .items()
                .iter()
                .filter(|entry| {
                    FurnitureCatalog::category_matches(entry, active)
                        && (series_filter == "all" || entry.series == series_filter)
                })
                .collect::<Vec<_>>()
        });
        let total = entries
            .as_ref()
            .map_or_else(|| entry_total(inventory, active, series_filter), Vec::len);
        let pages = page_count(total);
        let page = clamp_page(page, pages);

        let filters = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    width: percent(100),
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: px(8),
                    ..row()
                },
            ))
            .id();
        let tabs = self
            .c
            .spawn((
                ChildOf(filters),
                Node {
                    column_gap: px(5),
                    ..row()
                },
            ))
            .id();
        for &(category, label) in &UI_CATEGORIES {
            let button = self.button(tabs, Action::Category(category), PAPER, "", label);
            self.c
                .entity(button)
                .insert(UiJuice::new(Cue::Catalog, false));
        }
        let right = self
            .c
            .spawn((
                ChildOf(filters),
                Node {
                    column_gap: px(5),
                    ..row()
                },
            ))
            .id();
        let all = self.button(right, Action::Series("all"), PAPER, "", "全部");
        self.c.entity(all).insert(UiJuice::new(Cue::Catalog, false));
        for (key, _) in PACK_SERIES {
            let button = self.button(
                right,
                Action::Series(key),
                PAPER,
                "",
                series_short_label(key),
            );
            self.c
                .entity(button)
                .insert(UiJuice::new(Cue::Catalog, false));
        }
        self.text(right, &format!("{} / {}", page + 1, pages), 12., MUTED);
        let collapse = self.button(right, Action::CatalogToggle, MINT, "", "收起目录");
        self.c
            .entity(collapse)
            .insert(UiJuice::new(Cue::Catalog, false));

        let body = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    width: percent(100),
                    column_gap: px(8),
                    ..row()
                },
            ))
            .id();
        let prev = self.button(
            body,
            Action::CatalogPage(page.saturating_sub(1)),
            if page == 0 { DISABLED } else { PAPER },
            "",
            "<",
        );
        self.c
            .entity(prev)
            .insert(UiJuice::new(Cue::Catalog, false));

        let grid = self
            .c
            .spawn((
                ChildOf(body),
                Node {
                    width: px(GRID_COLS as f32 * CARD_WIDTH
                        + (GRID_COLS.saturating_sub(1)) as f32 * CARD_GAP),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: px(CARD_GAP),
                    row_gap: px(6),
                    ..default()
                },
            ))
            .id();

        if let Some(entries) = entries {
            let catalog = inventory.expect("entries require a catalog");
            let (_, start, _) = page_bounds(total, page);
            if total == 0 {
                self.text(grid, "这个分类暂时没有家具", 12., MUTED);
            }
            for (i, entry) in entries.into_iter().skip(start).take(PAGE_SIZE).enumerate() {
                let Some(kind) = catalog.kind(entry) else {
                    continue;
                };
                let card = self.button(grid, Action::Build(Edit::New(kind)), PAPER, "", "");
                self.c
                    .entity(card)
                    .insert(UiJuice::new(Cue::Card(i), false));
                let image = self.server.load(entry.thumb.clone());
                let font = self.assets.font.clone();
                let name = entry.name.clone();
                self.c.entity(card).with_children(|children| {
                    children
                        .spawn((
                            Node {
                                width: percent(100),
                                height: px(54),
                                flex_shrink: 0.,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border_radius: BorderRadius::all(px(9)),
                                ..default()
                            },
                            BackgroundColor(rgb(0xf1e7d6)),
                        ))
                        .with_children(|plate| {
                            plate.spawn((
                                Node {
                                    height: px(CARD_HEIGHT - 38.),
                                    max_width: percent(100),
                                    ..default()
                                },
                                ImageNode::new(image).with_mode(NodeImageMode::Auto),
                            ));
                        });
                    children.spawn((
                        Text::new(name),
                        TextFont {
                            font,
                            font_size: FontSize::Px(12.),
                            ..default()
                        },
                        TextLayout::no_wrap(),
                        TextColor(rgb(INK)),
                    ));
                });
            }
        } else {
            // Built-in fallback when the pack catalog has not loaded yet.
            let (_, start, _) = page_bounds(total, page);
            for (i, kind) in active
                .items()
                .into_iter()
                .skip(start)
                .take(PAGE_SIZE)
                .enumerate()
            {
                let (label, icon, _, _) = kind.info();
                let card = self.button(grid, Action::Build(Edit::New(kind)), PAPER, icon, label);
                self.c
                    .entity(card)
                    .insert(UiJuice::new(Cue::Card(i), false));
            }
        }

        let next = self.button(
            body,
            Action::CatalogPage((page + 1).min(pages.saturating_sub(1))),
            if page + 1 >= pages { DISABLED } else { PAPER },
            "",
            ">",
        );
        self.c
            .entity(next)
            .insert(UiJuice::new(Cue::Catalog, false));
    }
}

pub fn catalog_wheel(
    window: Single<&Window, With<PrimaryWindow>>,
    wheel: Res<AccumulatedMouseScroll>,
    game: Res<Game>,
    mut hud: ResMut<Hud>,
    inventory: Option<Res<FurnitureCatalog>>,
    panels: Query<(&ComputedNode, &UiGlobalTransform), With<CatalogPanel>>,
) {
    if !window.focused || !game.editor.active || hud.build_collapsed {
        return;
    }
    let dy = wheel.delta.y;
    if dy == 0. {
        return;
    }
    let Some(pointer) = window.physical_cursor_position() else {
        return;
    };
    if !panels
        .iter()
        .any(|(node, transform)| node.contains_point(*transform, pointer))
    {
        return;
    }
    let series_filter = if hud.series.is_empty() {
        "all"
    } else {
        hud.series
    };
    let total = entry_total(inventory.as_deref(), hud.category, series_filter);
    let pages = page_count(total);
    let current = clamp_page(hud.catalog_page, pages);
    let next = if dy > 0. {
        current.saturating_sub(1)
    } else {
        (current + 1).min(pages.saturating_sub(1))
    };
    if next != hud.catalog_page {
        hud.catalog_page = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_is_two_rows_of_seven_and_pages_fourteen() {
        assert_eq!((GRID_COLS, GRID_ROWS, PAGE_SIZE), (7, 2, 14));
        assert_eq!(page_count(250), 18);
        assert_eq!(page_count(98), 7);
        assert_eq!(page_count(0), 1);
        assert_eq!(page_count(14), 1);
        assert_eq!(page_count(15), 2);
        assert_eq!(clamp_page(99, page_count(250)), 17);
        assert_eq!(page_bounds(250, 17), (17, 238, 250));
        assert_eq!(page_bounds(250, 0), (0, 0, 14));
        assert_eq!(page_bounds(0, 4), (0, 0, 0));
    }

    #[test]
    fn eight_chinese_categories_keep_the_requested_labels() {
        let labels: Vec<_> = UI_CATEGORIES.iter().map(|(_, label)| *label).collect();
        assert_eq!(
            labels,
            [
                "全部", "座椅", "桌台", "床柜", "灯具", "绿植", "墙饰", "小物"
            ]
        );
    }
}
