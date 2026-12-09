//! Buttons and action grids.

use gpui::{Div, ElementId, FontWeight, Stateful, div, prelude::*, px, rgb};

use super::emoji::{emoji_label, emoji_span};
use crate::theme;

/// Old `.dp-btn`: cream pill, 2px border, soft shadow, emoji + label.
pub fn button(
    id: impl Into<ElementId>,
    leading: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .px(px(6.))
        .h(px(32.))
        .rounded(px(50.))
        .border_2()
        .border_color(rgb(theme::BORDER))
        .bg(rgb(theme::BG_INPUT))
        .shadow(vec![theme::soft_shadow()])
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(theme::TEXT_BODY))
        .cursor_pointer()
        .hover(|style| {
            style
                .border_color(rgb(0xa89878))
                .shadow(vec![theme::panel_shadow()])
        })
        .child(emoji_span(leading, 12.))
        .child(div().child(label))
}

/// Old `.dp-actions`: two equal columns with an 8px gap.
pub fn action_area() -> Div {
    div().grid().grid_cols(2).gap(px(8.)).mt(px(10.))
}

/// Compact pill used for inline editors (好 / 算了).
pub fn mini_button(
    id: impl Into<ElementId>,
    label: impl Into<gpui::SharedString>,
    primary: bool,
) -> Stateful<Div> {
    let label: gpui::SharedString = label.into();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .px(px(6.))
        .py(px(3.))
        .rounded(px(50.))
        .border_2()
        .border_color(if primary {
            rgb(theme::PRIMARY_ACTIVE)
        } else {
            rgb(theme::BORDER)
        })
        .bg(if primary {
            rgb(theme::PRIMARY)
        } else {
            rgb(theme::BG_INPUT)
        })
        .shadow(if primary {
            vec![gpui::BoxShadow {
                color: rgb(theme::PRIMARY_ACTIVE).into(),
                ..theme::button_edge()
            }]
        } else {
            vec![theme::soft_shadow()]
        })
        .text_size(px(10.))
        .font_weight(FontWeight::BOLD)
        .text_color(if primary {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT))
        })
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .child(emoji_label(label, 11.))
}
