use super::*;

pub(in crate::pages::settings) fn setting_switch_block(
    title: &'static str,
    note: impl Into<gpui::SharedString>,
    control: impl IntoElement,
) -> Div {
    let note: gpui::SharedString = note.into();
    div()
        .flex_none()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(12.))
                                .font_weight(FontWeight(700.))
                                .text_color(rgb(theme::TEXT))
                                .child(emoji_label(title.into(), 12.)),
                        )
                        .child(
                            div()
                                .text_size(px(10.))
                                .line_height(px(14.))
                                .text_color(rgb(theme::TEXT_2))
                                .child(note),
                        ),
                )
                .child(control),
        )
}

pub(in crate::pages::settings) fn setting_body_block(
    title: &'static str,
    note: impl Into<gpui::SharedString>,
    body: impl IntoElement,
) -> Div {
    let note: gpui::SharedString = note.into();
    div()
        .flex_none()
        .py(px(10.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child(emoji_label(title.into(), 12.)),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .line_height(px(14.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(note),
                ),
        )
        .child(body)
}

pub(in crate::pages::settings) fn setting_notify_block(
    enabled: impl IntoElement,
    quiet: impl IntoElement,
    custom: impl IntoElement,
    interval: impl IntoElement,
) -> Div {
    div()
        .py(px(6.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight(700.))
                        .text_color(rgb(theme::TEXT))
                        .child("系统通知"),
                )
                .child(enabled),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("免打扰"),
                )
                .child(quiet),
        )
        .child(div().mt(px(4.)).child(custom))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .mt(px(4.))
                .child(
                    div()
                        .w(px(44.))
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child("间隔"),
                )
                .child(interval),
        )
}

pub(in crate::pages::settings) fn format_cloud_time(ms: i64) -> String {
    use chrono::{Local, TimeZone};
    Local
        .timestamp_millis_opt(ms)
        .single()
        .map(|dt| dt.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "刚刚".to_string())
}
