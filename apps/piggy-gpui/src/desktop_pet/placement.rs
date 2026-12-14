use super::*;
use crate::desktop_placement::ScreenAnchor;
use crate::desktop_visuals::{ActivityProgress, Rect};

pub(super) struct Frame {
    screen: Option<ScreenAnchor>,
    pixels_per_unit: Option<f32>,
    baseline: f32,
    stable_y: f32,
    pig: f32,
}

pub(super) struct Progress {
    pub(super) size: Option<(f32, f32)>,
    pub(super) y: Option<f32>,
}

impl Frame {
    pub(super) fn new(
        screen: Option<ScreenAnchor>,
        pixels_per_unit: Option<f32>,
        baseline: f32,
        stable_y: f32,
        pig: f32,
    ) -> Self {
        Self {
            screen,
            pixels_per_unit,
            baseline,
            stable_y,
            pig,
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
            && screen.pet.y - screen.work_area.y < ((bounds.3 + 6.) * scale).round() as i32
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
            137.,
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
}
