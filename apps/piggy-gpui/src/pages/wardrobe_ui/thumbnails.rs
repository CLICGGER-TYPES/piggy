//! Ready-to-paint BGRA frames shared by the preview, the grid and the shop.
use super::*;
use std::{collections::VecDeque, sync::Mutex};

#[derive(PartialEq)]
enum Look {
    Layers(BTreeMap<WardrobeSlot, String>),
    Classic(String),
}

type Thumbnail = Arc<gpui::RenderImage>;
static IMAGES: Mutex<VecDeque<(Look, Thumbnail)>> = Mutex::new(VecDeque::new());

fn thumbnail(look: Look) -> Option<Thumbnail> {
    let mut images = IMAGES.lock().ok()?;
    if let Some(index) = images.iter().position(|(key, _)| key == &look) {
        let item = images.remove(index)?;
        let image = item.1.clone();
        images.push_front(item);
        return Some(image);
    }

    // GPUI decodes encoded Image sources asynchronously. Hand it a complete
    // frame instead, so even the first paint of a new page has all its art.
    let composed;
    let bytes = match &look {
        Look::Layers(slots) => {
            composed = crate::pages::skins::composer().compose(catalog(), slots, false)?;
            &composed[..]
        }
        Look::Classic(key) => crate::pages::skin_art::bytes(key)?,
    };
    let mut bgra = image::load_from_memory(bytes).ok()?.into_rgba8();
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let image = Arc::new(gpui::RenderImage::new(vec![image::Frame::new(bgra)]));
    images.push_front((look, image.clone()));
    images.truncate(64);
    Some(image)
}

pub(in crate::pages) fn wardrobe_thumbnail(
    slots: &BTreeMap<WardrobeSlot, String>,
) -> Option<Thumbnail> {
    thumbnail(Look::Layers(slots.clone()))
}

pub(super) fn classic_art(key: &str) -> Option<gpui::ImageSource> {
    PiggyPanel::custom_skin_art_path(key)
        .map(Into::into)
        .or_else(|| thumbnail(Look::Classic(key.into())).map(Into::into))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revisiting_classics_and_reusing_preview_in_shop_keeps_the_same_frames() {
        let peach = catalog().parts.get("peach").unwrap();
        let part = part_thumbnail(peach).unwrap();
        let first = thumbnail(Look::Classic("default".into())).unwrap();
        for skin in SKINS {
            thumbnail(Look::Classic(skin.key.into())).unwrap();
        }
        let back = thumbnail(Look::Classic("default".into())).unwrap();
        assert!(Arc::ptr_eq(&first, &back));
        let preview = wardrobe_thumbnail(&WardrobeState::default().equipped).unwrap();
        assert!(Arc::ptr_eq(&part, &preview));
    }
}
