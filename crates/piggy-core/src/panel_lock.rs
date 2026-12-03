//! Single-writer panel lock. The lock file is held with an OS advisory lock
//! (flock on Unix) and doubles as a PID heartbeat for the standalone scene.

use std::cell::RefCell;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Freshness window for the heartbeat half of the lock.
pub const LOCK_TTL_MS: i64 = 10_000;

/// RAII lock guard. Dropping it releases the OS lock and removes the file when
/// this process owns it.
#[derive(Debug)]
pub struct PanelLock {
    file: Option<RefCell<File>>,
    root: PathBuf,
    owned: bool,
    owner_pid: Option<u32>,
}

impl PanelLock {
    pub fn unavailable() -> Self {
        Self {
            file: None,
            root: PathBuf::new(),
            owned: false,
            owner_pid: None,
        }
    }

    /// Try to take the OS lock. A stale file left by a crashed process is
    /// harmless because its flock is released by the kernel.
    pub fn acquire(root: &Path, pid: u32, now_ms: i64) -> Self {
        if fs::create_dir_all(root).is_err() {
            return Self::unavailable();
        }
        let path = lock_path(root);
        let Ok(mut file) = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
        else {
            return Self::unavailable();
        };

        match try_lock(&file) {
            Ok(()) => {
                let _ = write_metadata(&mut file, pid, now_ms);
                Self {
                    file: Some(RefCell::new(file)),
                    root: root.to_path_buf(),
                    owned: true,
                    owner_pid: Some(pid),
                }
            }
            Err(_) => {
                let owner = read_metadata(&mut file)
                    .or_else(|| read_lock(&path))
                    .map(|(owner, _)| owner);
                Self {
                    file: None,
                    root: root.to_path_buf(),
                    owned: false,
                    owner_pid: owner,
                }
            }
        }
    }

    pub fn owned(&self) -> bool {
        self.owned
    }

    pub fn owner_pid(&self) -> Option<u32> {
        self.owner_pid
    }

    /// Refresh the heartbeat only while this guard still owns the lock.
    pub fn refresh(&self, pid: u32, now_ms: i64) -> bool {
        let Some(file) = self.file.as_ref() else {
            return false;
        };
        if !self.owned || self.owner_pid != Some(pid) {
            return false;
        }
        write_metadata(&mut file.borrow_mut(), pid, now_ms).is_ok()
    }

    /// Remove the file if this guard owns it. Called explicitly by the signal
    /// handler before exiting; `Drop` also handles normal shutdown.
    pub fn cleanup(&self) {
        if self.owned {
            remove_if_owned(&self.root, self.owner_pid.unwrap_or(0));
        }
    }
}

impl Drop for PanelLock {
    fn drop(&mut self) {
        self.cleanup();
    }
}

fn lock_path(root: &Path) -> PathBuf {
    root.join("piggy.panel.lock")
}

fn read_metadata(file: &mut File) -> Option<(u32, i64)> {
    file.seek(SeekFrom::Start(0)).ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let pid = value.get("pid")?.as_u64()? as u32;
    let at = value.get("at_ms")?.as_i64()?;
    Some((pid, at))
}

fn read_lock(path: &Path) -> Option<(u32, i64)> {
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let pid = value.get("pid")?.as_u64()? as u32;
    let at = value.get("at_ms")?.as_i64()?;
    Some((pid, at))
}

fn write_metadata(file: &mut File, pid: u32, now_ms: i64) -> Result<(), std::io::Error> {
    let bytes = serde_json::to_vec(&serde_json::json!({"pid": pid, "at_ms": now_ms}))?;
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;
    file.write_all(&bytes)?;
    file.flush()
}

#[cfg(unix)]
fn try_lock(file: &File) -> Result<(), std::io::Error> {
    use std::os::unix::io::AsRawFd;
    let result = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if result == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(not(unix))]
fn try_lock(_file: &File) -> Result<(), std::io::Error> {
    // Non-Unix builds rely on the PID/heartbeat checks below.
    Ok(())
}

/// Linux can check the process table directly; other platforms rely on the
/// heartbeat age alone.
pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

/// PID of a live panel with a fresh lock, if any.
pub fn active_panel_pid(root: &Path, now_ms: i64) -> Option<u32> {
    let (pid, at) = read_lock(&lock_path(root))?;
    (pid_alive(pid) && now_ms.saturating_sub(at) < LOCK_TTL_MS).then_some(pid)
}

/// Remove the lock file only if its metadata still names `pid`.
pub fn remove_if_owned(root: &Path, pid: u32) {
    let path = lock_path(root);
    if read_lock(&path).is_some_and(|(owner, _)| owner == pid) {
        let _ = fs::remove_file(&path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_root(tag: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("piggy-lock-{tag}-{}-{id}", std::process::id()))
    }

    #[test]
    fn lock_is_held_then_released() {
        let root = temp_root("held");
        let _ = fs::remove_dir_all(&root);
        let pid = std::process::id();
        let first = PanelLock::acquire(&root, pid, 1_000);
        assert!(first.owned());
        assert_eq!(active_panel_pid(&root, 2_000), Some(pid));

        let second = PanelLock::acquire(&root, pid, 2_000);
        assert!(!second.owned());
        assert_eq!(second.owner_pid(), Some(pid));

        assert!(first.refresh(pid, 3_000));
        drop(first);
        assert_eq!(active_panel_pid(&root, 4_000), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stale_metadata_does_not_block_a_new_lock() {
        let root = temp_root("stale");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(lock_path(&root), r#"{"pid":999999,"at_ms":1000}"#).unwrap();
        let pid = std::process::id();
        let lock = PanelLock::acquire(&root, pid, LOCK_TTL_MS + 1001);
        assert!(lock.owned());
        assert_eq!(active_panel_pid(&root, LOCK_TTL_MS + 2000), Some(pid));
        drop(lock);
        let _ = fs::remove_dir_all(&root);
    }
}
