//! Boolean switch and segmented controls.

use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb};

use crate::theme;

/// Old `.dp-switch`: a cream pill with a white knob and a 开/关 label.
pub fn switch(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    let knob = || {
        div()
            .flex_none()
            .size(px(13.))
            .rounded_full()
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(gpui::white())
    };
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .w(px(41.))
        .h(px(21.))
        .px(px(3.))
        .rounded_full()
        .border_2()
        .border_color(rgb(if on {
            theme::PRIMARY_ACTIVE
        } else {
            theme::BORDER_LIGHT
        }))
        .bg(rgb(if on {
            theme::PRIMARY
        } else {
            theme::BG_CONTENT
        }))
        .cursor_pointer()
        .when(!on, |switch| switch.child(knob()))
        .child(
            div()
                .text_size(px(9.))
                .font_weight(FontWeight::BOLD)
                .text_color(if on {
                    gpui::white()
                } else {
                    rgb(theme::TEXT_2).into()
                })
                .child(if on { "开" } else { "关" }),
        )
        .when(on, |switch| switch.child(knob()))
}

/// The rounded tray that holds segmented buttons.
pub fn segmented_control() -> Div {
    div()
        .flex()
        .flex_none()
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
        .cursor_pointer()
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
