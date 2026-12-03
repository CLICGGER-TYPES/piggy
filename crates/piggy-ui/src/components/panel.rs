//! Panel shell and scrollable content area.

use gpui::{Div, Stateful, div, prelude::*, px, relative, rgb};

use crate::theme;

/// The 292px cream card that hosts every panel screen.
///
/// The window itself is transparent and undecorated; this card draws the
/// border, radius, and shadow that the old `.dp-card` had.
pub fn panel_shell() -> Div {
    panel_shell_width(theme::PANEL_WIDTH)
}

/// Same shell with a caller-supplied width (desktop panel-size setting).
pub fn panel_shell_width(width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .w(px(width))
        .h_full()
        .bg(rgb(theme::BG))
        .text_color(rgb(theme::TEXT_BODY))
        .text_size(px(11.))
        .line_height(relative(1.3))
        .rounded(px(theme::RADIUS_CARD))
        .border_2()
        .border_color(rgb(theme::BORDER_LIGHT))
        .overflow_hidden()
        .shadow(vec![theme::panel_shadow()])
}

/// Scrollable content region matching `.dp-content`.
///
/// `id` is required by GPUI to keep the scroll offset across rerenders.
pub fn panel_content() -> Stateful<Div> {
    div()
        .id("piggy-panel-content")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(px(theme::CONTENT_PAD_X))
        .pt(px(theme::CONTENT_PAD_TOP))
        .pb(px(theme::CONTENT_PAD_BOTTOM))
}
