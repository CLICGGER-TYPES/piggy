//! Sims 4 style Build/Buy chrome: top build bar, status strip and the
//! bottom docked left-category / right-grid catalog drawer.
use super::super::catalog::{FurnitureCatalog, FurnitureEntry, PACK_SERIES, series_short_label};
use super::*;
use bevy::{
    input::mouse::AccumulatedMouseScroll, ui::widget::NodeImageMode, window::PrimaryWindow,
};

pub(super) const GRID_ROWS: usize = 2;
pub(super) const GRID_COLS_MIN: usize = 8;
pub(super) const GRID_COLS_MAX: usize = 9;
/// The legacy hand-built furniture series: 144 classic pieces that live
/// outside the photographed CC0 pack catalog.
pub(super) const CLASSIC_SERIES: &str = "classic";
const CARD_GAP: f32 = 5.;
const LEFT_WIDTH: f32 = 224.;
const PANEL_HEIGHT: f32 = 188.;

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

pub(super) fn page_size(cols: usize) -> usize {
    cols * GRID_ROWS
}

pub(super) fn page_count(total: usize, cols: usize) -> usize {
    total.div_ceil(page_size(cols)).max(1)
}

pub(super) fn clamp_page(page: usize, pages: usize) -> usize {
    page.min(pages.saturating_sub(1))
}

pub(super) fn page_bounds(total: usize, page: usize, cols: usize) -> (usize, usize, usize) {
    let pages = page_count(total, cols);
    let page = clamp_page(page, pages);
    let size = page_size(cols);
    let start = (page * size).min(total);
    let end = (start + size).min(total);
    (page, start, end)
}

pub(super) fn grid_cols(window_width: f32) -> usize {
    if window_width >= 1600. {
        GRID_COLS_MAX
    } else {
        GRID_COLS_MIN
    }
}

