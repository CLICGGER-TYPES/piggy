use super::super::render_image;
use crate::desktop_shape::{self, Rectangle};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Art {
    Impact,
    Ring,
    Heart,
    Star,
    Sweat,
}

struct Texture {
    image: Arc<gpui::RenderImage>,
    rows: Vec<Rectangle>,
}

impl Art {
    fn bytes(self) -> &'static [u8] {
        macro_rules! png {
            ($name:literal) => {
                include_bytes!(concat!("../../../assets/pigs/scene/play-", $name, ".png"))
            };
        }
        match self {
            Self::Impact => png!("impact"),
            Self::Ring => png!("ring"),
            Self::Heart => png!("heart"),
            Self::Star => png!("star"),
            Self::Sweat => png!("sweat"),
        }
    }

    fn texture(self) -> &'static Texture {
        static CACHE: [OnceLock<Texture>; 5] = [const { OnceLock::new() }; 5];
        CACHE[self as usize].get_or_init(|| {
            let src = image::load_from_memory(self.bytes()).expect("embedded play art");
            Texture {
                rows: desktop_shape::image_rows(&src, 256),
                image: render_image(src.into_rgba8()),
            }
        })
    }

    pub(super) fn image(self) -> Arc<gpui::RenderImage> {
        self.texture().image.clone()
    }

    pub(super) fn rows(self) -> &'static [Rectangle] {
        &self.texture().rows
    }
}

#[test]
fn play_sprites_have_transparent_borders_and_matching_masks() {
    use Art::*;
    for (art, edge) in [
        (Impact, 256),
        (Ring, 256),
        (Heart, 128),
        (Star, 128),
        (Sweat, 128),
    ] {
        let rgba = image::load_from_memory(art.bytes()).unwrap().into_rgba8();
        assert_eq!(rgba.dimensions(), (edge, edge), "{art:?}");
        assert!(rgba.pixels().any(|px| px[3] > 200), "{art:?}");
        for (x, y, pixel) in rgba.enumerate_pixels() {
            if x < 4 || y < 4 || x + 4 >= edge || y + 4 >= edge {
                assert_eq!(pixel[3], 0, "{art:?} at ({x}, {y})");
            }
        }
        let mask = art.rows();
        assert!(!mask.is_empty(), "{art:?}");
        let center_opaque = !matches!(art, Impact | Ring);
        assert_eq!(
            rgba[(edge / 2, edge / 2)][3] >= 16,
            center_opaque,
            "{art:?}"
        );
        assert_eq!(
            mask.iter().any(|row| row.y == 128
                && row.x <= 128
                && i32::from(row.x) + i32::from(row.width) > 128),
            center_opaque,
            "{art:?}"
        );
    }
}
