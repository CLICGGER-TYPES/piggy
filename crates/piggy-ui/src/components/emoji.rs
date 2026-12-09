use gpui::{Div, FontWeight, SharedString, div, prelude::*, px};

pub const EMOJI_FONT: &str = "Noto Color Emoji";

/// Keep emoji in its own font run so text-presentation symbols cannot fall
/// back to a monochrome character before the color font is consulted.
pub fn emoji_span(glyph: impl Into<SharedString>, size: f32) -> Div {
    div()
        .flex_none()
        .font_family(EMOJI_FONT)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(size))
        .line_height(px(size * 1.2))
        .child(glyph.into())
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

/// Split an optional leading emoji out of a button or meter label.
pub fn emoji_label(label: SharedString, size: f32) -> Div {
    let (icon, rest) = label.split_once(' ').unwrap_or((&label, ""));
    let is_emoji = icon.contains('\u{fe0f}')
        || icon
            .chars()
            .next()
            .is_some_and(|ch| matches!(ch, '\u{1f000}'..='\u{1faff}' | '✨' | '⭐'));
    if is_emoji {
        if rest.is_empty() {
            emoji_span(icon.to_owned(), size)
        } else {
            icon_label(icon.to_owned(), rest.to_owned(), size)
        }
    } else {
        div().child(label)
    }
}
