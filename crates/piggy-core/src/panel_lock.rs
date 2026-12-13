//! Single-writer panel lock. The lock file is held with an OS advisory lock
//! (flock on Unix) and doubles as a PID heartbeat for the standalone scene.

use fs2::FileExt;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// Freshness window for the heartbeat half of the lock.
pub const LOCK_TTL_MS: i64 = 10_000;

/// RAII lock guard. Dropping it releases the OS lock and removes the file when
/// this process owns it.
#[derive(Debug)]
pub struct PanelLock {
    guard: Option<File>,
    root: PathBuf,
    owned: bool,
    owner_pid: Option<u32>,
}

impl PanelLock {
    pub fn unavailable() -> Self {
        Self {
            guard: None,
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
        let guard_path = guard_path(root);
        let Ok(guard) = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&guard_path)
        else {
            return Self::unavailable();
        };

        match try_lock(&guard) {
            Ok(()) => {
                let _ = write_lock_file(root, pid, now_ms);
                Self {
                    guard: Some(guard),
                    root: root.to_path_buf(),
                    owned: true,
                    owner_pid: Some(pid),
                }
            }
            Err(_) => {
                let owner = read_lock(&lock_path(root)).map(|(owner, _)| owner);
                Self {
                    guard: None,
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
        if !self.owned || self.owner_pid != Some(pid) || self.guard.is_none() {
            return false;
        }
        write_lock_file(&self.root, pid, now_ms).is_ok()
    }

    /// Remove the file if this guard owns it. Called explicitly by the signal
    /// handler before exiting; `Drop` also handles normal shutdown.
    pub fn cleanup(&self) {
        if self.owned {
            cleanup_if_owned(&self.root, self.owner_pid.unwrap_or(0));
        }
    }
}

impl Drop for PanelLock {
    fn drop(&mut self) {
        if self.owned {
            self.cleanup();
            self.guard.take();
        }
    }
}

fn lock_path(root: &Path) -> PathBuf {
    root.join("piggy.panel.lock")
}

fn guard_path(root: &Path) -> PathBuf {
    root.join("piggy.panel.guard")
}

fn read_lock(path: &Path) -> Option<(u32, i64)> {
    let value: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    let pid = value.get("pid")?.as_u64()? as u32;
    let at = value.get("at_ms")?.as_i64()?;
    Some((pid, at))
}

fn write_lock_file(root: &Path, pid: u32, now_ms: i64) -> Result<(), std::io::Error> {
    let bytes = serde_json::to_vec(&serde_json::json!({"pid": pid, "at_ms": now_ms}))?;
    fs::write(lock_path(root), bytes)
}

fn try_lock(file: &File) -> Result<(), std::io::Error> {
    file.try_lock_exclusive()
}

/// Ignore stale heartbeats immediately when the owner has exited.
pub fn pid_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::{
            Foundation::{CloseHandle, WAIT_TIMEOUT},
            System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
        };
        // SAFETY: SYNCHRONIZE grants only wait access. Close every opened handle.
        unsafe {
            let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if process.is_null() {
                return false;
            }
            let alive = WaitForSingleObject(process, 0) == WAIT_TIMEOUT;
            CloseHandle(process);
            alive
        }
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        true
    }
}

/// PID of a live panel with a fresh lock, if any.
pub fn active_panel_pid(root: &Path, now_ms: i64) -> Option<u32> {
    let (pid, at) = read_lock(&lock_path(root))?;
    (pid_alive(pid) && now_ms.saturating_sub(at) < LOCK_TTL_MS).then_some(pid)
}

/// Remove the metadata file if metadata still names `pid`.
pub fn cleanup_if_owned(root: &Path, pid: u32) {
    let path = lock_path(root);
    if read_lock(&path).is_some_and(|(owner, _)| owner == pid) {
        let _ = fs::remove_file(&path);
    }
}

/// Remove the metadata file only if it still names `pid`.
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

        #[cfg(not(windows))]
        {
            let second = PanelLock::acquire(&root, pid, 2_000);
            assert!(!second.owned());
            assert_eq!(second.owner_pid(), Some(pid));
        }

        assert!(first.refresh(pid, 3_000));
        drop(first);
        assert_eq!(active_panel_pid(&root, 4_000), None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cleanup_keeps_the_guard_inode_for_the_next_owner() {
        let root = temp_root("guard");
        let first = PanelLock::acquire(&root, std::process::id(), 1_000);
        assert!(first.owned());
        first.cleanup();
        assert!(guard_path(&root).is_file());
        #[cfg(not(windows))]
        assert!(!PanelLock::acquire(&root, std::process::id(), 1_001).owned());
        drop(first);
        assert!(PanelLock::acquire(&root, std::process::id(), 1_002).owned());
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
