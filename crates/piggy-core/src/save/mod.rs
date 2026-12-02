//! Save-file schema and legacy inspection for the native client.
//!
//! M0.3 starts with the envelope and safe inspection. Full v4..v15 migration
//! and domain mapping land in follow-up commits.

pub mod store;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Marker written to native save files.
pub const NATIVE_FORMAT: &str = "piggy-save";
/// Native schema version. Independent from legacy `version: 15`.
pub const NATIVE_SCHEMA_VERSION: u32 = 1;
/// Highest legacy save version this build knows how to inspect/import.
pub const LEGACY_MAX_VERSION: u16 = 15;

/// Metadata about where a native save came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// Legacy `state.json` version, if the save was imported.
    pub legacy_version: Option<u16>,
    /// SHA-256 of the legacy source bytes. Never the save path.
    pub source_sha256: Option<String>,
    /// ISO-8601 import timestamp.
    pub migrated_at: Option<String>,
    /// Applied migration steps, e.g. `v15->native-v1`.
    pub migration_chain: Vec<String>,
    /// Client version that produced this file.
    pub app_version: String,
}

impl Default for Provenance {
    fn default() -> Self {
        Self {
            legacy_version: None,
            source_sha256: None,
            migrated_at: None,
            migration_chain: Vec::new(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

/// Native save envelope. Domain bodies stay JSON for M0.3 and become typed in
/// M0.3/M1 as the corresponding panels are migrated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeSave {
    pub format: String,
    pub schema_version: u32,
    pub provenance: Provenance,
    pub owner: Value,
    pub pig: Value,
    pub extensions: Value,
    #[serde(default)]
    pub legacy_opaque: Value,
}

impl NativeSave {
    /// A valid empty native save with opaque body placeholders.
    pub fn empty() -> Self {
        Self {
            format: NATIVE_FORMAT.to_string(),
            schema_version: NATIVE_SCHEMA_VERSION,
            provenance: Provenance::default(),
            owner: Value::Object(Default::default()),
            pig: Value::Object(Default::default()),
            extensions: Value::Object(Default::default()),
            legacy_opaque: Value::Object(Default::default()),
        }
    }

    /// Reject unknown formats and future native schemas instead of silently
    /// downgrading them.
    pub fn validate(&self) -> Result<(), SaveError> {
        if self.format != NATIVE_FORMAT {
            return Err(SaveError::UnsupportedFormat(self.format.clone()));
        }
        if self.schema_version > NATIVE_SCHEMA_VERSION {
            return Err(SaveError::SchemaTooNew(self.schema_version));
        }
        Ok(())
    }
}

/// What safe inspection learned about a legacy `state.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyInspection {
    /// Numeric `version`, when present and a non-negative integer.
    pub version: Option<u16>,
    /// Whether the root object had a `version` key at all.
    pub has_version_field: bool,
    /// Number of top-level keys, useful for diagnostics.
    pub top_level_keys: usize,
}

/// Save-related failures. All variants are safe to surface to the caller.
#[derive(Debug, Error)]
pub enum SaveError {
    #[error("save is not valid JSON: {0}")]
    InvalidJson(#[from] serde_json::Error),
    #[error("save I/O failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("save root must be a JSON object")]
    NotObject,
    #[error("legacy save version {0} is newer than supported ({LEGACY_MAX_VERSION})")]
    LegacyTooNew(u64),
    #[error("legacy save version {0:?} is not supported yet; M0.3 currently imports v15")]
    UnsupportedLegacyVersion(Option<u16>),
    #[error("unsupported native save format: {0}")]
    UnsupportedFormat(String),
    #[error("native save schema version {0} is newer than supported ({NATIVE_SCHEMA_VERSION})")]
    SchemaTooNew(u32),
}

const OWNER_KEYS: &[&str] = &[
    "coins",
    "wallets",
    "inventory",
    "dress",
    "customSkins",
    "dex",
    "souvenirs",
    "achievements",
    "daily",
    "extensions",
    "extensionsRemoved",
    "extData",
];
const PIG_KEYS: &[&str] = &[
    "name",
    "bornAt",
    "hatched",
    "dead",
    "diedAt",
    "stage",
    "form",
    "skin",
    "bodyWeight",
    "ageMs",
    "timeScale",
    "ageForced",
    "xp",
    "weightG",
    "satiety",
    "happiness",
    "cleanliness",
    "health",
    "criticalDoctorVisits",
    "worn",
    "traits",
    "lessons",
    "interests",
    "illness",
    "activity",
    "outingStreak",
    "restMinutes",
    "lastFedAt",
    "lastActiveAt",
    "lastSeenAt",
    "settledUpTo",
    "cooldowns",
    "pendingSeq",
    "dialogue",
    "memories",
    "stats",
    "seed",
    "diary",
    "pomodoro",
    "isOfflineFeedEnabled",
    "personality",
    "catchphrase",
    "motto",
    "profileEdits",
    "birthday",
    "realWorkGrowth",
];

/// Import a legacy v15 flat save into the native envelope. Unknown data is
/// preserved under `legacy_opaque`; `pending` is intentionally not persisted.
pub fn import_legacy(bytes: &[u8]) -> Result<NativeSave, SaveError> {
    migrate_legacy(bytes, 0)
}

/// Apply the legacy v4..v15 structural migration steps, then split the
/// normalized v15 shape into the native envelope.
pub fn migrate_legacy(bytes: &[u8], _now_ms: i64) -> Result<NativeSave, SaveError> {
    let value: Value = serde_json::from_slice(bytes)?;
    let mut object = value.as_object().cloned().ok_or(SaveError::NotObject)?;
    let original = object.get("version").and_then(Value::as_u64).unwrap_or(7);
    if original > u64::from(LEGACY_MAX_VERSION) {
        return Err(SaveError::LegacyTooNew(original));
    }
    if original < 4 {
        return Err(SaveError::UnsupportedLegacyVersion(Some(original as u16)));
    }
    let mut version = original;
    let mut steps = Vec::new();

    // v5: initial coins moved from 60 to 500.
    if version < 5 {
        let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
        if coins < 500 {
            object.insert("coins".to_string(), Value::from(500));
        }
        steps.push("v4->v5".to_string());
        version = 5;
    }

    // v8: hatched became explicit; old saves inferred it from xp.
    if version < 8 {
        if !object.contains_key("hatched") {
            let xp = object.get("xp").and_then(Value::as_f64).unwrap_or(0.0);
            object.insert("hatched".to_string(), Value::Bool(xp > 0.0));
        }
        steps.push("v7->v8".to_string());
        version = 8;
    }

    // v9: elder was retired; growth now uses xp, but the legacy xp value is
    // preserved for the later domain migration.
    if version < 9 {
        if object.get("stage").and_then(Value::as_str) == Some("elder") {
            object.insert("stage".to_string(), Value::from("middle"));
        }
        object.remove("sex");
        steps.push("v8->v9".to_string());
        version = 9;
    }

    // v10: riskMinutes was replaced by outingStreak/restMinutes. We do not
    // invent counts; removing the retired field matches the old migration.
    if version < 10 {
        object.remove("riskMinutes");
        steps.push("v9->v10".to_string());
        version = 10;
    }

    // v11: courses were folded into lessons; unknown legacy fields stay in
    // legacy_opaque for the domain migration instead of being invented here.
    if version < 11 {
        steps.push("v10->v11".to_string());
        version = 11;
    }

    // v12: finalForm was renamed to form.
    if version < 12 {
        if let Some(form) = object.remove("finalForm") {
            object.entry("form".to_string()).or_insert(form);
        }
        steps.push("v11->v12".to_string());
        version = 12;
    }

    // v13: offline feeding became explicit and defaulted on.
    if version < 13 {
        object
            .entry("isOfflineFeedEnabled".to_string())
            .or_insert(Value::Bool(true));
        steps.push("v12->v13".to_string());
        version = 13;
    }

    // v14: critical doctor visits moved onto the pig.
    if version < 14 {
        object
            .entry("criticalDoctorVisits".to_string())
            .or_insert(Value::from(0));
        steps.push("v13->v14".to_string());
        version = 14;
    }

    // v15: dialogue.open gained optional scene/index; old saves get null.
    if version < 15 {
        if let Some(dialogue) = object.get_mut("dialogue").and_then(Value::as_object_mut)
            && let Some(open) = dialogue.get_mut("open").and_then(Value::as_object_mut)
        {
            open.entry("scene".to_string()).or_insert(Value::Null);
            open.entry("index".to_string()).or_insert(Value::Null);
        }
        steps.push("v14->v15".to_string());
        version = 15;
    }
    let _ = version;
    object.insert("version".to_string(), Value::from(15));
    Ok(import_v15_object(&object, original as u16, steps))
}

fn import_v15_object(
    object: &serde_json::Map<String, Value>,
    legacy_version: u16,
    mut steps: Vec<String>,
) -> NativeSave {
    let mut owner = serde_json::Map::new();
    let mut pig = serde_json::Map::new();
    let mut opaque = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "version" | "pending" => {}
            "economy" => split_economy(value, &mut owner, &mut pig, &mut opaque),
            "fishing" => split_fishing(value, &mut owner, &mut pig, &mut opaque),
            other if OWNER_KEYS.contains(&other) => {
                owner.insert(other.to_string(), value.clone());
            }
            other if PIG_KEYS.contains(&other) => {
                pig.insert(other.to_string(), value.clone());
            }
            other => {
                opaque.insert(other.to_string(), value.clone());
            }
        }
    }

    let mut save = NativeSave::empty();
    save.provenance.legacy_version = Some(legacy_version);
    steps.push("v15->native-v1".to_string());
    save.provenance.migration_chain = steps;
    save.owner = Value::Object(owner);
    save.pig = Value::Object(pig);
    save.legacy_opaque = Value::Object(opaque);
    save
}

fn split_economy(
    value: &Value,
    owner: &mut serde_json::Map<String, Value>,
    pig: &mut serde_json::Map<String, Value>,
    opaque: &mut serde_json::Map<String, Value>,
) {
    let Some(object) = value.as_object() else {
        opaque.insert("economy".to_string(), value.clone());
        return;
    };
    let mut owner_part = serde_json::Map::new();
    let mut pig_part = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "totals" | "days" => {
                owner_part.insert(key.clone(), value.clone());
            }
            "fatigue" => {
                pig_part.insert(key.clone(), value.clone());
            }
            other => {
                opaque.insert(format!("economy.{other}"), value.clone());
            }
        }
    }
    if !owner_part.is_empty() {
        owner.insert("economy".to_string(), Value::Object(owner_part));
    }
    if !pig_part.is_empty() {
        pig.insert("economy".to_string(), Value::Object(pig_part));
    }
}

