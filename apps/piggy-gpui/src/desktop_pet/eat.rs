//! Food is its own layer. Scallops and motion keys follow effects.js at cee4545.
use super::*;

const SIDE: u32 = 160;
const BITES: [f32; 3] = [0.35, 0.95, 1.55];
const LEFT: [(f32, f32, f32); 5] = [
    (0.40, 0.12, 0.09),
    (0.37, 0.32, 0.13),
    (0.41, 0.53, 0.10),
    (0.36, 0.74, 0.12),
    (0.40, 0.93, 0.08),
];
const BOTTOM: [(f32, f32, f32); 5] = [
    (0.10, 0.64, 0.10),
    (0.30, 0.67, 0.13),
    (0.52, 0.65, 0.09),
    (0.72, 0.68, 0.12),
    (0.90, 0.64, 0.09),
];
// Seconds, scale, degrees, vertical translation in percent.
const KEYS: [(f32, f32, f32, f32); 16] = [
    (0., 0.82, -2., 2.),
    (0.12, 1.04, 1., -1.),
    (0.25, 1.06, -3., 0.),
    (0.35, 0.94, 0., 1.),
    (0.48, 1.04, 1.5, -2.),
    (0.62, 0.99, -1., 0.),
    (0.76, 1.03, 1., -1.),
    (0.88, 1.05, 2., -1.),
    (0.95, 0.93, 0., 1.),
    (1.08, 1.03, -1.5, -1.),
    (1.22, 0.99, 1., 0.),
    (1.36, 1.03, -1., -1.),
    (1.47, 1.08, 2., -2.),
    (1.55, 1.16, -2., -3.),
    (1.66, 0., 0., 3.),
    (2., 0., 0., 3.),
];

fn item_state(t: f32) -> (f32, f32, f32) {
    for pair in KEYS.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if t <= b.0 {
            let p = (t - a.0) / (b.0 - a.0);
            let p = p * p * (3. - 2. * p);
            let mix = |x: f32, y: f32| x + (y - x) * p;
            return (mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3));
        }
    }
    (0., 0., 3.)
}

fn bite(image: &mut image::RgbaImage, bottom: bool) {
    let side = SIDE as f32;
    let circles = if bottom { &BOTTOM } else { &LEFT };
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        if pixel[3] == 0 {
            continue;
        }
        let (x, y) = ((x as f32 + 0.5) / side, (y as f32 + 0.5) / side);
        let cut = if bottom { y >= 0.72 } else { x < 0.30 };
        if cut {
            *pixel = image::Rgba([0; 4]);
            continue;
        }
        for &(cx, cy, r) in circles {
            let d = (x - cx).powi(2) + (y - cy).powi(2);
            if d <= r * r {
                *pixel = image::Rgba([0; 4]);
                break;
            }
            // Half of the 9px stroke remains on the opaque side of the cut.
            if d < (r + 4.5 / side).powi(2) {
                *pixel = image::Rgba([255, 249, 232, pixel[3]]);
            }
        }
    }
}

pub(super) struct EatFx {
    emoji: String,
    started: Instant,
    frames: [Arc<gpui::RenderImage>; 3],
}

pub(super) struct FoodFrame {
    pub(super) bounds: Rect,
    image: Arc<gpui::RenderImage>,
    rect: Rect,
    motion: Transform,
    time: f32,
    intensity: f32,
}

impl EatFx {
    pub(super) fn start(
        slot: &mut Option<Self>,
        window: &mut Window,
        emoji: &str,
        started: Instant,
    ) {
        if let Some(fx) = slot
            && fx.emoji == emoji
        {
            fx.started = started;
            return;
        }
        if let Some(old) = slot.take() {
            for image in old.frames {
                let _ = window.drop_image(image);
            }
        }
        let Some(glyph) = SkinMask::emoji(window, emoji).or_else(|| SkinMask::emoji(window, "🍎"))
        else {
            return;
        };
        let glyph = glyph
            .resize(132, 132, image::imageops::FilterType::Lanczos3)
            .into_rgba8();
        let mut image = image::RgbaImage::new(SIDE, SIDE);
        let x = (SIDE - glyph.width()) / 2;
        let y = (SIDE - glyph.height()) / 2 + 4;
        image::imageops::overlay(&mut image, &glyph, x.into(), y.into());
        let whole = render_image(image.clone());
        bite(&mut image, false);
        let first = render_image(image.clone());
        bite(&mut image, true);
        *slot = Some(Self {
            emoji: emoji.into(),
            started,
            frames: [whole, first, render_image(image)],
        });
    }

    pub(super) fn active(&self) -> bool {
        self.started.elapsed() < Duration::from_millis(1680)
    }

