use super::*;
use crate::desktop_shape::{Rectangle, ShapeSprite};
use std::sync::OnceLock;

struct Texture {
    image: Arc<gpui::RenderImage>,
    rows: Vec<Rectangle>,
    // Source proportions inside a square alpha mask.
    aspect: (f32, f32),
}

impl Art {
    pub(super) fn bytes(self) -> &'static [u8] {
        macro_rules! png {
            ($file:literal) => {
                include_bytes!(concat!("../../../assets/pigs/scene/bath-", $file, ".png"))
            };
        }
        match self {
            Back => png!("tub-back"),
            Front => png!("tub-front"),
            Curtain => png!("curtain"),
            Nozzle => png!("shower"),
            Towel => png!("towel"),
            Bubble => png!("bubble"),
            Drop => png!("drop"),
            Star => png!("sparkle"),
        }
    }
    fn texture(self) -> &'static Texture {
        static CACHE: [OnceLock<Texture>; 8] = [const { OnceLock::new() }; 8];
        CACHE[self as usize].get_or_init(|| {
            let src = image::load_from_memory(self.bytes()).expect("embedded bath art");
            let edge = src.width().max(src.height()) as f32;
            Texture {
                aspect: (src.width() as f32 / edge, src.height() as f32 / edge),
                rows: desktop_shape::image_rows(&src, MASK),
                image: render_image(src.into_rgba8()),
            }
        })
    }
}

const MASK: u32 = 256;
impl Layer {
    fn draw(self) -> Div {
        let image = self.art.texture().image.clone();
        placed(self.rect).opacity(self.alpha).child(
            gpui::canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    let pivot = bounds.center();
                    let _ = window.paint_image_rotated(
                        bounds,
                        image,
                        pivot,
                        gpui::Radians(self.degrees.to_radians()),
                    );
                },
            )
            .size_full(),
        )
    }

    fn shape<'a>(self, scale: f32) -> ShapeSprite<'a> {
        let texture = self.art.texture();
        let (x, y, w, h) = self.rect;
        let side = MASK as f32 / scale;
        ShapeSprite {
            rows: &texture.rows,
            rect: centered(x + w * 0.5, y + h * 0.5, side, side),
            pivot: (0.5, 0.5),
            motion: Transform {
                sx: w / (side * texture.aspect.0),
                sy: h / (side * texture.aspect.1),
                degrees: self.degrees,
                ..Default::default()
            },
        }
    }
}

impl Frame {
    pub fn behind(&self) -> impl Iterator<Item = Div> + '_ {
        self.back.iter().copied().map(Layer::draw)
    }
    pub fn ahead(&self) -> impl Iterator<Item = Div> + '_ {
        self.front.iter().copied().map(Layer::draw)
    }
    pub fn shapes<'a>(&'a self, scale: f32) -> impl Iterator<Item = ShapeSprite<'a>> + 'a {
        self.back
            .iter()
            .chain(&self.front)
            .filter(|l| l.alpha > 0.01)
            .map(move |l| l.shape(scale))
    }
}
