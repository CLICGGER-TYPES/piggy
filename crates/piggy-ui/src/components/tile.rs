//! Home-screen app tiles.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

use crate::theme::{self, TileColor};

/// One app tile: a 50px coloured square with a 24px emoji, then a single-line
/// 10.5px label. Matches `.dp-tile` / `.dp-tile-icon` from the old panel.
pub fn tile(
    key: &'static str,
    emoji: &'static str,
    label: impl Into<SharedString>,
    color: TileColor,
) -> Div {
    let group: SharedString = format!("tile-{key}").into();
    let label: SharedString = label.into();

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .h(px(72.))
        .min_w_0()
        .cursor_pointer()
        .group(group.clone())
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(50.))
                .rounded(px(theme::RADIUS_TILE))
                .bg(rgb(color.hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .group_hover(group, |style| style.shadow(vec![theme::tile_shadow(5.)]))
                .child(div().text_size(px(24.)).line_height(px(26.)).child(emoji)),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
}

/// Three-column tile grid with the old 10px/8px gap and 4px/2px padding.
pub fn tile_grid() -> Div {
    div()
        .grid()
        .grid_cols(3)
        .gap_x(px(8.))
        .gap_y(px(10.))
        .pt(px(4.))
        .px(px(2.))
        .pb(px(2.))
}

/// App tile with an optional circular badge on the icon's top-left corner.
pub fn tile_with_badge(
    key: &'static str,
    emoji: &'static str,
    label: impl Into<SharedString>,
    color: TileColor,
    badge: Option<&'static str>,
) -> Div {
    let group: SharedString = format!("tile-{key}").into();
    let label: SharedString = label.into();

    let mut icon = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(50.))
        .rounded(px(theme::RADIUS_TILE))
        .bg(rgb(color.hex()))
        .shadow(vec![theme::tile_shadow(3.)])
        .group_hover(group.clone(), |style| {
            style.shadow(vec![theme::tile_shadow(5.)])
        })
        .child(div().text_size(px(24.)).line_height(px(26.)).child(emoji));
    if let Some(badge) = badge {
        icon = icon.child(
            div()
                .absolute()
                .top(px(-7.))
                .left(px(-7.))
                .flex()
                .items_center()
                .justify_center()
                .size(px(21.))
                .rounded(px(11.))
                .border_2()
                .border_color(rgb(0xfffdf5))
                .bg(rgb(0xf2b84b))
                .shadow(vec![theme::soft_shadow()])
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(0x6b4a1f))
                .child(badge),
        );
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .h(px(72.))
        .min_w_0()
        .cursor_pointer()
        .group(group)
        .child(icon)
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
}
