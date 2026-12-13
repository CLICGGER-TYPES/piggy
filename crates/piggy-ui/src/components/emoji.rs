#[cfg(any(windows, test))]
mod bitmap;
#[cfg(windows)]
pub use bitmap::bundled_emoji;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::emoji_image;

use gpui::{Div, SharedString, div, prelude::*, px};

pub const EMOJI_FONT_DATA: &[u8] = include_bytes!("../../assets/NotoColorEmoji.ttf");

pub const EMOJI_FONT: &str = "Noto Color Emoji";

// GPUI builds a view on the UI thread. Reset this at the start of each
// surface render so a changed preference also applies to the other window.
thread_local! {
    static SYSTEM_EMOJI: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn use_system_emoji(enabled: bool) {
    SYSTEM_EMOJI.set(enabled);
}

#[cfg(not(windows))]
/// Keep emoji in its own font run so text-presentation symbols cannot fall
/// back to a monochrome character before the color font is consulted.
pub fn emoji_span(glyph: impl Into<SharedString>, size: f32) -> Div {
    div()
        .flex_none()
        .when(!SYSTEM_EMOJI.get(), |span| span.font_family(EMOJI_FONT))
        .font_weight(gpui::FontWeight::NORMAL)
        .text_size(px(size))
        .line_height(px(size * 1.2))
        .child(glyph.into())
}

#[cfg(windows)]
pub fn emoji_span(glyph: impl Into<SharedString>, size: f32) -> Div {
    use unicode_segmentation::UnicodeSegmentation;
    let glyph = glyph.into();
    if glyph.graphemes(true).nth(1).is_some() {
        return emoji_label(glyph, size);
    }
    div().flex_none().child(windows::Icon {
        glyph,
        size,
        system: SYSTEM_EMOJI.get(),
    })
}

pub fn icon_label(icon: impl Into<SharedString>, label: impl Into<SharedString>, size: f32) -> Div {
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap(px(4.))
        .child(emoji_span(icon, size))
        .child(div().min_w_0().child(label.into()))
}

/// Keep the platform's normal inline layout where it already supports these
/// labels. On Windows a short mixed label needs explicit color image spans.
pub fn inline_label(label: impl Into<SharedString>, size: f32) -> impl IntoElement {
    #[cfg(windows)]
    {
        emoji_label(label.into(), size)
    }
    #[cfg(not(windows))]
    {
        let _ = size;
        label.into()
    }
}

#[cfg(not(windows))]
fn is_emoji_base(ch: char) -> bool {
    matches!(
        ch,
        '\u{1f000}'..='\u{1faff}' | '✨' | '⭐' | '⏰' | '⚽' | '⛵' | '⛺' | '⏳' | '⌛'
    )
}

#[cfg(not(windows))]
fn label_parts(label: &str) -> Vec<(bool, String)> {
    let mut parts: Vec<(bool, String)> = Vec::new();
    let chars: Vec<char> = label.chars().collect();
    let mut i = 0;
    let mut text = String::new();
    while i < chars.len() {
        let ch = chars[i];
        let next_is_vs16 = chars.get(i + 1) == Some(&'\u{fe0f}');
        if is_emoji_base(ch) || next_is_vs16 {
            if !text.is_empty() {
                parts.push((false, std::mem::take(&mut text)));
            }
            let mut glyph = String::new();
            glyph.push(ch);
            i += 1;
            while i < chars.len() {
                match chars[i] {
                    '\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}' => {
                        glyph.push(chars[i]);
                        i += 1;
                    }
                    '\u{200d}' if i + 1 < chars.len() => {
                        glyph.push(chars[i]);
                        glyph.push(chars[i + 1]);
                        i += 2;
                    }
                    _ => break,
                }
            }
            parts.push((true, glyph));
        } else {
            text.push(ch);
            i += 1;
        }
    }
    if !text.is_empty() {
        parts.push((false, text));
    }

    parts
}

/// Split embedded emoji clusters out of a label so each icon uses the
/// selected renderer without changing the surrounding text's font.
pub fn emoji_label(label: SharedString, size: f32) -> Div {
    #[cfg(windows)]
    let mut parts = bitmap::label_parts(&label);
    #[cfg(not(windows))]
    let mut parts = label_parts(&label);

    if !parts.iter().any(|(is_emoji, _)| *is_emoji) {
        return div().child(label);
    }
    if parts.len() == 1 {
        return emoji_span(parts.pop().unwrap().1, size);
    }
    if parts.len() == 2 && parts[0].0 && !parts[1].0 && parts[1].1.starts_with(' ') {
        return icon_label(
            parts[0].1.clone(),
            parts[1].1.trim_start_matches(' ').to_owned(),
            size,
        );
    }

    let mut row = div().flex().min_w_0().items_center();
    for (idx, (is_emoji, segment)) in parts.into_iter().enumerate() {
        if is_emoji {
            let mut span = emoji_span(segment, size);
            if idx > 0 {
                span = span.ml(px(2.));
            }
            row = row.child(span);
        } else {
            let trimmed_leading = segment.starts_with(' ');
            let trimmed = if idx > 0 && trimmed_leading {
                segment.trim_start_matches(' ').to_owned()
            } else {
                segment
            };
            if !trimmed.is_empty() {
                let mut cell = div().min_w_0().child(trimmed);
                if idx > 0 && trimmed_leading {
                    cell = cell.ml(px(4.));
                } else if idx > 0 {
                    cell = cell.ml(px(2.));
                }
                row = row.child(cell);
            }
        }
    }
    row
}
