//! Platform abstraction skeleton for window, notification, autostart and tray.
//!
//! The two Linux backends share most of their code; the split makes the
//! compositor-specific parts explicit and testable. Wayland window hiding uses
//! GPUI resize (1x1) because xdg-toplevel has no unmap/minimize round trip;
//! X11 keeps the wmctrl shrink path.

use std::sync::{Arc, Mutex};

use gpui::{Window, px, size};

use crate::tray::TrayAction;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlatformKind {
    X11,
    Wayland,
}

impl PlatformKind {
    pub(crate) fn from_env(wayland: bool) -> Self {
        if wayland { Self::Wayland } else { Self::X11 }
    }

    pub(crate) fn detect() -> Self {
        Self::from_env(std::env::var_os("WAYLAND_DISPLAY").is_some())
    }

    /// Wayland must create the window at origin 0,0 even when a nonzero saved
    /// position exists. GPUI feeds `window.bounds().origin` into
    /// `xdg_surface.set_window_geometry`; a nonzero origin offsets that
    /// geometry and makes the 1x1 hide / restore produce a 1x1 or short window.
    /// The saved position is still passed to `restore_position` for niri IPC.
    pub(crate) fn initial_window_origin(self, x: f32, y: f32) -> (f32, f32) {
        match self {
            Self::X11 => (x, y),
            Self::Wayland => (0.0, 0.0),
        }
    }
}

pub(crate) trait WindowOps: Send + Sync {
    fn hide(&self, window: &mut Window);
    fn show(&self, window: &mut Window);
    fn restore_position(&self, x: i32, y: i32);
}

pub(crate) trait NotifyOps: Send + Sync {
    fn send(&self, summary: &str, body: &str) -> Result<(), String>;
}

pub(crate) trait AutostartOps: Send + Sync {
    fn enabled(&self) -> bool;
    fn set_enabled(&self, on: bool) -> Result<(), String>;
}

pub(crate) trait TrayOps: Send + Sync {
    fn request(&self, action: TrayAction);
}

#[derive(Clone)]
pub(crate) struct Platform {
    pub(crate) window: Arc<dyn WindowOps>,
    pub(crate) notify: Arc<dyn NotifyOps>,
    pub(crate) autostart: Arc<dyn AutostartOps>,
    pub(crate) tray: Arc<dyn TrayOps>,
}

impl Platform {
    pub(crate) fn detect() -> Self {
        let kind = PlatformKind::detect();
        match kind {
            PlatformKind::X11 => Self {
                window: Arc::new(X11WindowOps::default()),
                notify: Arc::new(X11Notify),
                autostart: Arc::new(X11Autostart),
                tray: Arc::new(X11Tray),
            },
            PlatformKind::Wayland => Self {
                window: Arc::new(WaylandWindowOps::default()),
                notify: Arc::new(WaylandNotify),
                autostart: Arc::new(WaylandAutostart),
                tray: Arc::new(WaylandTray),
            },
        }
    }
}

pub(crate) fn restore_position(x: i32, y: i32) {
    Platform::detect().window.restore_position(x, y);
}

pub(crate) fn request_tray(action: TrayAction) {
    Platform::detect().tray.request(action);
}

#[derive(Default)]
struct X11WindowOps {
    hidden_size: Mutex<Option<(f32, f32)>>,
}

impl X11WindowOps {
    fn remember(&self, window: &Window) {
        let bounds = window.bounds();
        if let Ok(mut slot) = self.hidden_size.lock()
            && slot.is_none()
        {
            *slot = Some((f32::from(bounds.size.width), f32::from(bounds.size.height)));
        }
    }

    fn fallback_hide(&self, window: &mut Window) {
        self.remember(window);
        window.resize(size(px(1.), px(1.)));
    }

    fn fallback_show(&self, window: &mut Window) {
        let saved = self
            .hidden_size
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        if let Some((width, height)) = saved {
            window.resize(size(px(width), px(height)));
        }
        window.activate_window();
    }
}

impl WindowOps for X11WindowOps {
    fn hide(&self, window: &mut Window) {
        self.remember(window);
        if let Err(error) = crate::tray::x11_set_visible(false) {
            eprintln!("piggy: X11 hide failed ({error}); falling back to 1x1 resize");
            self.fallback_hide(window);
        }
    }

