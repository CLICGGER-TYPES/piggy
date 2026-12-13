//! Scene-window policy shared by the Windows, X11 and Wayland backends.
//!
//! Wayland's `xdg-toplevel` has no generic always-on-top request; winit maps
//! `WindowLevel::AlwaysOnTop` to a no-op there. We therefore request normal
//! stacking on Wayland and keep the compositor in charge of position. Wayland
//! also needs an explicit `PreMultiplied` surface; wgpu's `Auto` can pick an
//! opaque XRGB buffer. X11 keeps the existing always-on-top/absolute-position
//! behavior and `Auto` alpha.

use bevy::math::IVec2;
use bevy::window::{CompositeAlphaMode, WindowLevel, WindowPosition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScenePlatform {
    #[cfg(any(unix, test))]
    X11,
    #[cfg(windows)]
    Windows,
    Wayland,
}

impl ScenePlatform {
    #[cfg(any(unix, test))]
    pub(crate) fn from_env(wayland_display: bool) -> Self {
        if wayland_display {
            Self::Wayland
        } else {
            Self::X11
        }
    }

    pub(crate) fn detect() -> Self {
        #[cfg(windows)]
        {
            Self::Windows
        }
        #[cfg(unix)]
        Self::from_env(std::env::var_os("WAYLAND_DISPLAY").is_some())
    }

    pub(crate) fn supports_always_on_top(self) -> bool {
        self != Self::Wayland
    }

    pub(crate) fn window_level(self) -> WindowLevel {
        if self.supports_always_on_top() {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        }
    }

    pub(crate) fn composite_alpha_mode(self) -> CompositeAlphaMode {
        // winit Wayland honours the transparency hint, but wgpu's Auto mode can
        // still pick an opaque XRGB surface. Wayland reports PreMultiplied (not
        // PostMultiplied) in its supported list, so request that explicitly.
        if self == Self::Wayland {
            CompositeAlphaMode::PreMultiplied
        } else {
            CompositeAlphaMode::Auto
        }
    }

    pub(crate) fn window_position(self, x: i32, y: i32) -> WindowPosition {
        if self.supports_always_on_top() {
            WindowPosition::At(IVec2::new(x, y))
        } else {
            WindowPosition::Automatic
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn windows_uses_native_window_level_and_origin() {
        let platform = ScenePlatform::detect();
        assert_eq!(platform, ScenePlatform::Windows);
        assert_eq!(platform.window_level(), WindowLevel::AlwaysOnTop);
        assert_eq!(
            platform.window_position(35, 70),
            WindowPosition::At(IVec2::new(35, 70))
        );
    }

    #[test]
    fn x11_keeps_always_on_top_and_absolute_position() {
        let platform = ScenePlatform::from_env(false);
        assert_eq!(platform, ScenePlatform::X11);
        assert!(platform.supports_always_on_top());
        assert_eq!(platform.window_level(), WindowLevel::AlwaysOnTop);
        assert_eq!(
            platform.window_position(120, 80),
            WindowPosition::At(IVec2::new(120, 80))
        );
        assert_eq!(platform.composite_alpha_mode(), CompositeAlphaMode::Auto);
    }

    #[test]
    fn wayland_uses_normal_level_and_compositor_position() {
        let platform = ScenePlatform::from_env(true);
        assert_eq!(platform, ScenePlatform::Wayland);
        assert!(!platform.supports_always_on_top());
        assert_eq!(platform.window_level(), WindowLevel::Normal);
        assert_eq!(platform.window_position(120, 80), WindowPosition::Automatic);
        assert_eq!(
            platform.composite_alpha_mode(),
            CompositeAlphaMode::PreMultiplied
        );
    }
}
