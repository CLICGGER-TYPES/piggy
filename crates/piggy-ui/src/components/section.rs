//! Section heading and empty-state text.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

use crate::theme;

/// Old `.dp-title`: bold name on the left, muted value on the right.
pub fn section_title(title: impl Into<SharedString>, detail: Option<SharedString>) -> Div {
    let title: SharedString = title.into();

    let detail_id = gpui::ElementId::NamedChild(Box::new("section-detail".into()), title.clone());
    let mut row = div()
        .flex()
        .items_baseline()
        .justify_between()
        .mb(px(8.))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(super::inline_label(title, 11.)),
        );

    if let Some(detail) = detail {
        row = row.child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(crate::juice::value(
                    detail_id,
                    detail.clone(),
                    div().child(super::inline_label(detail, 10.5)),
                )),
        );
    }

    row
}

/// Old `.dp-row`: 11px label on the left, bold value on the right.
pub fn key_value_row(label: impl Into<SharedString>, value: impl Into<SharedString>) -> Div {
    let label: SharedString = label.into();
    let value: SharedString = value.into();

    div()
        .flex()
        .justify_between()
        .my(px(2.))
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(theme::TEXT_BODY))
        .child(div().child(super::inline_label(label, 11.)))
        .child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(super::inline_label(value, 11.)),
        )
}

/// Old `.dp-empty`: one line of 10.5px muted text, never a big illustration.
pub fn empty_state(text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();

    div()
        .pt(px(4.))
        .text_center()
        .text_size(px(10.5))
        .line_height(px(17.))
        .text_color(rgb(theme::TEXT_2))
        .child(text)
}
