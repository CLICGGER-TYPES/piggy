//! Logical sizes shared by the tray panel and standalone game windows.

pub(crate) const MINE_WIDTH: f32 = 344.;
pub(crate) const MINE_HEIGHT: f32 = 628.;
pub(crate) const FARM_WIDTH: f32 = 900.;
pub(crate) const FARM_HEIGHT: f32 = 600.;

use gpui::{Styled, px};

/// A GPUI image normally contributes its native aspect ratio to layout.
/// Tiles must instead follow the field bounds and clip to their own corners.
pub(super) fn texture(key: &str, radius: f32) -> impl gpui::IntoElement + Styled {
    let image = super::ext_art::load(key);
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            if let Some(image) = image {
                let _ = window.paint_image(bounds, px(radius).into(), image, 0, false);
            }
        },
    )
}
