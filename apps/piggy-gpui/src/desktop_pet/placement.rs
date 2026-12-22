use super::*;
use crate::desktop_placement::ScreenAnchor;
use crate::desktop_visuals::{ActivityProgress, Rect};
use crate::panel::DailyReward;

pub(super) struct Frame {
    screen: Option<ScreenAnchor>,
    pixels_per_unit: Option<f32>,
    baseline: f32,
    stable_x: f32,
    stable_y: f32,
    pig: f32,
    host_width: f32,
}

pub(super) struct Progress {
    pub(super) size: Option<(f32, f32)>,
    pub(super) y: Option<f32>,
}

#[derive(Clone, Copy)]
pub(super) struct EdgePositions {
    pub(super) progress: Option<f32>,
    pub(super) nickname: Option<f32>,
    pub(super) daily: Option<f32>,
    pub(super) speech: Option<f32>,
}

impl Frame {
    pub(super) fn new(
        screen: Option<ScreenAnchor>,
        pixels_per_unit: Option<f32>,
        layout: PetLayout,
        stable_x: f32,
        stable_y: f32,
        pig: f32,
    ) -> Self {
        Self {
            screen,
            pixels_per_unit,
            baseline: layout.baseline,
            stable_x,
            stable_y,
            pig,
            host_width: layout.host_width,
        }
    }

    pub(super) fn progress(
        &self,
        progress: Option<ActivityProgress>,
        style: piggy_core::save::ProgressBarStyle,
        scale: f32,
    ) -> Progress {
        let size = progress.map(|progress| progress.size(style, scale));
        let flip_up = size.is_some_and(|(_, height)| {
            self.screen
                .zip(self.pixels_per_unit)
                .is_some_and(|(screen, scale)| {
                    let remaining = screen.work_area.y + screen.work_area.height
                        - (screen.pet.y + screen.pet.height);
                    remaining < ((height + 7.) * scale).round() as i32
                })
        });
        let y = size.map(|(_, height)| {
            if flip_up {
                (self.stable_y - height - 3.).max(0.)
            } else {
                self.baseline + 3.
            }
        });
        Progress { size, y }
    }

    pub(super) fn speech_y(
        &self,
        bounds: Rect,
        panel_open: bool,
        boxed: bool,
        progress: &Progress,
    ) -> f32 {
        if panel_open && !boxed {
            self.baseline + 3.
        } else if let Some(progress_y) = progress.y.filter(|y| *y < self.stable_y) {
            progress_y - bounds.3 - 4.
        } else if let Some((screen, scale)) = self.screen.zip(self.pixels_per_unit)
            && screen.pet.y - screen.work_area.y
                < ((self.stable_y - bounds.1) * scale).round() as i32
        {
            progress
                .y
                .zip(progress.size)
                .map_or(self.stable_y + self.pig + 4., |(y, (_, height))| {
                    y + height + 4.
                })
        } else {
            bounds.1
        }
    }

    pub(super) fn anchor_bounds(
        &self,
        input_margin: f32,
        overlays: impl IntoIterator<Item = Rect>,
        inline_bottom: Option<f32>,
    ) -> (f32, f32) {
        let mut top = (self.stable_y - input_margin).max(0.);
        let mut bottom = self.stable_y + self.pig;
        for (_, y, _, height) in overlays {
            top = top.min(y.max(0.));
            bottom = bottom.max(y + height);
        }
        (top, inline_bottom.unwrap_or(bottom))
    }

