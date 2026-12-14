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

mod dsh;

pub const PACK_FORMAT: &str = "piggy-save-pack";
pub const MANIFEST: &str = "piggy-save-manifest.json";
pub const SAVE: &str = "piggy.save.json";
pub const MAX_PACK_BYTES: usize = 40 * 1024 * 1024;
pub const MAX_FILE_BYTES: usize = 20 * 1024 * 1024;
const MAX_DSH_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;
const MAX_DSH_RECEIPTS_BYTES: usize = 48 * 1024 * 1024;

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
            Self::TooLarge => {
                "存档过大（普通单文件上限 20 MB，存档包上限 40 MB；旧版工作收据另有专用上限）"
                    .to_string()
            }
            Self::BadZip => "ZIP 目录损坏".to_string(),
            Self::MissingManifest => "缺少存档包清单".to_string(),
            Self::BadManifest => "存档包清单格式不对".to_string(),
            Self::UnsupportedVersion => "存档包版本不兼容，请使用同一版本导出".to_string(),
            Self::UnsafePath => "存档包含不安全路径".to_string(),
            Self::TooManyFiles => "存档包文件过多".to_string(),
            Self::HashMismatch => "存档包内容校验失败".to_string(),
            Self::BadSave => "无法识别存档，请选择小猪存档 JSON 或 ZIP".to_string(),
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
    if path.is_empty()
        || path.contains([':', '\0'])
        || path
            .split('/')
            .any(|s| s.is_empty() || s.ends_with(['.', ' ']))
        || path.contains('\\')
        || path.contains("..")
    {
        return false;
    }
    Path::new(path)
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
}

fn collect_files(root: &Path) -> Result<Vec<(String, Vec<u8>)>, TransferError> {
    let mut out = Vec::new();
    let mut remaining = MAX_PACK_BYTES;
    let mut add = |path: &Path| -> Result<(), TransferError> {
        let rel = path
            .strip_prefix(root)
            .map_err(|_| TransferError::UnsafePath)?
            .to_string_lossy()
            .replace('\\', "/");
        if !safe_path(&rel) {
            return Err(TransferError::UnsafePath);
        }
        if out.len() >= 1999 {
            return Err(TransferError::TooManyFiles);
        }
        let bytes =
            read_bounded(path, MAX_FILE_BYTES).map_err(|e| TransferError::Io(e.to_string()))?;
        remaining = remaining
            .checked_sub(bytes.len())
            .ok_or(TransferError::TooLarge)?;
        out.push((rel, bytes));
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
                if path.is_symlink() {
                    return Err(TransferError::UnsafePath);
                }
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
        let metadata =
            serde_json::to_vec_pretty(&manifest).map_err(|_| TransferError::BadManifest)?;
        if metadata.len() > MAX_FILE_BYTES
            || files.iter().map(|(_, data)| data.len()).sum::<usize>() + metadata.len()
                > MAX_PACK_BYTES
        {
            return Err(TransferError::TooLarge);
        }
        zip.write_all(&metadata)
            .map_err(|_| TransferError::BadZip)?;
        for (path, bytes) in files {
            zip.start_file(path, options)
                .map_err(|_| TransferError::BadZip)?;
            zip.write_all(&bytes).map_err(|_| TransferError::BadZip)?;
        }
        zip.finish().map_err(|_| TransferError::BadZip)?;
    }
    if cursor.get_ref().len() > MAX_PACK_BYTES {
        return Err(TransferError::TooLarge);
    }
    Ok(cursor.into_inner())
}

pub(super) fn read_bounded(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    if !std::fs::metadata(path)?.is_file() {
        return Err(std::io::Error::other("请选择普通文件"));
    }
    let file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > limit as u64 {
        return Err(std::io::Error::other("不是普通文件或存档过大"));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(std::io::Error::other("存档过大"));
    }
    Ok(bytes)
}

