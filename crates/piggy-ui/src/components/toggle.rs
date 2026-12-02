//! Boolean switch and segmented controls.

use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb};

use crate::theme;

/// Old `.dp-switch`: a cream pill with a white knob and a 开/关 label.
pub fn switch(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .w(px(56.))
        .px(px(3.))
        .py(px(2.))
        .rounded(px(50.))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(if on {
            rgb(theme::PRIMARY)
        } else {
            rgb(theme::BG_CONTENT)
        })
        .cursor_pointer()
        .child(
            div()
                .size(px(16.))
                .rounded(px(8.))
                .bg(gpui::white())
                .border_2()
                .border_color(rgb(theme::BORDER_LIGHT)),
        )
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(if on {
                    gpui::white()
                } else {
                    gpui::Hsla::from(rgb(theme::TEXT_2))
                })
                .child(if on { "开" } else { "关" }),
        )
}

/// The rounded tray that holds segmented buttons.
pub fn segmented_control() -> Div {
    div()
        .flex()
        .gap(px(4.))
        .mt(px(8.))
        .p(px(3.))
        .rounded(px(50.))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .bg(rgb(theme::BG_CONTENT))
}

/// One option inside [`segmented_control`].
pub fn segment_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    let mut button = div()
        .id(id)
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .py(px(5.))
        .rounded(px(50.))
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(if selected {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT_2))
        })
        .child(label);
    if selected {
        button = button
            .bg(rgb(theme::PRIMARY))
            .shadow(vec![theme::tile_shadow(2.)]);
    }
    button
}
