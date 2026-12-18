//! Decode both poses once per outfit change. The normal mask, hit-testing,
//! mirroring and eye-only swap paths then work exactly as for the piglet.
use super::*;
use crate::pages::skins::{catalog, composer};
use piggy_core::wardrobe::WardrobeSlot;

pub(super) type Slots = std::collections::BTreeMap<WardrobeSlot, String>;

fn frames(slots: &Slots) -> Option<[image::DynamicImage; 2]> {
    let decode = |blink| {
        let png = composer().compose(catalog(), slots, blink)?;
        image::load_from_memory(&png).ok()
    };
    Some([decode(false)?, decode(true)?])
}

impl DesktopPet {
    pub(super) fn cache_costume(&mut self, slots: &Slots, extent: u32) {
        let Some(pair) = frames(slots) else {
            for pose in Pose::ALL {
                let key = skin_art::pet_art("default", "piglet", pose);
                self.art_keys[pose as usize] = key.clone();
                self.cache_art(key, extent);
            }
            return;
        };
        for (pose, source) in Pose::ALL.into_iter().zip(pair) {
            let key = match pose {
                Pose::Idle => "wardrobe/idle",
                Pose::Blink => "wardrobe/blink",
            };
            self.art_keys[pose as usize] = key.into();
            let flipped = source.fliph();
            self.art_cache.insert(
                key.into(),
                [
                    SkinMask::from_image(source, extent),
                    SkinMask::from_image(flipped, extent),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blink_preserves_both_hit_masks_and_skips_fade() {
        let slots = [
            (WardrobeSlot::Base, "peach".into()),
            (WardrobeSlot::Head, "beret".into()),
            (WardrobeSlot::Prop, "palette".into()),
        ]
        .into();
        let [idle, blink] = frames(&slots).unwrap();
        for (left, right) in [(idle.fliph(), blink.fliph()), (idle, blink)] {
            let a = SkinMask::from_image(left, 173);
            let b = SkinMask::from_image(right, 173);
            let rows = |mask: &SkinMask| {
                mask.rows
                    .iter()
                    .map(|row| (row.x, row.y, row.width, row.height))
                    .collect::<Vec<_>>()
            };
            assert_eq!(rows(&a), rows(&b));
            assert!(render::blink::blink_swap(&a.image, &b.image, &a, &b));
            assert!(render::blink::blink_swap(&b.image, &a.image, &a, &b));
        }
        assert!(frames(&[(WardrobeSlot::Base, "unknown".into())].into()).is_none());
    }
}
