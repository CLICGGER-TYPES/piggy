//! Windows GUI builds have no console. Keep graphics diagnostics available
//! even if the profile is inaccessible or GPUI never enters the message loop.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
};

static DIRECTORY: OnceLock<PathBuf> = OnceLock::new();
static SHOWING: AtomicBool = AtomicBool::new(false);

pub(crate) fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        report(&format!("小猪发生异常：{info}"));
        previous(info);
    }));
    if log::set_logger(&GraphicsLog).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

pub(crate) fn set_directory(root: &Path) {
    let _ = DIRECTORY.set(root.to_owned());
}

fn append(message: &str) -> Option<PathBuf> {
    let temp = std::env::temp_dir();
    for dir in DIRECTORY.get().into_iter().chain([&temp]) {
        let path = dir.join("piggy-startup.log");
        if crate::log_rotate::append(&path, &format!("[{}] {message}", chrono::Utc::now())).is_ok()
        {
            return Some(path);
        }
    }
    None
}

pub(crate) fn report(message: &str) {
    let log = append(message)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "无法写入存档目录或临时目录".into());
    if SHOWING.swap(true, Ordering::AcqRel) {
        return;
    }
    let text: Vec<_> = format!("{message}\n\n日志：{log}")
        .encode_utf16()
        .chain([0])
        .collect();
    // An unowned dialog on its own thread cannot re-enter the GPUI window
    // procedure while the UI thread is unwinding or has a mutable App borrow.
    std::thread::scope(|scope| {
        let show = || {
            // SAFETY: Both UTF-16 strings are terminated and live through the call.
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    windows_sys::core::w!("Piggy"),
                    MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
                );
            }
        };
        if std::thread::Builder::new()
            .spawn_scoped(scope, show)
            .is_err()
        {
            show();
        }
    });
    SHOWING.store(false, Ordering::Release);
}

struct GraphicsLog;

impl log::Log for GraphicsLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.target().starts_with("gpui::platform::windows")
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            append(&format!("{} {}", record.level(), record.args()));
        }
    }

    fn flush(&self) {}
}
