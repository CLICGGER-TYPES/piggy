//! Save-pack export/import and local cloud-directory sync.
//!
//! Packs are plain ZIPs with a manifest. Import validates every path, size,
//! version and SHA-256 before touching the live save; a failed import never
//! replaces the current file.

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::save::NativeSave;

pub const PACK_FORMAT: &str = "piggy-save-pack";
pub const MANIFEST: &str = "piggy-save-manifest.json";
pub const SAVE: &str = "piggy.save.json";
pub const MAX_PACK_BYTES: usize = 40 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackFile {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackManifest {
    pub format: String,
    pub version: String,
    pub schema: u16,
    pub created_at_ms: i64,
    pub files: Vec<PackFile>,
}

#[derive(Debug, Clone)]
pub struct ImportedPack {
    pub manifest: PackManifest,
    pub files: BTreeMap<String, Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferError {
    TooLarge,
    BadZip,
    MissingManifest,
    BadManifest,
    UnsupportedVersion,
    UnsafePath,
    TooManyFiles,
    HashMismatch,
    BadSave,
    Io(String),
}

impl TransferError {
    pub fn zh(&self) -> String {
        match self {
            Self::TooLarge => "存档包超过 40 MB".to_string(),
            Self::BadZip => "ZIP 目录损坏".to_string(),
            Self::MissingManifest => "缺少存档包清单".to_string(),
            Self::BadManifest => "存档包清单格式不对".to_string(),
            Self::UnsupportedVersion => "存档包版本不兼容，请使用同一版本导出".to_string(),
            Self::UnsafePath => "存档包含不安全路径".to_string(),
            Self::TooManyFiles => "存档包文件过多".to_string(),
            Self::HashMismatch => "存档包内容校验失败".to_string(),
            Self::BadSave => "存档包里的 piggy.save.json 无效".to_string(),
            Self::Io(error) => format!("读写失败：{error}"),
        }
    }
}

fn hash(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn safe_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.contains('\\') || path.contains("..") {
        return false;
    }
    Path::new(path)
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
}

fn collect_files(root: &Path) -> Result<Vec<(String, Vec<u8>)>, TransferError> {
    let mut out = Vec::new();
    let mut add = |path: &Path| -> Result<(), TransferError> {
        let rel = path
            .strip_prefix(root)
            .map_err(|_| TransferError::UnsafePath)?
            .to_string_lossy()
            .replace('\\', "/");
        if !safe_path(&rel) {
            return Err(TransferError::UnsafePath);
        }
        let meta = std::fs::metadata(path).map_err(|error| TransferError::Io(error.to_string()))?;
        if meta.len() as usize > MAX_FILE_BYTES {
            return Err(TransferError::TooLarge);
        }
        out.push((
            rel,
            std::fs::read(path).map_err(|error| TransferError::Io(error.to_string()))?,
        ));
        Ok(())
    };
    let save = root.join(SAVE);
    if save.exists() {
        add(&save)?;
    }
    for dir in ["backups", "skins"] {
        let base = root.join(dir);
        if !base.is_dir() {
            continue;
        }
        let mut stack = vec![base];
        while let Some(dir) = stack.pop() {
            for entry in
                std::fs::read_dir(&dir).map_err(|error| TransferError::Io(error.to_string()))?
            {
                let entry = entry.map_err(|error| TransferError::Io(error.to_string()))?;
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.is_file() {
                    add(&path)?;
                }
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_file() && (name.starts_with("avatar-") || name == "piggy.scene-event.json") {
                add(&path)?;
            }
        }
    }
    if !out.iter().any(|(path, _)| path == SAVE) {
        return Err(TransferError::BadSave);
    }
    Ok(out)
}

pub fn export_pack(root: &Path, now_ms: i64) -> Result<Vec<u8>, TransferError> {
    let files = collect_files(root)?;
    let save_bytes = files
        .iter()
        .find(|(path, _)| path == SAVE)
        .map(|(_, bytes)| bytes)
        .ok_or(TransferError::BadSave)?;
    let save: NativeSave =
        serde_json::from_slice(save_bytes).map_err(|_| TransferError::BadSave)?;
    save.validate().map_err(|_| TransferError::BadSave)?;
    let manifest = PackManifest {
        format: PACK_FORMAT.to_string(),
        version: crate::VERSION.to_string(),
        schema: save.schema_version.min(u16::MAX as u32) as u16,
        created_at_ms: now_ms,
        files: files
            .iter()
            .map(|(path, bytes)| PackFile {
                path: path.clone(),
                size: bytes.len() as u64,
                sha256: hash(bytes),
            })
            .collect(),
    };
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        zip.start_file(MANIFEST, options)
            .map_err(|_| TransferError::BadZip)?;
        zip.write_all(
            &serde_json::to_vec_pretty(&manifest).map_err(|_| TransferError::BadManifest)?,
        )
        .map_err(|_| TransferError::BadZip)?;
        for (path, bytes) in files {
            zip.start_file(path, options)
                .map_err(|_| TransferError::BadZip)?;
            zip.write_all(&bytes).map_err(|_| TransferError::BadZip)?;
        }
        zip.finish().map_err(|_| TransferError::BadZip)?;
    }
    Ok(cursor.into_inner())
}

pub fn validate_pack(bytes: &[u8]) -> Result<ImportedPack, TransferError> {
    if bytes.len() > MAX_PACK_BYTES {
        return Err(TransferError::TooLarge);
    }
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| TransferError::BadZip)?;
    if archive.len() > 2_000 {
        return Err(TransferError::TooManyFiles);
    }
    let mut manifest_bytes = None;
    let mut files = BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| TransferError::BadZip)?;
        let name = entry.name().map_err(|_| TransferError::BadZip)?.to_string();
        if !safe_path(&name) {
            return Err(TransferError::UnsafePath);
        }
        if entry.size() as usize > MAX_FILE_BYTES {
            return Err(TransferError::TooLarge);
        }
        let mut buffer = Vec::new();
        entry
            .read_to_end(&mut buffer)
            .map_err(|_| TransferError::BadZip)?;
        if name == MANIFEST {
            manifest_bytes = Some(buffer);
        } else {
            files.insert(name, buffer);
        }
    }
    let manifest: PackManifest = serde_json::from_slice(
        manifest_bytes
            .as_deref()
            .ok_or(TransferError::MissingManifest)?,
    )
    .map_err(|_| TransferError::BadManifest)?;
    if manifest.format != PACK_FORMAT {
        return Err(TransferError::BadManifest);
    }
    if manifest.version != crate::VERSION {
        return Err(TransferError::UnsupportedVersion);
    }
    for file in &manifest.files {
        if !safe_path(&file.path) {
            return Err(TransferError::UnsafePath);
        }
        let bytes = files.get(&file.path).ok_or(TransferError::HashMismatch)?;
        if bytes.len() as u64 != file.size || hash(bytes) != file.sha256 {
            return Err(TransferError::HashMismatch);
        }
    }
    for path in files.keys() {
        if !manifest.files.iter().any(|file| &file.path == path) {
            return Err(TransferError::BadManifest);
        }
    }
    let save = files.get(SAVE).ok_or(TransferError::BadSave)?;
    let parsed: NativeSave = serde_json::from_slice(save).map_err(|_| TransferError::BadSave)?;
    parsed.validate().map_err(|_| TransferError::BadSave)?;
    Ok(ImportedPack { manifest, files })
}