fn split_fishing(
    value: &Value,
    owner: &mut serde_json::Map<String, Value>,
    pig: &mut serde_json::Map<String, Value>,
    opaque: &mut serde_json::Map<String, Value>,
) {
    let Some(object) = value.as_object() else {
        opaque.insert("fishing".to_string(), value.clone());
        return;
    };
    let mut owner_part = serde_json::Map::new();
    let mut pig_part = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "bag" | "seq" | "autoDay" | "autoTrips" | "rod" | "spots" | "automation" => {
                owner_part.insert(key.clone(), value.clone());
            }
            "pending" | "spot" => {
                pig_part.insert(key.clone(), value.clone());
            }
            other => {
                opaque.insert(format!("fishing.{other}"), value.clone());
            }
        }
    }
    if !owner_part.is_empty() {
        owner.insert("fishing".to_string(), Value::Object(owner_part));
    }
    if !pig_part.is_empty() {
        pig.insert("fishing".to_string(), Value::Object(pig_part));
    }
}

/// Parse just enough of a legacy save to decide whether it is safe to import.
/// Does not write files, does not migrate, and does not touch the source.
pub fn inspect_legacy(bytes: &[u8]) -> Result<LegacyInspection, SaveError> {
    let value: Value = serde_json::from_slice(bytes)?;
    let object = value.as_object().ok_or(SaveError::NotObject)?;
    let has_version_field = object.contains_key("version");
    let version = object
        .get("version")
        .and_then(Value::as_u64)
        .map(|raw| {
            if raw > u64::from(LEGACY_MAX_VERSION) {
                Err(SaveError::LegacyTooNew(raw))
            } else {
                Ok(raw as u16)
            }
        })
        .transpose()?;
    Ok(LegacyInspection {
        version,
        has_version_field,
        top_level_keys: object.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_native_save_roundtrips() {
        let save = NativeSave::empty();
        let json = serde_json::to_vec(&save).unwrap();
        let parsed: NativeSave = serde_json::from_slice(&json).unwrap();
        assert_eq!(parsed, save);
        parsed.validate().unwrap();
    }

    #[test]
    fn future_native_schema_is_rejected() {
        let mut save = NativeSave::empty();
        save.schema_version = NATIVE_SCHEMA_VERSION + 1;
        assert!(matches!(save.validate(), Err(SaveError::SchemaTooNew(_))));
    }

    #[test]
    fn unknown_native_format_is_rejected() {
        let mut save = NativeSave::empty();
        save.format = "not-piggy".into();
        assert!(matches!(
            save.validate(),
            Err(SaveError::UnsupportedFormat(_))
        ));
    }

    #[test]
    fn inspects_v15() {
        let info =
            inspect_legacy("{\"version\":15,\"name\":\"猪猪\",\"coins\":500}".as_bytes()).unwrap();
        assert_eq!(info.version, Some(15));
        assert!(info.has_version_field);
        assert_eq!(info.top_level_keys, 3);
    }

    #[test]
    fn treats_missing_version_as_unknown() {
        let info = inspect_legacy("{\"name\":\"猪猪\"}".as_bytes()).unwrap();
        assert_eq!(info.version, None);
        assert!(!info.has_version_field);
    }

    #[test]
    fn rejects_non_object_roots() {
        for bytes in [b"[]".as_slice(), b"null".as_slice(), b"42".as_slice()] {
            assert!(matches!(inspect_legacy(bytes), Err(SaveError::NotObject)));
        }
    }

    #[test]
    fn rejects_future_legacy_version() {
        assert!(matches!(
            inspect_legacy(br#"{"version":16}"#),
            Err(SaveError::LegacyTooNew(16))
        ));
    }

    #[test]
    fn imports_v15_and_splits_owner_pig_opaque() {
        let raw = r#"{
            "version":15,
            "name":"猪猪",
            "coins":500,
            "inventory":{"apple":2},
            "pending":[{"id":1}],
            "economy":{"totals":{"work":{"in":1,"out":0}},"days":[],"fatigue":0.25,"future":42},
            "fishing":{"bag":[],"seq":3,"pending":null,"spot":"pond","futureFish":7},
            "futureTopLevel":{"hello":"world"}
        }"#;
        let save = import_legacy(raw.as_bytes()).unwrap();
        save.validate().unwrap();
        assert_eq!(save.provenance.legacy_version, Some(15));
        assert_eq!(save.owner["coins"], 500);
        assert_eq!(save.owner["inventory"]["apple"], 2);
        assert_eq!(save.owner["economy"]["totals"]["work"]["in"], 1);
        assert_eq!(save.owner["fishing"]["seq"], 3);
        assert_eq!(save.pig["name"], "猪猪");
        assert_eq!(save.pig["economy"]["fatigue"], 0.25);
        assert_eq!(save.pig["fishing"]["spot"], "pond");
        assert_eq!(save.legacy_opaque["futureTopLevel"]["hello"], "world");
        assert_eq!(save.legacy_opaque["economy.future"], 42);
        assert_eq!(save.legacy_opaque["fishing.futureFish"], 7);
        assert!(save.legacy_opaque.get("pending").is_none());
    }

    #[test]
    fn imports_v4_structural_chain() {
        let save = import_legacy(
            br#"{"version":4,"name":"pig","coins":60,"xp":10,"stage":"elder","finalForm":"crown","riskMinutes":3,"dialogue":{"open":{}}}"#,
        )
        .unwrap();
        assert_eq!(save.provenance.legacy_version, Some(4));
        assert_eq!(save.owner["coins"], 500);
        assert_eq!(save.pig["hatched"], true);
        assert_eq!(save.pig["stage"], "middle");
        assert_eq!(save.pig["form"], "crown");
        assert_eq!(save.pig["isOfflineFeedEnabled"], true);
        assert_eq!(save.pig["criticalDoctorVisits"], 0);
        assert_eq!(save.pig["dialogue"]["open"]["scene"], Value::Null);
        assert!(save.legacy_opaque.get("riskMinutes").is_none());
        assert!(
            save.provenance
                .migration_chain
                .contains(&"v4->v5".to_string())
        );
        assert!(
            save.provenance
                .migration_chain
                .contains(&"v15->native-v1".to_string())
        );
    }

    #[test]
    fn rejects_pre_v4_and_defaults_missing_version_to_v7() {
        assert!(matches!(
            import_legacy(br#"{"version":3}"#),
            Err(SaveError::UnsupportedLegacyVersion(Some(3)))
        ));
        let save = import_legacy(br#"{"name":"pig"}"#).unwrap();
        assert_eq!(save.provenance.legacy_version, Some(7));
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(matches!(
            inspect_legacy(b"{"),
            Err(SaveError::InvalidJson(_))
        ));
    }
}
