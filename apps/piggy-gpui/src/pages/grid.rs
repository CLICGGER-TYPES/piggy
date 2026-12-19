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

fn wheel_step(x: f32, y: f32) -> isize {
    let delta = if x.abs() > y.abs() { x } else { y };
    if delta.abs() < 4. {
        0
    } else {
        -delta.signum() as isize
    }
}

impl PiggyPanel {
    fn set_grid_page(
        &mut self,
        key: Grid,
        page: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reset_scroll();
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
        self.resize_panel(window, cx);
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
        if tiles.0.is_empty() {
            return div();
        }
        // tile_grid always reserves three tracks with 4/2 px top/bottom
        // padding. Sparse pages fill the same slots as a full page.
        let filter = self.catalogue_filter(key);
        let scope = gpui::SharedString::from(format!("grid-{key:?}-{filter}-{active}"));
        let layout = if key == Grid::Extensions {
            // The playable extensions have their own rows above this grid.
            let rows = tiles.0.len().min(HOME_PAGE_SIZE).div_ceil(3) as u16;
            tile_grid()
                .grid_rows(rows)
                .min_h(px(77. * f32::from(rows) - 4.))
        } else {
            tile_grid().min_h(px(NINE_GRID_HEIGHT - 65.))
        };
        let grid = layout.children(
            tiles
                .0
                .into_iter()
                .skip(active * HOME_PAGE_SIZE)
                .take(HOME_PAGE_SIZE)
                .enumerate()
                .map(|(slot, child)| {
                    piggy_ui::juice::entrance(
                        gpui::ElementId::named_usize(scope.clone(), slot),
                        slot,
                        child,
                    )
                }),
        );
        if pages == 1 {
            return grid;
        }
        let step = move |delta: isize| active.saturating_add_signed(delta).min(pages - 1);
        let wheel =
            cx.listener(move |this, event: &gpui::ScrollWheelEvent, window, cx| {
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
                this.set_grid_page(key, next, window, cx);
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
            .capture_any_mouse_up(cx.listener(
                move |this, event: &gpui::MouseUpEvent, window, cx| {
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
                            this.set_grid_page(key, next, window, cx);
                        }
                    }
                },
            ));
        let mut controls = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(8.))
            .mt(px(9.))
            .mb(px(2.));
        if pages > 6 || catalogue {
            for (delta, label) in [(-1, "‹"), (1, "›")] {
                let next = step(delta);
                if delta == 1 {
                    controls = controls.child(piggy_ui::juice::value(
                        "page-number",
                        format!("{active}/{pages}"),
                        div()
                            .text_size(px(10.))
                            .child(format!("{} / {pages}", active + 1)),
                    ));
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
                            b.cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.set_grid_page(key, next, window, cx)
                                }))
                        }),
                );
            }
        } else {
            for page in 0..pages {
                controls = controls.child(piggy_ui::juice::value(
                    ("page-indicator", page),
                    if active == page { "on" } else { "off" },
                    div()
                        .id(("grid-dot", page))
                        .size(px(9.))
                        .rounded_full()
                        .border(px(1.5))
                        .border_color(rgb(theme::PRIMARY))
                        .when(active == page, |d| d.bg(rgb(theme::PRIMARY)))
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.play_sound(sound::Effect::Click);
                            this.set_grid_page(key, page, window, cx);
                        })),
                ));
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