    fn show(&self, window: &mut Window) {
        if let Err(error) = crate::tray::x11_set_visible(true) {
            eprintln!("piggy: X11 show failed ({error}); falling back to resize restore");
            self.fallback_show(window);
        }
    }

    fn restore_position(&self, x: i32, y: i32) {
        crate::helpers::restore_x11_position(x, y);
    }
}

#[derive(Default)]
struct WaylandWindowOps {
    hidden_size: Mutex<Option<(f32, f32)>>,
}

impl WindowOps for WaylandWindowOps {
    fn hide(&self, window: &mut Window) {
        let bounds = window.bounds();
        if let Ok(mut slot) = self.hidden_size.lock()
            && slot.is_none()
        {
            *slot = Some((f32::from(bounds.size.width), f32::from(bounds.size.height)));
        }
        window.resize(size(px(1.), px(1.)));
    }

    fn show(&self, window: &mut Window) {
        let saved = self
            .hidden_size
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        if let Some((width, height)) = saved {
            window.resize(size(px(width), px(height)));
        }
        window.activate_window();
    }

    fn restore_position(&self, x: i32, y: i32) {
        crate::helpers::restore_wayland_position(x, y);
    }
}

struct X11Notify;
struct WaylandNotify;

impl NotifyOps for X11Notify {
    fn send(&self, summary: &str, body: &str) -> Result<(), String> {
        crate::notify::send_system(summary, body)
    }
}

impl NotifyOps for WaylandNotify {
    fn send(&self, summary: &str, body: &str) -> Result<(), String> {
        crate::notify::send_system(summary, body)
    }
}

struct X11Autostart;
struct WaylandAutostart;

impl AutostartOps for X11Autostart {
    fn enabled(&self) -> bool {
        crate::autostart::enabled()
    }

    fn set_enabled(&self, on: bool) -> Result<(), String> {
        crate::autostart::set_enabled(on)
    }
}

impl AutostartOps for WaylandAutostart {
    fn enabled(&self) -> bool {
        crate::autostart::enabled()
    }

    fn set_enabled(&self, on: bool) -> Result<(), String> {
        crate::autostart::set_enabled(on)
    }
}

struct X11Tray;
struct WaylandTray;

impl TrayOps for X11Tray {
    fn request(&self, action: TrayAction) {
        crate::tray::queue_action(action);
    }
}

impl TrayOps for WaylandTray {
    fn request(&self, action: TrayAction) {
        crate::tray::queue_action(action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn platform_kind_from_env_is_explicit() {
        assert_eq!(PlatformKind::from_env(false), PlatformKind::X11);
        assert_eq!(PlatformKind::from_env(true), PlatformKind::Wayland);
    }

    #[test]
    fn wayland_starts_at_origin_but_x11_keeps_saved_position() {
        assert_eq!(
            PlatformKind::Wayland.initial_window_origin(200.0, 140.0),
            (0.0, 0.0)
        );
        assert_eq!(
            PlatformKind::X11.initial_window_origin(200.0, 140.0),
            (200.0, 140.0)
        );
    }

    #[test]
    fn both_backends_expose_the_same_tray_queue() {
        let _ = crate::tray::take_actions();
        let x11 = Platform {
            window: Arc::new(X11WindowOps::default()),
            notify: Arc::new(X11Notify),
            autostart: Arc::new(X11Autostart),
            tray: Arc::new(X11Tray),
        };
        let wayland = Platform {
            window: Arc::new(WaylandWindowOps::default()),
            notify: Arc::new(WaylandNotify),
            autostart: Arc::new(WaylandAutostart),
            tray: Arc::new(WaylandTray),
        };
        x11.tray.request(TrayAction::Hide);
        wayland.tray.request(TrayAction::Show);
        let actions = crate::tray::take_actions();
        assert!(actions.contains(&TrayAction::Hide));
        assert!(actions.contains(&TrayAction::Show));
    }

    #[test]
    fn notification_command_is_shared_by_both_backends() {
        let (program, args) = crate::notify::notify_command("hi", "body");
        assert_eq!(program, "notify-send");
        assert!(args.contains(&"hi".to_string()));
        assert!(args.contains(&"body".to_string()));
    }
}
