use super::*;

pub(super) fn apply_tree(install: &Path, staged: &Path, version: &str) -> Result<(), String> {
    let backup = install.join(".piggy-update-backup").join(version);
    reject_link_ancestors(&backup)?;
    if backup.exists() {
        return Err(format!(
            "发现未清理的更新备份，请先检查 {}",
            backup.display()
        ));
    }
    #[cfg(windows)]
    {
        schedule_windows_apply(install, staged, &backup)
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        exchange(install, staged, &backup, || {
            std::process::Command::new(install.join("piggy"))
                .current_dir(install)
                .env("PIGGY_UPDATE_PARENT", std::process::id().to_string())
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .process_group(0)
                .spawn()
                .map(|_| ())
        })
    }
}

// Record every completed rename, including the backup move of an item
// whose subsequent installation may fail. Undo in reverse order.
#[cfg(any(target_os = "linux", test))]
fn exchange(
    install: &Path,
    staged: &Path,
    backup: &Path,
    restart: impl FnOnce() -> io::Result<()>,
) -> Result<(), String> {
    fs::create_dir_all(backup.parent().ok_or("没有备份目录")?).map_err(|e| e.to_string())?;
    fs::create_dir(backup).map_err(|e| e.to_string())?;
    let mut journal = Vec::new();
    let result = (|| -> io::Result<()> {
        for name in ROOT_ITEMS {
            let source = staged.join(name);
            if !source.try_exists()? {
                continue;
            }
            let dest = install.join(name);
            if dest.try_exists()? {
                let saved = backup.join(name);
                fs::rename(&dest, &saved)?;
                journal.push((saved, dest.clone()));
            }
            fs::rename(&source, &dest)?;
            journal.push((dest, source));
        }
        restart()
    })();
    if let Err(error) = result {
        let mut failures = Vec::new();
        for (from, to) in journal.into_iter().rev() {
            if let Err(e) = fs::rename(&from, &to) {
                failures.push(format!("{}: {e}", from.display()));
            }
        }
        if !failures.is_empty() {
            return Err(format!(
                "{error}，请保留备份并恢复：{}",
                failures.join(", ")
            ));
        }
        let _ = fs::remove_dir(backup);
        return Err(format!("安装失败，已恢复原版：{error}"));
    }
    let _ = fs::remove_dir_all(backup);
    let _ = fs::remove_dir_all(staged);
    Ok(())
}

#[cfg(any(windows, test))]
fn windows_script() -> String {
    let items = ROOT_ITEMS
        .iter()
        .map(|name| format!("'{name}'"))
        .collect::<Vec<_>>()
        .join(",");
    include_str!("apply.ps1").replace("__MANAGED_ITEMS__", &items)
}

#[cfg(windows)]
fn schedule_windows_apply(install: &Path, staged: &Path, backup: &Path) -> Result<(), String> {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    let pid = std::process::id().to_string();
    let script = install.join(format!(".piggy-update-{pid}.ps1"));
    let mut file = fs::File::create_new(&script).map_err(|e| e.to_string())?;
    let write = file.write_all(windows_script().as_bytes());
    drop(file);
    let powershell =
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32\\WindowsPowerShell\\v1.0\\powershell.exe");
    write
        .and_then(|()| {
            std::process::Command::new(powershell)
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                ])
                .arg(&script)
                .arg(pid)
                .arg(install)
                .arg(staged)
                .arg(backup)
                .current_dir(install)
                .creation_flags(0x08000000)
                .spawn()
        })
        .map(|_| ())
        .map_err(|e| {
            let _ = fs::remove_file(&script);
            e.to_string()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rollback_on_restart_failure_restores_all_entries() {
        let temp = tempfile::tempdir().unwrap();
        let install = temp.path();
        let staged = install.join("staged");
        let backup = install.join("backup");
        fs::create_dir_all(staged.join("assets")).unwrap();
        fs::write(staged.join("assets/new"), b"new").unwrap();
        fs::write(staged.join("piggy"), b"new").unwrap();
        fs::write(install.join("piggy"), b"old").unwrap();
        fs::write(install.join("README.md"), b"keep").unwrap();
        let result = exchange(install, &staged, &backup, || {
            Err(io::Error::other("restart failed"))
        });
        assert!(result.is_err());
        assert_eq!(fs::read(install.join("piggy")).unwrap(), b"old");
        assert_eq!(fs::read(install.join("README.md")).unwrap(), b"keep");
        assert!(!install.join("assets").exists());
        assert!(!backup.exists());
    }

    #[cfg(unix)]
    #[test]
    fn metadata_failure_partway_through_swap_restores_earlier_moves() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let stage = root.join("stage");
        fs::create_dir(&stage).unwrap();
        fs::write(root.join("piggy"), b"old").unwrap();
        fs::write(stage.join("piggy"), b"new").unwrap();
        std::os::unix::fs::symlink("assets", stage.join("assets")).unwrap();
        assert!(exchange(root, &stage, &root.join("backup"), || panic!()).is_err());
        assert_eq!(fs::read(root.join("piggy")).unwrap(), b"old");
    }

    #[test]
    fn windows_apply_waits_and_undoes_only_completed_moves() {
        let script = windows_script();
        for needle in [
            "WaitForExit(15000)",
            "Move-Item",
            "$undo.Push",
            "$undo.Pop",
            "Start-Process",
            "$PSCommandPath",
            "'piggy.exe'",
            "'libexec'",
        ] {
            assert!(script.contains(needle), "{needle}");
        }
        assert!(!script.contains("save-data"));
        assert!(!script.contains("__MANAGED_ITEMS__"));
        assert!(!script.contains("Remove-Item -LiteralPath $dest"));
    }
}
