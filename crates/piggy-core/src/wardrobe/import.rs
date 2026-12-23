//! Install a local pack. ZIP names are lookup keys only, never disk paths.
use super::*;
use std::io::{Read, Write};

pub const MAX_WARDROBE_ZIP_BYTES: usize = 8 * 1024 * 1024;
const INVALID: &str = "穿搭包目录或文件无效";
const MANIFEST: &str = "穿搭清单无效，请使用第 1 版、256×256 画布";
const CONFLICT: &str = "穿搭 ID 重复，无法覆盖已有单品或套装";
const WRITE: &str = "无法写入穿搭包目录";
const SIZE: &str = "穿搭包文件过多或过大";

type Files = BTreeMap<String, Vec<u8>>;

fn valid_path(name: &str) -> bool {
    name.len() <= 512
        && safe_relative(name)
        && !name.contains(['\\', ':'])
        && !name.chars().any(char::is_control)
        && name.split('/').all(|p| !matches!(p, "" | "." | ".."))
}

fn unpack(bytes: &[u8]) -> Result<Option<Files>, &'static str> {
    if bytes.len() > MAX_WARDROBE_ZIP_BYTES {
        return Err(SIZE);
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "ZIP 文件损坏")?;
    if zip.index_for_name("manifest.json").is_none() {
        return Ok(None);
    }
    if zip.len() > 256 {
        return Err(SIZE);
    }
    let mut files = Files::new();
    let mut remaining = 16 * 1024 * 1024;
    for i in 0..zip.len() {
        let entry = zip.by_index(i).map_err(|_| INVALID)?;
        let name = entry.name().map_err(|_| INVALID)?.into_owned();
        if entry.is_symlink() || !valid_path(name.strip_suffix('/').unwrap_or(&name)) {
            return Err(INVALID);
        }
        if entry.is_dir() {
            continue;
        }
        let limit = if name == "manifest.json" {
            1_048_576
        } else if name.ends_with(".png") {
            2_097_152
        } else {
            return Err(INVALID);
        };
        let size = entry.size();
        if size > limit || size > remaining {
            return Err(SIZE);
        }
        remaining -= size;
        let mut data = Vec::new();
        entry
            .take(size + 1)
            .read_to_end(&mut data)
            .map_err(|_| INVALID)?;
        if data.len() as u64 != size || files.insert(name, data).is_some() {
            return Err(INVALID);
        }
    }
    Ok(Some(files))
}

fn valid_meta(id: &str, label: &str, theme: &str) -> bool {
    !id.trim().is_empty()
        && id.len() <= 96
        && !id.chars().any(char::is_control)
        && !label.trim().is_empty()
        && label.len() <= 128
        && theme.len() <= 96
}

fn prepare(catalog: &WardrobeCatalog, files: &mut Files) -> Result<WardrobeManifest, &'static str> {
    let raw = files.remove("manifest.json").ok_or(MANIFEST)?;
    let mut pack: WardrobeManifest = serde_json::from_slice(&raw).map_err(|_| MANIFEST)?;
    if pack.version != 1
        || pack.canvas != [256, 256]
        || pack.parts.is_empty()
        || pack.parts.len() > 128
        || pack.presets.len() > 128
    {
        return Err(MANIFEST);
    }
    let mut ids: BTreeSet<_> = catalog
        .parts
        .keys()
        .cloned()
        .chain(catalog.presets.iter().map(|p| p.id.clone()))
        .collect();
    let mut assets = BTreeSet::new();
    for p in &mut pack.parts {
        if !valid_meta(&p.id, &p.label, &p.theme) {
            return Err(MANIFEST);
        }
        if !ids.insert(p.id.clone()) {
            return Err(CONFLICT);
        }
        // Imported pieces are locally wearable and cannot enter the shop or prize pool.
        p.source = WardrobeSource::Free;
        p.price = 0;
        for name in std::iter::once(&p.asset).chain(&p.blink_asset) {
            if !files.contains_key(name) {
                return Err("穿搭包缺少清单指定的 PNG");
            }
            assets.insert(name);
        }
    }
    if assets.len() != files.len() {
        return Err(INVALID);
    }
    for preset in &pack.presets {
        if !ids.insert(preset.id.clone()) {
            return Err(CONFLICT);
        }
        if !valid_meta(&preset.id, &preset.label, &preset.theme)
            || !preset.slots.contains_key(&WardrobeSlot::Base)
            || !preset.slots.iter().all(|(slot, id)| {
                pack.parts.iter().any(|p| p.slot == *slot && p.id == *id)
                    || catalog
                        .parts
                        .get(id)
                        .is_some_and(|p| p.slot == *slot && p.source == WardrobeSource::Free)
            })
        {
            return Err(MANIFEST);
        }
    }
    let mut names = BTreeMap::new();
    for (i, (name, bytes)) in std::mem::take(files).into_iter().enumerate() {
        decode_rgba(&bytes).ok_or("穿搭图片必须是 256×256 的有效 PNG")?;
        let local = format!("part-{i}.png");
        names.insert(name, local.clone());
        files.insert(local, bytes);
    }
    for p in &mut pack.parts {
        p.asset = names[&p.asset].clone();
        p.blink_asset = p.blink_asset.as_ref().map(|name| names[name].clone());
    }
    Ok(pack)
}

