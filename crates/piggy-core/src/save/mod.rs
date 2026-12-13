//! Save-file schema and legacy inspection for the native client.
//!
//! M0.3 starts with the envelope and safe inspection. Full v4..v15 migration
//! and domain mapping land in follow-up commits.

pub mod store;
pub mod transfer;

pub use store::SaveStore;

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
            app_version: crate::VERSION.to_string(),
        }
    }
}

/// Presentation of the timer below the desktop pet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressBarStyle {
    #[default]
    Both,
    TimeOnly,
    BarOnly,
}

/// Percentages are shared by save decoding, settings and desktop rendering.
pub const PANEL_SCALE: std::ops::RangeInclusive<u8> = 70..=220;
pub const BUBBLE_SCALE: std::ops::RangeInclusive<u8> = 70..=220;
pub const PET_SCALE: std::ops::RangeInclusive<u8> = 50..=250;
pub const VOLUME: std::ops::RangeInclusive<u8> = 0..=100;
pub const ANIMATION: std::ops::RangeInclusive<u8> = 0..=150;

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
    #[serde(default = "default_enabled")]
    pub always_on_top: bool,
    #[serde(default = "default_enabled")]
    pub sfx_on: bool,
    #[serde(default = "default_enabled")]
    pub voice_on: bool,
    #[serde(default)]
    pub progress_bar_style: ProgressBarStyle,
    #[serde(default = "default_enabled")]
    pub work_events_on: bool,
    #[serde(default)]
    pub legacy_opaque: Value,
}

fn default_enabled() -> bool {
    true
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
            always_on_top: default_enabled(),
            sfx_on: true,
            voice_on: true,
            progress_bar_style: ProgressBarStyle::Both,
            work_events_on: true,
            extensions: Value::Object(Default::default()),
            legacy_opaque: Value::Object(Default::default()),
        }
    }

    /// Preserve the legacy pig.soundOn key as the single master switch.
    pub fn sound_on(&self) -> bool {
        self.pig["soundOn"].as_bool().unwrap_or(true)
    }

    pub fn percent(&self, key: &str, bounds: std::ops::RangeInclusive<u8>, default: u8) -> u8 {
        self.pig[key]
            .as_f64()
            .unwrap_or(f64::from(default))
            .round()
            .clamp(f64::from(*bounds.start()), f64::from(*bounds.end())) as u8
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
    #[error("legacy field {field} has the wrong type; expected {expected}")]
    InvalidField {
        field: &'static str,
        expected: &'static str,
    },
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
    "sex",
    "gender",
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

const V11_SUBJECT_OF: &[(&str, &str)] = &[
    ("literacy", "chinese"),
    ("chinese", "chinese"),
    ("english", "chinese"),
    ("history", "chinese"),
    ("philosophy", "chinese"),
    ("mathematics", "mathematics"),
    ("science", "mathematics"),
    ("physics", "mathematics"),
    ("chemistry", "mathematics"),
    ("biology", "mathematics"),
    ("it", "mathematics"),
    ("economics", "mathematics"),
    ("go", "mathematics"),
    ("politics", "politics"),
    ("geography", "politics"),
    ("sing", "music"),
    ("piano", "music"),
    ("doodle", "art"),
    ("painting", "art"),
    ("art", "art"),
    ("pe", "pe"),
    ("football", "pe"),
    ("engineering", "labour"),
];
const V11_OLD_JOB_PAY: &[(&str, i64)] = &[
    ("odd", 30),
    ("dish", 70),
    ("site", 260),
    ("foreman", 700),
    ("street", 200),
    ("tutor", 480),
    ("office", 900),
    ("manager", 2200),
    ("researcher", 4000),
];
const V10_REFUND: &[(&str, i64)] = &[("med1", 30), ("med2", 70), ("med3", 140), ("med4", 260)];

fn v8_level_floor(level: i64) -> i64 {
    if level <= 1 {
        0
    } else {
        20 * level * (level - 1)
    }
}

fn v9_level_floor(level: i64) -> i64 {
    if level <= 1 { 0 } else { 122 * level * level }
}

fn level_on_curve(xp: i64, floor: fn(i64) -> i64, cap: i64) -> i64 {
    let mut level = 1;
    while level < cap && xp >= floor(level + 1) {
        level += 1;
    }
    level
}

/// Carry an old v8 xp total onto the v9 growth curve: same level, same
/// fraction of the way to the next level.
fn growth_from_v8_xp(xp: f64) -> i64 {
    let value = if xp.is_finite() && xp > 0.0 { xp } else { 0.0 };
    let level = level_on_curve(value as i64, v8_level_floor, 999);
    if level >= 60 {
        return v9_level_floor(60);
    }
    let floor = v8_level_floor(level);
    let fraction =
        ((value - floor as f64) / (v8_level_floor(level + 1) - floor).max(1) as f64).min(1.0);
    let next_floor = v9_level_floor(level + 1);
    (v9_level_floor(level) as f64 + fraction * (next_floor - v9_level_floor(level)) as f64).round()
        as i64
}

fn subject_of(old: &str) -> Option<&'static str> {
    V11_SUBJECT_OF
        .iter()
        .find(|(key, _)| *key == old)
        .map(|(_, subject)| *subject)
}

