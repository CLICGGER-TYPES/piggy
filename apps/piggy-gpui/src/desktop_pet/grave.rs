use super::*;

pub(super) fn active(view: &PanelView, preview: Option<&str>) -> bool {
    view.dead || preview == Some(skin_art::GRAVE_PREVIEW)
}

#[derive(Clone, Copy)]
pub(super) struct Orbit {
    pub rect: Rect,
    pub depth: f32,
    pub opacity: f32,
    pub mirrored: bool,
}

const GHOST_SCALE: f32 = 0.52;

impl Orbit {
    pub fn sample(
        now: Duration,
        layout: PetLayout,
        (x, y, pig, _): Rect,
        facing_left: &mut bool,
    ) -> Self {
        // Stagger the clocks like the fly slots. Drift the phase, radius and
        // elevation independently, keeping depth crossings clear of the stone.
        let t = now.as_secs_f64();
        let path = |t: f64| {
            let phase = t * 0.91 + 0.52 * (t * 0.731).sin() + 0.24 * (t * 1.713).sin();
            let (side, depth) = phase.sin_cos();
            let radius = 0.482 + 0.028 * (1.357 * t).sin();
            (radius * side + 0.058 * depth * (2.173 * t).sin(), depth)
        };
        let (dx, depth) = path(t);
        let vx = (path(t + 0.01).0 - path(t - 0.01).0) / 0.02;
        // A small dead band retains the last facing through slow turnarounds.
        if vx.abs() > 0.035 {
            *facing_left = vx < 0.;
        }
        let dy = 0.36
            + 0.205 * depth
            + 0.125 * (1.241 * t + 0.5).sin()
            + 0.073 * (0.577 * t).sin()
            + 0.019 * (2.93 * t).sin();
        let depth = depth as f32;
        let edge = pig * GHOST_SCALE * (1. + depth * if depth < 0. { 0.085 } else { 0.05 });
        // Bound the entire transparent square, including the halo, after
        // applying the native surface offset. Never borrow a visitor's lane.
        let left = x + pig * (0.5 + dx as f32) - edge * 0.5;
        let top = y + pig * dy as f32 - edge * 0.5;
        Self {
            rect: (
                left.clamp(1., layout.host_width - edge - 1.),
                top.clamp(1., layout.height - edge - 1.),
                edge,
                edge,
            ),
            depth,
            opacity: 0.92 + 0.04 * depth + 0.019 * (2.93 * t).sin() as f32,
            mirrored: *facing_left,
        }
    }

    pub fn shape(self, mask: &SkinMask, pig: f32) -> desktop_shape::ShapeSprite<'_> {
        // The cached rows are at full pet resolution. Project them with the
        // same scale as the image instead of resampling a mask every frame.
        let scale = self.rect.2 / pig;
        desktop_shape::ShapeSprite {
            rect: self.rect,
            rows: &mask.rows,
            pivot: (0., 0.),
            motion: Transform {
                sx: scale,
                sy: scale,
                ..Default::default()
            },
        }
    }
}
impl Orbit {
    pub fn layers(self, mask: &SkinMask, layout: PetLayout) -> (Option<Div>, Option<Div>) {
        let image = body_layer(
            mask.image.clone(),
            self.rect,
            layout,
            Transform::default(),
            SPRITE_PIVOT,
            self.opacity,
        );
        if self.depth < 0. {
            (Some(image), None)
        } else {
            (None, Some(image))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn death_and_catalog_preview_share_the_grave_scene() {
        let mut view = PanelView::demo();
        assert!(!active(&view, None));
        assert!(!active(&view, Some("piglet/idle")));
        assert!(active(&view, Some("feedback/ghost-grave")));
        view.dead = true;
        assert!(active(&view, None));
        assert!(active(&view, Some("piglet/idle")));
        assert!(!render::ornaments::has_pests(&view));
        for key in ["grave", "soul", skin_art::GRAVE_PREVIEW] {
            let png = skin_art::asset_bytes(key).expect("embedded art");
            let img = image::load_from_memory(png).unwrap().to_rgba8();
            assert_eq!(img.dimensions(), (256, 256));
            assert!(
                img.enumerate_pixels().all(|(x, y, p)| {
                    (1..255).contains(&x) && (1..255).contains(&y) || p[3] == 0
                })
            );
        }
    }

    #[test]
    fn halo_and_tail_stay_inside_the_host_at_every_scale() {
        let mut view = PanelView::demo();
        view.dead = true;
        view.bubble_scale = 50;
        for scale in piggy_core::save::PET_SCALE {
            view.scene_scale = scale;
            let layout = PetLayout::new(&view, 2);
            let body = placement::visible_bounds(layout, &view);
            let mut facing = false;
            for i in 0..2400 {
                let now = Duration::from_millis(i * 47);
                let ghost = Orbit::sample(now, layout, body, &mut facing);
                let (x, y, w, h) = ghost.rect;
                assert!(x >= 1. && x + w <= layout.host_width - 0.99);
                assert!(y >= 1. && y + h <= layout.height - 0.99);
                assert!((0.86..=0.98).contains(&ghost.opacity));
                let scale = w / (body.2 * GHOST_SCALE);
                if ghost.depth < 0. {
                    assert!((0.91..=1.).contains(&scale));
                } else {
                    assert!((1.0..=1.051).contains(&scale));
                }
            }
        }
    }

    #[test]
    fn meander_varies_height_and_reverses_away_from_the_stone() {
        let view = PanelView::demo();
        let layout = PetLayout::new(&view, 0);
        let body = placement::visible_bounds(layout, &view);
        let mut facing = false;
        let mut previous = None;
        let mut crossings = 0;
        let (mut low, mut high) = (0_f32, 1_f32);
        let mut coverage = [false; 5];
        for i in 0..6000 {
            let flight = Orbit::sample(Duration::from_millis(i * 16), layout, body, &mut facing);
            let (x, y, w, _) = flight.rect;
            let dx = (x + w / 2. - body.0) / body.2 - 0.5;
            let dy = (y + w / 2. - body.1) / body.2;
            coverage[0] |= dx < -0.44;
            coverage[1] |= dx > 0.44;
            coverage[2] |= dy < 0.12;
            coverage[3] |= dx.abs() < 0.15 && dy > 0.4 && flight.depth > 0.;
            coverage[4] |= dx.abs() < 0.15 && dy > 0.21 && flight.depth < 0.;
            if dx.abs() < 0.02 && flight.depth > 0. {
                low = low.max(dy);
                high = high.min(dy);
            }
            if let Some((px, py, behind)) = previous {
                let step: f32 = dx - px;
                assert!(step.hypot(dy - py) < 0.02);
                if step.abs() > 0.001 {
                    assert_eq!(flight.mirrored, step < 0.);
                }
                if behind != (flight.depth < 0.) {
                    assert!(dx.abs() > 0.45);
                    crossings += 1;
                }
            }
            previous = Some((dx, dy, flight.depth < 0.));
        }
        assert!(coverage.into_iter().all(|seen| seen));
        assert!(crossings > 20);
        assert!(
            low - high > 0.15,
            "successive front passes repeat an ellipse"
        );
    }
}