    /// Stack visible overlays on the side of the sprite with enough room.
    /// None keeps the original in-window layout away from screen edges.
    pub(super) fn edge_positions(
        &self,
        progress_height: Option<f32>,
        nickname_height: Option<f32>,
        daily_height: Option<f32>,
        speech_height: Option<f32>,
    ) -> Option<EdgePositions> {
        let (screen, scale) = self.screen.zip(self.pixels_per_unit)?;
        if scale <= 0. {
            return None;
        }
        let heights = [
            progress_height,
            nickname_height,
            daily_height,
            speech_height,
        ];
        let count = heights.iter().filter(|height| height.is_some()).count();
        if count == 0 {
            return None;
        }
        let required = heights.iter().flatten().sum::<f32>() + 4. * count as f32;
        let above = (screen.pet.y - screen.work_area.y) as f32 / scale;
        let below = (screen.work_area.y + screen.work_area.height
            - screen.pet.y
            - screen.pet.height) as f32
            / scale;
        let side_above = if below < required {
            above >= required || above >= below
        } else if above < required {
            false
        } else {
            return None;
        };

        let mut cursor = if side_above {
            self.stable_y - 4.
        } else {
            self.stable_y + self.pig + 4.
        };
        let mut next = |height: Option<f32>| {
            height.map(|height| {
                let y = if side_above {
                    cursor -= height;
                    cursor
                } else {
                    cursor
                };
                if !side_above {
                    cursor += height;
                }
                cursor += if side_above { -4. } else { 4. };
                y
            })
        };
        Some(EdgePositions {
            progress: next(progress_height),
            nickname: next(nickname_height),
            daily: next(daily_height),
            speech: next(speech_height),
        })
    }

    pub(super) fn place_overlays(
        &self,
        progress: &mut Option<(ActivityProgress, Rect)>,
        nickname: &mut Option<Rect>,
        daily: &mut Option<(DailyReward, Rect)>,
        bubble: &mut Option<(String, Rect)>,
    ) {
        let positions = self.edge_positions(
            progress.as_ref().map(|(_, rect)| rect.3),
            nickname.as_ref().map(|rect| rect.3),
            daily.as_ref().map(|(_, rect)| rect.3),
            bubble.as_ref().map(|(_, rect)| rect.3),
        );
        if let Some((_, rect)) = progress {
            self.place(rect, positions.and_then(|positions| positions.progress));
        }
        if let Some(rect) = nickname {
            self.place(rect, positions.and_then(|positions| positions.nickname));
        }
        if let Some((_, rect)) = daily {
            self.place(rect, positions.and_then(|positions| positions.daily));
        }
        if let Some((_, rect)) = bubble {
            self.place(rect, positions.and_then(|positions| positions.speech));
        }
    }

    fn place(&self, rect: &mut Rect, y: Option<f32>) {
        if let Some(y) = y {
            rect.1 = y;
        }
        *rect = self.visible_x(*rect);
    }

    /// Keep edge-facing UI inside both the host surface and its visible work area.
    pub(super) fn visible_x(&self, mut rect: Rect) -> Rect {
        let Some((screen, scale)) = self.screen.zip(self.pixels_per_unit) else {
            return rect;
        };
        if scale <= 0. {
            return rect;
        }
        let left = (self.stable_x + (screen.work_area.x - screen.pet.x) as f32 / scale).max(0.);
        let right = (self.stable_x
            + (screen.work_area.x + screen.work_area.width - screen.pet.x) as f32 / scale)
            .min(self.host_width);
        let visible_width = (right - left).max(0.);
        if visible_width == 0. {
            return rect;
        }
        rect.0 = if rect.2 > visible_width {
            left
        } else {
            rect.0.clamp(left, right - rect.2)
        };
        rect
    }
}

