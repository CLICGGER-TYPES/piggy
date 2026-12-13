//! Resident-card decorative dots and label/value rows.

use gpui::{Div, FontWeight, div, prelude::*, px, rgb};

use super::emoji::emoji_label;
use crate::theme;

pub fn card_field(label: &'static str, value: String, bubble: bool) -> Div {
    let mut pill = div()
        .flex_1()
        .min_w_0()
        .px(px(11.))
        .py(px(5.))
        .bg(rgb(0xfaf8f2))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_BODY));

    pill = if bubble {
        pill.rounded(px(12.)).line_height(px(17.))
    } else {
        pill.rounded(px(50.)).truncate()
    };

    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .mt(px(7.))
        .child(
            div()
                .w(px(44.))
                .flex_none()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
        .child(pill.child(emoji_label(value.into(), 11.)))
}

/// Two-level warm dot pattern, approximated with a fixed layered grid because
/// GPUI 0.2 has no CSS gradients.
pub fn card_dots() -> Div {
    themed_card_dots(0xc4b89e26)
}

pub fn themed_card_dots(color: u32) -> Div {
    let mut layer = div()
        .absolute()
        .inset(px(0.))
        .flex()
        .flex_wrap()
        .overflow_hidden();
    for _ in 0..140 {
        layer = layer.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(px(26.6))
                .h(px(28.))
                .child(div().size(px(1.5)).rounded(px(1.)).bg(gpui::rgba(color))),
        );
    }
    layer
}