fn old_job_pay(key: &str) -> Option<i64> {
    V11_OLD_JOB_PAY
        .iter()
        .find(|(job, _)| *job == key)
        .map(|(_, pay)| *pay)
}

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
    validate_legacy_fields(&object, original)?;
    let mut version = original;
    let mut steps = Vec::new();

    // v5: starting coins moved from 60 to 500; the top-up is applied after
    // the v10 medicine refund, matching the old on-disk-version check.
    if version < 5 {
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

    // v9: xp moves onto the v9 growth curve (same level and progress), stage
    // is derived from growth, and the retired elder stage becomes middle.
    if version < 9 {
        let xp = object.get("xp").and_then(Value::as_f64).unwrap_or(0.0);
        let growth = growth_from_v8_xp(xp);
        object.insert("xp".to_string(), Value::from(growth));
        let hatched = object
            .get("hatched")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let dead = object.get("dead").and_then(Value::as_bool).unwrap_or(false);
        if hatched && !dead {
            let level = level_on_curve(growth, v9_level_floor, 60);
            let stage = if level >= 40 {
                "middle"
            } else if level >= 10 {
                "young"
            } else {
                "piglet"
            };
            object.insert("stage".to_string(), Value::from(stage));
        } else if object.get("stage").and_then(Value::as_str) == Some("elder") {
            object.insert("stage".to_string(), Value::from("middle"));
        }
        steps.push("v8->v9".to_string());
        version = 9;
    }

    // v10: refund the four retired generic medicines, drop riskMinutes, and
    // seed the new outing/rest counters.
    if version < 10 {
        let mut refund = 0;
        if let Some(inventory) = object.get_mut("inventory").and_then(Value::as_object_mut) {
            for &(key, price) in V10_REFUND {
                if let Some(value) = inventory.get(key).and_then(Value::as_f64) {
                    let count = value.max(0.0).floor() as i64;
                    refund += count * price;
                    inventory.remove(key);
                }
            }
        }
        if refund > 0 {
            let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
            object.insert("coins".to_string(), Value::from(coins + refund));
        }
        object.remove("riskMinutes");
        object
            .entry("outingStreak".to_string())
            .or_insert(Value::from(0));
        object
            .entry("restMinutes".to_string())
            .or_insert(Value::from(0));
        steps.push("v9->v10".to_string());
        version = 10;
    }

    // v11: fold the old 23 courses into the nine QQ Pet subjects; remap a
    // study activity and freeze old job pay for a shift still in progress.
    if version < 11 {
        let mut lessons = object
            .remove("lessons")
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default();
        if let Some(courses) = object
            .remove("courses")
            .and_then(|value| value.as_object().cloned())
        {
            for (old, count) in courses {
                let Some(into) = subject_of(&old) else {
                    continue;
                };
                let count = count.as_f64().unwrap_or(0.0).max(0.0).floor() as i64;
                if count <= 0 {
                    continue;
                }
                let current = lessons.get(into).and_then(Value::as_i64).unwrap_or(0);
                lessons.insert(into.to_string(), Value::from(current + count));
            }
        }
        object.insert("lessons".to_string(), Value::Object(lessons));
        object.remove("coursesByStage");
        object.remove("lessonsByStage");
        if let Some(activity) = object.get_mut("activity").and_then(Value::as_object_mut) {
            match activity.get("kind").and_then(Value::as_str) {
                Some("study") => {
                    if let Some(key) = activity.get("key").and_then(Value::as_str)
                        && let Some(into) = subject_of(key)
                    {
                        activity.insert("key".to_string(), Value::from(into));
                    }
                    activity.remove("stage");
                }
                Some("work") => {
                    if let Some(key) = activity.get("key").and_then(Value::as_str)
                        && let Some(pay) = old_job_pay(key)
                    {
                        let started = activity
                            .get("startedAt")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0);
                        let ends = activity
                            .get("endsAt")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0);
                        let minutes = ((ends - started) / 60_000.0).round().max(0.0) as i64;
                        activity.insert("legacyCoins".to_string(), Value::from(pay));
                        activity.insert("minutes".to_string(), Value::from(minutes));
                    }
                }
                _ => {}
            }
        }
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
            let scene = open
                .get("scene")
                .and_then(Value::as_str)
                .map(|value| Value::from(value.to_string()))
                .unwrap_or(Value::Null);
            let index = open
                .get("index")
                .and_then(Value::as_i64)
                .filter(|value| *value >= 0)
                .map(Value::from)
                .unwrap_or(Value::Null);
            open.insert("scene".to_string(), scene);
            open.insert("index".to_string(), index);
        }
        steps.push("v14->v15".to_string());
        version = 15;
    }

    let _ = version;
    if original < 5 {
        let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
        if (0..500).contains(&coins) {
            object.insert("coins".to_string(), Value::from(500));
        }
    }
    object.insert("version".to_string(), Value::from(15));
    Ok(import_v15_object(&object, original as u16, steps))
}

