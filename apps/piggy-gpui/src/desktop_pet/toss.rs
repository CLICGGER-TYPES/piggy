//! Bridge physical desktop coordinates and the logical, fixed-step simulation.
use super::*;
use crate::desktop_placement::Rect as ScreenRect;
use flight::ThrowFlight;

#[derive(Default)]
pub(super) struct Toss {
    active: Option<(ThrowFlight, Instant)>,
    dizzy: Option<Instant>,
}

#[derive(Default)]
struct LaunchBlockers {
    panel_open: bool,
    show_active: bool,
}

impl Toss {
    pub(super) fn catch(&mut self) -> bool {
        self.dizzy = None;
        self.active.take().is_some()
    }

    fn launch(
        &mut self,
        view: &PanelView,
        blockers: LaunchBlockers,
        origin: (i32, i32),
        velocity: (f32, f32),
        scale: f32,
        (area, sprite): (ScreenRect, ScreenRect),
    ) -> bool {
        if blockers.panel_open || blockers.show_active || !view.hatched || view.dead {
            return false;
        }
        // Compute both extrema with the same rounded device-pixel insets as
        // move_pet_to. In particular, the top-left can be negative.
        let (l, t) = area.clamp_surface_origin((i32::MIN, i32::MIN), sprite);
        let (r, b) = area.clamp_surface_origin((i32::MAX, i32::MAX), sprite);
        let Some(body) = ThrowFlight::new(
            origin.0 as f32 / scale,
            origin.1 as f32 / scale,
            velocity.0 / scale,
            velocity.1 / scale,
            [l, t, r, b].map(|v| v as f32 / scale),
        ) else {
            return false;
        };
        self.active = Some((body, Instant::now()));
        true
    }

    pub(super) fn stretch(&self) -> f32 {
        self.active.as_ref().map_or(0., |(body, _)| {
            ((body.vy.abs() - body.vx.abs()) / 2200.).clamp(-1., 1.) * 0.075
        })
    }

    fn tick(&mut self, now: Instant) -> Option<(f32, f32, bool)> {
        let (body, previous) = self.active.as_mut()?;
        let contact = body.advance(now.duration_since(*previous).as_secs_f32());
        *previous = now;
        let frame = (body.x, body.y, contact);
        if body.landed {
            self.dizzy = body.pending_dizzy.then_some(now);
            self.active = None;
        }
        Some(frame)
    }
}

impl DesktopPet {
    pub(super) fn is_flying(&self) -> bool {
        self.toss.active.is_some()
    }

    pub(super) fn dizzy_age(&self) -> Option<Duration> {
        self.toss
            .dizzy
            .map(|t| t.elapsed())
            .filter(|age| *age < Duration::from_secs(3))
    }

    pub(super) fn flight_pose(&self) -> (f32, f32, f32) {
        self.toss.active.as_ref().map_or_else(
            || {
                let contact = self.landing.map_or(0., |(at, _)| {
                    (1. - at.elapsed().as_secs_f32() / 0.14).max(0.)
                });
                (0., 0., contact)
            },
            |(body, _)| body.pose(),
        )
    }

    pub(super) fn start_throw(&mut self, velocity: (f32, f32), cx: &Context<Self>) -> bool {
        let blockers = LaunchBlockers {
            panel_open: desktop::pet_panel_open(cx),
            show_active: self.show_active(),
        };
        if self.art_source == Some(ArtSource::Grave) {
            return false;
        }
        let (Some(native), Some(origin)) = (&self.native, self.native_origin) else {
            return false;
        };
        let model = self.model.read(cx);
        let (x, y, w, h) = placement::visible_bounds(self.layout, &model.view);
        // X11 keeps its managed surface on screen by translating the artwork
        // inside it. screen_anchor expects that translation, physics does not.
        #[cfg(target_os = "linux")]
        let screen_y = y + native.sprite_shift() as f32 / native.scale_factor();
        #[cfg(windows)]
        let screen_y = y;
        let area = native.screen_anchor(origin, x, screen_y, w, h).work_area;
        let sprite = ScreenRect {
            x: native.pixels(x),
            y: native.pixels(y),
            width: native.pixels(w),
            height: native.pixels(h),
        };
        let launched = self.toss.launch(
            &model.view,
            blockers,
            origin,
            velocity,
            native.scale_factor(),
            (area, sprite),
        );
        if launched {
            model.play_sound(sound::Effect::Toss);
        }
        launched
    }

    pub(super) fn advance_throw(&mut self, cx: &mut Context<Self>) {
        if !self.is_flying() && self.toss.dizzy.is_none() {
            return;
        }
        if self.is_flying() && desktop::pet_panel_open(cx) {
            self.toss.catch();
            self.save_origin(cx);
            return;
        }
        let model = self.model.read(cx);
        if model.view.dead || !model.view.hatched {
            self.toss.catch();
            return;
        }
        if self.dizzy_age().is_none() {
            self.toss.dizzy = None;
        }
        let now = Instant::now();
        let Some((x, y, contact)) = self.toss.tick(now) else {
            return;
        };
        if contact {
            model.play_sound(sound::Effect::Bounce);
        }
        if let Some(native) = &self.native {
            let visible = placement::visible_bounds(self.layout, &model.view);
            let next = (native.pixels(x), native.pixels(y));
            if Some(next) != self.native_origin {
                self.native_origin =
                    Some(native.move_pet_to(next.0, next.1, visible, self.layout.height));
            }
        }
        if !self.is_flying() {
            self.landing = Some((now, 0.));
            self.save_origin(cx);
        }
    }

