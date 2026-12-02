//! Reusable panel components. M1 adds one component at a time; every panel
//! must use these instead of reimplementing base controls.

mod header;
mod panel;
mod section;
mod tile;

pub use header::app_header;
pub use panel::{panel_content, panel_shell};
pub use section::{empty_state, section_title};
pub use tile::{tile, tile_grid};
