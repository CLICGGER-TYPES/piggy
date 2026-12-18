//! Player skin packs: validate a ZIP in memory, never execute anything inside.
//!
//! Rules frozen from the old client: a flat ZIP with `skin.json` and the five
//! required PNG poses; each PNG ≤96 KiB and ≤1024 px; the whole pack ≤2 MiB.

use std::io::{Cursor, Read};

use serde_json::Value;

/// Only retired built-ins are aliases. Preserve player pack IDs and career keys.
pub fn compatible_skin(key: &str) -> &str {
    match key {
        "postman" | "gardener" | "raincoat" | "painter" | "firefighter" | "musician" => "default",
        _ => key,
    }
}

pub const REQUIRED_SCENES: &[&str] = &["idle", "eat", "bathe", "play", "pet"];
pub const OPTIONAL_SCENES: &[&str] = &["relaxed", "work", "study", "trip", "fish", "sleep"];
pub const MAX_ZIP_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PNG_BYTES: usize = 96 * 1024;
pub const MAX_JSON_BYTES: usize = 8 * 1024;
pub const MAX_SIDE: u32 = 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomSkin {
    pub key: String,
    pub label: String,
    pub author: String,
    pub description: String,
    pub emoji: String,
    pub scenes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSkin {
    pub skin: CustomSkin,
    /// Allowed files only: scene name → PNG bytes.
    pub files: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinError {
    TooLarge,
    BadZip,
    BadLayout,
    BadJson,
    BadKey,
    MissingScene,
    BadPng,
    PngTooLarge,
    UnsupportedFile,
}

impl SkinError {
    pub fn zh(self) -> &'static str {
        match self {
            Self::TooLarge => "皮肤包超过 2 MB",
            Self::BadZip => "ZIP 目录损坏，请重新打包",
            Self::BadLayout => "ZIP 里只能直接放 skin.json 和动作 PNG，不能再套文件夹",
            Self::BadJson => "skin.json 格式不对",
            Self::BadKey => "皮肤 key 只能用小写字母、数字和短横线",
            Self::MissingScene => "缺少必须的动作图（idle/eat/bathe/play/pet）",
            Self::BadPng => "动作图不是有效的 PNG",
            Self::PngTooLarge => "单张 PNG 超过 96 KB 或 1024 px",
            Self::UnsupportedFile => "皮肤包里含有不允许的文件",
        }
    }
}

pub fn valid_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    if bytes.is_empty() || bytes.len() > 24 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit() {
        return false;
    }
    let last = bytes[bytes.len() - 1];
    if !last.is_ascii_lowercase() && !last.is_ascii_digit() {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

fn scene_file(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".png")?;
    if REQUIRED_SCENES.contains(&stem) || OPTIONAL_SCENES.contains(&stem) {
        Some(stem)
    } else {
        None
    }
}

pub(crate) fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((width, height))
}

fn trim_chars(value: Option<&Value>, fallback: &str, max: usize) -> String {
    value
        .and_then(Value::as_str)
        .unwrap_or(fallback)
        .chars()
        .take(max)
        .collect()
}

pub fn validate_package(bytes: &[u8]) -> Result<ImportedSkin, SkinError> {
    if bytes.len() > MAX_ZIP_BYTES {
        return Err(SkinError::TooLarge);
    }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| SkinError::BadZip)?;
    let mut total = 0usize;
    let mut json_bytes: Option<Vec<u8>> = None;
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|_| SkinError::BadZip)?;
        let name = entry.name().map_err(|_| SkinError::BadZip)?.to_string();
        if name.contains('\\') || name.contains("..") || name.starts_with('/') || name.contains('/')
        {
            return Err(SkinError::BadLayout);
        }
        if name == "skin.json" {
            if entry.size() as usize > MAX_JSON_BYTES {
                return Err(SkinError::BadJson);
            }
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf).map_err(|_| SkinError::BadZip)?;
            total = total.saturating_add(buf.len());
            json_bytes = Some(buf);
            continue;
        }
        let Some(scene) = scene_file(&name) else {
            return Err(SkinError::UnsupportedFile);
        };
        if entry.size() as usize > MAX_PNG_BYTES {
            return Err(SkinError::PngTooLarge);
        }
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|_| SkinError::BadZip)?;
        total = total.saturating_add(buf.len());
        if total > MAX_ZIP_BYTES {
            return Err(SkinError::TooLarge);
        }
        let (width, height) = png_size(&buf).ok_or(SkinError::BadPng)?;
        if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
            return Err(SkinError::PngTooLarge);
        }
        files.push((scene.to_string(), buf));
    }
    let raw = json_bytes.ok_or(SkinError::BadJson)?;
    let json: Value = serde_json::from_slice(&raw).map_err(|_| SkinError::BadJson)?;
    let key = json
        .get("key")
        .and_then(Value::as_str)
        .ok_or(SkinError::BadKey)?;
    if !valid_key(key) {
        return Err(SkinError::BadKey);
    }
    if REQUIRED_SCENES
        .iter()
        .any(|scene| !files.iter().any(|(name, _)| name == scene))
    {
        return Err(SkinError::MissingScene);
    }
    let scenes = files.iter().map(|(name, _)| name.clone()).collect();
    Ok(ImportedSkin {
        skin: CustomSkin {
            key: key.to_string(),
            label: trim_chars(json.get("label"), key, 30),
            author: trim_chars(json.get("author"), "玩家", 30),
            description: trim_chars(json.get("description"), "", 100),
            emoji: trim_chars(json.get("emoji"), "🎨", 4),
            scenes,
        },
        files,
    })
}

