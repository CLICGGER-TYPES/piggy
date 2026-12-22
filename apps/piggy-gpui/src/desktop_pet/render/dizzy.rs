use super::*;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub(super) struct Ghost {
    pub x: f32,
    pub y: f32,
    pub alpha: f32,
}

pub(super) struct Frame {
    pub ghosts: [Ghost; 2],
    pub orbit: [Particle; 4],
    clearance: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Frame {
    pub fn sample(
        age: Duration,
        pig: f32,
        center: f32,
        top: f32,
        intensity: f32,
        body: &mut Transform,
    ) -> Self {
        let t = age.as_secs_f32();
        let strength = ease((3. - t) / 0.6) * intensity.clamp(0., 1.);
        let sway = (8. * t).sin() + 0.35 * (13. * t).sin();
        let squeeze = 0.043 * (10.5 * t).sin() * strength;
        body.x += 0.055 * pig * strength * sway;
        body.y -= 0.022 * pig * strength * sway.abs();
        body.degrees += (8. * (8. * t + 0.42).sin() + 3. * (12.3 * t).sin()) * strength;
        body.sx *= 1. + squeeze;
        body.sy *= 1. - squeeze;
        let ghosts = [-1., 1.].map(|side| {
            let phase = 9.7 * t + side * 0.9;
            Ghost {
                x: side * pig * (0.115 + 0.034 * phase.cos()) * strength,
                y: pig * 0.048 * phase.sin() * strength,
                alpha: (0.185 + 0.05 * phase.cos()) * strength,
            }
        });

        let expand = ease(t / 0.18) + 0.10 * (1. - ease((t - 0.18) / 0.14)) * ease(t / 0.18);
        let fade = ease((3. - t) / 0.5);
        let radius = expand * fade;
        let mut orbit = std::array::from_fn(|index| {
            let phase = TAU * (t / 1.18 + index as f32 * 0.25) + 0.3;
            let (z, u) = phase.sin_cos();
            let x = center + radius * pig * 0.33 * u;
            let y = top + radius * pig * (-0.155 + 0.105 * z - 0.048 * u);
            let edge = (pig * 0.222).max(12.) * (1. + 0.19 * z) * radius;
            Particle {
                kind: [Kind::Gold, Kind::Purple, Kind::Gold, Kind::Mint][index],
                rect: (x - edge / 2., y - edge / 2., edge, edge),
                transform: Transform {
                    degrees: t * 255. + 45. * index as f32,
                    opacity: (0.82 + 0.18 * z) * fade * ease(t / 0.12),
                    ..Default::default()
                },
            }
        });
        orbit.sort_by(|a, b| a.rect.2.total_cmp(&b.rect.2));
        Self {
            ghosts,
            orbit,
            clearance: pig * 0.40 + 5.,
        }
    }

    // Edge placement can put the whole badge stack above the pig at
    // touchdown. Shift the stack together, leaving below-pig UI alone.
    pub fn clear_head(&self, top: f32, overlays: [Option<&mut Rect>; 4]) {
        for rect in overlays.into_iter().flatten() {
            if rect.1 < top {
                rect.1 = (rect.1 - self.clearance).max(0.);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Gold,
    Purple,
    Mint,
}

#[derive(Clone, Copy)]
pub(super) struct Particle {
    kind: Kind,
    rect: Rect,
    transform: Transform,
}

impl Particle {
    pub fn visible(&self) -> bool {
        self.rect.2 >= 1. && self.transform.opacity > 0.001
    }

    pub fn clip(self) -> Rect {
        let (x, y, w, h) = self.rect;
        (x - 2., y - 2., w + 4., h + 4.)
    }

    pub fn render(self) -> Div {
        static ICONS: OnceLock<[Arc<gpui::RenderImage>; 3]> = OnceLock::new();
        let icons = ICONS.get_or_init(|| [Kind::Gold, Kind::Purple, Kind::Mint].map(icon));
        let image = icons[self.kind as usize].clone();
        placed(self.rect).opacity(self.transform.opacity).child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    paint_sprite(window, bounds, image, self.transform, (0.5, 0.5));
                },
            )
            .size_full(),
        )
    }
}

// Cache outlined five-point stars and two-colour potion curls. Both fit a
// unit disc so turning the sprites never exposes a clipped square corner.
fn icon(kind: Kind) -> Arc<gpui::RenderImage> {
    render_image(image::RgbaImage::from_fn(96, 96, |x, y| {
        let x = (x as f32 + 0.5) / 48. - 1.;
        let y = (y as f32 + 0.5) / 48. - 1.;
        let radius = x.hypot(y);
        let angle = x.atan2(-y);
        let (distance, inner, rim) = match kind {
            Kind::Gold => {
                let theta = ((angle + PI / 5.).rem_euclid(TAU / 5.) - PI / 5.).abs();
                let (dx, dy) = (0.45 * (PI / 5.).sin(), 0.45 * (PI / 5.).cos() - 0.88);
                let (u, v) = (radius * theta.sin(), radius * theta.cos() - 0.88);
                let fraction = ((dx * u + dy * v) / (dx * dx + dy * dy)).clamp(0., 1.);
                let d = (u - dx * fraction)
                    .hypot(v - dy * fraction)
                    .copysign(dx * v - dy * u);
                (d, [255, 229, 82], [194, 104, 10])
            }
            Kind::Purple | Kind::Mint => {
                let spiral = |a: f32| {
                    let a = a.clamp(0., 1.45 * TAU);
                    let r = 0.08 + 0.75 * a / (1.45 * TAU);
                    (x - r * a.sin()).hypot(y + r * a.cos())
                };
                let d = spiral(angle)
                    .min(spiral(angle + TAU))
                    .min(spiral(angle + 2. * TAU))
                    - 0.085;
                match kind {
                    Kind::Purple => (d, [208, 165, 255], [115, 65, 195]),
                    _ => (d, [135, 255, 190], [23, 151, 122]),
                }
            }
        };
        let [r, g, b] = if distance < 0. { inner } else { rim };
        let alpha = ((0.105 - distance) * 48.).clamp(0., 1.);
        image::Rgba([r, g, b, (255. * alpha).round() as u8])
    }))
}

impl Ghost {
    pub fn clip(
        self,
        mut sprite: desktop_shape::ShapeSprite<'_>,
        scale: f32,
    ) -> impl Iterator<Item = Rect> + use<> {
        sprite.rect.0 += self.x;
        sprite.rect.1 += self.y;
        sprite.project(scale).into_iter().map(move |r| {
            (
                f32::from(r.x) / scale,
                f32::from(r.y) / scale,
                f32::from(r.width) / scale,
                f32::from(r.height) / scale,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(ms: u64, pig: f32) -> (Frame, Transform) {
        let mut body = Transform::default();
        let sample = Frame::sample(Duration::from_millis(ms), pig, pig, pig, 1., &mut body);
        (sample, body)
    }

    #[test]
    fn spinning_keeps_resident_stage_art() {
        for (form, expected) in [
            ("piglet", "piglet/idle"),
            ("round", "round/idle"),
            ("fat", "fat/idle"),
        ] {
            let keys = Pose::ALL.map(|pose| skin_art::pet_art("default", form, pose));
            assert_eq!(body_key(&keys, Pose::Idle, false), expected);
            for pose in Pose::ALL {
                let key = body_key(&keys, pose, false);
                assert!(!key.contains("dizzy"));
                assert!(skin_art::asset_bytes(key).is_some());
            }
        }
    }

    #[test]
    fn sway_and_ghosts_move_and_return_to_rest() {
        let (early, a) = at(450, 100.);
        let (later, b) = at(750, 100.);
        assert!((a.degrees - b.degrees).abs() > 2.);
        assert_ne!(early.ghosts[0].x, later.ghosts[0].x);
        assert!(early.ghosts[0].x < 0. && early.ghosts[1].x > 0.);
        for t in (0..3000).step_by(15) {
            let (frame, body) = at(t, 100.);
            assert!(body.x.abs() < 8. && body.degrees.abs() <= 11.);
            for ghost in frame.ghosts {
                assert!((0.0..=0.24).contains(&ghost.alpha));
                assert!(ghost.x.abs() <= 15. && ghost.y.abs() <= 5.);
            }
        }
        let (end, rest) = at(3000, 100.);
        assert_eq!(rest, Transform::default());
        assert!(
            end.ghosts
                .iter()
                .all(|g| g.x == 0. && g.y == 0. && g.alpha == 0.)
        );
        assert!(
            end.orbit
                .iter()
                .all(|p| p.rect.2 == 0. && p.transform.opacity == 0.)
        );
    }

    #[test]
    fn orbit_has_depth_and_clears_bubbles_at_each_size() {
        for pig in [36., 72., 108., 144.] {
            for t in (0..3000).step_by(10) {
                let (sample, _) = at(t, pig);
                let mut speech = (0., pig - 14., 80., 10.);
                sample.clear_head(pig, [Some(&mut speech), None, None, None]);
                for icon in sample.orbit {
                    let (x, y, w, h) = icon.clip();
                    assert!(x >= pig * 0.225 && x + w <= pig * 1.775);
                    assert!(y >= speech.1 + speech.3 && y + h < 1.3 * pig);
                    assert!((0.0..=1.).contains(&icon.transform.opacity));
                }
                if (350..2500).contains(&t) {
                    let [back, _, _, front] = sample.orbit;
                    assert!(back.rect.2 < front.rect.2);
                    assert!(back.transform.opacity < front.transform.opacity);
                }
            }
        }
        let purple = |t| {
            at(t, 100.)
                .0
                .orbit
                .into_iter()
                .find(|p| matches!(p.kind, Kind::Purple))
                .unwrap()
        };
        let (a, b) = (purple(500), purple(800));
        assert!((a.rect.0 - b.rect.0).hypot(a.rect.1 - b.rect.1) > 10.);
        assert!(!purple(0).visible() && !purple(3000).visible());
    }
}