    pub(super) fn chomp(&self, body: &mut Transform, intensity: f32) {
        let time = self.started.elapsed().as_secs_f32();
        for at in BITES {
            let age = time - at;
            if (-0.11..0.27).contains(&age) {
                let phase = if age < 0. { age / 0.11 } else { age / 0.27 };
                let dip = (phase * std::f32::consts::FRAC_PI_2).cos().powi(2) * intensity;
                body.y += 2.5 * dip;
                body.x -= 2. * dip;
                body.sx *= 1. + 0.055 * dip;
                body.sy *= 1. - 0.09 * dip;
                body.degrees -= 3. * dip;
            }
        }
    }

    pub(super) fn frame(
        &self,
        left: f32,
        top: f32,
        bottom: f32,
        pig: f32,
        intensity: f32,
    ) -> FoodFrame {
        let t = self.started.elapsed().as_secs_f32();
        let stage = usize::from(t >= BITES[0]) + usize::from(t >= BITES[1]);
        let (s, angle, y) = item_state(t);
        let shake = BITES
            .into_iter()
            .find_map(|at| {
                let p = (t - at) / 0.12;
                (0.0..1.)
                    .contains(&p)
                    .then(|| (p * std::f32::consts::TAU * 3.).sin() * 0.05 * (1. - p))
            })
            .unwrap_or(0.);
        let edge = (pig * 0.57).clamp(32., 48.);
        let x = (left - edge * 0.79).clamp(5., WIDTH - edge - 5.);
        let cy = top + (bottom - top) * 0.61;
        let scale = if t >= BITES[2] {
            s
        } else {
            1. + (s - 1.) * intensity
        };
        FoodFrame {
            bounds: (x - 5., cy - edge * 0.5 - 7., edge + 10., edge + 14.),
            rect: (
                x + shake * edge * intensity,
                cy - edge * 0.5 + y * edge * 0.01 * intensity,
                edge,
                edge,
            ),
            motion: Transform {
                sx: scale,
                sy: scale,
                degrees: angle * intensity,
                ..Default::default()
            },
            image: self.frames[stage].clone(),
            time: t,
            intensity,
        }
    }
}

impl FoodFrame {
    pub(super) fn render(self) -> Div {
        let (x, y, edge, _) = self.rect;
        let (bx, by, _, _) = self.bounds;
        let motion = self.motion;
        let image = self.image;
        let mut layer = placed(self.bounds).child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    if motion.sx > 0.01 {
                        let rect = Bounds::new(
                            bounds.origin + point(px(x - bx), px(y - by)),
                            size(px(edge), px(edge)),
                        );
                        paint_sprite(window, rect, image.clone(), motion, (0.5, 0.68));
                    }
                },
            )
            .size_full(),
        );
        for (index, at) in BITES.into_iter().enumerate() {
            let q = (self.time - at) / 0.34;
            if !(0.0..1.).contains(&q) || self.intensity == 0. {
                continue;
            }
            let (ox, oy) = [(0.31, 0.62), (0.54, 0.67), (0.50, 0.62)][index];
            for (i, color) in [0xe8a23c, 0xf6d58c, 0xa85d2a, 0xfff0c2]
                .into_iter()
                .enumerate()
            {
                let k = i as f32;
                let vx = (k - 1.5) * 9. + if index == 1 { 4. } else { -2. };
                let vy = -19. - k * 4. + if index == 1 { 10. } else { 0. };
                let side = 3.4 - k * 0.45;
                let dx = vx * q * self.intensity;
                let dy = (vy * q + 26. * q * q) * self.intensity;
                layer = layer.child(
                    placed((x - bx + edge * ox + dx, y - by + edge * oy + dy, side, side))
                        .bg(rgb(color))
                        .opacity(1. - q),
                );
            }
        }
        layer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bites_only_remove_pixels_and_outline_the_remaining_food() {
        let mut food = image::RgbaImage::from_pixel(SIDE, SIDE, image::Rgba([220, 0, 0, 255]));
        food.put_pixel(79, 50, image::Rgba([0; 4]));
        let area = |im: &image::RgbaImage| im.pixels().filter(|p| p[3] != 0).count();
        let whole = area(&food);
        bite(&mut food, false);
        let first = area(&food);
        assert!(first < whole);
        assert_eq!(food[(79, 50)][3], 0);
        assert_eq!(food[(81, 50)].0, [255, 249, 232, 255]);
        assert_eq!(food[(118, 110)][3], 255);
        bite(&mut food, true);
        assert_eq!(food[(118, 110)][3], 0);
        assert!(area(&food) < first);
        assert_eq!(food[(125, 45)][3], 255);
        assert_eq!(item_state(1.55), (1.16, -2., -3.));
        assert_eq!(item_state(1.68).0, 0.);
    }
}
