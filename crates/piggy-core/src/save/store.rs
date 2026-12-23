//! Native save file I/O: atomic write, read, and one-way legacy import.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use super::{NativeSave, SaveError, import_legacy};

/// What a successful corruption recovery used.
#[derive(Debug, Clone)]
pub struct NativeRecovery {
    /// Valid backup that replaced the native file.
    pub backup: PathBuf,
    /// Copy of the corrupt native file, kept for inspection.
    pub corrupt_copy: Option<PathBuf>,
}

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

    /// Small hand-off file the panel writes and the desktop scene polls.
    pub fn scene_event_path(&self) -> PathBuf {
        self.root.join("piggy.scene-event.json")
    }

    /// Publish a signed panel action for the scene. Atomic like the save itself.
    pub fn publish_scene_event(
        &self,
        kind: &str,
        seq_ms: i64,
        ts_ms: i64,
        nonce: &str,
        signature: &str,
    ) -> Result<(), SaveError> {
        fs::create_dir_all(&self.root)?;
        let path = self.scene_event_path();
        let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
        let bytes = serde_json::to_vec(&serde_json::json!({
            "seq": seq_ms,
            "kind": kind,
            "ts": ts_ms,
            "nonce": nonce,
            "sig": signature,
        }))?;
        {
            let mut file = File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
        }
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Read and validate the native save. A missing file is `None`, not an error.
    pub fn read_native(&self) -> Result<Option<NativeSave>, SaveError> {
        let path = self.native_path();
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(SaveError::Io(error)),
        };
        let mut save: NativeSave = serde_json::from_slice(&bytes)?;
        save.normalize_compat();
        save.validate()?;
        Ok(Some(save))
    }

    /// Read the native save; if it is corrupt, restore the newest valid backup.
    ///
    /// The corrupt file is copied into `backups/` before the native path is
    /// replaced. A missing native file is still `None` and never resurrects a
    /// backup.
    pub fn read_native_with_recovery(
        &self,
        now_ms: i64,
    ) -> Result<(Option<NativeSave>, Option<NativeRecovery>), SaveError> {
        match self.read_native() {
            Ok(save) => Ok((save, None)),
            Err(error) => {
                let backups = self.backup_files()?;
                if backups.is_empty() {
                    return Err(error);
                }
                let native = self.native_path();
                let mut corrupt_copy = None;
                if native.exists() {
                    fs::create_dir_all(self.backup_dir())?;
                    let mut path = self
                        .backup_dir()
                        .join(format!("piggy.save-corrupt-{now_ms}.json"));
                    let mut suffix = 1;
                    while path.exists() {
                        path = self
                            .backup_dir()
                            .join(format!("piggy.save-corrupt-{now_ms}-{suffix}.json"));
                        suffix += 1;
                    }
                    fs::copy(&native, &path)?;
                    corrupt_copy = Some(path);
                }
                for backup in backups.into_iter().rev() {
                    let bytes = match fs::read(&backup) {
                        Ok(bytes) => bytes,
                        Err(_) => continue,
                    };
                    let mut save: NativeSave = match serde_json::from_slice(&bytes) {
                        Ok(save) => save,
                        Err(_) => continue,
                    };
                    save.normalize_compat();
                    if save.validate().is_err() {
                        continue;
                    }
                    self.write_native(&save)?;
                    return Ok((
                        Some(save),
                        Some(NativeRecovery {
                            backup,
                            corrupt_copy,
                        }),
                    ));
                }
                Err(error)
            }
        }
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

    /// Write a native save after copying the previous file into `backups/`.
    ///
    /// The write itself is still atomic. If it fails, the backup is copied
    /// back over the native path as a best-effort rollback; the backup file is
    /// kept either way.
    pub fn write_native_with_backup(
        &self,
        save: &NativeSave,
        now_ms: i64,
    ) -> Result<Option<PathBuf>, SaveError> {
        save.validate()?;
        let native = self.native_path();
        let backup = if native.exists() {
            fs::create_dir_all(self.backup_dir())?;
            let mut backup = self
                .backup_dir()
                .join(format!("piggy.save-v{}-{now_ms}.json", save.schema_version));
            let mut suffix = 1;
            while backup.exists() {
                backup = self.backup_dir().join(format!(
                    "piggy.save-v{}-{now_ms}-{suffix}.json",
                    save.schema_version
                ));
                suffix += 1;
            }
            fs::copy(&native, &backup)?;
            Some(backup)
        } else {
            None
        };

        match self.write_native(save) {
            Ok(()) => Ok(backup),
            Err(error) => {
                if let Some(backup) = &backup {
                    let _ = fs::copy(backup, &native);
                }
                Err(error)
            }
        }
    }

    /// Native-save backups, oldest first. Legacy import backups are excluded.
    pub fn backup_files(&self) -> Result<Vec<PathBuf>, SaveError> {
        let dir = self.backup_dir();
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(SaveError::Io(error)),
        };
        let mut files = Vec::new();
        for entry in entries {
            let path = entry?.path();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if name.starts_with("piggy.save-v") && name.ends_with(".json") {
                files.push(path);
            }
        }
        files.sort();
        Ok(files)
    }

    /// Delete the oldest native-save backups, keeping `keep` newest files.
    pub fn prune_backups(&self, keep: usize) -> Result<usize, SaveError> {
        let files = self.backup_files()?;
        let remove = files.len().saturating_sub(keep);
        for path in files.into_iter().take(remove) {
            fs::remove_file(path)?;
        }
        Ok(remove)
    }

    /// Create a first-run native save with the demo starter state.
    ///
    /// Reuses the legacy import mapper so every native field gets the same
    /// defaults as a migrated v15 save, but records first-run provenance.
    pub fn create_first_run(&self, _now_ms: i64) -> Result<NativeSave, SaveError> {
        let save = Self::first_run_save()?;
        self.write_native(&save)?;
        Ok(save)
    }

    pub fn first_run_save() -> Result<NativeSave, SaveError> {
        let legacy = serde_json::json!({
            "version": 15,
            "name": "猪猪",
            "coins": 500,
            "xp": 0,
            "satiety": 70,
            "happiness": 70,
            "cleanliness": 90,
            "health": 5,
            "weightG": 1200,
            "stage": "box",
            "hatched": false,
            "personality": "peppy",
            "catchphrase": "嘿嘿",
            "motto": "今天也要元气满满！",
            "birthday": {"month": 9, "day": 30},
            "inventory": {
                "apple": 3,
                "bread": 1,
                "soap": 2,
                "ball": 1,
                "bait_worm": 5
            },
            "traits": {"intel": 0, "charm": 0, "strong": 0}
        });
        let bytes = serde_json::to_vec(&legacy)?;
        let mut save = import_legacy(&bytes)?;
        save.provenance.legacy_version = None;
        save.provenance.source_sha256 = None;
        save.provenance.migrated_at = None;
        save.provenance.migration_chain = vec!["first-run-demo->native-v1".to_string()];
        save.pig["onboardingDone"] = serde_json::Value::Bool(false);
        save.pig["soundOn"] = serde_json::Value::Bool(true);
        Ok(save)
    }

    /// Import the legacy `state.json` into a new native save.
    ///
    /// The legacy source is copied to `backups/` first and never modified.
    pub fn import_legacy_file(&self, now_ms: i64) -> Result<NativeSave, SaveError> {
        let source = self.legacy_path();
        let bytes = super::transfer::read_bounded(&source, super::transfer::MAX_FILE_BYTES)?;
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
    fn retired_skin_falls_back_on_read_without_changing_career_or_inventory() {
        let root = temp_root("retired-skin");
        let store = SaveStore::new(&root);
        for key in [
            "raincoat",
            "postman",
            "gardener",
            "painter",
            "firefighter",
            "musician",
            "custom-rain",
            "wizard",
        ] {
            let mut save = NativeSave::empty();
            save.owner = serde_json::json!({"coins": 517});
            save.pig = serde_json::json!({
                "skin": key, "active_skin": key, "job": "gardener", "name": "桃子",
                "unlockedSkins": ["raincoat", "mint"], "extensionField": {"keep": true}
            });
            store.write_native(&save).unwrap();
            if !matches!(key, "custom-rain" | "wizard") {
                save.pig["skin"] = "default".into();
                save.pig["active_skin"] = "default".into();
            }
            if key == "wizard" {
                save.pig["wardrobe"] = serde_json::json!({
                    "active": true,
                    "equipped": {"Base":"peach", "Outfit":"wizard_robe", "Head":"wizard_hat"},
                    "unlocked_parts": ["peach", "wizard_robe", "wizard_hat"],
                });
            }
            assert_eq!(store.read_native().unwrap().unwrap(), save, "{key}");
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn native_read_normalizes_mature_legacy_alias_and_remains_crownable() {
        let root = temp_root("compat-read");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut save = NativeSave::empty();
        save.pig["stage"] = serde_json::json!("elder");
        save.pig["xp"] = serde_json::json!(10.75);
        save.pig["traits"] = serde_json::json!({"intel":20,"charm":20,"strong":20});
        save.owner["inventory"] = serde_json::json!({"crown":1.0});
        save.owner["stats"] = serde_json::json!({"jobs":10.0});
        store.write_native(&save).unwrap();
        let mut loaded = store.read_native().unwrap().unwrap();
        assert!(crate::life::crown(&mut loaded, "king", 1).is_ok());
        assert_eq!(loaded.owner["inventory"]["crown"], 0);

        loaded.pig["form"] = serde_json::json!("crown");
        store.write_native(&loaded).unwrap();
        let loaded = store.read_native().unwrap().unwrap();
        assert_eq!(loaded.pig["form"], "king");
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
    fn corrupt_legacy_import_leaves_native_and_source_untouched() {
        let root = temp_root("bad-import");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let source = root.join("state.json");
        let legacy = br#"{"version":15,"name":"broken""#;
        fs::write(&source, legacy).unwrap();

        let store = SaveStore::new(&root);
        assert!(store.import_legacy_file(1_700_000_000_000).is_err());
        assert!(!store.native_path().exists());
        assert!(!store.backup_dir().exists());
        assert_eq!(fs::read(&source).unwrap(), legacy);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn write_with_backup_keeps_the_previous_file() {
        let root = temp_root("backup");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut first = NativeSave::empty();
        first.owner = serde_json::json!({"coins": 1});
        store.write_native(&first).unwrap();

        let mut second = first.clone();
        second.owner = serde_json::json!({"coins": 2});
        let backup = store
            .write_native_with_backup(&second, 1_700_000_000_000)
            .unwrap()
            .expect("existing save should be backed up");

        assert!(backup.exists());
        assert!(backup.to_string_lossy().contains("piggy.save-v1-"));
        let backup_json: serde_json::Value =
            serde_json::from_slice(&fs::read(&backup).unwrap()).unwrap();
        assert_eq!(backup_json["owner"]["coins"], 1);
        assert_eq!(store.read_native().unwrap(), Some(second));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn invalid_native_write_does_not_touch_the_file() {
        let root = temp_root("invalid-write");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({"coins": 7});
        store.write_native(&save).unwrap();
        let before = fs::read(store.native_path()).unwrap();

        let mut bad = save.clone();
        bad.format = "not-piggy".to_string();
        assert!(
            store
                .write_native_with_backup(&bad, 1_700_000_000_001)
                .is_err()
        );
        assert_eq!(fs::read(store.native_path()).unwrap(), before);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn prune_backups_keeps_the_newest_files() {
        let root = temp_root("prune");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut save = NativeSave::empty();
        store.write_native(&save).unwrap();
        for step in 1..=4 {
            save.owner = serde_json::json!({ "coins": step });
            store
                .write_native_with_backup(&save, 1_700_000_000_000 + step)
                .unwrap();
        }
        assert_eq!(store.backup_files().unwrap().len(), 4);
        assert_eq!(store.prune_backups(2).unwrap(), 2);
        let left = store.backup_files().unwrap();
        assert_eq!(left.len(), 2);
        assert!(left[0].to_string_lossy().contains("0003"));
        assert!(left[1].to_string_lossy().contains("0004"));
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn failed_write_rolls_back_to_the_backup() {
        use std::os::unix::fs::PermissionsExt;

        let root = temp_root("rollback");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        fs::create_dir_all(store.backup_dir()).unwrap();
        let mut original = NativeSave::empty();
        original.owner = serde_json::json!({"coins": 11});
        store.write_native(&original).unwrap();
        let before = fs::read(store.native_path()).unwrap();

        // Backups stay writable, but the native directory cannot create the
        // temp file, so the write fails after the backup exists.
        fs::set_permissions(&root, fs::Permissions::from_mode(0o555)).unwrap();
        let mut next = original.clone();
        next.owner = serde_json::json!({"coins": 22});
        let result = store.write_native_with_backup(&next, 1_700_000_000_002);
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();

        assert!(result.is_err());
        assert_eq!(fs::read(store.native_path()).unwrap(), before);
        let backups: Vec<_> = fs::read_dir(store.backup_dir())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(backups.len(), 1, "the failed attempt keeps its backup");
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
    #[test]
    fn recovers_newest_valid_backup_and_keeps_corrupt_copy() {
        let root = temp_root("recover");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut old = NativeSave::empty();
        old.owner = serde_json::json!({"coins": 100});
        let mut new = NativeSave::empty();
        new.owner = serde_json::json!({"coins": 200});
        fs::create_dir_all(store.backup_dir()).unwrap();
        fs::write(
            store.backup_dir().join("piggy.save-v1-1000.json"),
            serde_json::to_vec(&old).unwrap(),
        )
        .unwrap();
        fs::write(
            store.backup_dir().join("piggy.save-v1-2000.json"),
            serde_json::to_vec(&new).unwrap(),
        )
        .unwrap();
        fs::write(store.native_path(), b"{not json").unwrap();

        let (save, recovery) = store.read_native_with_recovery(3000).unwrap();
        let save = save.unwrap();
        assert_eq!(save.owner["coins"], 200);
        let recovery = recovery.unwrap();
        assert!(recovery.backup.ends_with("piggy.save-v1-2000.json"));
        assert!(recovery.corrupt_copy.unwrap().exists());
        assert_eq!(store.read_native().unwrap().unwrap().owner["coins"], 200);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn skips_corrupt_backup_and_uses_older_valid_one() {
        let root = temp_root("recover-skip");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let mut good = NativeSave::empty();
        good.owner = serde_json::json!({"coins": 150});
        fs::create_dir_all(store.backup_dir()).unwrap();
        fs::write(
            store.backup_dir().join("piggy.save-v1-1000.json"),
            serde_json::to_vec(&good).unwrap(),
        )
        .unwrap();
        fs::write(store.backup_dir().join("piggy.save-v1-2000.json"), b"[]").unwrap();
        fs::write(store.native_path(), b"broken").unwrap();

        let (save, recovery) = store.read_native_with_recovery(3000).unwrap();
        assert_eq!(save.unwrap().owner["coins"], 150);
        assert!(
            recovery
                .unwrap()
                .backup
                .ends_with("piggy.save-v1-1000.json")
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn corruption_without_backup_returns_error_and_keeps_native() {
        let root = temp_root("recover-none");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(store.native_path(), b"broken").unwrap();

        assert!(store.read_native_with_recovery(3000).is_err());
        assert_eq!(fs::read(store.native_path()).unwrap(), b"broken");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn first_run_creates_native_demo_save() {
        let root = temp_root("first-run");
        let _ = fs::remove_dir_all(&root);
        let store = SaveStore::new(&root);
        let save = store.create_first_run(42).unwrap();
        assert_eq!(save.format, "piggy-save");
        assert_eq!(save.owner["coins"], 500);
        assert_eq!(save.pig["name"], "猪猪");
        assert_eq!(save.owner["inventory"]["apple"], 3);
        assert_eq!(save.pig["onboardingDone"], false);
        assert!(!crate::life::hatched(&save));
        assert_eq!(
            save.provenance.migration_chain,
            vec!["first-run-demo->native-v1".to_string()]
        );
        assert_eq!(store.read_native().unwrap().unwrap(), save);
        let _ = fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod event_tests {
    use super::*;

    #[test]
    fn scene_event_roundtrip_and_replace() {
        let root = std::env::temp_dir().join(format!(
            "piggy-scene-event-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let store = SaveStore::new(&root);
        store
            .publish_scene_event("petted", 100, 100, "nonce-1", "sig-1")
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(store.scene_event_path()).unwrap()).unwrap();
        assert_eq!(value["seq"], 100);
        assert_eq!(value["kind"], "petted");
        assert_eq!(value["sig"], "sig-1");
        assert_eq!(value["nonce"], "nonce-1");

        store
            .publish_scene_event("fished", 200, 200, "nonce-2", "sig-2")
            .unwrap();
        let value: serde_json::Value =
            serde_json::from_slice(&fs::read(store.scene_event_path()).unwrap()).unwrap();
        assert_eq!(value["seq"], 200);
        assert_eq!(value["kind"], "fished");
        assert_eq!(value["sig"], "sig-2");
        assert_eq!(value["nonce"], "nonce-2");
        let _ = fs::remove_dir_all(&root);
    }
}
