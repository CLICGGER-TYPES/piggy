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

impl ScreenAnchor {
    pub(crate) fn panel(self, width: i32, height: i32) -> Rect {
        let Self {
            pet,
            work_area,
            gap,
        } = self;
        let width = width.clamp(1, work_area.width.max(1));
        let height = height.max(1);
        let x = (pet.x + (pet.width - width) / 2).clamp(work_area.x, work_area.right() - width);
        let above = (pet.y - gap - work_area.y).max(0);
        let below = (work_area.bottom() - pet.bottom() - gap).max(0);
        let left = pet.x - gap - work_area.x;
        let right = work_area.right() - pet.right() - gap;

        let (x, y, height) = if height <= above {
            (x, pet.y - gap - height, height)
        } else if height <= below {
            (x, pet.bottom() + gap, height)
        } else if right.max(left) >= width && height <= work_area.height {
            let x = if right >= left {
                pet.right() + gap
            } else {
                pet.x - gap - width
            };
            let y =
                (pet.y + (pet.height - height) / 2).clamp(work_area.y, work_area.bottom() - height);
            (x, y, height)
        } else if above >= below {
            let height = height.min(above.max(1));
            (x, work_area.y, height)
        } else {
            (x, pet.bottom() + gap, height.min(below))
        };
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn follows_the_pet_and_keeps_the_gap_as_pages_resize() {
        let first = anchor(600, 540);
        for height in [416, 485] {
            let layout = first.panel(292, height);
            assert_eq!(layout.bottom() + 10, first.pet.y);
            assert_eq!(layout.height, height);
        }
        let moved = anchor(670, 580).panel(292, 416);
        let original = first.panel(292, 416);
        assert_eq!((moved.x - original.x, moved.y - original.y), (70, 40));
    }

    #[test]
    fn flips_below_at_the_top_and_stays_inside_horizontal_edges() {
        let top_left = anchor(14, 52);
        let layout = top_left.panel(292, 416);
        assert_eq!((layout.x, layout.y), (0, top_left.pet.bottom() + 10));
        let top_right = anchor(1300, 52);
        assert_eq!(top_right.panel(292, 416).right(), AREA.right());
    }

    #[test]
    fn moves_a_tall_page_to_the_available_side_before_reducing_height() {
        for pet in [anchor(20, 330), anchor(1280, 330)] {
            let layout = pet.panel(292, 700);
            assert!(layout.right() + 10 == pet.pet.x || layout.x == pet.pet.right() + 10);
            assert!(layout.y >= AREA.y && layout.bottom() <= AREA.bottom());
            assert_eq!(layout.height, 700);
        }
    }

    #[test]
    fn a_narrow_display_gives_a_scrollable_panel_the_longer_vertical_side() {
        let mut pet = anchor(130, 200);
        pet.work_area.width = 380;
        pet.work_area.height = 510;
        let layout = pet.panel(292, 700);
        assert_eq!(layout.y, pet.pet.bottom() + 10);
        assert_eq!(layout.bottom(), pet.work_area.bottom());
        assert!(layout.right() <= pet.work_area.right());
    }
}
