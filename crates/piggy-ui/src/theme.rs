//! Animal Island panel palette and the original desktop panel dimensions.
//!
//! Sources: `css-base.js`, `css-tabs.js`, `css-tiles.js` in the archived
//! client, and `docs/notes/m0.4-component-inventory.md` section 1.

use gpui::{BoxShadow, Hsla, point, px, rgba};

/// Panel card width. Fixed for M1 (old desktop panel was 292px).
pub const PANEL_WIDTH: f32 = 292.0;
/// Panel card height used by the G0 two-window layout.
pub const PANEL_HEIGHT: f32 = 520.0;
/// Content padding from `.dp-content`.
pub const CONTENT_PAD_X: f32 = 15.0;
pub const CONTENT_PAD_TOP: f32 = 12.0;
pub const CONTENT_PAD_BOTTOM: f32 = 13.0;

const _: () = {
    assert!(CONTENT_PAD_X >= 12.0);
    assert!(CONTENT_PAD_TOP >= 12.0);
    assert!(CONTENT_PAD_BOTTOM >= 12.0);
};

/// Card radius (old `--ac-radius-card`).
pub const RADIUS_CARD: f32 = 20.0;
/// Small controls and inset cards (old `--ac-radius-sm`).
pub const RADIUS_SM: f32 = 12.0;
/// Home tile icon radius.
pub const RADIUS_TILE: f32 = 15.0;

/// Primary text (`--ac-text`).
pub const TEXT: u32 = 0x4e3b2b;
/// Body text (`--ac-text-body`).
pub const TEXT_BODY: u32 = 0x4e3b2b;
/// Secondary text (`--ac-text-2`).
pub const TEXT_2: u32 = 0x9f927d;
/// Muted text.
pub const TEXT_MUTED: u32 = 0x8a7b66;
/// Disabled text.
pub const TEXT_DISABLED: u32 = 0xc4b89e;

/// Panel and input backgrounds.
pub const BG: u32 = 0xfffbf2;
pub const BG_CONTENT: u32 = 0xf7f3df;
pub const BG_INPUT: u32 = 0xfffbf2;
pub const BG_DISABLED: u32 = 0xf0ece2;
pub const SAND: u32 = 0xefe6d4;

/// Borders.
pub const BORDER: u32 = 0xe4d8c1;
pub const BORDER_LIGHT: u32 = 0xe4d8c1;

/// Primary accent.
pub const PRIMARY: u32 = 0x18a89a;
pub const PRIMARY_HOVER: u32 = 0x25bbac;
pub const PRIMARY_ACTIVE: u32 = 0x108477;
pub const PRIMARY_SOFT: u32 = 0xe6f9f6;

/// Coral for alerts and warm tiles.
pub const CORAL: u32 = 0xff7e6b;

/// Shadow base colour with 16% alpha, used by cards and tiles.
pub const SHADOW: u32 = 0x3d342828;

/// Panel shadow: `0 8px 24px rgba(61,52,40,.16)`.
pub fn panel_shadow() -> BoxShadow {
    BoxShadow {
        color: rgba(SHADOW).into(),
        offset: point(px(0.), px(8.)),
        blur_radius: px(24.),
        spread_radius: px(0.),
    }
}

/// Tile shadow: `0 <lift>px 0 rgba(61,52,40,.16)`.
pub fn tile_shadow(lift: f32) -> BoxShadow {
    BoxShadow {
        color: rgba(SHADOW).into(),
        offset: point(px(0.), px(lift)),
        blur_radius: px(0.),
        spread_radius: px(0.),
    }
}

/// Primary button edge in the same mint as the outline.
pub fn primary_edge(lift: f32) -> BoxShadow {
    BoxShadow {
        color: gpui::rgb(PRIMARY_ACTIVE).into(),
        offset: point(px(0.), px(lift)),
        blur_radius: px(0.),
        spread_radius: px(0.),
    }
}

/// Soft control shadow: `0 2px 4px rgba(61,52,40,.06)`.
pub fn soft_shadow() -> BoxShadow {
    BoxShadow {
        color: rgba(0x3d34280f).into(),
        offset: point(px(0.), px(2.)),
        blur_radius: px(4.),
        spread_radius: px(0.),
    }
}

/// Home tile palette (11 colours from `css-tiles.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileColor {
    Pink,
    Purple,
    Blue,
    Yellow,
    Orange,
    Teal,
    Green,
    Red,
    Lime,
    Peach,
    Brown,
}

impl TileColor {
    pub const fn hex(self) -> u32 {
        match self {
            Self::Pink => 0xf8a6b2,
            Self::Purple => 0xb77dee,
            Self::Blue => 0x889df0,
            Self::Yellow => 0xf7cd67,
            Self::Orange => 0xe59266,
            Self::Teal => PRIMARY,
            Self::Green => 0x8ac68a,
            Self::Red => CORAL,
            Self::Lime => 0xd1da49,
            Self::Peach => 0xe18c6f,
            Self::Brown => 0x9a835a,
        }
    }
}

/// Semantic colours as `Hsla` for elements that need them directly.
pub fn text() -> Hsla {
    gpui::rgb(TEXT).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_sizes_are_frozen() {
        assert_eq!(PANEL_WIDTH, 292.0);
        assert_eq!(RADIUS_CARD, 20.0);
        assert_eq!(RADIUS_SM, 12.0);
        assert_eq!(RADIUS_TILE, 15.0);
    }

    #[test]
    fn every_tile_colour_is_distinct() {
        let colours = [
            TileColor::Pink,
            TileColor::Purple,
            TileColor::Blue,
            TileColor::Yellow,
            TileColor::Orange,
            TileColor::Teal,
            TileColor::Green,
            TileColor::Red,
            TileColor::Lime,
            TileColor::Peach,
            TileColor::Brown,
        ];
        let mut seen = std::collections::BTreeSet::new();
        for colour in colours {
            assert!(seen.insert(colour.hex()), "duplicate tile colour");
        }
    }
}
