//! Placement in root-window pixels, after converting the pet's logical bounds.

pub(crate) const GAP: f32 = 10.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    /// Clamp a transparent surface so its visible content stays in the work
    /// area. The surface itself may extend past the screen edges.
    pub(crate) fn clamp_surface_origin(self, (x, y): (i32, i32), visible: Self) -> (i32, i32) {
        let axis = |origin: i32, start: i32, extent: i32, inset: i32, visible: i32| {
            if visible >= extent {
                start + (extent - visible) / 2 - inset
            } else {
                origin.clamp(start - inset, start + extent - inset - visible)
            }
        };
        (
            axis(x, self.x, self.width, visible.x, visible.width),
            axis(y, self.y, self.height, visible.y, visible.height),
        )
    }

    /// Keep the managed canvas on the same output as the sprite. Any
    /// difference from its virtual top is applied inside the canvas.
    #[cfg(any(target_os = "linux", test))]
    pub(crate) fn managed_top(self, y: i32, height: i32) -> i32 {
        y.clamp(self.y, self.y + (self.height - height).max(0))
    }

    /// _NET_WORKAREA spans the X screen. Keep an attached panel on the
    /// monitor containing its pet even when the outputs have different sizes.
    #[cfg(any(target_os = "linux", test))]
    pub fn on_monitor(self, monitors: &[Rect], pet: Rect) -> Self {
        let (cx, cy) = (pet.x + pet.width / 2, pet.y + pet.height / 2);
        let Some(m) = monitors
            .iter()
            .find(|m| (m.x..m.right()).contains(&cx) && (m.y..m.bottom()).contains(&cy))
        else {
            return self;
        };
        let x = m.x.max(self.x);
        let y = m.y.max(self.y);
        let width = m.right().min(self.right()) - x;
        let height = m.bottom().min(self.bottom()) - y;
        if width > 0 && height > 0 {
            Self {
                x,
                y,
                width,
                height,
            }
        } else {
            *m
        }
    }

    /// Position the sprite center and baseline relative to the usable desktop.
    /// Clamp the entire surface, including room for speech, on small displays.
    #[cfg(any(windows, test))]
    pub(crate) fn pet_origin(
        self,
        width: i32,
        height: i32,
        baseline: i32,
        scale: f32,
    ) -> (i32, i32) {
        let x = self.right() - (160. * scale).round() as i32 - width / 2;
        let y = self.bottom() - (140. * scale).round() as i32 - baseline;
        (
            x.clamp(self.x, self.x + (self.width - width).max(0)),
            y.clamp(self.y, self.y + (self.height - height).max(0)),
        )
    }

    fn right(self) -> i32 {
        self.x + self.width
    }

    fn bottom(self) -> i32 {
        self.y + self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ScreenAnchor {
    pub pet: Rect,
    pub work_area: Rect,
    pub gap: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelEdge {
    Above,
    Below,
}

impl ScreenAnchor {
    /// Game surfaces have fixed controls and no scroll container. Try either
    /// vertical edge first, then use the space beside the pet without changing
    /// the preferred edge of the regular panel.
    pub(crate) fn place_panel(
        self,
        width: i32,
        height: i32,
        edge: Option<PanelEdge>,
        fixed: bool,
    ) -> (Rect, PanelEdge) {
        let (mut rect, chosen) = self.panel(width, height, edge);
        if !fixed || rect.height == height {
            return (rect, chosen);
        }
        let alternate = self.panel(width, height, None);
        if alternate.0.height == height {
            return alternate;
        }
        let area = self.work_area;
        rect.height = height.clamp(1, area.height.max(1));
        let right = self.pet.right() + self.gap;
        let left = self.pet.x - self.gap - rect.width;
        rect.x = if right + rect.width <= area.right() {
            right
        } else {
            left.max(area.x)
        };
        rect.y = rect.y.clamp(area.y, area.bottom() - rect.height);
        (rect, chosen)
    }

    pub(crate) fn panel(
        self,
        width: i32,
        height: i32,
        edge: Option<PanelEdge>,
    ) -> (Rect, PanelEdge) {
        let Self {
            pet,
            work_area,
            gap,
        } = self;
        let width = width.clamp(1, work_area.width.max(1));
        let height = height.max(1);
        let x = (pet.x + (pet.width - width) / 2).clamp(work_area.x, work_area.right() - width);
        let above_end = (pet.y - gap).clamp(work_area.y, work_area.bottom());
        let below_start = (pet.bottom() + gap).clamp(work_area.y, work_area.bottom());
        let above = above_end - work_area.y;
        let below = work_area.bottom() - below_start;

        // Keep enough room for the header and one usable row. Taller pages
        // can scroll in the remaining space without moving across the pet.
        let min_usable = height.min((120 * width / crate::theme::PANEL_WIDTH as i32).max(120));
        let chosen = match edge {
            Some(PanelEdge::Above) if above >= min_usable => PanelEdge::Above,
            Some(PanelEdge::Below) if below >= min_usable => PanelEdge::Below,
            _ if height <= above => PanelEdge::Above,
            _ if height <= below => PanelEdge::Below,
            _ if above >= below => PanelEdge::Above,
            _ => PanelEdge::Below,
        };
        let (y, height) = match chosen {
            PanelEdge::Above => {
                let height = height.min(above.max(1));
                ((above_end - height).max(work_area.y), height)
            }
            PanelEdge::Below => (below_start, height.min(below.max(1))),
        };
        (
            Rect {
                x,
                y,
                width,
                height,
            },
            chosen,
        )
    }
}

pub(crate) fn panel_window_bounds(
    anchor: ScreenAnchor,
    width: f32,
    height: f32,
    scale: f32,
    edge: Option<PanelEdge>,
) -> (Rect, (f32, f32, f32, f32), PanelEdge) {
    let scale = if scale.is_finite() && scale > 0. {
        scale
    } else {
        1.
    };
    let (rect, edge) = anchor.panel(
        (width * scale).round() as i32,
        (height * scale).round() as i32,
        edge,
    );
    let logical = (
        rect.x as f32 / scale,
        rect.y as f32 / scale,
        rect.width as f32 / scale,
        rect.height as f32 / scale,
    );
    (rect, logical, edge)
}

#[cfg(any(target_os = "linux", test))]
pub(crate) fn should_correct_panel_geometry(matches: Option<bool>) -> bool {
    matches == Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_pet_uses_work_area_and_keeps_transparent_margins_inside() {
        assert_eq!(AREA.pet_origin(174, 363, 227, 1.), (1193, 533));
        assert_eq!(AREA.pet_origin(261, 545, 341, 1.5), (1070, 349));
        let small = Rect {
            x: 40,
            y: 20,
            width: 210,
            height: 380,
        };
        assert_eq!(small.pet_origin(174, 363, 227, 1.), (40, 33));
        assert_eq!(small.pet_origin(250, 430, 227, 1.), (40, 20));
    }
    #[test]
    fn managed_canvas_keeps_the_sprite_at_both_edges_on_each_4k_output() {
        let desktop = Rect {
            x: 0,
            y: 0,
            width: 7680,
            height: 2160,
        };
        let monitors = [
            Rect {
                width: 3840,
                ..desktop
            },
            Rect {
                x: 3840,
                width: 3840,
                ..desktop
            },
        ];
        for scale in [1, 2] {
            let sprite = Rect {
                x: 51 * scale,
                y: 162 * scale,
                width: 72 * scale,
                height: 72 * scale,
            };
            let height = 370 * scale;
            for x in [800, 5200] {
                let area = desktop.on_monitor(&monitors, Rect { x, ..sprite });
                assert_eq!(area.x, if x < 3840 { 0 } else { 3840 });
                for (requested, target) in [
                    (-900, 0),
                    (500, 500 + sprite.y),
                    (3000, 2160 - sprite.height),
                ] {
                    let (_, y) = area.clamp_surface_origin((x, requested), sprite);
                    let top = area.managed_top(y, height);
                    let inside = sprite.y + (y - top);
                    assert!(top >= 0 && top + height <= 2160);
                    assert!(inside >= 0 && inside + sprite.height <= height);
                    assert_eq!(top + inside, target);
                }
            }
        }
    }

    #[test]
    fn panel_bounds_scale_from_root_pixels_to_window_logical_pixels_once() {
        let anchor = ScreenAnchor {
            pet: Rect {
                x: 700,
                y: 500,
                width: 120,
                height: 140,
            },
            work_area: Rect {
                x: 0,
                y: 0,
                width: 1600,
                height: 1000,
            },
            gap: 10,
        };
        let (layout, logical, edge) = panel_window_bounds(anchor, 400., 300., 2., None);
        assert_eq!(edge, PanelEdge::Above);
        assert_eq!(
            layout,
            Rect {
                x: 360,
                y: 0,
                width: 800,
                height: 490
            }
        );
        assert_eq!(logical, (180., 0., 400., 245.));
    }

    #[test]
    fn odd_physical_panel_coordinates_keep_fractional_logical_bounds() {
        let anchor = ScreenAnchor {
            pet: Rect {
                x: 201,
                y: 401,
                width: 100,
                height: 100,
            },
            work_area: Rect {
                x: 0,
                y: 0,
                width: 1000,
                height: 1000,
            },
            gap: 10,
        };
        let (physical, logical, _) = panel_window_bounds(anchor, 100., 100., 2., None);
        assert_eq!(physical.x % 2, 1);
        assert_eq!(logical.0, physical.x as f32 / 2.);
    }
    #[test]
    fn settle_correction_runs_only_when_native_geometry_differs() {
        assert!(!should_correct_panel_geometry(None));
        assert!(!should_correct_panel_geometry(Some(true)));
        assert!(should_correct_panel_geometry(Some(false)));
    }

    #[test]
    fn draggable_surface_clamps_the_visible_sprite_to_all_work_area_edges() {
        let area = Rect {
            x: 0,
            y: 32,
            width: 1280,
            height: 708,
        };
        let window = (174, 363);
        let sprite = Rect {
            x: 51,
            y: 155,
            width: 72,
            height: 72,
        };
        let corners = [
            ((-2_000, -2_000), (-51, -123)),
            ((2_000, -2_000), (1_157, -123)),
            ((-2_000, 2_000), (-51, 513)),
            ((2_000, 2_000), (1_157, 513)),
        ];
        for ((x, y), expected) in corners {
            let actual = area.clamp_surface_origin((x, y), sprite);
            assert_eq!(actual, expected);
            let visible = Rect {
                x: actual.0 + sprite.x,
                y: actual.1 + sprite.y,
                ..sprite
            };
            assert!(visible.x >= area.x && visible.y >= area.y);
            assert!(visible.right() <= area.right() && visible.bottom() <= area.bottom());
            assert!(
                actual.0 < area.x
                    || actual.0 + window.0 > area.right()
                    || (actual.0 == area.x && sprite.x == 0)
            );
        }
    }
    #[test]
    fn x11_drag_uses_full_physical_monitor_at_one_and_two_x_scale() {
        let screen = Rect {
            x: 0,
            y: 0,
            width: 3840,
            height: 2160,
        };
        // This EWMH work area excludes a 58 px top panel and 132 px bottom
        // reservation. Dragging the pet must still reach the physical edges.
        let work_area = Rect {
            x: 0,
            y: 58,
            width: 3840,
            height: 1970,
        };
        for scale in [1., 2.] {
            let sprite = Rect {
                x: (51. * scale) as i32,
                y: (155. * scale) as i32,
                width: (72. * scale) as i32,
                height: (72. * scale) as i32,
            };
            for (request, expected) in [
                ((-10_000, -10_000), (-sprite.x, -sprite.y)),
                (
                    (10_000, -10_000),
                    (3840 - sprite.x - sprite.width, -sprite.y),
                ),
                (
                    (-10_000, 10_000),
                    (-sprite.x, 2160 - sprite.y - sprite.height),
                ),
                (
                    (10_000, 10_000),
                    (
                        3840 - sprite.x - sprite.width,
                        2160 - sprite.y - sprite.height,
                    ),
                ),
            ] {
                let origin = screen.clamp_surface_origin(request, sprite);
                assert_eq!(origin, expected, "scale={scale}");
                let visible = Rect {
                    x: origin.0 + sprite.x,
                    y: origin.1 + sprite.y,
                    ..sprite
                };
                assert!(visible.x >= 0 && visible.y >= 0, "scale={scale}");
                assert!(visible.right() <= 3840 && visible.bottom() <= 2160);
                assert!(visible.y < work_area.y || visible.bottom() > work_area.bottom());
            }
        }
    }

    #[test]
    fn draggable_surface_supports_monitors_with_negative_origins() {
        let area = Rect {
            x: -1280,
            y: -80,
            width: 1280,
            height: 720,
        };
        let sprite = Rect {
            x: 51,
            y: 155,
            width: 72,
            height: 72,
        };
        let origin = area.clamp_surface_origin((2_000, -2_000), sprite);
        assert_eq!(origin, (-123, -235));
        let visible = Rect {
            x: origin.0 + sprite.x,
            y: origin.1 + sprite.y,
            ..sprite
        };
        assert!(visible.x >= area.x && visible.y >= area.y);
        assert!(visible.right() <= area.right() && visible.bottom() <= area.bottom());
    }

    const AREA: Rect = Rect {
        x: 0,
        y: 32,
        width: 1440,
        height: 868,
    };

    fn anchor(x: i32, y: i32) -> ScreenAnchor {
        ScreenAnchor {
            pet: Rect {
                x,
                y,
                width: 130,
                height: 140,
            },
            work_area: AREA,
            gap: 10,
        }
    }

    #[test]
    fn zoomed_panel_stays_on_the_second_monitor_and_below_the_taskbar() {
        let monitors = [
            AREA,
            Rect {
                x: 1440,
                y: 0,
                width: 3840,
                height: 2160,
            },
        ];
        let work = Rect {
            x: 0,
            y: 32,
            width: 5280,
            height: 2128,
        };
        let mut second = anchor(1430, 1140);
        second.work_area = work.on_monitor(&monitors, second.pet);
        let (rect, _) = second.panel(643, 1144, None);
        assert_eq!(rect.x, 1440);
        assert!(rect.y >= 32 && rect.bottom() <= 2160);
        assert_eq!(work.on_monitor(&monitors, anchor(1240, 700).pet), AREA);
    }

    #[test]
    fn follows_the_pet_and_keeps_the_gap_as_pages_resize() {
        let first = anchor(600, 540);
        for height in [416, 485] {
            let layout = first.panel(292, height, None).0;
            assert_eq!(layout.bottom() + 10, first.pet.y);
            assert_eq!(layout.height, height);
        }
        let moved = anchor(670, 580).panel(292, 416, None).0;
        let original = first.panel(292, 416, None).0;
        assert_eq!((moved.x - original.x, moved.y - original.y), (70, 40));
    }

    #[test]
    fn flips_below_at_the_top_and_stays_inside_horizontal_edges() {
        let top_left = anchor(14, 52);
        let layout = top_left.panel(292, 416, None).0;
        assert_eq!((layout.x, layout.y), (0, top_left.pet.bottom() + 10));
        let top_right = anchor(1300, 52);
        assert_eq!(top_right.panel(292, 416, None).0.right(), AREA.right());
    }

    #[test]
    fn keeps_the_opening_edge_through_home_status_and_feeding() {
        for (y, expected) in [
            (50, PanelEdge::Below),
            (410, PanelEdge::Above),
            (680, PanelEdge::Above),
        ] {
            let pet = anchor(600, y);
            let mut edge = None;
            for height in [336, 482, 240, 482, 520] {
                let (layout, next) = pet.panel(292, height, edge);
                assert_eq!(next, expected);
                match next {
                    PanelEdge::Above => assert_eq!(layout.bottom() + 10, pet.pet.y),
                    PanelEdge::Below => assert_eq!(layout.y, pet.pet.bottom() + 10),
                }
                assert!(layout.y >= AREA.y && layout.bottom() <= AREA.bottom());
                edge = Some(next);
            }
        }
    }

    #[test]
    fn switches_edge_when_a_drag_removes_usable_space() {
        let top = anchor(600, 60);
        let (_, edge) = top.panel(292, 485, Some(PanelEdge::Above));
        assert_eq!(edge, PanelEdge::Below);
    }

    #[test]
    fn a_narrow_display_gives_a_scrollable_panel_the_longer_vertical_side() {
        let mut pet = anchor(130, 200);
        pet.work_area.width = 380;
        pet.work_area.height = 510;
        let layout = pet.panel(292, 700, None).0;
        assert_eq!(layout.y, pet.pet.bottom() + 10);
        assert_eq!(layout.bottom(), pet.work_area.bottom());
        assert!(layout.right() <= pet.work_area.right());
    }

    #[test]
    fn fixed_board_keeps_the_bottom_dock_when_only_583_pixels_fit_below() {
        for x in [20, 1200] {
            let anchor = anchor(x, 167);
            let edge = Some(PanelEdge::Below);
            let (regular, _) = anchor.place_panel(344, 628, edge, false);
            assert_eq!(regular.height, 583);
            let (game, _) = anchor.place_panel(344, 628, edge, true);
            assert_eq!((game.width, game.height), (344, 628));
            assert!(game.bottom() <= AREA.bottom() && game.y >= AREA.y);
            assert!(game.x >= AREA.x && game.right() <= AREA.right());
            assert!(game.x >= anchor.pet.right() || game.right() <= anchor.pet.x);
        }
    }
}
