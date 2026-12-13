//! Reusable panel components. M1 adds one component at a time; every panel
//! must use these instead of reimplementing base controls.

mod button;
mod card;
mod chip;
mod emoji;
mod header;
mod meter;
mod motion;
mod notice;
mod panel;
mod section;
mod slider;
pub mod text_field;
mod tile;
mod toggle;

pub use button::{action_area, button, mini_button};
pub use card::{card_dots, card_field, themed_card_dots};
pub use chip::filter_chip;
pub use emoji::{
    EMOJI_FONT, EMOJI_FONT_DATA, emoji_label, emoji_span, icon_label, inline_label,
    use_system_emoji,
};
#[cfg(windows)]
pub use emoji::{bundled_emoji, emoji_image};
pub use header::app_header;
pub use meter::{MeterColor, labelled_bar, meter};
pub use motion::{EntryMotion, TOAST_DURATION, enter, holographic_shine, toast};
pub use notice::{NoticeKind, notice};
pub use panel::{PanelFrame, panel_content, panel_shell, panel_shell_width};
pub use section::{empty_state, key_value_row, section_title};
pub use slider::{Slider, SliderChange};
pub use text_field::TextField;
pub use tile::{TileStyle, app_tile, tile, tile_grid, tile_with_badge};
pub use toggle::{segment_button, segmented_control, switch};