fn entry_total(
    inventory: Option<&FurnitureCatalog>,
    active: Category,
    series_filter: &str,
) -> usize {
    if series_filter == CLASSIC_SERIES {
        return classic_items(active).len();
    }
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

/// The eight tabs keep working under the classic filter, with the All tab
/// paging through every legacy kind. A few kinds repeat across the legacy
/// category lists, so All deduplicates to exactly 144 pieces.
fn classic_items(active: Category) -> Vec<Kind> {
    if active == Category::All {
        let mut kinds = Vec::with_capacity(144);
        for category in Category::ALL {
            for kind in category.items() {
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
        kinds
    } else {
        active.items().to_vec()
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

// Keep the wheel target on the unanimated drawer. Its contents shrink and
// slide in again whenever changing the page rebuilds the catalog.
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
                    row_gap: px(4),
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
                    padding: UiRect::axes(px(13), px(4)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::MAX,
                    ..row()
                },
                BackgroundColor(rgb(CREAM).with_alpha(0.72)),
                BorderColor::all(rgb(SAND).with_alpha(0.6)),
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
            12.,
            MUTED,
        );
    }

    /// One explicit card row of the two-row grid. Rows are filled with
    /// exactly `cols` cards on a full page so both lines always stay flush.
    fn card_row(&mut self, parent: Entity) -> Entity {
        self.c
            .spawn((
                ChildOf(parent),
                Node {
                    width: percent(100),
                    height: percent(50),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: px(CARD_GAP),
                    ..default()
                },
            ))
            .id()
    }

    /// Photographed pack card with its thumbnail plate and name strip.
    fn photo_card(&mut self, parent: Entity, entry: &FurnitureEntry, kind: Kind, index: usize) {
        let card = self.button(parent, Action::Build(Edit::New(kind)), PAPER, "", "");
        self.c
            .entity(card)
            .insert(UiJuice::new(Cue::Card(index), false));
        let image = self.server.load(entry.thumb.clone());
        let font = self.assets.font.clone();
        let name = entry.name.clone();
        self.c.entity(card).with_children(|children| {
            children
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(55),
                        flex_shrink: 0.,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(7)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(rgb(0xf1e7d6)),
                ))
                .with_children(|plate| {
                    plate.spawn((
                        Node {
                            height: px(47),
                            max_width: percent(100),
                            ..default()
                        },
                        ImageNode::new(image).with_mode(NodeImageMode::Auto),
                    ));
                });
            children
                .spawn((Node {
                    width: percent(100),
                    height: px(15),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },))
                .with_children(|label| {
                    label.spawn((
                        Text::new(name),
                        TextFont {
                            font,
                            font_size: FontSize::Px(11.),
                            ..default()
                        },
                        TextLayout::no_wrap(),
                        TextColor(rgb(INK)),
                    ));
                });
        });
    }

    /// Icon-style card for the classic legacy series, kept separate from the
    /// photographed pack cards so the two visual languages never mix.
    fn icon_card(&mut self, parent: Entity, kind: Kind, index: usize) {
        let (label, icon, _, _) = kind.info();
        let card = self.button(parent, Action::Build(Edit::New(kind)), PAPER, icon, label);
        self.c
            .entity(card)
            .insert(UiJuice::new(Cue::Card(index), false));
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn catalog(
        &mut self,
        active: Category,
        _style: Style,
        series_filter: &'static str,
        page: usize,
        cols: usize,
        collapsed: bool,
        filter_open: bool,
        inventory: Option<&FurnitureCatalog>,
    ) {
        let drawer = self
            .c
            .spawn((
                Root::Catalog,
                CatalogPanel,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(8),
                    right: px(8),
                    bottom: px(8),
                    ..default()
                },
                GlobalZIndex(9),
            ))
            .id();

        if collapsed {
            let bar = self.panel(
                drawer,
                Node {
                    width: percent(100),
                    height: px(46),
                    padding: UiRect::horizontal(px(14)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(16)),
                    ..row()
                },
                CREAM,
            );
            self.c.entity(bar).insert(UiJuice::new(Cue::Catalog, false));
            let label = self.c.spawn((ChildOf(bar), row())).id();
            self.text(label, "建造目录", 13., INK);
            self.text(label, "已收起", 12., MUTED);
            let expand = self.button(bar, Action::CatalogToggle, MINT, "", "展开目录");
            self.c
                .entity(expand)
                .insert(UiJuice::new(Cue::Catalog, false));
            return;
        }

        let panel = self.panel(
            drawer,
            Node {
                width: percent(100),
                height: px(PANEL_HEIGHT),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                padding: UiRect::axes(px(8), px(8)),
                column_gap: px(8),
                border_radius: BorderRadius::all(px(20)),
                overflow: Overflow::clip(),
                ..default()
            },
            CREAM,
        );
        self.c
            .entity(panel)
            .insert(UiJuice::new(Cue::Catalog, false));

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
        let pages = page_count(total, cols);
        let page = clamp_page(page, pages);

        // Floating ear tab attached above the top-right edge of the drawer.
        let ear = self.panel(
            drawer,
            Node {
                position_type: PositionType::Absolute,
                top: px(-32),
                right: px(0),
                padding: UiRect::axes(px(5), px(1)),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(5),
                border_radius: BorderRadius::all(px(12)),
                ..default()
            },
            CREAM,
        );
        let series_label = if series_filter == "all" {
            "全部"
        } else {
            series_short_label(series_filter)
        };
        let filter_label = format!(
            "筛选风格：{series_label} {}",
            if filter_open { "^" } else { "v" }
        );
        let filter = self.button(ear, Action::FilterToggle, PAPER, "", &filter_label);
        self.c
            .entity(filter)
            .insert(UiJuice::new(Cue::Catalog, false));
        self.text(ear, &format!("{}/{}", page + 1, pages), 12., MUTED);
        let collapse = self.button(ear, Action::CatalogToggle, MINT, "", "收起");
        self.c
            .entity(collapse)
            .insert(UiJuice::new(Cue::Catalog, false));

        if filter_open {
            let popup = self.panel(
                ear,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(34),
                    right: px(0),
                    width: px(188),
                    padding: UiRect::all(px(8)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(5),
                    border_radius: BorderRadius::all(px(14)),
                    ..default()
                },
                CREAM,
            );
            self.text(popup, "筛选风格", 12., MUTED);
            let choices = self
                .c
                .spawn((
                    ChildOf(popup),
                    Node {
                        width: px(170),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: px(4),
                        row_gap: px(4),
                        ..default()
                    },
                ))
                .id();
            let options = std::iter::once(("all", "全部"))
                .chain(std::iter::once((CLASSIC_SERIES, "经典")))
                .chain(
                    PACK_SERIES
                        .iter()
                        .map(|(key, _)| (*key, series_short_label(key))),
                );
            for (key, label) in options {
                let choice = self.button(choices, Action::Series(key), PAPER, "", label);
                self.c
                    .entity(choice)
                    .insert(UiJuice::new(Cue::Catalog, false));
            }
        }

        // Left column: clean 2 x 4 category matrix.
        let left = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    width: px(LEFT_WIDTH),
                    height: percent(100),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    align_items: AlignItems::Center,
                    align_content: AlignContent::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::axes(px(8), px(1)),
                    column_gap: px(6),
                    row_gap: px(5),
                    ..default()
                },
            ))
            .id();
        for &(category, label) in &UI_CATEGORIES {
            let button = self.button(left, Action::Category(category), PAPER, "", label);
            self.c
                .entity(button)
                .insert(UiJuice::new(Cue::Catalog, false));
        }

        self.c.spawn((
            ChildOf(panel),
            Node {
                width: px(1),
                height: percent(100),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(rgb(SAND).with_alpha(0.9)),
        ));

        // Right column: dense two-row item catalog filling the rest.
        let body = self
            .c
            .spawn((
                ChildOf(panel),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    height: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Stretch,
                    column_gap: px(6),
                    ..default()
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

        // Right column: two explicit card rows so a full page always lays
        // out as exactly cols per row. Flex wrap used to fit an extra card
        // on wide windows, leaving the second row short and ragged.
        let grid = self
            .c
            .spawn((
                ChildOf(body),
                Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    height: percent(100),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(6),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .id();
        let rows = [self.card_row(grid), self.card_row(grid)];

        if series_filter == CLASSIC_SERIES {
            let kinds = classic_items(active);
            let (_, start, _) = page_bounds(kinds.len(), page, cols);
            if kinds.is_empty() {
                self.text(grid, "这个分类暂时没有家具", 12., MUTED);
            }
            for (i, kind) in kinds
                .into_iter()
                .skip(start)
                .take(page_size(cols))
                .enumerate()
            {
                self.icon_card(rows[i / cols], kind, i);
            }
        } else if let Some(entries) = entries {
            let catalog = inventory.expect("entries require a catalog");
            let (_, start, _) = page_bounds(total, page, cols);
            if total == 0 {
                self.text(grid, "这个分类暂时没有家具", 12., MUTED);
            }
            for (i, entry) in entries
                .into_iter()
                .skip(start)
                .take(page_size(cols))
                .enumerate()
            {
                let Some(kind) = catalog.kind(entry) else {
                    continue;
                };
                self.photo_card(rows[i / cols], entry, kind, i);
            }
        } else {
            // Built-in fallback when the pack catalog has not loaded yet.
            let (_, start, _) = page_bounds(total, page, cols);
            for (i, kind) in active
                .items()
                .into_iter()
                .skip(start)
                .take(page_size(cols))
                .enumerate()
            {
                self.icon_card(rows[i / cols], kind, i);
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

#[allow(clippy::too_many_arguments)]
pub fn route_wheel(
    window: Single<&Window, With<PrimaryWindow>>,
    wheel: Res<AccumulatedMouseScroll>,
    game: Res<Game>,
    mut hud: ResMut<Hud>,
    inventory: Option<Res<FurnitureCatalog>>,
    mut rig: ResMut<Rig>,
    panels: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<CatalogPanel>>,
    surfaces: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<UiJuice>>,
) {
    let dy = wheel.delta.y;
    if !window.focused || game.transit.is_some() || dy == 0. {
        return;
    }
    let Some(pointer) = window.physical_cursor_position() else {
        return;
    };
    // Visible panels own the wheel even before entrance animations allow
    // clicks. Capture before checking page limits, collapse or edit mode.
    let hit =
        |(node, transform, visible): (&ComputedNode, &UiGlobalTransform, &InheritedVisibility)| {
            visible.get() && node.contains_point(*transform, pointer)
        };
    let catalog = game.editor.active && panels.iter().any(hit);
    if catalog || surfaces.iter().any(hit) {
        rig.over_ui = true;
    }
    if !catalog || hud.build_collapsed || hud.chat.open || hud.block_controls {
        return;
    }
    let cols = grid_cols(window.width());
    let series_filter = if hud.series.is_empty() {
        "all"
    } else {
        hud.series
    };
    let total = entry_total(inventory.as_deref(), hud.category, series_filter);
    let pages = page_count(total, cols);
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
    use bevy::input::mouse::MouseScrollUnit;

    fn wheel_app() -> App {
        let mut app = play::tests::input_app(true);
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .set_physical_cursor_position(Some(Vec2::splat(10.).as_dvec2()));
        *world.query::<&mut Projection>().single_mut(world).unwrap() =
            Projection::from(OrthographicProjection::default_3d());
        // Let the camera settle to the target each frame.
        world
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs(2));
        app
    }

    fn zoom(app: &mut App) -> f32 {
        app.update();
        let world = app.world_mut();
        let Projection::Orthographic(camera) = world.query::<&Projection>().single(world).unwrap()
        else {
            panic!("expected orthographic camera");
        };
        camera.scale
    }

    fn wheel_surface() -> impl Bundle {
        (
            ComputedNode {
                size: Vec2::splat(100.),
                ..default()
            },
            UiGlobalTransform::default(),
            InheritedVisibility::VISIBLE,
        )
    }

    #[test]
    fn catalog_wheel_pages_without_zoom_during_rebuild_at_limits_and_when_collapsed() {
        let mut app = wheel_app();
        app.world_mut().resource_mut::<Game>().editor.active = true;
        let mut hud = app.world_mut().resource_mut::<Hud>();
        hud.series = CLASSIC_SERIES;
        hud.catalog_page = 2;
        app.world_mut().spawn((CatalogPanel, wheel_surface()));
        let initial = zoom(&mut app);
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = 1.;
        for page in [1, 0, 0] {
            assert_eq!(zoom(&mut app), initial);
            assert_eq!(app.world().resource::<Hud>().catalog_page, page);
        }
        let mut hud = app.world_mut().resource_mut::<Hud>();
        hud.build_collapsed = true;
        hud.catalog_page = 2;
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = 0.;
        let collapsed = zoom(&mut app);
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = 1.;
        assert_eq!(zoom(&mut app), collapsed);
        assert_eq!(app.world().resource::<Hud>().catalog_page, 2);
    }

    #[test]
    fn visible_popup_captures_pixel_scroll_before_clicks_are_enabled() {
        let mut app = wheel_app();
        app.world_mut().resource_mut::<Hud>().menu = true;
        let popup = app
            .world_mut()
            .spawn((
                wheel_surface(),
                Button {
                    action: Action::Panel,
                    base: CREAM,
                },
                UiJuice::new(Cue::Menu, false),
            ))
            .id();
        let initial = zoom(&mut app);
        let mut wheel = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
        wheel.unit = MouseScrollUnit::Pixel;
        wheel.delta.y = 32.;
        assert_eq!(zoom(&mut app), initial);
        app.world_mut()
            .entity_mut(popup)
            .insert(InheritedVisibility::HIDDEN);
        assert!(zoom(&mut app) < initial);
    }

    #[test]
    fn grid_is_two_rows_of_eight_or_nine_and_pages_sixteen_or_eighteen() {
        assert_eq!(GRID_ROWS, 2);
        assert_eq!((GRID_COLS_MIN, GRID_COLS_MAX), (8, 9));
        assert_eq!(page_size(8), 16);
        assert_eq!(page_size(9), 18);
        assert_eq!(grid_cols(1152.), 8);
        assert_eq!(grid_cols(1680.), 9);
        assert_eq!(page_count(250, 8), 16);
        assert_eq!(page_count(250, 9), 14);
        assert_eq!(page_count(98, 8), 7);
        assert_eq!(page_count(0, 8), 1);
        assert_eq!(page_count(16, 8), 1);
        assert_eq!(page_count(17, 8), 2);
        assert_eq!(page_count(18, 9), 1);
        assert_eq!(page_count(19, 9), 2);
        assert_eq!(clamp_page(99, page_count(250, 8)), 15);
        assert_eq!(page_bounds(250, 15, 8), (15, 240, 250));
        assert_eq!(page_bounds(250, 0, 9), (0, 0, 18));
        assert_eq!(page_bounds(0, 4, 8), (0, 0, 0));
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

    #[test]
    fn filter_choices_keep_the_requested_order() {
        let options: Vec<_> = std::iter::once(("all", "全部"))
            .chain(std::iter::once((CLASSIC_SERIES, "经典")))
            .chain(
                PACK_SERIES
                    .iter()
                    .map(|(key, _)| (*key, series_short_label(key))),
            )
            .map(|(_, label)| label)
            .collect();
        assert_eq!(
            options,
            [
                "全部", "经典", "居家", "客厅", "厨房", "甜点", "花园", "暖灯", "冬庆", "市集",
                "书房", "卫浴", "娱乐"
            ]
        );
    }

    #[test]
    fn classic_series_pages_all_144_legacy_kinds_and_keeps_category_tabs() {
        assert_eq!(classic_items(Category::All).len(), 144);
        assert_eq!(classic_items(Category::Living).len(), 8);
        assert_eq!(
            classic_items(Category::Decor),
            Category::Decor.items().to_vec()
        );
        assert_eq!(entry_total(None, Category::All, CLASSIC_SERIES), 144);
        assert_eq!(entry_total(None, Category::Plants, CLASSIC_SERIES), 8);
        assert_eq!(page_count(144, 8), 9);
        assert_eq!(page_bounds(144, 8, 8), (8, 128, 144));
        // The pack catalog never hides the classic series.
        let catalog =
            FurnitureCatalog::from_json(include_str!("../../../assets/furniture/catalog.json"))
                .expect("bundled furniture catalog must remain loadable");
        assert_eq!(
            entry_total(Some(&catalog), Category::All, CLASSIC_SERIES),
            144
        );
        assert_eq!(entry_total(Some(&catalog), Category::All, "all"), 402);
    }
}