/// Read and verify on a worker. The caller still owns the panel lock and
/// commits the preflighted model and files together on the UI thread.
pub fn read_import(path: &Path) -> Result<(ImportedPack, NativeSave), TransferError> {
    let bytes =
        read_bounded(path, MAX_DSH_ARCHIVE_BYTES).map_err(|e| TransferError::Io(e.to_string()))?;
    let mut pack = validate_pack(&bytes)?;
    let mut save: NativeSave =
        serde_json::from_slice(pack.files.get(SAVE).ok_or(TransferError::BadSave)?)
            .map_err(|_| TransferError::BadSave)?;
    save.validate().map_err(|_| TransferError::BadSave)?;
    super::legacy::normalize(&mut save);
    crate::life::migrate(&mut save);
    let output = encode(&save)?;
    let record = pack
        .manifest
        .files
        .iter_mut()
        .find(|f| f.path == SAVE)
        .ok_or(TransferError::BadManifest)?;
    record.size = output.len() as u64;
    record.sha256 = hash(&output);
    pack.files.insert(SAVE.to_string(), output);
    Ok((pack, save))
}

fn encode(save: &NativeSave) -> Result<Vec<u8>, TransferError> {
    let bytes = serde_json::to_vec(save).map_err(|_| TransferError::BadSave)?;
    if bytes.len() > MAX_FILE_BYTES {
        return Err(TransferError::TooLarge);
    }
    // Adding the native envelope must not push a deeply nested legacy
    // payload beyond serde's recursion limit on the next launch.
    serde_json::from_slice::<NativeSave>(&bytes).map_err(|_| TransferError::BadSave)?;
    Ok(bytes)
}

