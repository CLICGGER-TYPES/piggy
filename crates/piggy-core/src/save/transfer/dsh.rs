use super::*;
use serde_json::Value;

const STATE: &str = "state.json";
const OWNER: &str = "owner-document.json";
const BACKUP: &str = "backup.json";
const OWNER_MANIFEST: &str = "owner-archive.json";
const SMALL_RECEIPTS_BYTES: usize = 1024 * 1024;

pub(super) fn archive(mut files: BTreeMap<String, Vec<u8>>) -> Result<ImportedPack, TransferError> {
    let (manifest, document) = match (
        files.contains_key(BACKUP),
        files.contains_key(OWNER_MANIFEST),
    ) {
        (true, false) => (BACKUP, STATE),
        (false, true) => (OWNER_MANIFEST, OWNER),
        (false, false) => return Err(TransferError::MissingManifest),
        _ => return Err(TransferError::BadManifest),
    };
    let bytes = files
        .remove(manifest)
        .ok_or(TransferError::MissingManifest)?;
    let m: Value = serde_json::from_slice(&bytes).map_err(|_| TransferError::BadManifest)?;
    let records = m["files"].as_object().ok_or(TransferError::BadManifest)?;
    if m["version"] != 1 || records.len() != files.len() {
        return Err(TransferError::BadManifest);
    }
    for (name, data) in &files {
        let record = records.get(name).ok_or(TransferError::BadManifest)?;
        if record["size"] != data.len() as u64 || record["sha256"] != hash(data) {
            return Err(TransferError::HashMismatch);
        }
    }
    let bytes = files.get(document).ok_or(TransferError::BadSave)?;
    let raw: Value = serde_json::from_slice(bytes).map_err(|_| TransferError::BadSave)?;
    if document == OWNER {
        let ids: Vec<_> = raw["pigs"]
            .as_array()
            .ok_or(TransferError::BadSave)?
            .iter()
            .map(|pig| &pig["pigId"])
            .collect();
        if m["format"] != "dsh-piggy-owner-document"
            || m["ownerId"] != raw["ownerId"]
            || m["documentVersion"] != raw["documentVersion"]
            || m["pigIds"] != serde_json::json!(ids)
            || m["legacyFormatVersion"] != raw["legacyFormat"]["version"]
        {
            return Err(TransferError::BadManifest);
        }
    } else if m["stateVersion"] != raw.get("version").cloned().unwrap_or(Value::from(0)) {
        return Err(TransferError::BadManifest);
    }
    // Never replay receipts as live work events. Keep small ledgers in the
    // legacy metadata as before; large ones remain byte-for-byte sidecars.
    let receipts_path = format!("{document}.work-events/receipts.json");
    let receipt_bytes = files.get(&receipts_path).map(Vec::as_slice);
    let mut imported = pack(bytes, None)?;
    if let Some(receipts) = receipt_bytes {
        let mut save: super::super::NativeSave = serde_json::from_slice(
            imported
                .files
                .get(super::SAVE)
                .ok_or(TransferError::BadSave)?,
        )
        .map_err(|_| TransferError::BadSave)?;
        if receipts.len() <= SMALL_RECEIPTS_BYTES {
            save.legacy_opaque["workReceipts"] =
                serde_json::from_slice(receipts).map_err(|_| TransferError::BadSave)?;
        } else {
            serde_json::from_slice::<serde::de::IgnoredAny>(receipts)
                .map_err(|_| TransferError::BadSave)?;
            let source_sha256 = hash(receipts);
            let sidecar_path = format!("legacy-archives/dsh-work-receipts-{source_sha256}.json");
            let sidecar = files.remove(&receipts_path).ok_or(TransferError::BadSave)?;
            save.legacy_opaque["workReceiptsArchive"] = serde_json::json!({
                "path": sidecar_path,
                "sha256": source_sha256,
                "size": sidecar.len(),
                "sourcePath": receipts_path,
                "replay": false,
                "localOnly": true,
            });
            imported.manifest.files.push(PackFile {
                path: sidecar_path.clone(),
                size: sidecar.len() as u64,
                sha256: source_sha256,
            });
            imported.files.insert(sidecar_path, sidecar);
        }
        let output = encode(&save)?;
        let record = imported
            .manifest
            .files
            .iter_mut()
            .find(|file| file.path == super::SAVE)
            .ok_or(TransferError::BadManifest)?;
        record.size = output.len() as u64;
        record.sha256 = hash(&output);
        imported.files.insert(super::SAVE.to_string(), output);
    }
    let shared = if document == OWNER {
        &raw["resources"]
    } else {
        &raw
    };
    restore_skins(&mut imported, shared, &files);
    Ok(imported)
}

pub(super) fn pack(bytes: &[u8], receipts: Option<Value>) -> Result<ImportedPack, TransferError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(TransferError::TooLarge);
    }
    let mut save = super::super::legacy::decode(bytes, true).map_err(|_| TransferError::BadSave)?;
    if let Some(data) = receipts {
        save.legacy_opaque["workReceipts"] = data;
    }
    let bytes = encode(&save)?;
    let record = PackFile {
        path: SAVE.into(),
        size: bytes.len() as u64,
        sha256: hash(&bytes),
    };
    Ok(ImportedPack {
        manifest: PackManifest {
            format: PACK_FORMAT.into(),
            version: crate::VERSION.into(),
            schema: save.schema_version as u16,
            created_at_ms: 0,
            files: vec![record],
        },
        files: BTreeMap::from([(SAVE.to_string(), bytes)]),
    })
}

// DSH uses skins/custom-KEY[-SCENE].png. Derive both paths from
// validated keys and the native scene list, never the legacy art path.
fn restore_skins(pack: &mut ImportedPack, shared: &Value, files: &BTreeMap<String, Vec<u8>>) {
    use crate::skins;
    for skin in shared["customSkins"]
        .as_array()
        .into_iter()
        .flatten()
        .take(128)
        .filter_map(skins::custom_skin_from_value)
    {
        if skin.key == "default" || crate::dex_catalog::SKINS.iter().any(|s| s.key == skin.key) {
            continue;
        }
        for scene in skin.scenes {
            let suffix = if scene == "idle" {
                String::new()
            } else {
                format!("-{scene}")
            };
            let name = format!("skins/custom-{}{suffix}.png", skin.key);
            let Some(bytes) = files.get(&name) else {
                continue;
            };
            let path = format!("skins/{}/{scene}.png", skin.key);
            if pack.files.contains_key(&path)
                || bytes.len() > skins::MAX_PNG_BYTES
                || !skins::png_size(bytes).is_some_and(|(w, h)| {
                    w > 0 && h > 0 && w <= skins::MAX_SIDE && h <= skins::MAX_SIDE
                })
            {
                continue;
            }
            pack.manifest.files.push(PackFile {
                path: path.clone(),
                size: bytes.len() as u64,
                sha256: hash(bytes),
            });
            pack.files.insert(path, bytes.clone());
        }
    }
}
