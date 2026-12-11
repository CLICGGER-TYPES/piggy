//! Buttons and action grids.

use gpui::{Div, ElementId, FontWeight, Stateful, div, prelude::*, px, rgb};

use super::emoji::{emoji_label, emoji_span};
use super::motion::depth;
use crate::theme;

/// Old `.dp-btn`: cream pill, 2px border, soft shadow, emoji + label.
pub fn button(
    id: impl Into<ElementId>,
    leading: &'static str,
    label: &'static str,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(5.))
        .px(px(9.))
        .h(px(36.))
        .rounded(px(18.))
        .whitespace_nowrap()
        .flex_shrink_0()
        .border_2()
        .border_color(rgb(theme::BORDER))
        .bg(rgb(theme::BG_INPUT))
        .shadow(vec![theme::tile_shadow(3.), theme::soft_shadow()])
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(theme::TEXT_BODY))
        .cursor_pointer()
        .hover(|style| {
            style
                .border_color(rgb(0xa89878))
                .top(px(-1.))
                .shadow(vec![theme::tile_shadow(3.), theme::soft_shadow()])
        })
        .active(|style| depth(style, 2., Some(theme::tile_shadow(1.))))
        .child(emoji_span(leading, 12.))
        .child(div().flex_shrink_0().whitespace_nowrap().child(label))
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
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .px(px(9.))
        .py(px(3.))
        .whitespace_nowrap()
        .flex_shrink_0()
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
            vec![theme::primary_edge(3.)]
        } else {
            vec![theme::tile_shadow(2.), theme::soft_shadow()]
        })
        .text_size(px(11.))
        .font_weight(FontWeight::BOLD)
        .text_color(if primary {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT))
        })
        .cursor_pointer()
        .hover(move |style| {
            if primary {
                style
                    .bg(rgb(theme::PRIMARY_HOVER))
                    .shadow(vec![theme::primary_edge(4.)])
            } else {
                style.border_color(rgb(0xa89878))
            }
        })
        .active(move |style| {
            if primary {
                depth(
                    style.bg(rgb(theme::PRIMARY_ACTIVE)),
                    2.,
                    Some(theme::primary_edge(1.)),
                )
            } else {
                depth(style, 2., Some(theme::tile_shadow(1.)))
            }
        })
        .child(emoji_label(label, 12.).flex_shrink_0().whitespace_nowrap())
}
