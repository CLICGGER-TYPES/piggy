//! Reusable panel components. M1 adds one component at a time; every panel
//! must use these instead of reimplementing base controls.

mod button;
mod card;
mod chip;
mod header;
mod meter;
mod notice;
mod panel;
mod section;
pub mod text_field;
mod tile;
mod toggle;

pub use button::{action_area, button, mini_button};
pub use card::{card_dots, card_field};
pub use chip::filter_chip;
pub use header::app_header;
pub use meter::{MeterColor, labelled_bar, meter};
pub use notice::{NoticeKind, notice};
pub use panel::{panel_content, panel_shell, panel_shell_width};
pub use section::{empty_state, key_value_row, section_title};
pub use text_field::TextField;
pub use tile::{tile, tile_grid, tile_with_badge};
pub use toggle::{segment_button, segmented_control, switch};
