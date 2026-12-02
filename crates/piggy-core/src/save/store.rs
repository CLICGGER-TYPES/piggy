//! Native save file I/O: atomic write, read, and one-way legacy import.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use super::{NativeSave, SaveError, import_legacy};

/// A native save plus its legacy source and backup locations.
#[derive(Debug, Clone)]
pub struct SaveStore {
    root: PathBuf,
}

impl SaveStore {
    /// `root` is the per-profile data directory.
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    /// Native file; never the old `state.json`.
    pub fn native_path(&self) -> PathBuf {
        self.root.join("piggy.save.json")
    }

    /// Legacy source. Read-only for import.
    pub fn legacy_path(&self) -> PathBuf {
        self.root.join("state.json")
    }

    /// Migration backups live outside the legacy source directory.
    pub fn backup_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    /// Read and validate the native save. A missing file is `None`, not an error.
    pub fn read_native(&self) -> Result<Option<NativeSave>, SaveError> {
        let path = self.native_path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(SaveError::Io(error)),
        };
        let save: NativeSave = serde_json::from_slice(&bytes)?;
        save.validate()?;
        Ok(Some(save))
    }

    /// Atomic write: temp file, fsync, rename, then fsync the parent directory.
    pub fn write_native(&self, save: &NativeSave) -> Result<(), SaveError> {
        save.validate()?;
        fs::create_dir_all(&self.root)?;
        let path = self.native_path();
        let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
        let bytes = serde_json::to_vec_pretty(save)?;
        {
            let mut file = File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        fs::rename(&tmp, &path)?;
        if let Some(parent) = path.parent()
            && let Ok(dir) = File::open(parent)
        {
            let _ = dir.sync_all();
        }
        Ok(())
    }

    /// Import the legacy `state.json` into a new native save.
    ///
    /// The legacy source is copied to `backups/` first and never modified.
    pub fn import_legacy_file(&self, now_ms: i64) -> Result<NativeSave, SaveError> {
        let source = self.legacy_path();
        let bytes = fs::read(&source)?;
        let save = import_legacy(&bytes)?;
        fs::create_dir_all(self.backup_dir())?;
        let version = save
            .provenance
            .legacy_version
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let mut backup = self
            .backup_dir()
            .join(format!("state-v{version}-{now_ms}.json"));
        let mut suffix = 1;
        while backup.exists() {
            backup = self
                .backup_dir()
                .join(format!("state-v{version}-{now_ms}-{suffix}.json"));
            suffix += 1;
        }
        fs::copy(&source, &backup)?;
        self.write_native(&save)?;
        Ok(save)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_root(tag: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("piggy-core-{tag}-{}-{id}", std::process::id()))
    }

    #[test]
    fn native_roundtrip_and_missing() {
        let root = temp_root("roundtrip");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        assert_eq!(store.read_native().unwrap(), None);

        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({"coins": 500});
        store.write_native(&save).unwrap();
        assert_eq!(store.read_native().unwrap(), Some(save));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_import_copies_source_and_writes_native() {
        let root = temp_root("import");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let source = root.join("state.json");
        let legacy = br#"{"version":15,"name":"pig","coins":500}"#;
        fs::write(&source, legacy).unwrap();

        let store = SaveStore::new(&root);
        let save = store.import_legacy_file(1_700_000_000_000).unwrap();
        assert_eq!(save.provenance.legacy_version, Some(15));
        assert!(store.native_path().exists());
        assert_eq!(fs::read(&source).unwrap(), legacy, "source must not change");
        let backups: Vec<_> = fs::read_dir(store.backup_dir())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read(&backups[0]).unwrap(), legacy);
        assert_eq!(store.read_native().unwrap(), Some(save));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_native_is_rejected() {
        let root = temp_root("invalid");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let store = SaveStore::new(&root);
        fs::write(store.native_path(), b"not-json").unwrap();
        assert!(matches!(
            store.read_native(),
            Err(SaveError::InvalidJson(_))
        ));
        let _ = fs::remove_dir_all(&root);
    }
}
