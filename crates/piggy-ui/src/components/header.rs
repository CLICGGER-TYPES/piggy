//! App header: back button, emoji + title, optional right-side info.

use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, PathBuilder, SharedString, Window,
    canvas, div, point, prelude::*, px, rgb,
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
            canvas(
                |_, _, _| (),
                |bounds, (), window, _| {
                    let center = bounds.center();
                    let at = |x, y| center + point(px(x), px(y));
                    let mut arrow = PathBuilder::fill();
                    arrow.move_to(at(-3.5, -0.8));
                    arrow.line_to(at(1.7, -5.8));
                    arrow.curve_to(at(3.5, -5.), at(3.5, -6.6));
                    arrow.curve_to(at(3.1, -4.2), at(3.5, -4.55));
                    arrow.line_to(at(-1.3, 0.));
                    arrow.line_to(at(3.1, 4.2));
                    arrow.curve_to(at(3.5, 5.), at(3.5, 4.55));
                    arrow.curve_to(at(1.7, 5.8), at(3.5, 6.6));
                    arrow.line_to(at(-3.5, 0.8));
                    arrow.curve_to(at(-3.5, -0.8), at(-4.3, 0.));
                    arrow.close();
                    if let Ok(arrow) = arrow.build() {
                        window.paint_path(arrow, rgb(theme::TEXT));
                    }
                },
            )
            .size(px(22.)),
        )
        .on_click(on_back);

    let mut row = div()
        .flex()
        .flex_none()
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
                        .font_weight(FontWeight(800.))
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
