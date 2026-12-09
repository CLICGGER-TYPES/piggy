//! App header: back button, emoji + title, optional right-side info.

use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, SharedString, Window, div, prelude::*,
    px, rgb,
};

use super::emoji::{emoji_label, emoji_span};
use crate::theme;

/// Old `.dp-drill` row: a 26px round back button, a 12px bold title with the
/// app emoji, and one grey line on the right.
pub fn app_header(
    emoji: &'static str,
    title: impl Into<SharedString>,
    info: Option<SharedString>,
    on_back: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let title: SharedString = title.into();

    let back = div()
        .id("piggy-app-back")
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(26.))
        .rounded(px(13.))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_INPUT))
        .shadow(vec![theme::soft_shadow()])
        .cursor_pointer()
        .hover(|style| style.bg(rgb(theme::PRIMARY_SOFT)))
        .child(
            div()
                .text_size(px(18.))
                .font_weight(FontWeight::BOLD)
                .line_height(px(20.))
                .child("‹"),
        )
        .on_click(on_back);

    let mut row = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .mb(px(10.))
        .child(back)
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(5.))
                .child(emoji_span(emoji, 14.))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT))
                        .child(title),
                ),
        );

    if let Some(info) = info {
        row = row.child(
            div()
                .flex_none()
                .max_w(px(92.))
                .truncate()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(emoji_label(info, 10.)),
        );
    }

    row
}