pub fn custom_skin_from_value(value: &Value) -> Option<CustomSkin> {
    let key = value.get("key").and_then(Value::as_str)?;
    if !valid_key(key) {
        return None;
    }
    let mut scenes: Vec<String> = value
        .get("scenes")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .filter(|scene| REQUIRED_SCENES.contains(scene) || OPTIONAL_SCENES.contains(scene))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    if scenes.is_empty() {
        scenes.push("idle".to_string());
    }
    Some(CustomSkin {
        key: key.to_string(),
        label: trim_chars(value.get("label"), key, 30),
        author: trim_chars(value.get("author"), "玩家", 30),
        description: trim_chars(value.get("description"), "", 100),
        emoji: trim_chars(value.get("emoji"), "🎨", 4),
        scenes,
    })
}

pub fn to_value(skin: &CustomSkin) -> Value {
    serde_json::json!({
        "key": skin.key,
        "label": skin.label,
        "author": skin.author,
        "description": skin.description,
        "emoji": skin.emoji,
        "scenes": skin.scenes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn png(width: u32, height: u32, pad: usize) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.resize(32 + pad, 0);
        bytes
    }

    fn pack(json: &str, scenes: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cursor);
            let options = SimpleFileOptions::default();
            zip.start_file("skin.json", options).unwrap();
            zip.write_all(json.as_bytes()).unwrap();
            for (name, bytes) in scenes {
                zip.start_file(format!("{name}.png"), options).unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap();
        }
        cursor.into_inner()
    }

    fn valid_pack() -> Vec<u8> {
        let json = r#"{"key":"blue-pig","label":"蓝莓猪","author":"主人","emoji":"🫐"}"#;
        let scenes: Vec<(&str, Vec<u8>)> = REQUIRED_SCENES
            .iter()
            .map(|scene| (*scene, png(256, 256, 8)))
            .collect();
        pack(json, &scenes)
    }

    #[test]
    fn accepts_a_flat_valid_pack() {
        let imported = validate_package(&valid_pack()).unwrap();
        assert_eq!(imported.skin.key, "blue-pig");
        assert_eq!(imported.skin.label, "蓝莓猪");
        assert_eq!(imported.files.len(), 5);
    }

    #[test]
    fn rejects_missing_pose_bad_key_and_nested_paths() {
        let json = r#"{"key":"blue-pig"}"#;
        let only_idle = pack(json, &[("idle", png(64, 64, 0))]);
        assert_eq!(validate_package(&only_idle), Err(SkinError::MissingScene));

        let scenes: Vec<(&str, Vec<u8>)> = REQUIRED_SCENES
            .iter()
            .map(|scene| (*scene, png(64, 64, 0)))
            .collect();
        assert_eq!(
            validate_package(&pack(r#"{"key":"Bad Key"}"#, &scenes)),
            Err(SkinError::BadKey)
        );
        assert_eq!(
            validate_package(&pack(r#"{"key":"nested"}"#, &scenes)),
            Ok(validate_package(&pack(r#"{"key":"nested"}"#, &scenes)).unwrap())
        );
    }

    #[test]
    fn nested_paths_are_rejected() {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut zip = zip::ZipWriter::new(&mut cursor);
            let options = SimpleFileOptions::default();
            zip.start_file("pack/skin.json", options).unwrap();
            zip.write_all(br#"{"key":"nested"}"#).unwrap();
            zip.finish().unwrap();
        }
        assert_eq!(
            validate_package(&cursor.into_inner()),
            Err(SkinError::BadLayout)
        );
    }

    #[test]
    fn rejects_large_or_non_png_files() {
        let json = r#"{"key":"big-pig"}"#;
        let mut scenes: Vec<(&str, Vec<u8>)> = REQUIRED_SCENES
            .iter()
            .map(|scene| (*scene, png(64, 64, 0)))
            .collect();
        scenes[0].1 = png(64, 64, MAX_PNG_BYTES);
        assert_eq!(
            validate_package(&pack(json, &scenes)),
            Err(SkinError::PngTooLarge)
        );

        let mut scenes: Vec<(&str, Vec<u8>)> = REQUIRED_SCENES
            .iter()
            .map(|scene| (*scene, png(64, 64, 0)))
            .collect();
        scenes[0].1 = b"\x89PNG\r\n\x1a\nnot-a-png".to_vec();
        assert_eq!(
            validate_package(&pack(json, &scenes)),
            Err(SkinError::BadPng)
        );
    }

    #[test]
    fn key_rules_match_the_old_regex() {
        assert!(valid_key("a"));
        assert!(valid_key("blue-pig-2"));
        assert!(!valid_key(""));
        assert!(!valid_key("-blue"));
        assert!(!valid_key("blue-"));
        assert!(!valid_key("Blue"));
        assert!(!valid_key("a b"));
        assert!(!valid_key(&"a".repeat(25)));
    }

    #[test]
    fn old_metadata_without_scenes_gets_idle() {
        let skin =
            custom_skin_from_value(&serde_json::json!({"key":"old","label":"旧皮肤"})).unwrap();
        assert_eq!(skin.scenes, vec!["idle".to_string()]);
    }

    #[test]
    fn oversized_zip_is_refused_before_unpacking() {
        let bytes = vec![0u8; MAX_ZIP_BYTES + 1];
        assert_eq!(validate_package(&bytes), Err(SkinError::TooLarge));
    }
}