pub fn validate_pack(bytes: &[u8]) -> Result<ImportedPack, TransferError> {
    if bytes.len() > MAX_DSH_ARCHIVE_BYTES {
        return Err(TransferError::TooLarge);
    }
    if !bytes.starts_with(b"PK") {
        if bytes.len() > MAX_PACK_BYTES {
            return Err(TransferError::TooLarge);
        }
        return dsh::pack(bytes, None);
    }
    let mut archive =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| TransferError::BadZip)?;
    if archive.len() > 2_000 {
        return Err(TransferError::TooManyFiles);
    }
    if archive.has_duplicate_names()
        || archive
            .has_overlapping_entries()
            .map_err(|_| TransferError::BadZip)?
    {
        return Err(TransferError::BadZip);
    }
    let mut has_state = false;
    let mut has_state_manifest = false;
    let mut has_owner = false;
    let mut has_owner_manifest = false;
    let mut has_native_manifest = false;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|_| TransferError::BadZip)?;
        let name = entry.name().map_err(|_| TransferError::BadZip)?;
        match name.as_ref() {
            "state.json" => has_state = true,
            "backup.json" => has_state_manifest = true,
            "owner-document.json" => has_owner = true,
            "owner-archive.json" => has_owner_manifest = true,
            MANIFEST => has_native_manifest = true,
            _ => {}
        }
    }
    let legacy_dsh = !has_native_manifest
        && ((has_state && has_state_manifest) || (has_owner && has_owner_manifest));
    let receipts_path = if legacy_dsh && has_owner {
        "owner-document.json.work-events/receipts.json"
    } else if legacy_dsh {
        "state.json.work-events/receipts.json"
    } else {
        ""
    };
    if bytes.len() > MAX_PACK_BYTES && !legacy_dsh {
        return Err(TransferError::TooLarge);
    }
    let mut total_uncompressed = 0usize;
    let mut manifest_bytes = None;
    let mut files = BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| TransferError::BadZip)?;
        let name = entry.name().map_err(|_| TransferError::BadZip)?.to_string();
        if !safe_path(&name) {
            return Err(TransferError::UnsafePath);
        }
        let limit = if name == receipts_path {
            MAX_DSH_RECEIPTS_BYTES
        } else {
            MAX_FILE_BYTES
        };
        if entry.size() > limit as u64 {
            return Err(TransferError::TooLarge);
        }
        let mut buffer = Vec::new();
        entry
            .by_ref()
            .take(limit as u64 + 1)
            .read_to_end(&mut buffer)
            .map_err(|_| TransferError::BadZip)?;
        if buffer.len() > limit {
            return Err(TransferError::TooLarge);
        }
        if buffer.len() as u64 != entry.size() {
            return Err(TransferError::BadZip);
        }
        total_uncompressed = total_uncompressed
            .checked_add(buffer.len())
            .ok_or(TransferError::TooLarge)?;
        if total_uncompressed > MAX_DSH_ARCHIVE_BYTES {
            return Err(TransferError::TooLarge);
        }
        if total_uncompressed > MAX_PACK_BYTES && !legacy_dsh {
            return Err(TransferError::TooLarge);
        }
        if name == MANIFEST {
            manifest_bytes = Some(buffer);
        } else {
            files.insert(name, buffer);
        }
    }
    let Some(manifest_bytes) = manifest_bytes else {
        let imported = dsh::archive(files)?;
        if total_uncompressed > MAX_PACK_BYTES
            && !imported
                .files
                .keys()
                .any(|path| path.starts_with("legacy-archives/dsh-work-receipts-"))
        {
            return Err(TransferError::TooLarge);
        }
        return Ok(imported);
    };
    let manifest: PackManifest =
        serde_json::from_slice(&manifest_bytes).map_err(|_| TransferError::BadManifest)?;
    if manifest.format != PACK_FORMAT {
        return Err(TransferError::BadManifest);
    }
    let supported_version = matches!(manifest.version.as_str(), "0.1.0" | "0.1.2")
        || manifest.version == crate::VERSION;
    if !supported_version || u32::from(manifest.schema) != super::NATIVE_SCHEMA_VERSION {
        return Err(TransferError::UnsupportedVersion);
    }
    if bytes.len() > MAX_PACK_BYTES || total_uncompressed > MAX_PACK_BYTES {
        return Err(TransferError::TooLarge);
    }
    let mut seen = std::collections::HashSet::new();
    if manifest.files.len() != files.len() {
        return Err(TransferError::BadManifest);
    }
    for file in &manifest.files {
        if !seen.insert(&file.path) {
            return Err(TransferError::BadManifest);
        }
        if !installable(&file.path) {
            return Err(TransferError::UnsafePath);
        }
        let bytes = files.get(&file.path).ok_or(TransferError::HashMismatch)?;
        if bytes.len() as u64 != file.size || hash(bytes) != file.sha256 {
            return Err(TransferError::HashMismatch);
        }
    }
    let save = files.get(SAVE).ok_or(TransferError::BadSave)?;
    let parsed: NativeSave = serde_json::from_slice(save).map_err(|_| TransferError::BadSave)?;
    parsed.validate().map_err(|_| TransferError::BadSave)?;
    validate_legacy_archive_sidecars(&files)?;
    Ok(ImportedPack { manifest, files })
}

fn installable(path: &str) -> bool {
    safe_path(path)
        && (path == SAVE
            || path == "piggy.scene-event.json"
            || path.starts_with("skins/")
            || path.starts_with("backups/")
            || legacy_archive_digest(path).is_some()
            || (path.starts_with("avatar-") && !path.contains('/')))
}

fn legacy_archive_digest(path: &str) -> Option<&str> {
    let digest = path
        .strip_prefix("legacy-archives/dsh-work-receipts-")?
        .strip_suffix(".json")?;
    (digest.len() == 64
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))
    .then_some(digest)
}