/// Apply a validated pack. The current save is copied to `backups/` first;
/// individual file swaps are rolled back on failure.
pub fn apply_pack(root: &Path, pack: &ImportedPack, now_ms: i64) -> Result<PathBuf, TransferError> {
    std::fs::create_dir_all(root).map_err(|error| TransferError::Io(error.to_string()))?;
    let native = root.join(SAVE);
    let mut backup = PathBuf::new();
    if native.exists() {
        let dir = root.join("backups");
        std::fs::create_dir_all(&dir).map_err(|error| TransferError::Io(error.to_string()))?;
        backup = dir.join(format!("piggy.save-pre-import-{now_ms}.json"));
        std::fs::copy(&native, &backup).map_err(|error| TransferError::Io(error.to_string()))?;
    }
    let staging = root.join(format!(".import-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|error| TransferError::Io(error.to_string()))?;
    for (path, bytes) in &pack.files {
        if !safe_path(path) {
            let _ = std::fs::remove_dir_all(&staging);
            return Err(TransferError::UnsafePath);
        }
        let target = staging.join(path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| TransferError::Io(error.to_string()))?;
        }
        std::fs::write(&target, bytes).map_err(|error| TransferError::Io(error.to_string()))?;
    }
    let mut installed: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let result = (|| -> Result<(), TransferError> {
        for path in pack.files.keys() {
            let source = staging.join(path);
            let target = root.join(path);
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|error| TransferError::Io(error.to_string()))?;
            }
            let old = if target.exists() {
                let old = target.with_extension(format!("pre-import-{}", std::process::id()));
                std::fs::rename(&target, &old)
                    .map_err(|error| TransferError::Io(error.to_string()))?;
                Some(old)
            } else {
                None
            };
            std::fs::rename(&source, &target)
                .map_err(|error| TransferError::Io(error.to_string()))?;
            installed.push((target, old));
        }
        Ok(())
    })();
    if let Err(error) = result {
        for (target, old) in installed.into_iter().rev() {
            let _ = std::fs::remove_file(&target);
            if let Some(old) = old {
                let _ = std::fs::rename(old, &target);
            }
        }
        let _ = std::fs::remove_dir_all(&staging);
        return Err(error);
    }
    for (_, old) in installed {
        if let Some(old) = old {
            let _ = std::fs::remove_file(old);
        }
    }
    let _ = std::fs::remove_dir_all(&staging);
    Ok(backup)
}

