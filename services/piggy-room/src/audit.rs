//! Append-only admin audit log with the same rotation budget as service logs.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Rotate when the active audit file exceeds this size (M3.2 log budget).
pub const AUDIT_LIMIT_BYTES: u64 = 1024 * 1024;
/// Keep at most this many rotated audit files.
pub const AUDIT_KEEP: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub ts_ms: i64,
    /// Admin transport and peer identity.
    pub operator: String,
    pub action: String,
    pub target: serde_json::Value,
    pub result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AuditLog {
    path: PathBuf,
}

impl AuditLog {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn tail(&self, limit: usize) -> io::Result<Vec<AuditEntry>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        let mut file = match fs::File::open(&self.path) {
            Ok(file) => file,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(err) => return Err(err),
        };
        let start = file.metadata()?.len().saturating_sub(AUDIT_LIMIT_BYTES);
        file.seek(SeekFrom::Start(start))?;
        let mut bytes = Vec::new();
        file.take(AUDIT_LIMIT_BYTES).read_to_end(&mut bytes)?;
        let mut entries: Vec<_> = bytes
            .rsplit(|byte| *byte == b'\n')
            .skip(usize::from(!bytes.ends_with(b"\n")))
            .filter_map(|line| serde_json::from_slice(line).ok())
            .take(limit)
            .collect();
        entries.reverse();
        Ok(entries)
    }

    pub fn append(&self, entry: &AuditEntry) -> io::Result<()> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        self.rotate_if_needed()?;
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&self.path)?;
        let line = serde_json::to_vec(entry)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        file.write_all(&line)?;
        file.write_all(b"\n")?;
        file.flush()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&self.path, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    fn rotate_if_needed(&self) -> io::Result<()> {
        let Ok(metadata) = fs::metadata(&self.path) else {
            return Ok(());
        };
        if metadata.len() <= AUDIT_LIMIT_BYTES {
            return Ok(());
        }
        let epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_millis())
            .unwrap_or(0);
        let base = self
            .path
            .file_stem()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "audit".to_string());
        let mut target = self.path.with_file_name(format!("{base}-{epoch}.log"));
        let mut attempt = 0;
        while target.exists() {
            attempt += 1;
            target = self
                .path
                .with_file_name(format!("{base}-{epoch}-{attempt}.log"));
        }
        fs::rename(&self.path, &target)?;

        let mut rotated: Vec<PathBuf> = fs::read_dir(
            self.path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new(".")),
        )?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.file_name()
                .map(|name| {
                    let name = name.to_string_lossy();
                    name.starts_with(&format!("{base}-")) && name.ends_with(".log")
                })
                .unwrap_or(false)
        })
        .collect();
        rotated.sort();
        while rotated.len() > AUDIT_KEEP {
            if let Some(path) = rotated.first() {
                let _ = fs::remove_file(path);
            }
            rotated.remove(0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/m3.4")
            .join(format!("audit-{name}-{}-{unique}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn entry(action: &str) -> AuditEntry {
        AuditEntry {
            ts_ms: 1,
            operator: "unix:/tmp/admin.sock".to_string(),
            action: action.to_string(),
            target: serde_json::json!({"player_id": "p1"}),
            result: "ok".to_string(),
            detail: None,
        }
    }

    #[test]
    fn appends_json_lines_private() {
        let dir = dir("append");
        let log = AuditLog::new(dir.join("audit.log"));
        log.append(&entry("kick")).unwrap();
        log.append(&entry("ban")).unwrap();
        let text = fs::read_to_string(log.path()).unwrap();
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        let first: AuditEntry = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(first.action, "kick");
        assert_eq!(first.operator, "unix:/tmp/admin.sock");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(log.path()).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn rotates_and_keeps_budget() {
        let dir = dir("rotate");
        let log = AuditLog::new(dir.join("audit.log"));
        fs::write(log.path(), vec![b'x'; AUDIT_LIMIT_BYTES as usize + 1]).unwrap();
        log.append(&entry("kick")).unwrap();
        let names: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert!(names.iter().any(|name| name.starts_with("audit-")));
        assert!(names.contains(&"audit.log".to_string()));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn write_failure_is_reported() {
        let dir = dir("failure");
        let blocker = dir.join("blocker");
        fs::write(&blocker, b"file").unwrap();
        let log = AuditLog::new(blocker.join("audit.log"));
        assert!(log.append(&entry("kick")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