    pub(super) fn save_origin(&self, cx: &mut Context<Self>) {
        if let (Some((x, y)), Some(native)) = (self.native_origin, &self.native) {
            let (dx, dy) = self.layout.offset();
            self.model.update(cx, |state, cx| {
                state.persist_pet_position(x + native.pixels(dx), y + native.pixels(dy));
                cx.notify();
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A secondary output left of the primary at 150%, with a 48px reserved bar.
    const AREA: ScreenRect = ScreenRect {
        x: -1920,
        y: 48,
        width: 1920,
        height: 1032,
    };
    const PIG: ScreenRect = ScreenRect {
        x: 76,
        y: 232,
        width: 108,
        height: 108,
    };

    fn launch(view: &PanelView, velocity: (f32, f32)) -> Toss {
        let mut toss = Toss::default();
        toss.launch(
            view,
            LaunchBlockers::default(),
            (-950, 200),
            velocity,
            1.5,
            (AREA, PIG),
        );
        toss
    }

    #[test]
    fn piglet_middle_and_adult_fly_then_get_dizzy_on_landing() {
        for (stage, form) in [
            ("piglet", "piglet"),
            ("young", "pig-round"),
            ("middle", "pig-round"),
            ("adult", "pig-fat"),
        ] {
            let mut save = NativeSave::empty();
            save.pig = serde_json::json!({"stage":stage,"form":form,"hatched":true});
            let view = PanelView::from_native(&save);
            let mut toss = launch(&view, (0., 3000.));
            let start = toss.active.as_ref().unwrap().1;
            assert!(toss.tick(start + Duration::from_millis(250)).unwrap().2);
            assert!(toss.dizzy.is_none());
            let end = start + Duration::from_secs(4);
            let (_, y, _) = toss.tick(end).unwrap();
            assert_eq!((y * 1.5).round(), 740.);
            assert!(toss.active.is_none());
            assert_eq!(toss.dizzy, Some(end), "{stage}");
        }
    }

    #[test]
    fn catches_discard_pending_impact_and_allow_an_immediate_rethrow() {
        let view = PanelView::demo();
        let mut toss = launch(&view, (0., 3000.));
        let start = toss.active.as_ref().unwrap().1;
        toss.tick(start + Duration::from_millis(250));
        assert!(toss.active.as_ref().unwrap().0.pending_dizzy);
        assert!(toss.catch());
        assert!(toss.tick(start + Duration::from_secs(5)).is_none());
        assert!(toss.dizzy.is_none());
        assert!(toss.launch(
            &view,
            LaunchBlockers::default(),
            (-800, 500),
            (500., -200.),
            1.5,
            (AREA, PIG)
        ));
        assert!(!toss.active.as_ref().unwrap().0.pending_dizzy);
    }

    #[test]
    fn care_shows_block_fast_throws_until_the_show_ends() {
        let view = PanelView::demo();
        let mut panel = PiggyPanel::new();
        panel.view.quiet = true;
        for (kind, duration) in [
            ("fed", eat::DURATION),
            ("bathed", bath::DURATION),
            ("played", play::DURATION),
        ] {
            panel.react_to_care(kind, None);
            let event = panel.desktop_feedback.as_ref().unwrap();
            let mut show = bath_state::ShowState::default();
            show.advance(&view, false, Some(event), event.started);
            let mut toss = Toss::default();
            for age in [Duration::ZERO, duration / 2, duration] {
                show.advance(&view, false, None, event.started + age);
                let blockers = LaunchBlockers {
                    show_active: show.motion().is_some(),
                    panel_open: false,
                };
                let launched = toss.launch(
                    &view,
                    blockers,
                    (-900, 200),
                    (2400., -1000.),
                    1.5,
                    (AREA, PIG),
                );
                assert_eq!(launched, age == duration, "{kind} at {age:?}");
                assert_eq!(toss.active.is_some(), launched);
                assert!(toss.dizzy.is_none());
            }
        }
    }

    #[test]
    fn grave_cannot_launch_even_at_max_scale_and_high_release_speed() {
        let mut view = PanelView::demo();
        view.dead = true;
        view.scene_scale = 250;
        let toss = launch(&view, (-2200., -1800.));
        assert!(toss.active.is_none() && toss.dizzy.is_none());
    }

    #[test]
    fn launch_respects_scale_and_blocks_box_soul_and_open_panel() {
        let mut view = PanelView::demo();
        assert!(launch(&view, (269., 0.)).active.is_none());
        assert!(launch(&view, (270., 0.)).active.is_some());
        let mut blocked = Toss::default();
        assert!(!blocked.launch(
            &view,
            LaunchBlockers {
                panel_open: true,
                show_active: false
            },
            (-950, 200),
            (1200., 0.),
            1.5,
            (AREA, PIG)
        ));
        assert!(blocked.active.is_none());
        view.dead = true;
        assert!(launch(&view, (1200., 0.)).active.is_none());
        view.dead = false;
        view.hatched = false;
        assert!(launch(&view, (1200., 0.)).active.is_none());
    }
}
