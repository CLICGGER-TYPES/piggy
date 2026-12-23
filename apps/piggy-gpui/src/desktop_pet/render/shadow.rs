use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub(in crate::desktop_pet) struct Contact {
    pub rect: Rect,
    opacity: f32,
}

impl Contact {
    pub fn bath(frame: &bath::Frame, bottom: f32) -> Option<Self> {
        frame.shadow.map(|(cx, floor, size, lift)| {
            Self::new(cx, floor - (1. - bottom) * size, size, false, lift, 0.)
        })
    }
    pub fn new(center: f32, feet: f32, pig: f32, held: bool, height: f32, squash: f32) -> Self {
        let airborne = (height / (1.6 * pig)).clamp(0., 1.);
        let lift = if held {
            0.34
        } else {
            airborne * airborne * (3. - 2. * airborne)
        };
        let width = pig * 0.58 * (1. - 0.48 * lift + 0.10 * squash);
        let depth = pig * 0.155 * (1. - 0.35 * lift + 0.08 * squash);
        Self {
            rect: (center - width * 0.5, feet - depth * 0.56, width, depth),
            opacity: (0.78 - 0.72 * lift + 0.20 * squash).clamp(0., 1.),
        }
    }

    pub fn render(self) -> Div {
        static IMAGE: OnceLock<Arc<gpui::RenderImage>> = OnceLock::new();
        let texture = IMAGE.get_or_init(|| {
            render_image(image::RgbaImage::from_fn(256, 72, |x, y| {
                let dx = (x as f32 + 0.5) / 128. - 1.;
                let dy = (y as f32 + 0.5) / 36. - 1.;
                image::Rgba([55, 32, 23, alpha(dx, dy)])
            }))
        });
        placed(self.rect).opacity(self.opacity).child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let _ = window.paint_image_subpixel(bounds, texture.clone());
                },
            )
            .size_full(),
        )
    }
}

// A single radial falloff with zero slope at the edge. GPU interpolation
// keeps the penumbra smooth as its two radii change independently.
fn alpha(x: f32, y: f32) -> u8 {
    (94. * (1. - x * x - y * y).max(0.).powi(2)).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_is_elliptical_and_fades_to_zero() {
        assert_eq!(alpha(0., 0.), 94);
        assert_eq!(alpha(0.5, 0.), alpha(0., 0.5));
        assert!(alpha(0.5, 0.) > alpha(0.5, 0.5));
        assert!(alpha(0.5, 0.5) > alpha(0.75, 0.5));
        assert_eq!(alpha(0.8, 0.6), 0);
        assert_eq!(alpha(0., 1.), 0);
    }

    #[test]
    fn lift_and_height_reduce_contact_and_impact_deepens_it() {
        let sample = |held, y, hit| Contact::new(75., 120., 100., held, y, hit);
        let frames = [
            sample(false, 0., 1.),
            sample(false, 0., 0.),
            sample(true, 0., 0.),
            sample(false, 80., 0.),
            sample(false, 250., 0.),
        ];
        for pair in frames.windows(2) {
            assert!(pair[0].opacity > pair[1].opacity);
            assert!(pair[0].rect.2 > pair[1].rect.2 && pair[0].rect.3 > pair[1].rect.3);
        }
        let (x, y, w, h) = frames[1].rect;
        assert!((x + w / 2. - 75.).abs() < 0.001 && y < 120. && y + h > 120.);
        assert!(frames[4].opacity < 0.1);
    }
}
