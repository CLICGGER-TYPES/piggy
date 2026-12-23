//! Three rows per page, with independent positions for each shelf and catalogue.
use crate::*;
use gpui::{MouseButton, prelude::*};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Grid {
    Home,
    Bag(BagShelf),
    Shop(Option<ShopShelf>),
    Extensions,
    ExtensionShelf(&'static str),
    Study(Option<&'static str>),
    Interests,
    Work(Option<&'static str>),
    Travel,
    Dex(Option<DexSection>),
    Settings,
}

#[derive(Default)]
pub(crate) struct Pager {
    positions: HashMap<Grid, usize>,
    drag: Option<gpui::Point<gpui::Pixels>>,
    wheel: Option<(Grid, Instant)>,
}

impl Pager {
    pub(crate) fn reset(&mut self, key: Grid) {
        self.positions.remove(&key);
    }

    pub(crate) fn reveal(&mut self, key: Grid, index: usize) {
        self.positions.insert(key, index / HOME_PAGE_SIZE);
    }

    pub(crate) fn page(&self, key: Grid, pages: usize) -> usize {
        self.positions
            .get(&key)
            .copied()
            .unwrap_or(0)
            .min(pages.saturating_sub(1))
    }
}

#[derive(Default)]
pub(crate) struct Tiles(Vec<AnyElement>);

impl ParentElement for Tiles {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(elements);
    }
}

pub(crate) fn pager_height(count: usize) -> f32 {
    match count.div_ceil(HOME_PAGE_SIZE) {
        0 | 1 => 0.,
        2..=6 => 20.,
        _ => 34.,
    }
}

// Keep the footer even when a filter leaves a single page or no matches.
// Home has a compact dot strip and its own fixed-height shell.
const GRID_HEIGHT: f32 = NINE_GRID_HEIGHT - 65.;
pub(crate) const GRID_FOOTER: f32 = 34.;
const PAGED_HEIGHT: f32 = GRID_HEIGHT + GRID_FOOTER;

pub(super) fn empty_tiles(message: impl Into<gpui::SharedString>) -> Div {
    empty_state(message).flex_none().h(px(PAGED_HEIGHT))
}

fn page_grid() -> Div {
    tile_grid().h(px(GRID_HEIGHT))
}

fn footer_height(key: Grid, count: usize) -> f32 {
    if key == Grid::Home {
        pager_height(count).max(20.)
    } else {
        GRID_FOOTER
    }
}

fn wheel_step(x: f32, y: f32) -> isize {
    let delta = if x.abs() > y.abs() { x } else { y };
    if delta.abs() < 4. {
        0
    } else {
        -delta.signum() as isize
    }
}

impl PiggyPanel {
    fn set_grid_page(&mut self, key: Grid, page: usize, cx: &mut Context<Self>) {
        if key == Grid::Home {
            self.home_page_step(page as isize - self.home_page as isize);
        } else {
            self.pager.positions.insert(key, page);
            match key {
                Grid::Bag(_) => {
                    self.bag_diary_index = None;
                    self.bag_souvenir = None;
                    self.bag_confirm = None;
                    self.stop_bag_hold(cx);
                }
                Grid::Shop(_) => self.shop_pick = None,
                Grid::Extensions => self.clear_extension_selection(),
                Grid::Work(_) => self.work_pick = None,
                _ => {}
            }
        }

        cx.notify();
    }

    pub(crate) fn paged_tiles(&self, key: Grid, tiles: Tiles, cx: &mut Context<Self>) -> Div {
        let pages = tiles.0.len().div_ceil(HOME_PAGE_SIZE).max(1);
        let active = if key == Grid::Home {
            self.home_page.min(pages - 1)
        } else {
            self.pager.page(key, pages)
        };
        let catalogue = matches!(key, Grid::Dex(Some(_)));
        let footer = footer_height(key, tiles.0.len());
        // A fresh entrance animation per page/slot briefly hides the new
        // contents. Keep only the enclosing panel's initial entry motion.
        let grid = page_grid().children(
            tiles
                .0
                .into_iter()
                .skip(active * HOME_PAGE_SIZE)
                .take(HOME_PAGE_SIZE),
        );
        if pages == 1 {
            return div()
                .flex_none()
                .flex()
                .flex_col()
                .child(grid)
                .child(div().flex_none().h(px(footer)));
        }
        let step = move |delta: isize| active.saturating_add_signed(delta).min(pages - 1);
        let wheel =
            cx.listener(move |this, event: &gpui::ScrollWheelEvent, _, cx| {
                let delta = event.delta.pixel_delta(px(20.));
                let next = step(wheel_step(delta.x.into(), delta.y.into()));
                if next == active {
                    return;
                }
                cx.stop_propagation();
                if this.pager.wheel.is_some_and(|(last, at)| {
                    last == key && at.elapsed() < Duration::from_millis(450)
                }) {
                    return;
                }
                this.pager.wheel = Some((key, Instant::now()));
                this.set_grid_page(key, next, cx);
            });
        // The home panel is a single pager. Its empty slots, footer and
        // hover tips should scroll just like the tiles. Other grids share
        // their window with independently scrollable controls.
        let grid = if key == Grid::Home {
            grid.child(
                gpui::canvas(
                    |_, _, _| (),
                    move |_, _, window, _| {
                        window.on_mouse_event(move |event, phase, window, cx| {
                            if phase == gpui::DispatchPhase::Capture {
                                wheel(event, window, cx);
                            }
                        });
                    },
                )
                .absolute(),
            )
        } else {
            grid.on_scroll_wheel(wheel)
        };
        let grid = grid
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, _| {
                    this.pager.drag = Some(event.position);
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.pager.drag = None),
            )
            .capture_any_mouse_up(cx.listener(move |this, event: &gpui::MouseUpEvent, _, cx| {
                if event.button != MouseButton::Left {
                    return;
                }
                let Some(start) = this.pager.drag.take() else {
                    return;
                };
                let dx = f32::from(event.position.x - start.x);
                let dy = f32::from(event.position.y - start.y);
                if dx.abs() >= 6. && dx.abs() >= dy.abs() {
                    cx.stop_propagation();
                    let next = step(if dx < 0. { 1 } else { -1 });
                    if dx.abs() > 40. && next != active {
                        this.set_grid_page(key, next, cx);
                    }
                }
            }));
        let mut controls = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .h(px(footer))
            .pt(px(7.));
        if pages > 6 || catalogue {
            for (delta, label) in [(-1, "‹"), (1, "›")] {
                let next = step(delta);
                if delta == 1 {
                    controls = controls.child(
                        div()
                            .w(px(52.))
                            .text_center()
                            .text_size(px(10.))
                            .child(format!("{} / {pages}", active + 1)),
                    );
                }
                controls = controls.child(
                    div()
                        .id(label)
                        .size(px(23.))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(theme::BORDER_LIGHT))
                        .bg(rgb(theme::BG_INPUT))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(14.))
                        .child(label)
                        .opacity(if next == active { 0.4 } else { 1. })
                        .when(next != active, |b| {
                            b.cursor_pointer().on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.set_grid_page(key, next, cx)
                                }),
                            )
                        }),
                );
            }
        } else {
            for page in 0..pages {
                controls = controls.child(
                    div()
                        .id(("grid-dot", page))
                        .size(px(9.))
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(rgb(theme::PRIMARY))
                        .when(active == page, |d| d.bg(rgb(theme::PRIMARY)))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if page == active {
                                return;
                            }
                            this.play_sound(sound::Effect::Click);
                            this.set_grid_page(key, page, cx);
                        })),
                );
            }
        }
        div()
            .flex_none()
            .flex()
            .flex_col()
            .child(grid)
            .child(controls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn partial_and_empty_grids_keep_all_rows_and_the_footer() {
        for count in 0..=HOME_PAGE_SIZE {
            let mut grid = page_grid().children((0..count).map(|_| div()));
            let style = grid.style();
            assert_eq!(style.grid_rows, Some(3));
            assert_eq!(style.grid_cols, Some(3));
            assert_eq!(style.size.height, Some(px(GRID_HEIGHT).into()));
        }
        assert_eq!(
            empty_tiles("empty").style().size.height,
            Some(px(PAGED_HEIGHT).into())
        );
        for key in [
            Grid::Bag(BagShelf::Food),
            Grid::Shop(None),
            Grid::Extensions,
            Grid::ExtensionShelf("demo"),
            Grid::Study(None),
            Grid::Work(None),
            Grid::Dex(Some(DexSection::Achievements)),
            Grid::Dex(None),
            Grid::Travel,
            Grid::Settings,
            Grid::Interests,
        ] {
            for count in [0, 1, 9, 10, 19, 55, 100] {
                assert_eq!(GRID_HEIGHT + footer_height(key, count), PAGED_HEIGHT);
            }
        }
        assert_eq!(footer_height(Grid::Home, 18), footer_height(Grid::Home, 10));
    }

    #[test]
    fn extensions_keep_standard_nine_grid_viewport_with_selection() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Extensions);
        assert_eq!(panel.height_for(), NINE_GRID_HEIGHT + GRID_FOOTER);
        panel.ext_selected = Some("mine");
        assert_eq!(panel.height_for(), 450.);
    }

    #[test]
    fn paged_shelf_uses_only_the_grid_footer_and_stats_on_every_page() {
        let mut panel = PiggyPanel::new();
        panel.route = Route::App(AppKey::Bag);
        panel.bag_shelf = BagShelf::Food;
        panel.view.inventory = ITEMS.iter().map(|item| (item.key.into(), 5)).collect();
        assert!(panel.bag_tile_count() > HOME_PAGE_SIZE);
        assert_eq!(
            panel.height_for(),
            NINE_GRID_HEIGHT + GRID_FOOTER + super::super::bag::STAT_STRIP_HEIGHT
        );
        let size = panel.panel_size();
        panel.bag_confirm = Some("apple".into());
        assert_eq!(size, panel.panel_size());
        panel
            .pager
            .reveal(Grid::Bag(BagShelf::Food), panel.bag_tile_count() - 1);
        panel.bag_confirm = None;
        assert_eq!(size, panel.panel_size());
    }

    #[test]
    fn pages_are_scoped_clamped_and_resettable() {
        let mut pager = Pager::default();
        let key = Grid::Shop(Some(ShopShelf::Food));
        pager.positions.insert(key, 3);
        assert_eq!(pager.page(key, 4), 3);
        assert_eq!(pager.page(key, 2), 1);
        assert_eq!(pager.page(key, 0), 0);
        assert_eq!(pager.page(Grid::Bag(BagShelf::Food), 5), 0);
        pager.reset(key);
        assert_eq!(pager.page(key, 4), 0);
        assert_eq!(
            [0, 1, 9, 10, 54, 55].map(pager_height),
            [0., 0., 0., 20., 20., 34.]
        );
        assert_eq!(wheel_step(-8., 3.), 1);
        assert_eq!(wheel_step(2., 5.), -1);
        assert_eq!(wheel_step(1., 2.), 0);
    }
}
