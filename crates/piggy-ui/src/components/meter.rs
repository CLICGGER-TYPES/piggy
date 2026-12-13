//! Attribute meter and labelled bar.

use gpui::{
    Div, FontWeight, SharedString, div, linear_color_stop, linear_gradient, prelude::*, px,
    relative, rgb,
};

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
        .h(px(10.))
        .w_full()
        .mt(px(3.))
        .mb(px(8.))
        .rounded(px(5.))
        .bg(linear_gradient(
            180.,
            linear_color_stop(rgb(0xe2dccf), 0.),
            linear_color_stop(rgb(0xefece2), 0.65),
        ))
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
    let key =
        |name: &'static str| gpui::ElementId::NamedChild(Box::new(name.into()), label.clone());
    let number = key("meter-number");
    let track = key("meter-track");

    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .child(
            div()
                .flex()
                .justify_between()
                .h(px(16.))
                .items_center()
                .text_size(px(11.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT_BODY))
                .child(emoji_label(label, 11.))
                .child(
                    div()
                        .font_weight(FontWeight(800.))
                        .text_color(rgb(theme::TEXT))
                        .child(crate::juice::value(
                            number,
                            value.clone(),
                            div().child(value.clone()),
                        )),
                ),
        )
        .child(crate::juice::value(track, value, meter(percent, color)))
}
