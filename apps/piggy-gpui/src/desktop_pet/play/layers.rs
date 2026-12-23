use super::*;
use crate::desktop_shape::ShapeSprite;
use render::shadow::Contact;
use std::sync::OnceLock;

impl Actor {
    pub fn shadow(self, bottom: f32) -> Contact {
        let feet = self.floor - (1. - bottom) * self.dims().1;
        Contact::new(self.cx, feet, self.size, false, self.lift, self.squash)
    }
}

impl Frame {
    fn mask(&self) -> &'static SkinMask {
        static CACHE: [OnceLock<[SkinMask; 2]>; play_state::BASES.len()] =
            [const { OnceLock::new() }; play_state::BASES.len()];
        let pair = CACHE[self.skin].get_or_init(|| {
            let src =
                image::load_from_memory(play_state::BASES[self.skin].1).expect("bundled playmate");
            let flipped = src.fliph();
            [
                SkinMask::from_image(src, 256),
                SkinMask::from_image(flipped, 256),
            ]
        });
        &pair[usize::from(self.friend.mirrored)]
    }

    pub fn shadow(&self) -> Contact {
        let mask = self.mask();
        self.friend.shadow(mask.bottom / mask.extent as f32)
    }

    pub fn layer(&self, layout: PetLayout, front: bool) -> Option<Div> {
        if front != (self.friend.depth > self.host.depth) {
            return None;
        }
        let (x, y, motion) = self.friend.pose(256.);
        Some(body_layer(
            self.mask().image.clone(),
            (x, y, 256., 256.),
            layout,
            motion,
            (0.5, 0.5),
            self.friend.alpha,
        ))
    }

    pub fn effects(&self, layout: PetLayout) -> impl Iterator<Item = Div> + '_ {
        self.particles.iter().map(move |p| {
            body_layer(
                p.art.image(),
                p.rect,
                layout,
                Transform::default(),
                (0.5, 0.5),
                p.alpha,
            )
        })
    }

    pub fn shapes(&self, scale: f32) -> impl Iterator<Item = ShapeSprite<'_>> + '_ {
        // The native projector expects source rows in device pixels.
        let side = 256. / scale;
        let (x, y, motion) = self.friend.pose(side);
        std::iter::once(ShapeSprite {
            rows: &self.mask().rows,
            rect: (x, y, side, side),
            pivot: (0.5, 0.5),
            motion,
        })
        .chain(self.particles.iter().map(move |p| {
            let (x, y, w, h) = p.rect;
            ShapeSprite {
                rows: p.art.rows(),
                rect: (x + (w - side) * 0.5, y + (h - side) * 0.5, side, side),
                pivot: (0.5, 0.5),
                motion: Transform {
                    sx: w / side,
                    sy: h / side,
                    ..Default::default()
                },
            }
        }))
    }
}
