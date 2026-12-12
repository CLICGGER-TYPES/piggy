//! Three-column app and shelf tiles from the desktop panel.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

use super::emoji::{emoji_label, emoji_span};
use super::motion::{pressed_tile, pulse, raised_tile};
use crate::theme::{self, TileColor};

#[derive(Default)]
pub struct TileStyle {
    pub small: bool,
    pub dim: bool,
    pub locked: bool,
    pub selected: bool,
    pub count: Option<i64>,
    pub quantity: Option<SharedString>,
    pub art: Option<gpui::AnyElement>,
    pub progress_badge: Option<SharedString>,
    pub note: Option<SharedString>,
    pub badge: Option<&'static str>,
    pub hovered: bool,
}

pub fn app_tile(
    key: &'static str,
    emoji: impl Into<SharedString>,
    label: impl Into<SharedString>,
    color: TileColor,
    style: TileStyle,
) -> Div {
    tile_with_motion(key, emoji, label, color, style, 0.)
}

fn tile_with_motion(
    key: &'static str,
    emoji: impl Into<SharedString>,
    label: impl Into<SharedString>,
    color: TileColor,
    style: TileStyle,
    strength: f32,
) -> Div {
    let group: SharedString = format!("tile-{key}").into();
    let edge = if style.small { 44. } else { 50. };
    let mut icon = div().relative().flex_none().size(px(edge)).child(
        div()
            .id(gpui::SharedString::from(format!("tile-icon-{key}")))
            .relative()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(if style.small { 13. } else { theme::RADIUS_TILE }))
            .bg(rgb(if style.locked && !style.small {
                blend(color.hex(), 0xb8b3aa, 33)
            } else if style.small {
                blend(color.hex(), theme::BG_INPUT, 42)
            } else {
                color.hex()
            }))
            .shadow(vec![theme::tile_shadow(3.)])
            .opacity(if style.locked {
                0.53
            } else if style.dim {
                0.44
            } else {
                1.
            })
            .group_hover(group.clone(), raised_tile)
            .when(style.hovered && strength > 0., |face| {
                face.top(px(-2.)).shadow(vec![theme::tile_shadow(5.)])
            })
            .group_active(group.clone(), pressed_tile)
            .child(style.art.unwrap_or_else(|| {
                emoji_span(emoji, if style.small { 21. } else { 24. }).into_any_element()
            })),
    );
    if style.selected {
        icon = icon.child(
            div()
                .absolute()
                .inset(px(-4.))
                .rounded(px(16.))
                .border_2()
                .border_color(rgb(0x9bb5f0)),
        );
    }
    if let Some(count) = style.count.filter(|&count| count > 0) {
        icon = icon.child(tile_badge(false, theme::PRIMARY, count.to_string(), false));
    }
    if let Some(quantity) = style.quantity {
        icon = icon.child(tile_badge(false, theme::PRIMARY, quantity, false));
    }
    if let Some(progress) = style.progress_badge {
        icon = icon.child(tile_badge(false, 0x6cae76, progress, false));
    }
    if style.locked {
        icon = icon.child(tile_badge(true, 0xf4dc8a, "🔒", true));
    } else if let Some(label) = style.badge {
        icon = icon.child(pulse(
            gpui::SharedString::from(format!("tile-alert-{key}")),
            if key == "settings" {
                tile_badge(false, 0xfc736d, label, false)
            } else {
                tile_badge(true, 0xf2b84b, label, true)
            },
            strength,
        ));
    }

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_h(px(67.))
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
                .line_height(px(13.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(if style.dim || style.locked {
                    theme::TEXT_2
                } else {
                    theme::TEXT
                }))
                .child(label.into()),
        )
        .when_some(style.note, |tile, note| {
            tile.child(
                div()
                    .mt(px(-2.))
                    .max_w_full()
                    .truncate()
                    .text_size(px(9.5))
                    .line_height(px(12.))
                    .text_color(rgb(theme::TEXT_2))
                    .child(emoji_label(note, 9.5)),
            )
        })
}

fn tile_badge(left: bool, background: u32, text: impl Into<SharedString>, warm_text: bool) -> Div {
    div()
        .absolute()
        .top(px(-5.))
        .when(left, |badge| badge.left(px(-9.)))
        .when(!left, |badge| badge.right(px(-9.)))
        .min_w(px(17.))
        .h(px(19.))
        .px(px(4.))
        .whitespace_nowrap()
        .flex()
        .justify_center()
        .items_center()
        .rounded_full()
        .border(px(1.5))
        .border_color(rgb(0xfffdf5))
        .bg(rgb(background))
        .text_size(px(9.))
        .font_weight(FontWeight::BOLD)
        .text_color(if warm_text {
            rgb(theme::TEXT).into()
        } else {
            gpui::white()
        })
        .child(emoji_label(text.into(), 9.))
}

fn blend(color: u32, base: u32, percentage: u32) -> u32 {
    let mix = |shift: u32| {
        let c = (color >> shift) & 255u32;
        let b = (base >> shift) & 255u32;
        ((c * percentage + b * (100 - percentage)) / 100u32) << shift
    };
    mix(16) | mix(8) | mix(0)
}

pub fn tile(
    key: &'static str,
    emoji: &'static str,
    label: impl Into<SharedString>,
    color: TileColor,
) -> Div {
    app_tile(key, emoji, label, color, TileStyle::default())
}

pub fn tile_with_badge(
    key: &'static str,
    emoji: &'static str,
    label: impl Into<SharedString>,
    color: TileColor,
    badge: Option<&'static str>,
) -> Div {
    app_tile(
        key,
        emoji,
        label,
        color,
        TileStyle {
            badge,
            ..Default::default()
        },
    )
}

pub fn tile_with_pulsing_badge(
    key: &'static str,
    emoji: &'static str,
    label: impl Into<SharedString>,
    color: TileColor,
    badge: Option<&'static str>,
    strength: f32,
    hovered: bool,
) -> Div {
    tile_with_motion(
        key,
        emoji,
        label,
        color,
        TileStyle {
            badge,
            hovered,
            ..TileStyle::default()
        },
        strength,
    )
}

pub fn tile_grid() -> Div {
    div()
        .flex_none()
        .grid()
        .grid_cols(3)
        .grid_rows(3)
        .min_h(px(3. * 67. + 2. * 10. + 6.))
        .gap_x(px(8.))
        .gap_y(px(10.))
        .pt(px(4.))
        .px(px(2.))
        .pb(px(2.))
}