/// Reject shapes that the old UI would have written with a different type.
/// Missing optional fields keep their historical defaults, but a present field
/// must have the expected JSON type; v15 must also carry a usable pig name.
fn validate_legacy_fields(
    object: &serde_json::Map<String, Value>,
    version: u64,
) -> Result<(), SaveError> {
    fn expect(
        object: &serde_json::Map<String, Value>,
        field: &'static str,
        ok: impl Fn(&Value) -> bool,
        expected: &'static str,
    ) -> Result<(), SaveError> {
        if let Some(value) = object.get(field)
            && !ok(value)
        {
            return Err(SaveError::InvalidField { field, expected });
        }
        Ok(())
    }

    if let Some(value) = object.get("version")
        && value.as_u64().is_none()
    {
        return Err(SaveError::InvalidField {
            field: "version",
            expected: "non-negative integer",
        });
    }
    expect(object, "name", Value::is_string, "string")?;
    expect(object, "coins", Value::is_i64, "integer")?;
    for field in [
        "xp",
        "satiety",
        "happiness",
        "cleanliness",
        "health",
        "weightG",
        "lastSeenAt",
    ] {
        expect(object, field, Value::is_number, "number")?;
    }
    expect(object, "hatched", Value::is_boolean, "boolean")?;
    expect(object, "dead", Value::is_boolean, "boolean")?;
    for field in [
        "inventory",
        "lessons",
        "courses",
        "dialogue",
        "economy",
        "fishing",
    ] {
        expect(
            object,
            field,
            |value| value.is_object() || value.is_null(),
            "object",
        )?;
    }
    expect(
        object,
        "activity",
        |value| value.is_object() || value.is_null(),
        "object or null",
    )?;
    expect(
        object,
        "memories",
        |value| {
            value
                .as_array()
                .is_some_and(|rows| rows.iter().all(Value::is_string))
        },
        "array of strings",
    )?;
    expect(
        object,
        "stage",
        |value| value.is_string() || value.is_null(),
        "string",
    )?;

    if version >= 15 {
        let name = object.get("name").and_then(Value::as_str).unwrap_or("");
        if name.trim().is_empty() {
            return Err(SaveError::InvalidField {
                field: "name",
                expected: "non-empty string",
            });
        }
    }
    Ok(())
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
        assert_eq!(save.pig["stage"], "piglet");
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
    fn pin_defaults_on_for_old_saves_and_preserves_explicit_off() {
        let mut old = serde_json::to_value(NativeSave::empty()).unwrap();
        old.as_object_mut().unwrap().remove("always_on_top");
        let mut save: NativeSave = serde_json::from_value(old).unwrap();
        assert!(save.always_on_top);
        save.always_on_top = false;
        let bytes = serde_json::to_vec(&save).unwrap();
        assert!(
            !serde_json::from_slice::<NativeSave>(&bytes)
                .unwrap()
                .always_on_top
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
    fn v9_converts_xp_and_derives_stage() {
        let save = import_legacy(br#"{"version":8,"hatched":true,"xp":100}"#).unwrap();
        assert_eq!(save.pig["xp"], 946);
        assert_eq!(save.pig["stage"], "piglet");
    }

    #[test]
    fn v10_refunds_retired_medicine_and_seeds_counters() {
        let save = import_legacy(
            br#"{"version":9,"coins":100,"inventory":{"med1":2,"med4":1,"apple":3}}"#,
        )
        .unwrap();
        assert_eq!(save.owner["coins"], 420);
        assert_eq!(save.owner["inventory"]["apple"], 3);
        assert!(save.owner["inventory"].get("med1").is_none());
        assert!(save.owner["inventory"].get("med4").is_none());
        assert_eq!(save.pig["outingStreak"], 0);
        assert_eq!(save.pig["restMinutes"], 0);
    }

    #[test]
    fn v11_folds_courses_into_lessons_and_remaps_study() {
        let save = import_legacy(
            br#"{"version":10,"lessons":{"chinese":1},"courses":{"literacy":2,"mathematics":3,"unknown":4},"activity":{"kind":"study","key":"mathematics","stage":"old"}}"#,
        )
        .unwrap();
        assert_eq!(save.pig["lessons"]["chinese"], 3);
        assert_eq!(save.pig["lessons"]["mathematics"], 3);
        assert!(save.pig.get("courses").is_none());
        assert!(save.legacy_opaque.get("courses").is_none());
        assert_eq!(save.pig["activity"]["key"], "mathematics");
        assert!(save.pig["activity"].get("stage").is_none());
    }

    #[test]
    fn rejects_wrong_types_and_missing_v15_name() {
        let bad_coins = br#"{"version":15,"name":"pig","coins":"500"}"#;
        assert!(matches!(
            import_legacy(bad_coins),
            Err(SaveError::InvalidField { field: "coins", .. })
        ));
        let bad_version = br#"{"version":"15","name":"pig","coins":500}"#;
        assert!(matches!(
            import_legacy(bad_version),
            Err(SaveError::InvalidField {
                field: "version",
                ..
            })
        ));
        let no_name = br#"{"version":15,"coins":500}"#;
        assert!(matches!(
            import_legacy(no_name),
            Err(SaveError::InvalidField { field: "name", .. })
        ));
        let bad_inventory = br#"{"version":15,"name":"pig","coins":500,"inventory":[]}"#;
        assert!(matches!(
            import_legacy(bad_inventory),
            Err(SaveError::InvalidField {
                field: "inventory",
                ..
            })
        ));
    }

    #[test]
    fn rejects_invalid_json() {
        assert!(matches!(
            inspect_legacy(b"{"),
            Err(SaveError::InvalidJson(_))
        ));
    }
}
