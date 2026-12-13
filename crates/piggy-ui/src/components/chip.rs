//! Filter chips and small pills.

use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb};

use crate::theme;

/// One pill in a filter row. Selected uses the primary fill; unselected stays
/// on the cream content background.
pub fn filter_chip(
    id: impl Into<ElementId>,
    emoji: &'static str,
    label: impl Into<SharedString>,
    count: Option<i64>,
    selected: bool,
) -> Stateful<Div> {
    let label: SharedString = label.into();

    let mut chip = div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(3.))
        .px(px(7.))
        .py(px(3.))
        .rounded(px(50.))
        .border_2()
        .border_color(if selected {
            rgb(theme::PRIMARY_ACTIVE)
        } else {
            rgb(theme::BORDER_LIGHT)
        })
        .bg(if selected {
            rgb(theme::PRIMARY)
        } else {
            rgb(theme::BG_CONTENT)
        })
        .text_size(px(10.))
        .font_weight(FontWeight::BOLD)
        .text_color(if selected {
            gpui::white()
        } else {
            gpui::Hsla::from(rgb(theme::TEXT_2))
        })
        .cursor_pointer()
        .when(!emoji.is_empty(), |chip| {
            chip.child(div().child(super::inline_label(emoji, 10.)))
        })
        .child(div().child(label));

    if let Some(count) = count {
        chip = chip.child(div().text_size(px(9.)).font_weight(FontWeight::BOLD).child(
            crate::juice::value(
                "chip-count",
                count.to_string(),
                div().child(count.to_string()),
            ),
        ));
    }

    chip
}
