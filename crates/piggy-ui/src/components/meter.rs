//! Attribute meter and labelled bar.

use gpui::{Div, FontWeight, SharedString, div, prelude::*, px, relative, rgb};

use super::emoji::emoji_label;
use crate::theme;

/// Meter fill colour. The track is always the disabled cream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeterColor {
    /// Default yellow, used by the level and satiety bars.
    Warning,
    Mood,
    Clean,
    Health,
}

impl MeterColor {
    const fn hex(self) -> u32 {
        match self {
            Self::Warning => 0xf5c31c,
            Self::Mood => 0xf8a6b2,
            Self::Clean => 0x82d5bb,
            Self::Health => 0x8ac68a,
        }
    }
}

/// Old `.dp-meter`: a 9px pill track with a rounded fill.
pub fn meter(percent: f32, color: MeterColor) -> Div {
    let fraction = (percent.clamp(0., 100.)) / 100.;

    div()
        .h(px(9.))
        .w_full()
        .mt(px(3.))
        .mb(px(8.))
        .rounded(px(5.))
        .bg(rgb(theme::BG_DISABLED))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded(px(5.))
                .bg(rgb(color.hex())),
        )
}

/// Old `.dp-row` + `.dp-meter`: label and value on one line, meter below.
pub fn labelled_bar(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    percent: f32,
    color: MeterColor,
) -> Div {
    let label: SharedString = label.into();
    let value: SharedString = value.into();

    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .justify_between()
                .h(px(15.))
                .items_center()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(theme::TEXT_BODY))
                .child(emoji_label(label, 11.))
                .child(
                    div()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(theme::TEXT))
                        .child(value),
                ),
        )
        .child(meter(percent, color))
}
