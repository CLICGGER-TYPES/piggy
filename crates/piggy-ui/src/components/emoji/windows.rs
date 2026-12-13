use super::bundled_emoji;
use gpui::{App, Global, RenderImage, SharedString, Window, div, img, prelude::*, px};
use image::RgbaImage;
use std::{collections::HashMap, sync::Arc};

#[derive(IntoElement)]
pub(super) struct Icon {
    pub glyph: SharedString,
    pub size: f32,
    pub system: bool,
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let edge = self.size * 1.2;
        if let Some(image) = emoji_image(window, cx, &self.glyph, edge, self.system) {
            div().child(img(image).size(px(edge)))
        } else {
            // Some extension icons are plain text or several characters.
            div()
                .font_weight(gpui::FontWeight::NORMAL)
                .text_size(px(self.size))
                .line_height(px(edge))
                .child(self.glyph)
        }
    }
}

#[derive(Default)]
struct Icons(HashMap<(SharedString, bool, u32), Arc<RenderImage>>);
impl Global for Icons {}

/// Resolve a panel icon to the actual straight-alpha BGRA uploaded to GPUI.
/// Keep a stable image ID across frames and bound the number of DPI variants
/// during continuous panel zoom.
pub fn emoji_image(
    window: &mut Window,
    cx: &mut App,
    glyph: &SharedString,
    edge: f32,
    system: bool,
) -> Option<Arc<RenderImage>> {
    let physical = edge * window.scale_factor();
    let pixels = [16, 24, 32, 48, 64, 96]
        .into_iter()
        .find(|&size| size as f32 >= physical)
        .unwrap_or(128);
    let key = (glyph.clone(), system, pixels);
    let icons = &mut cx.default_global::<Icons>().0;
    if let Some(icon) = icons.get(&key) {
        return Some(icon.clone());
    }

    let rgba = if system {
        system_emoji(window, glyph, pixels).or_else(|| bundled_emoji(glyph))?
    } else {
        bundled_emoji(glyph)?
    };
    let icon = super::bitmap::panel_image(rgba, pixels);
    // Labels can contain user-supplied emoji. Release the corresponding
    // atlas entries as well as CPU buffers when clearing the cache.
    if icons.len() >= 1024 {
        for old in std::mem::take(icons).into_values() {
            cx.drop_image(old, Some(window));
        }
    }
    cx.default_global::<Icons>().0.insert(key, icon.clone());
    Some(icon)
}

fn system_emoji(window: &Window, cluster: &str, pixels: u32) -> Option<RgbaImage> {
    let text = window.text_system();
    let size = px(pixels as f32);
    let layout = text.layout_line(
        cluster,
        size,
        &[gpui::TextRun {
            len: cluster.len(),
            font: gpui::font("Segoe UI Emoji"),
            color: gpui::white(),
            background_color: None,
            underline: None,
            strikethrough: None,
        }],
        None,
    );
    // Don't accept the first component of an unsupported ZWJ sequence.
    let [run] = layout.runs.as_slice() else {
        return None;
    };
    let [glyph] = run.glyphs.as_slice() else {
        return None;
    };
    if !glyph.is_emoji {
        return None;
    }
    let (bounds, mut bgra) = text.rasterize_emoji(run.font_id, glyph.id, size).ok()?;
    // A successful DirectWrite call can still yield a black outline or
    // an empty strike. Older Segoe versions lack some of the app icons.
    if !bgra
        .chunks_exact(4)
        .any(|p| p[3] >= 16 && (p[0] != p[1] || p[1] != p[2]))
    {
        return None;
    }
    for p in bgra.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    RgbaImage::from_raw(bounds.width.0 as u32, bounds.height.0 as u32, bgra)
}
