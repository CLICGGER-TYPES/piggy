//! M4.3 synthetic legacy-save migration drill.
//!
//! Reads `output/m4.3-migration/samples/*.json`, runs the real
//! `SaveStore::import_legacy_file` path, records a field diff, proves the
//! pre-migration backup and rollback are byte-identical, and restores the
//! local cloud copy. Synthetic/desensitised data only.
//!
//! Run with:
//! `cargo run -p piggy-core --example migration_drill -- <samples> <out>`

use std::fs;
use std::path::{Path, PathBuf};

use piggy_core::save::{NativeSave, SaveStore};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const NOW_MS: i64 = 1_760_000_000_000;

fn sha(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn field<'a>(save: &'a NativeSave, key: &str) -> Option<&'a Value> {
    save.owner
        .get(key)
        .or_else(|| save.pig.get(key))
        .or_else(|| save.legacy_opaque.get(key))
}

fn diff_sample(source: &Value, save: &NativeSave) -> Vec<Value> {
    let mut rows = Vec::new();
    let Some(object) = source.as_object() else {
        return rows;
    };
    for (key, value) in object {
        match key.as_str() {
            "version" | "pending" => rows.push(json!({
                "field": key,
                "source": value,
                "target": null,
                "status": "dropped",
                "note": "envelope-only or intentionally not persisted",
            })),
            "economy" => {
                if let Some(economy) = value.as_object() {
                    for (inner, inner_value) in economy {
                        let target = if inner == "fatigue" {
                            save.pig.get("economy").and_then(|v| v.get(inner))
                        } else {
                            save.owner.get("economy").and_then(|v| v.get(inner))
                        };
                        rows.push(json!({
                            "field": format!("economy.{inner}"),
                            "source": inner_value,
                            "target": target,
                            "status": if target == Some(inner_value) { "same" } else { "mapped" },
                        }));
                    }
                }
            }
            "fishing" => {
                if let Some(fishing) = value.as_object() {
                    for (inner, inner_value) in fishing {
                        let target = if inner == "bag" || inner == "seq" {
                            save.owner.get("fishing").and_then(|v| v.get(inner))
                        } else {
                            save.pig.get("fishing").and_then(|v| v.get(inner))
                        };
                        rows.push(json!({
                            "field": format!("fishing.{inner}"),
                            "source": inner_value,
                            "target": target,
                            "status": if target == Some(inner_value) { "same" } else { "mapped" },
                        }));
                    }
                }
            }
            _ => {
                let target = field(save, key);
                let status = match target {
                    None => "dropped",
                    Some(target) if target == value => "same",
                    Some(_) => "mapped",
                };
                let note = match (key.as_str(), status) {
                    ("coins", "mapped") => "v4 top-up or v10 medicine refund",
                    ("xp", "mapped") => "v8->v9 growth curve",
                    ("finalForm", _) => "renamed to form",
                    ("med1", "dropped") => "retired medicine refunded",
                    ("riskMinutes", "dropped") => "removed in v9->v10",
                    ("courses", "dropped") => "folded into lessons",
                    _ => "",
                };
                rows.push(json!({
                    "field": key,
                    "source": value,
                    "target": target,
                    "status": status,
                    "note": note,
                }));
            }
        }
    }
    rows
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    fs::write(
        path,
        serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let samples = PathBuf::from(args.next().unwrap_or_else(|| {
        "/zyx/agents/opencode/work/20261202-piggy-gpui/output/m4.3-migration/samples".into()
    }));
    let out = PathBuf::from(args.next().unwrap_or_else(|| {
        "/zyx/agents/opencode/work/20261202-piggy-gpui/output/m4.3-migration".into()
    }));
    let results = out.join("results");
    fs::create_dir_all(&results).map_err(|e| e.to_string())?;

    let mut names: Vec<PathBuf> = fs::read_dir(&samples)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    names.sort();

    let mut summary = Vec::new();
    for path in names {
        let id = path.file_stem().unwrap().to_string_lossy().to_string();
        let bytes = fs::read(&path).map_err(|e| e.to_string())?;
        let source_sha = sha(&bytes);
        let source: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        let root = out.join("run").join(&id);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        fs::write(root.join("state.json"), &bytes).map_err(|e| e.to_string())?;

        let store = SaveStore::new(&root);
        let attempt = store.import_legacy_file(NOW_MS);
        match attempt {
            Ok(save) => {
                let after_source = fs::read(root.join("state.json")).map_err(|e| e.to_string())?;
                let source_unchanged = sha(&after_source) == source_sha;

                let backups: Vec<PathBuf> = fs::read_dir(store.backup_dir())
                    .map_err(|e| e.to_string())?
                    .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                    .collect();
                let backup = backups.first().cloned();
                let backup_sha = backup
                    .as_ref()
                    .and_then(|path| fs::read(path).ok())
                    .map(|bytes| sha(&bytes));

                let native_path = store.native_path();
                let native_bytes = fs::read(&native_path).map_err(|e| e.to_string())?;
                let native_sha = sha(&native_bytes);
                let mut native_json: Value =
                    serde_json::from_slice(&native_bytes).map_err(|e| e.to_string())?;
                write_json(&results.join(format!("{id}.native.json")), &native_json)?;
                if let Some(map) = native_json
                    .get_mut("provenance")
                    .and_then(|value| value.get_mut("migrated_at"))
                {
                    *map = Value::String("<drill>".to_string());
                }
                write_json(
                    &results.join(format!("{id}.provenance.json")),
                    &native_json["provenance"],
                )?;

                let diff = diff_sample(&source, &save);
                write_json(
                    &results.join(format!("{id}.diff.json")),
                    &json!({"sample": id, "diff": diff}),
                )?;

                // Rollback drill: remove native, restore the pre-migration source
                // from the backup, prove byte equality, repeat for idempotence.
                fs::remove_file(&native_path).map_err(|e| e.to_string())?;
                let backup_path = backup.clone().unwrap();
                fs::copy(&backup_path, root.join("state.json")).map_err(|e| e.to_string())?;
                let rollback_once =
                    sha(&fs::read(root.join("state.json")).map_err(|e| e.to_string())?)
                        == source_sha;
                let rollback_idempotent = {
                    fs::copy(&backup_path, root.join("state.json")).map_err(|e| e.to_string())?;
                    sha(&fs::read(root.join("state.json")).map_err(|e| e.to_string())?)
                        == source_sha
                        && store.read_native().map_err(|e| e.to_string())?.is_none()
                };

                // Cloud copy drill: re-import, sync to the local cloud dir,
                // delete the native save, restore from the cloud copy.
                let save2 = store
                    .import_legacy_file(NOW_MS + 1)
                    .map_err(|e| e.to_string())?;
                let cloud = out.join("cloud").join(&id);
                let _ = fs::remove_dir_all(&cloud);
                piggy_core::save::transfer::sync_cloud(&root, &cloud, NOW_MS + 2)
                    .map_err(|e| format!("{e:?}"))?;
                let cloud_bytes =
                    fs::read(cloud.join("piggy.save.json")).map_err(|e| e.to_string())?;
                fs::remove_file(&native_path).map_err(|e| e.to_string())?;
                fs::write(root.join("piggy.save.json"), &cloud_bytes).map_err(|e| e.to_string())?;
                let restored = store
                    .read_native()
                    .map_err(|e| e.to_string())?
                    .ok_or("cloud restore produced no native save")?;
                let cloud_fields_equal = serde_json::to_value(&restored)
                    .map_err(|e| e.to_string())?
                    == serde_json::to_value(&save2).map_err(|e| e.to_string())?;

                let record = json!({
                    "sample": id,
                    "result": "migrated",
                    "legacy_version": save.provenance.legacy_version,
                    "migration_chain": save.provenance.migration_chain,
                    "source_sha256": source_sha,
                    "source_unchanged": source_unchanged,
                    "backup_sha256": backup_sha,
                    "backup_matches_source": backup_sha.as_deref() == Some(source_sha.as_str()),
                    "native_sha256": native_sha,
                    "rollback_byte_identical": rollback_once,
                    "rollback_idempotent": rollback_idempotent,
                    "cloud_sha256": sha(&cloud_bytes),
                    "cloud_restore_fields_equal": cloud_fields_equal,
                });
                write_json(&results.join(format!("{id}.json")), &record)?;
                summary.push(record);
            }
            Err(error) => {
                let after_source = fs::read(root.join("state.json")).map_err(|e| e.to_string())?;
                let record = json!({
                    "sample": id,
                    "result": "rejected",
                    "error": error.to_string(),
                    "source_sha256": source_sha,
                    "source_unchanged": sha(&after_source) == source_sha,
                    "native_created": store.native_path().exists(),
                });
                write_json(&results.join(format!("{id}.json")), &record)?;
                summary.push(record);
            }
        }
    }

    write_json(
        &out.join("drill-summary.json"),
        &json!({"generated_at_ms": NOW_MS, "samples": summary}),
    )?;
    println!("wrote {} results to {}", summary.len(), out.display());
    Ok(())
}
