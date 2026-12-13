//! Per-user autostart, via XDG or the Windows Run key.
#[cfg(windows)]
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

#[cfg(target_os = "linux")]
use std::path::PathBuf;

#[cfg(target_os = "linux")]
fn desktop_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    Some(home.join(".config/autostart/piggy-panel.desktop"))
}

pub fn enabled() -> bool {
    #[cfg(target_os = "linux")]
    {
        desktop_path().is_some_and(|path| path.exists())
    }
    #[cfg(windows)]
    {
        windows_registry::CURRENT_USER
            .open(RUN_KEY)
            .and_then(|key| key.get_string("Piggy"))
            .is_ok_and(|value| !value.trim().is_empty())
    }
}

pub fn set_enabled(on: bool) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let path = desktop_path().ok_or_else(|| "找不到 HOME，无法写入自启目录".to_string())?;
        if on {
            let exe = std::env::current_exe()
                .map_err(|error| format!("找不到当前可执行文件：{error}"))?;
            let parent = path.parent().ok_or_else(|| "自启路径无效".to_string())?;
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("创建自启目录失败：{error}"))?;
            std::fs::write(&path, desktop_entry(&exe))
                .map_err(|error| format!("写入自启文件失败：{error}"))
        } else {
            match std::fs::remove_file(&path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(format!("删除自启文件失败：{error}")),
            }
        }
    }
    #[cfg(windows)]
    {
        let key = windows_registry::CURRENT_USER
            .create(RUN_KEY)
            .map_err(|e| e.to_string())?;
        if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            key.set_string("Piggy", format!("\"{}\"", exe.display()))
        } else {
            match key.remove_value("Piggy") {
                // HRESULT_FROM_WIN32(ERROR_FILE_NOT_FOUND) means already disabled.
                Err(error) if error.code().0 == 0x80070002u32 as i32 => Ok(()),
                result => result,
            }
        }
        .map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "linux")]
fn desktop_entry(exe: &std::path::Path) -> String {
    let exec = format!("\"{}\"", exe.display());
    format!(
        "[Desktop Entry]\nType=Application\nName=Piggy\nComment=Piggy desktop panel\nExec={exec}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn desktop_entry_has_required_fields() {
        let entry = desktop_entry(std::path::Path::new("/tmp/piggy-panel"));
        assert!(entry.contains("Type=Application"));
        assert!(entry.contains("Exec=\"/tmp/piggy-panel\""));
        assert!(entry.contains("X-GNOME-Autostart-enabled=true"));
    }
}
