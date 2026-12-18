//! System tray icon with show/hide/quit and pomodoro tooltip.

/// A tray action handled on the GPUI window thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    Hide,
    Quit,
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

    pub fn queue_action(action: TrayAction) {
        queue(action);
    }
    fn show_window() {
        crate::platform::request_tray(TrayAction::Show);
    }
    fn hide_window() {
        crate::platform::request_tray(TrayAction::Hide);
    }
    fn quit() {
        queue(TrayAction::Quit);
    }
    fn log(message: &str) {
        if let Some(root) = crate::save_root() {
            let path = root.join("piggy.tray.log");
            let _ = crate::log_rotate::append(&path, message);
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::{queue_action, set_tooltip, spawn, take_actions};

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{notify, queue_action, set_tooltip, shutdown, spawn, take_actions};
