//! Size-based log rotation and diagnostics log snapshots.
//!
//! Each family keeps one current file plus `BACKUPS` rotated files. The
//! per-file cap is 2 MiB; startup also trims the family if old releases left
//! more files than the current policy allows.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) const LOG_MAX_BYTES: u64 = 2 * 1024 * 1024;
pub(crate) const LOG_BACKUPS: usize = 3;
pub(crate) const LOG_TOTAL_MAX_BYTES: u64 = LOG_MAX_BYTES * (LOG_BACKUPS as u64 + 1);
pub(crate) const LOG_FAMILIES: [&str; 2] = ["piggy.notify.log", "piggy.tray.log"];

fn rotated(path: &Path, index: usize) -> PathBuf {
    PathBuf::from(format!("{}.{index}", path.display()))
}

pub(crate) fn append(path: &Path, line: &str) -> std::io::Result<()> {
    append_with(path, line, LOG_MAX_BYTES, LOG_BACKUPS)
}

fn append_with(path: &Path, line: &str, max_bytes: u64, backups: usize) -> std::io::Result<()> {
    let mut line = line.to_string();
    if !line.ends_with('\n') {
        line.push('\n');
    }
    if let Ok(metadata) = fs::metadata(path)
        && metadata.len() + line.len() as u64 > max_bytes
    {
        rotate_with(path, backups)?;
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(line.as_bytes())?;
    if fs::metadata(path)
        .map(|m| m.len() > max_bytes)
        .unwrap_or(false)
    {
        rotate_with(path, backups)?;
        if let Ok(metadata) = fs::metadata(rotated(path, 1))
            && metadata.len() > max_bytes
        {
            truncate_tail(&rotated(path, 1), max_bytes);
        }
    }
    Ok(())
}

fn truncate_tail(path: &Path, max_bytes: u64) {
    let Ok(bytes) = fs::read(path) else {
        return;
    };
    if bytes.len() as u64 <= max_bytes {
        return;
    }
    let start = bytes.len() - max_bytes as usize;
    let _ = fs::write(path, &bytes[start..]);
}

fn rotate_with(path: &Path, backups: usize) -> std::io::Result<()> {
    if backups == 0 {
        if path.exists() {
            fs::remove_file(path)?;
        }
        return Ok(());
    }
    for index in (1..backups).rev() {
        let from = rotated(path, index);
        if from.exists() {
            let _ = fs::rename(&from, rotated(path, index + 1));
        }
    }
    if path.exists() {
        let _ = fs::rename(path, rotated(path, 1));
    }
    Ok(())
}

pub(crate) fn trim_at_startup(root: &Path) {
    for family in LOG_FAMILIES {
        trim_family(
            &root.join(family),
            LOG_MAX_BYTES,
            LOG_TOTAL_MAX_BYTES,
            LOG_BACKUPS,
        );
    }
}

fn trim_family(path: &Path, max_bytes: u64, total_max_bytes: u64, backups: usize) {
    if fs::metadata(path)
        .map(|m| m.len() > max_bytes)
        .unwrap_or(false)
    {
        let _ = rotate_with(path, backups);
        if let Ok(metadata) = fs::metadata(rotated(path, 1))
            && metadata.len() > max_bytes
        {
            truncate_tail(&rotated(path, 1), max_bytes);
        }
    }
    let mut files: Vec<(usize, PathBuf)> = Vec::new();
    let Some(parent) = path.parent() else {
        return;
    };
    let base = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string();
    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some(suffix) = name.strip_prefix(&format!("{base}.")) else {
                continue;
            };
            if let Ok(index) = suffix.parse::<usize>() {
                files.push((index, entry.path()));
            }
        }
    }
    files.sort_by_key(|(index, _)| *index);
    for (index, file) in &files {
        if *index > backups {
            let _ = fs::remove_file(file);
        }
    }
    files.retain(|(index, _)| *index <= backups);
    let mut total = fs::metadata(path).map(|m| m.len()).unwrap_or(0)
        + files
            .iter()
            .filter_map(|(_, file)| fs::metadata(file).ok().map(|m| m.len()))
            .sum::<u64>();
    // Delete the oldest (highest index) first.
    for (_, file) in files.iter().rev() {
        if total <= total_max_bytes {
            break;
        }
        if let Ok(metadata) = fs::metadata(file)
            && fs::remove_file(file).is_ok()
        {
            total = total.saturating_sub(metadata.len());
        }
    }
}

pub(crate) fn diagnostic_snapshot(root: &Path) -> serde_json::Value {
    let mut logs = serde_json::Map::new();
    for family in LOG_FAMILIES {
        let path = root.join(family);
        let current = fs::read_to_string(&path).ok();
        let previous = fs::read_to_string(rotated(&path, 1)).ok();
        logs.insert(
            family.to_string(),
            serde_json::json!({"current": current, "previous": previous}),
        );
    }
    serde_json::Value::Object(logs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn root(tag: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("piggy-log-{tag}-{}-{id}", std::process::id()))
    }

    #[test]
    fn rotates_at_size_boundary_and_keeps_recent_backups() {
        let root = root("rotate");
        let path = root.join("piggy.notify.log");
        for _ in 0..8 {
            append_with(&path, "0123456789", 20, 2).unwrap();
        }
        assert!(path.exists());
        assert!(rotated(&path, 1).exists());
        assert!(rotated(&path, 2).exists());
        assert!(!rotated(&path, 3).exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_trim_removes_excess_files_and_total() {
        let root = root("trim");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("piggy.tray.log");
        fs::write(&path, vec![b'x'; 30]).unwrap();
        for index in 1..=5 {
            fs::write(rotated(&path, index), vec![b'x'; 30]).unwrap();
        }
        trim_family(&path, 100, 120, 2);
        assert!(!rotated(&path, 3).exists());
        assert!(!rotated(&path, 4).exists());
        assert!(!rotated(&path, 5).exists());
        let total = fs::metadata(&path).unwrap().len()
            + [1, 2]
                .iter()
                .filter_map(|index| fs::metadata(rotated(&path, *index)).ok().map(|m| m.len()))
                .sum::<u64>();
        assert!(total <= 120);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn startup_truncates_oversized_current_file() {
        let root = root("oversize");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("piggy.notify.log");
        fs::write(&path, vec![b'x'; 300]).unwrap();
        trim_family(&path, 100, 400, 2);
        assert!(!path.exists());
        assert_eq!(fs::metadata(rotated(&path, 1)).unwrap().len(), 100);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn diagnostics_only_reads_current_and_previous() {
        let root = root("diag");
        fs::create_dir_all(&root).unwrap();
        let path = root.join("piggy.notify.log");
        fs::write(&path, "current").unwrap();
        fs::write(rotated(&path, 1), "previous").unwrap();
        fs::write(rotated(&path, 2), "older").unwrap();
        let snapshot = diagnostic_snapshot(&root);
        assert_eq!(snapshot["piggy.notify.log"]["current"], "current");
        assert_eq!(snapshot["piggy.notify.log"]["previous"], "previous");
        assert!(snapshot["piggy.notify.log"]["older"].is_null());
        let _ = fs::remove_dir_all(&root);
    }
}
