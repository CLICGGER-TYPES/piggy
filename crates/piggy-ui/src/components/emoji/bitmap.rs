//! Noto stores its artwork as PNG strikes, without usable outline bounds.
//! Shape the entire grapheme before looking it up in CBLC/CBDT.
use image::RgbaImage;
use rustybuzz::{BufferFlags, Face, UnicodeBuffer, ttf_parser::GlyphId};
use std::sync::{Arc, LazyLock};

static NOTO: LazyLock<Face<'static>> = LazyLock::new(|| {
    Face::from_slice(super::EMOJI_FONT_DATA, 0).expect("bundled Noto Color Emoji font")
});

pub(super) fn label_parts(label: &str) -> Vec<(bool, String)> {
    use unicode_segmentation::UnicodeSegmentation;
    let mut parts = Vec::new();
    let mut start = 0;
    for (offset, cluster) in label.grapheme_indices(true) {
        let Some(base) = cluster.chars().next() else {
            continue;
        };
        // ASCII digits, '#' and '*' also have a cmap entry for keycaps.
        if !cluster.contains(['\u{fe0f}', '\u{20e3}'])
            && (base.is_ascii() || NOTO.glyph_index(base).is_none())
        {
            continue;
        }
        if offset > start {
            parts.push((false, label[start..offset].to_owned()));
        }
        parts.push((true, cluster.to_owned()));
        start = offset + cluster.len();
    }
    if start < label.len() {
        parts.push((false, label[start..].to_owned()));
    }
    parts
}

pub fn bundled_emoji(cluster: &str) -> Option<RgbaImage> {
    let mut input = UnicodeBuffer::new();
    input.push_str(cluster);
    // Remove unused selectors only after GSUB has had a chance to match
    // the sequence (including joiners and skin-tone modifiers).
    input.set_flags(BufferFlags::REMOVE_DEFAULT_IGNORABLES);
    let shaped = rustybuzz::shape(&NOTO, &[], input);
    let [glyph] = shaped.glyph_infos() else {
        return None;
    };
    if glyph.glyph_id == 0 {
        return None;
    }
    let strike = NOTO.glyph_raster_image(GlyphId(glyph.glyph_id as u16), u16::MAX)?;
    let rgba = image::load_from_memory_with_format(strike.data, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    rgba.pixels().any(|p| p[3] >= 16).then_some(rgba)
}

/// Filter the large PNG before the GPU samples it for a small toolbar icon.
/// Resample premultiplied colors to avoid black fringes, then return straight
/// BGRA, the same format as GPUI's image atlas.
pub(super) fn panel_image(mut rgba: RgbaImage, pixels: u32) -> Arc<gpui::RenderImage> {
    if rgba.width().max(rgba.height()) > pixels {
        for pixel in rgba.pixels_mut() {
            let alpha = u16::from(pixel[3]);
            for c in &mut pixel.0[..3] {
                *c = ((u16::from(*c) * alpha + 127) / 255) as u8;
            }
        }
        rgba = image::DynamicImage::ImageRgba8(rgba)
            .resize(pixels, pixels, image::imageops::FilterType::Triangle)
            .into_rgba8();
        for pixel in rgba.pixels_mut() {
            let alpha = u16::from(pixel[3]);
            if let Some(alpha) = std::num::NonZeroU16::new(alpha) {
                for c in &mut pixel.0[..3] {
                    *c = ((u16::from(*c) * 255 + alpha.get() / 2) / alpha).min(255) as u8;
                }
            }
        }
    }
    for p in rgba.pixels_mut() {
        p.0.swap(0, 2);
    }
    Arc::new(gpui::RenderImage::new(vec![image::Frame::new(rgba)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_icons_and_sprites_have_color_and_alpha() {
        let icons = "📦 🪦 🍎 🏠 🍅 ⚙️ 🌐 ❤️ 🗣️ 🖥️ ✏️ 🏗️ 🧼 🎾 📚 💼 🧳 🎨 👩‍💻 🏳️‍🌈 👋🏽 1️⃣";
        for cluster in icons.split_whitespace() {
            let image = bundled_emoji(cluster).unwrap_or_else(|| panic!("missing {cluster}"));
            let colored = image
                .pixels()
                .filter(|p| p[3] > 0 && (p[0] != p[1] || p[1] != p[2]))
                .count();
            assert!(colored > 100, "{cluster} has only {colored} colored pixels");
            assert!(image.pixels().any(|p| p[3] == 0), "{cluster} has no margin");
            let icon = panel_image(image, 16);
            assert!(
                icon.as_bytes(0)
                    .unwrap()
                    .chunks_exact(4)
                    .any(|p| p[3] > 0 && (p[0] != p[1] || p[1] != p[2])),
                "{cluster} lost color at 16 px"
            );
        }
    }

    #[test]
    fn mixed_labels_keep_selectors_flags_and_joiners_together() {
        assert_eq!(
            label_parts("第1页 ⚙️👩‍💻🇨🇳1️⃣ 10#*"),
            [
                (false, "第1页 ".into()),
                (true, "⚙️".into()),
                (true, "👩‍💻".into()),
                (true, "🇨🇳".into()),
                (true, "1️⃣".into()),
                (false, " 10#*".into()),
            ]
        );
    }

    #[test]
    fn resizing_preserves_hue_and_converts_rgba_to_straight_bgra() {
        let mut image = RgbaImage::new(2, 1);
        image.put_pixel(0, 0, image::Rgba([240, 0, 0, 255]));
        let icon = panel_image(image, 1);
        let [b, g, r, a] = icon.as_bytes(0).unwrap() else {
            panic!("one pixel expected")
        };
        assert_eq!((*b, *g), (0, 0));
        assert!(*r > 230 && (125..=130).contains(a));
    }

    #[test]
    fn sequences_are_shaped_as_a_whole() {
        assert_eq!(bundled_emoji("❤"), bundled_emoji("❤️"));
        assert_ne!(bundled_emoji("👩‍💻"), bundled_emoji("👩"));
        assert_ne!(bundled_emoji("👋🏽"), bundled_emoji("👋"));
        for invalid in ["", "汉", "🍎📦", "\u{fe0f}"] {
            assert!(bundled_emoji(invalid).is_none());
        }
    }
}
