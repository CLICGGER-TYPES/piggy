//! Linux StatusNotifierItem tray icon with show/hide/quit and pomodoro tooltip.

/// A tray action handled on the GPUI window thread.
#[derive(Clone, Copy, Debug)]
pub enum TrayAction {
    Show,
    Hide,
}

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Mutex;

    use super::TrayAction;

    use ksni::blocking::Handle;
    use ksni::blocking::TrayMethods;
    use ksni::menu::{MenuItem, StandardItem};
    use ksni::{ToolTip, Tray};

    static HANDLE: Mutex<Option<Handle<PiggyTray>>> = Mutex::new(None);
    static TOOLTIP: Mutex<String> = Mutex::new(String::new());
    static HIDDEN_GEOMETRY: Mutex<Option<(i16, i16, u16, u16)>> = Mutex::new(None);
    static ACTIONS: Mutex<Vec<TrayAction>> = Mutex::new(Vec::new());

    #[derive(Debug)]
    struct PiggyTray {
        description: String,
    }

    impl Tray for PiggyTray {
        fn id(&self) -> String {
            "piggy-panel".to_string()
        }

        fn title(&self) -> String {
            "Piggy".to_string()
        }

        fn icon_name(&self) -> String {
            "face-smile".to_string()
        }

        fn activate(&mut self, _x: i32, _y: i32) {
            show_window();
        }

        fn tool_tip(&self) -> ToolTip {
            ToolTip {
                icon_name: "face-smile".to_string(),
                title: "Piggy".to_string(),
                description: self.description.clone(),
                ..Default::default()
            }
        }

        fn menu(&self) -> Vec<MenuItem<Self>> {
            vec![
                StandardItem {
                    label: "显示面板".to_string(),
                    activate: Box::new(|_| show_window()),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "隐藏面板".to_string(),
                    activate: Box::new(|_| hide_window()),
                    ..Default::default()
                }
                .into(),
                MenuItem::Separator,
                StandardItem {
                    label: "退出".to_string(),
                    icon_name: "application-exit".to_string(),
                    activate: Box::new(|_| quit()),
                    ..Default::default()
                }
                .into(),
            ]
        }
    }

    pub fn spawn() {
        std::thread::spawn(|| {
            let tray = PiggyTray {
                description: TOOLTIP.lock().map(|text| text.clone()).unwrap_or_default(),
            };
            match tray.spawn() {
                Ok(handle) => {
                    if let Ok(mut slot) = HANDLE.lock() {
                        *slot = Some(handle);
                    }
                }
                Err(error) => log(&format!("tray spawn failed: {error}")),
            }
        });
    }

    pub fn set_tooltip(text: &str) {
        let changed = TOOLTIP
            .lock()
            .map(|current| current.as_str() != text)
            .unwrap_or(false);
        if !changed {
            return;
        }
        if let Ok(mut current) = TOOLTIP.lock() {
            *current = text.to_string();
        }
        if let Ok(slot) = HANDLE.lock()
            && let Some(handle) = slot.as_ref()
        {
            handle.update(|tray| tray.description = text.to_string());
        }
    }

    fn queue(action: TrayAction) {
        if let Ok(mut actions) = ACTIONS.lock() {
            actions.push(action);
        }
    }

    pub fn take_actions() -> Vec<TrayAction> {
        ACTIONS
            .lock()
            .map(|mut actions| std::mem::take(&mut *actions))
            .unwrap_or_default()
    }

    pub fn is_native_wayland() -> bool {
        std::env::var_os("WAYLAND_DISPLAY").is_some()
    }

    fn show_window() {
        log("show callback");
        if is_native_wayland() {
            queue(TrayAction::Show);
            log("wayland show queued");
            return;
        }
        if let Err(error) = set_window_visible(true) {
            log(&format!("show failed: {error}"));
        }
    }

    fn hide_window() {
        log("hide callback");
        if is_native_wayland() {
            queue(TrayAction::Hide);
            log("wayland hide queued");
            return;
        }
        if let Err(error) = set_window_visible(false) {
            log(&format!("hide failed: {error}"));
        }
    }

    fn quit() {
        #[cfg(unix)]
        unsafe {
            libc::kill(libc::getpid(), libc::SIGTERM);
        }
    }

    fn log(message: &str) {
        if let Some(root) = crate::save_root() {
            let path = root.join("piggy.tray.log");
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                use std::io::Write;
                let _ = writeln!(file, "{message}");
            }
        }
    }

    fn set_window_visible(visible: bool) -> Result<(), String> {
        use x11rb::connection::Connection;
        use x11rb::protocol::xproto::{ConfigureWindowAux, ConnectionExt, InputFocus, StackMode};

        let (connection, screen) = x11rb::connect(None).map_err(|error| error.to_string())?;
        let root = connection.setup().roots[screen].root;
        let window = find_window(&connection, root).ok_or_else(|| "未找到面板窗口".to_string())?;
        log(&format!("target window 0x{window:x} visible={visible}"));
        if visible {
            let saved = HIDDEN_GEOMETRY.lock().ok().and_then(|mut slot| slot.take());
            if let Some((x, y, width, height)) = saved {
                wm_move_resize(&connection, root, window, x, y, width, height)?;
            }
            connection
                .map_window(window)
                .map_err(|error| error.to_string())?;
            connection
                .configure_window(
                    window,
                    &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE),
                )
                .map_err(|error| error.to_string())?;
            let _ = connection.set_input_focus(InputFocus::PARENT, window, x11rb::CURRENT_TIME);
        } else {
            let geometry = connection
                .get_geometry(window)
                .map_err(|error| error.to_string())?
                .reply()
                .map_err(|error| error.to_string())?;
            if let Ok(mut slot) = HIDDEN_GEOMETRY.lock()
                && slot.is_none()
            {
                *slot = Some((geometry.x, geometry.y, geometry.width, geometry.height));
            }
            wm_move_resize(&connection, root, window, geometry.x, geometry.y, 1, 1)?;
        }
        let _ = connection.flush();
        Ok(())
    }

    fn wm_move_resize(
        _connection: &impl x11rb::connection::Connection,
        _root: x11rb::protocol::xproto::Window,
        window: x11rb::protocol::xproto::Window,
        x: i16,
        y: i16,
        width: u16,
        height: u16,
    ) -> Result<(), String> {
        let id = format!("0x{:x}", window);
        let geometry = format!("0,{x},{y},{width},{height}");
        let output = std::process::Command::new("wmctrl")
            .args(["-ir", &id, "-e", &geometry])
            .output()
            .map_err(|error| format!("wmctrl: {error}"))?;
        log(&format!(
            "wmctrl id={id} geometry={geometry} status={} stderr={}",
            output.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
        if output.status.success() {
            Ok(())
        } else {
            Err(format!(
                "wmctrl exit {}: {}",
                output.status.code().unwrap_or(-1),
                String::from_utf8_lossy(&output.stderr).trim()
            ))
        }
    }

    fn find_window(
        connection: &impl x11rb::connection::Connection,
        parent: x11rb::protocol::xproto::Window,
    ) -> Option<x11rb::protocol::xproto::Window> {
        use x11rb::protocol::xproto::ConnectionExt;
        let tree = connection.query_tree(parent).ok()?.reply().ok()?;
        for window in tree.children {
            if is_panel_window(connection, window) {
                return Some(window);
            }
            if let Some(found) = find_window(connection, window) {
                return Some(found);
            }
        }
        None
    }

    fn is_panel_window(
        connection: &impl x11rb::connection::Connection,
        window: x11rb::protocol::xproto::Window,
    ) -> bool {
        use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
        let Ok(cookie) =
            connection.get_property(false, window, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 1024)
        else {
            return false;
        };
        let Ok(property) = cookie.reply() else {
            return false;
        };
        property
            .value
            .windows(11)
            .any(|part| part == b"piggy-panel")
    }
}

#[cfg(target_os = "linux")]
pub use linux::{is_native_wayland, set_tooltip, spawn, take_actions};

#[cfg(not(target_os = "linux"))]
pub fn spawn() {}

#[cfg(not(target_os = "linux"))]
pub fn set_tooltip(_text: &str) {}

#[cfg(not(target_os = "linux"))]
pub fn take_actions() -> Vec<TrayAction> {
    Vec::new()
}

#[cfg(not(target_os = "linux"))]
pub fn is_native_wayland() -> bool {
    false
}
