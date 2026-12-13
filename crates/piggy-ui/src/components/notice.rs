//! Inline banners, matching the old `.dp-alert` colours.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, rgb};

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Info,
    Success,
    Warning,
    Error,
    Neutral,
}

impl NoticeKind {
    const fn colors(self) -> (u32, u32) {
        match self {
            Self::Info => (0xfaf5e4, 0xe3d5b8),
            Self::Success => (0xe8f6e0, 0xb8dda6),
            Self::Warning => (0xfdf7e2, 0xf0dfa8),
            Self::Error => (0xfdeeee, 0xf2c2c2),
            Self::Neutral => (theme::BG_DISABLED, theme::BORDER_LIGHT),
        }
    }
}

/// One 2px-bordered banner with optional bold title and a body line.
pub fn notice(
    kind: NoticeKind,
    title: Option<impl Into<SharedString>>,
    body: impl Into<SharedString>,
) -> Div {
    let (bg, border) = kind.colors();
    let title: Option<SharedString> = title.map(Into::into);
    let body: SharedString = body.into();

    let mut banner = div()
        .flex_none()
        .mb(px(9.))
        .px(px(10.))
        .py(px(8.))
        .rounded(px(theme::RADIUS_SM))
        .border_2()
        .border_color(rgb(border))
        .bg(rgb(bg))
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(px(16.))
        .text_color(rgb(theme::TEXT_BODY));

    if let Some(title) = title {
        banner = banner.child(
            div()
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(title),
        );
    }

    banner.child(div().child(super::inline_label(body, 10.5)))
}
