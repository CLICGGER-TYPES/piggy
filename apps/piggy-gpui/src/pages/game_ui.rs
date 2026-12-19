use crate::*;
use gpui::prelude::*;

pub(super) fn card() -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(6.))
        .p(px(9.))
        .bg(rgb(theme::BG_CONTENT))
        .rounded(px(14.))
        .border_1()
        .border_color(rgb(theme::BORDER_LIGHT))
        .text_color(rgb(theme::TEXT))
        .text_size(px(12.))
}

pub(super) fn row() -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(5.))
}

pub(super) fn note(message: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .text_color(rgb(0x78654d))
        .child(message.into())
}