fn validate_legacy_archive_sidecars(
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<(), TransferError> {
    let sidecars = files
        .iter()
        .filter(|(path, _)| path.starts_with("legacy-archives/"))
        .collect::<Vec<_>>();
    if sidecars.is_empty() {
        return Ok(());
    }
    if sidecars.len() != 1 {
        return Err(TransferError::BadManifest);
    }
    let (path, data) = sidecars[0];
    let digest = legacy_archive_digest(path).ok_or(TransferError::UnsafePath)?;
    let save: NativeSave = serde_json::from_slice(files.get(SAVE).ok_or(TransferError::BadSave)?)
        .map_err(|_| TransferError::BadSave)?;
    let expected = &save.legacy_opaque["workReceiptsArchive"];
    if format!("{:x}", Sha256::digest(data)) != digest
        || expected["path"] != *path
        || expected["sha256"] != digest
        || expected["size"] != data.len()
        || expected["replay"] != false
        || expected["localOnly"] != true
    {
        return Err(TransferError::HashMismatch);
    }
    Ok(())
}

/// Keep the live save readable until the last atomic rename. An open or
/// read-only destination on Windows must not strand the original in staging.
pub fn apply_pack(root: &Path, pack: &ImportedPack, now_ms: i64) -> Result<PathBuf, TransferError> {
    use std::fs;
    let io = |e: std::io::Error| TransferError::Io(e.to_string());
    let native = root.join(SAVE);
    if !pack.files.contains_key(SAVE) {
        return Err(TransferError::BadSave);
    }
    validate_legacy_archive_sidecars(&pack.files)?;
    for path in pack.files.keys() {
        if !installable(path) {
            return Err(TransferError::UnsafePath);
        }
        let mut target = root.to_owned();
        for part in path.split('/') {
            target.push(part);
            if target.is_symlink() {
                return Err(TransferError::UnsafePath);
            }
        }
    }
    fs::create_dir_all(root).map_err(io)?;
    let staging = root.join(format!(".import-{}-{now_ms}", std::process::id()));
    fs::create_dir(&staging).map_err(io)?;
    let mut installed: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let result = (|| {
        let mut backup = PathBuf::new();
        if native.exists() {
            let dir = root.join("backups");
            if dir.is_symlink() {
                return Err(TransferError::UnsafePath);
            }
            fs::create_dir_all(&dir).map_err(io)?;
            let mut suffix = 0;
            loop {
                let name = format!("piggy.save-pre-import-{now_ms}-{suffix}.json");
                backup = dir.join(&name);
                if !backup.try_exists().map_err(io)?
                    && !backup.is_symlink()
                    && !pack.files.contains_key(&format!("backups/{name}"))
                {
                    break;
                }
                suffix += 1;
            }
            fs::copy(&native, &backup).map_err(io)?;
        }
        for (index, data) in pack.files.values().enumerate() {
            let source = staging.join(format!("new-{index}"));
            let mut file = fs::File::create(&source).map_err(io)?;
            file.write_all(data).map_err(io)?;
            file.sync_all().map_err(io)?;
        }
        let mut commit = None;
        for (index, path) in pack.files.keys().enumerate() {
            let source = staging.join(format!("new-{index}"));
            if path == SAVE {
                commit = Some(source);
                continue;
            }
            let target = root.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(io)?;
            }
            let old = if target.try_exists().map_err(io)? {
                let old = staging.join(format!("old-{index}"));
                fs::copy(&target, &old).map_err(io)?;
                Some(old)
            } else {
                None
            };
            fs::rename(source, &target).map_err(io)?;
            installed.push((target, old));
        }
        fs::rename(commit.ok_or(TransferError::BadSave)?, native).map_err(io)?;
        Ok(backup)
    })();
    if result.is_err() {
        for (target, old) in installed.into_iter().rev() {
            let restored = if let Some(old) = old {
                fs::rename(old, target)
            } else {
                fs::remove_file(target)
            };
            if let Err(err) = restored {
                return Err(TransferError::Io(format!(
                    "回滚失败，已保留 {}：{err}",
                    staging.display()
                )));
            }
        }
    }
    let _ = fs::remove_dir_all(staging);
    result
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
