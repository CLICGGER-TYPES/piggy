//! App header: back button, emoji + title, optional right-side info.

use gpui::{
    App, Bounds, ClickEvent, Div, FontWeight, InteractiveElement, PathBuilder, SharedString,
    Window, canvas, div, fill, point, prelude::*, px, rgb, size,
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
                    let tips = [
                        center + point(px(2.6), px(-4.8)),
                        center + point(px(-2.6), px(0.)),
                        center + point(px(2.6), px(4.8)),
                    ];
                    let weight = px(2.2);
                    let ink = rgb(theme::TEXT);
                    let mut arrow = PathBuilder::stroke(weight);
                    arrow.move_to(tips[0]);
                    arrow.line_to(tips[1]);
                    arrow.move_to(tips[1]);
                    arrow.line_to(tips[2]);
                    if let Ok(arrow) = arrow.build() {
                        window.paint_path(arrow, ink);
                    }
                    for tip in tips {
                        let mut cap = fill(Bounds::centered_at(tip, size(weight, weight)), ink);
                        cap.corner_radii = (weight / 2.).into();
                        window.paint_quad(cap);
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
                        .child(super::inline_label(title, 12.)),
                ),
        );

    if let Some(info) = info {
        row = row.child(crate::juice::value(
            "header-info",
            info.clone(),
            div()
                .flex_none()
                .max_w(px(130.))
                .truncate()
                .text_size(px(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_2))
                .child(emoji_label(info, 10.)),
        ));
    }

    row
}