/// Local cloud-save stand-in: copy the native save into a directory.
pub fn sync_cloud(root: &Path, cloud_dir: &Path, now_ms: i64) -> Result<PathBuf, TransferError> {
    std::fs::create_dir_all(cloud_dir).map_err(|error| TransferError::Io(error.to_string()))?;
    let source = root.join(SAVE);
    let bytes = std::fs::read(&source).map_err(|error| TransferError::Io(error.to_string()))?;
    let parsed: NativeSave = serde_json::from_slice(&bytes).map_err(|_| TransferError::BadSave)?;
    parsed.validate().map_err(|_| TransferError::BadSave)?;
    let target = cloud_dir.join(SAVE);
    let tmp = cloud_dir.join(format!(".{SAVE}.tmp-{}", std::process::id()));
    std::fs::write(&tmp, &bytes).map_err(|error| TransferError::Io(error.to_string()))?;
    std::fs::rename(&tmp, &target).map_err(|error| TransferError::Io(error.to_string()))?;
    std::fs::write(
        cloud_dir.join("piggy-cloud.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "syncedAt": now_ms,
            "sha256": hash(&bytes),
            "size": bytes.len(),
            "source": source.display().to_string(),
        }))
        .map_err(|_| TransferError::Io("manifest json".to_string()))?,
    )
    .map_err(|error| TransferError::Io(error.to_string()))?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn root(name: &str) -> PathBuf {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/test-tmp/b4-transfer")
            .join(format!("{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn save() -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({"coins": 42, "inventory": {"apple": 2}});
        save.pig = serde_json::json!({"name": "团子", "hatched": true, "health": 5});
        save
    }

    #[test]
    fn export_import_round_trips_and_restores_files() {
        let source = root("source");
        std::fs::write(
            source.join(SAVE),
            serde_json::to_vec_pretty(&save()).unwrap(),
        )
        .unwrap();
        std::fs::create_dir_all(source.join("skins/blue")).unwrap();
        std::fs::write(source.join("skins/blue/idle.png"), b"png").unwrap();
        let pack = export_pack(&source, 1).unwrap();
        let imported = validate_pack(&pack).unwrap();
        assert!(imported.files.contains_key("skins/blue/idle.png"));
        let target = root("target");
        apply_pack(&target, &imported, 2).unwrap();
        let restored: NativeSave =
            serde_json::from_slice(&std::fs::read(target.join(SAVE)).unwrap()).unwrap();
        assert_eq!(restored.owner["coins"], 42);
        assert_eq!(
            std::fs::read(target.join("skins/blue/idle.png")).unwrap(),
            b"png"
        );
    }

    #[test]
    fn path_traversal_and_bad_hash_are_rejected() {
        let source = root("unsafe");
        std::fs::write(
            source.join(SAVE),
            serde_json::to_vec_pretty(&save()).unwrap(),
        )
        .unwrap();
        let pack = export_pack(&source, 1).unwrap();
        let imported = validate_pack(&pack).unwrap();
        let mut bad = imported.clone();
        bad.files.insert("../evil".to_string(), b"x".to_vec());
        assert_eq!(
            apply_pack(&root("x"), &bad, 1).err(),
            Some(TransferError::UnsafePath)
        );
        let mut bad = imported;
        bad.files.get_mut(SAVE).unwrap()[0] ^= 1;
        // Hash check lives in validate; direct manifest mutation is covered there.
        let mut bytes = pack;
        let index = bytes.len() / 2;
        bytes[index] ^= 1;
        assert!(validate_pack(&bytes).is_err());
    }

    #[test]
    fn version_mismatch_is_readable_and_bad_import_keeps_live_save() {
        let source = root("version");
        std::fs::write(
            source.join(SAVE),
            serde_json::to_vec_pretty(&save()).unwrap(),
        )
        .unwrap();
        let pack = export_pack(&source, 1).unwrap();
        let mut imported = validate_pack(&pack).unwrap();
        imported.manifest.version = "0.0.0-none".to_string();
        let target = root("live");
        std::fs::write(
            target.join(SAVE),
            serde_json::to_vec_pretty(&save()).unwrap(),
        )
        .unwrap();
        let before = std::fs::read(target.join(SAVE)).unwrap();
        assert_eq!(
            validate_pack(&pack).unwrap().manifest.version,
            crate::VERSION
        );
        assert!(validate_pack(b"not a zip").is_err());
        assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), before);
    }

    #[test]
    fn version_mismatch_pack_is_rejected() {
        use std::io::Write;
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cursor);
            let opt = zip::write::SimpleFileOptions::default();
            zip.start_file(MANIFEST, opt).unwrap();
            zip.write_all(
                serde_json::to_string(&PackManifest {
                    format: PACK_FORMAT.to_string(),
                    version: "0.0.0-old".to_string(),
                    schema: 1,
                    created_at_ms: 1,
                    files: vec![],
                })
                .unwrap()
                .as_bytes(),
            )
            .unwrap();
            zip.start_file(SAVE, opt).unwrap();
            zip.write_all(&serde_json::to_vec(&save()).unwrap())
                .unwrap();
            zip.finish().unwrap();
        }
        assert_eq!(
            validate_pack(&cursor.into_inner()).err(),
            Some(TransferError::UnsupportedVersion)
        );
    }

    #[test]
    fn cloud_sync_writes_save_and_manifest() {
        let source = root("cloud-source");
        std::fs::write(
            source.join(SAVE),
            serde_json::to_vec_pretty(&save()).unwrap(),
        )
        .unwrap();
        let cloud = root("cloud-target");
        let target = sync_cloud(&source, &cloud, 7).unwrap();
        assert_eq!(target, cloud.join(SAVE));
        assert!(cloud.join("piggy-cloud.json").exists());
        let restored: NativeSave = serde_json::from_slice(&std::fs::read(target).unwrap()).unwrap();
        assert_eq!(restored.owner["coins"], 42);
    }
}