pub(super) fn visible_bounds(layout: PetLayout, view: &PanelView) -> Rect {
    let pig = sprite_size(view);
    let y = layout.baseline
        - pig
        - if !view.hatched {
            17.
        } else if view.dead {
            9.
        } else {
            0.
        };
    ((layout.host_width - pig) * 0.5, y, pig, pig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop_placement::Rect as ScreenRect;
    use crate::desktop_visuals::ActivityKind;

    fn frame(pet_y: i32) -> Frame {
        Frame::new(
            Some(ScreenAnchor {
                pet: ScreenRect {
                    x: 100,
                    y: pet_y,
                    width: 72,
                    height: 72,
                },
                work_area: ScreenRect {
                    x: 0,
                    y: 0,
                    width: 1280,
                    height: 720,
                },
                gap: 0,
            }),
            Some(1.),
            PetLayout {
                host_width: 174.,
                width: 174.,
                baseline: 137.,
                height: 363.,
            },
            51.,
            100.,
            72.,
        )
    }

    #[test]
    fn bottom_edge_places_activity_and_speech_above_the_pet() {
        let frame = frame(648);
        let progress = frame.progress(
            Some(ActivityProgress {
                icon: "🧳",
                kind: ActivityKind::Trip,
                fraction: 0.5,
                seconds: 600,
            }),
            piggy_core::save::ProgressBarStyle::Both,
            1.,
        );

        assert_eq!(progress.y, Some(73.));
        assert_eq!(
            frame.speech_y((0., 0., 100., 20.), false, false, &progress),
            49.
        );
    }

    #[test]
    fn top_edge_places_speech_below_the_pet_when_no_progress_is_visible() {
        let frame = frame(0);
        let progress = frame.progress(None, piggy_core::save::ProgressBarStyle::Both, 1.);

        assert_eq!(
            frame.speech_y((0., 60., 100., 30.), false, false, &progress),
            176.
        );
    }

    #[test]
    fn speech_with_room_for_hearts_fits_below_at_the_top_edge() {
        let frame = frame(60);
        let progress = frame.progress(None, piggy_core::save::ProgressBarStyle::Both, 1.);
        assert_eq!(
            frame.speech_y((0., 12., 100., 30.), false, false, &progress),
            176.
        );
    }

    #[test]
    fn bottom_edge_stacks_daily_and_speech_above_the_progress_bar() {
        let frame = frame(648);
        let y = frame
            .edge_positions(Some(24.), None, Some(28.), Some(40.))
            .unwrap();

        assert_eq!(y.progress, Some(72.));
        assert_eq!(y.daily, Some(40.));
        assert_eq!(y.speech, Some(-4.));
    }

    #[test]
    fn top_edge_stacks_daily_below_progress_and_speech() {
        let frame = frame(0);
        let y = frame
            .edge_positions(Some(24.), None, Some(28.), Some(40.))
            .unwrap();

        assert_eq!(y.progress, Some(176.));
        assert_eq!(y.daily, Some(204.));
        assert_eq!(y.speech, Some(236.));
    }

    #[test]
    fn horizontal_edge_clamps_pills_to_the_visible_host_intersection() {
        let mut left = frame(100);
        left.screen.as_mut().unwrap().pet.x = 0;
        let rect = left.visible_x((22., 0., 100., 28.));
        assert_eq!(rect.0, 51.);
        assert!(rect.0 >= 51. && rect.0 + rect.2 <= 174.);

        let mut right = frame(100);
        right.screen.as_mut().unwrap().pet.x = 1_208;
        let rect = right.visible_x((50., 0., 100., 28.));
        assert_eq!(rect.0, 23.);
        assert!(rect.0 >= 0. && rect.0 + rect.2 <= 123.);
    }

    #[test]
    fn horizontal_edge_intersection_uses_native_scale_factor() {
        let mut frame = frame(100);
        frame.pixels_per_unit = Some(1.5);
        let screen = frame.screen.as_mut().unwrap();
        screen.work_area.width = 1920;
        screen.work_area.height = 1080;
        screen.pet.width = 108;
        screen.pet.height = 108;
        screen.pet.x = 0;
        let left = frame.visible_x((20., 0., 100., 28.));
        assert_eq!(left.0, 51.);

        frame.screen.as_mut().unwrap().pet.x = 1812;
        let right = frame.visible_x((50., 0., 100., 28.));
        assert_eq!(right.0, 23.);
        let too_wide = frame.visible_x((50., 0., 140., 28.));
        assert_eq!(too_wide.0, 0.);
    }
}