/// Returns None for legacy skin archives, or the number of newly installed pieces.
/// Publish the manifest last so no reader can load a partially written pack.
pub fn import_wardrobe_zip(root: &Path, bytes: &[u8]) -> Result<Option<usize>, &'static str> {
    let Some(mut files) = unpack(bytes)? else {
        return Ok(None);
    };
    let packs = root.join("wardrobe-packs");
    if packs.is_symlink() || root.is_symlink() {
        return Err(WRITE);
    }
    if load_official_wardrobe_catalog().parts.is_empty() {
        return Err("未找到官方穿搭清单，无法核对单品 ID");
    }
    let pack = prepare(&load_wardrobe_catalog(root), &mut files)?;
    let json = serde_json::to_vec(&pack).map_err(|_| MANIFEST)?;
    if json.len() > 1_048_576 {
        return Err(SIZE);
    }
    fs::create_dir_all(&packs).map_err(|_| WRITE)?;
    let id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| WRITE)?
        .as_nanos();
    let dir = packs.join(format!("pack-{id}"));
    fs::create_dir(&dir).map_err(|_| WRITE)?;
    for (name, data) in files.into_iter().chain([("manifest.json".into(), json)]) {
        if fs::File::create_new(dir.join(name))
            .and_then(|mut f| f.write_all(&data))
            .is_err()
        {
            let _ = fs::remove_dir_all(&dir);
            return Err(WRITE);
        }
    }
    Ok(Some(pack.parts.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zip::write::SimpleFileOptions;

    const PNG: &[u8] = include_bytes!("../../../../assets/wardrobe/head/beret-idle.png");

    fn zip_bytes(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, bytes) in entries {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn pack(id: &str, base: &str, path: &str, image: &[u8]) -> Vec<u8> {
        let json = serde_json::json!({
            "version": 1, "canvas": [256,256],
            "parts": [{"id": id, "slot": "Head", "label": "帽", "asset": path,
                       "source": "Extension", "price": 40}],
            "presets": [{"id": "local-set", "label": "一套",
                         "slots": {"Head": id, "Base": base}}]
        });
        zip_bytes(&[
            ("manifest.json", json.to_string().as_bytes()),
            (path, image),
        ])
    }

    #[test]
    fn import_then_reload_and_compose_without_unlocking_official_parts() {
        let root = std::env::temp_dir().join(format!("piggy-zip-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let bytes = pack("local-hat", "peach", "head/hat.png", PNG);
        assert_eq!(import_wardrobe_zip(&root, &bytes), Ok(Some(1)));
        assert_eq!(import_wardrobe_zip(&root, &bytes), Err(CONFLICT));
        let catalog = load_wardrobe_catalog(&root);
        let preset = catalog
            .presets
            .iter()
            .find(|p| p.id == "local-set")
            .unwrap();
        let mut state = WardrobeState {
            equipped: preset.slots.clone(),
            ..Default::default()
        };
        catalog.unlock_free_parts(&mut state);
        assert!(catalog.can_wear(&state));
        assert_eq!(catalog.parts["local-hat"].price, 0);
        assert!(!state.unlocked_parts.contains("chef_hat"));
        assert!(!state.unlocked_parts.contains("charcoal"));
        assert!(
            WardrobeComposer::new(1)
                .compose(&catalog, &state.equipped, true)
                .is_some()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn legacy_passthrough_and_rejected_archives_leave_no_pack() {
        let root = std::env::temp_dir().join(format!("piggy-invalid-zip-{}", std::process::id()));
        let skin = zip_bytes(&[("skin.json", b"{}")]);
        assert_eq!(import_wardrobe_zip(&root, &skin), Ok(None));
        for bytes in [
            pack("chef_hat", "peach", "file.png", PNG),
            pack("charcoal", "peach", "file.png", PNG),
            pack("local-hat", "charcoal", "file.png", PNG),
            pack("local-hat", "peach", "../file.png", PNG),
            pack("local-hat", "peach", "file.png", b"not png"),
            pack("local-hat", "peach", "file.png", &vec![0; 2_097_153]),
        ] {
            assert!(import_wardrobe_zip(&root, &bytes).is_err());
        }
        assert!(!root.exists());
    }
}
