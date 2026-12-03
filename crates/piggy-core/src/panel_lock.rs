//! Single-writer panel lock. The lock file doubles as a PID heartbeat so the
//! standalone scene can tell whether a panel is currently running.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Freshness window for the heartbeat half of the lock.
pub const LOCK_TTL_MS: i64 = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockState {
    /// This process now owns the lock.
    Acquired,
    /// Another live process owns a fresh lock.
    Held(u32),
    /// No save directory or filesystem error; the caller may run without a lock.
    Unavailable,
}

fn lock_path(root: &Path) -> PathBuf {
    root.join("piggy.panel.lock")
}

fn read_lock(path: &Path) -> Option<(u32, i64)> {
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let pid = value.get("pid")?.as_u64()? as u32;
    let at = value.get("at_ms")?.as_i64()?;
    Some((pid, at))
}

fn write_lock(path: &Path, pid: u32, now_ms: i64) -> Result<(), std::io::Error> {
    let temp = path.with_extension(format!("tmp-{pid}"));
    let bytes = serde_json::to_vec(&serde_json::json!({"pid": pid, "at_ms": now_ms}))?;
    {
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
    }
    fs::rename(&temp, path)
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

/// Try to become the single panel writer. Stale locks are stolen once.
pub fn acquire(root: &Path, pid: u32, now_ms: i64) -> LockState {
    if fs::create_dir_all(root).is_err() {
        return LockState::Unavailable;
    }
    let path = lock_path(root);
    for attempt in 0..2 {
        if let Some((owner, at)) = read_lock(&path)
            && owner != pid
            && pid_alive(owner)
            && now_ms.saturating_sub(at) < LOCK_TTL_MS
        {
            return LockState::Held(owner);
        }
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                let bytes = serde_json::to_vec(&serde_json::json!({"pid": pid, "at_ms": now_ms}))
                    .unwrap_or_default();
                let _ = file.write_all(&bytes);
                return LockState::Acquired;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                if attempt == 0 {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                return LockState::Unavailable;
            }
            Err(_) => return LockState::Unavailable,
        }
    }
    LockState::Unavailable
}

/// Refresh the heartbeat only if this process still owns the lock.
pub fn refresh(root: &Path, pid: u32, now_ms: i64) -> bool {
    let path = lock_path(root);
    match read_lock(&path) {
        Some((owner, _)) if owner == pid => write_lock(&path, pid, now_ms).is_ok(),
        _ => false,
    }
}

/// Remove the lock if this process owns it.
pub fn release(root: &Path, pid: u32) {
    let path = lock_path(root);
    if read_lock(&path).is_some_and(|(owner, _)| owner == pid) {
        let _ = fs::remove_file(&path);
    }
}

/// PID of a live panel with a fresh lock, if any.
pub fn active_panel_pid(root: &Path, now_ms: i64) -> Option<u32> {
    let (pid, at) = read_lock(&lock_path(root))?;
    (pid_alive(pid) && now_ms.saturating_sub(at) < LOCK_TTL_MS).then_some(pid)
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
        assert_eq!(acquire(&root, pid, 1_000), LockState::Acquired);
        assert_eq!(active_panel_pid(&root, 2_000), Some(pid));
        assert_eq!(acquire(&root, pid + 1, 2_000), LockState::Held(pid));
        assert!(refresh(&root, pid, 3_000));
        release(&root, pid);
        assert_eq!(active_panel_pid(&root, 4_000), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn stale_lock_is_stolen() {
        let root = temp_root("stale");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(lock_path(&root), r#"{"pid":999999,"at_ms":1000}"#).unwrap();
        let pid = std::process::id();
        assert_eq!(acquire(&root, pid, LOCK_TTL_MS + 1001), LockState::Acquired);
        assert_eq!(active_panel_pid(&root, LOCK_TTL_MS + 2000), Some(pid));
        let _ = fs::remove_dir_all(&root);
    }
}
