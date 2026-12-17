//! Save-file schema and legacy inspection for the native client.
//!
//! Legacy documents are projected onto the flat state before upgrading.

mod legacy;

pub mod store;
pub mod transfer;

pub use store::SaveStore;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Both entry points use the same profile when launched independently.
pub fn save_root() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    if let Some(dir) = std::env::var_os("PIGGY_SAVE_DIR") {
        return Some(dir.into());
    }
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::home_dir().map(|dir| dir.join("AppData/Local")))
            .map(|dir| dir.join("Piggy"))
    }
    #[cfg(unix)]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|dir| PathBuf::from(dir).join(".local/share")))
            .map(|dir| dir.join("piggy"))
    }
}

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

    /// Canonicalize aliases and mirrored fields in already-native saves.
    /// This is safe to run repeatedly: legacy pig inventory is removed once,
    /// and mirrored counters use max rather than addition.
    pub fn normalize_compat(&mut self) {
        if !self.pig.is_object() || !self.owner.is_object() {
            return;
        }
        if self.pig.get("form").and_then(Value::as_str) == Some("crown") {
            self.pig["form"] = Value::from("king");
        }
        if let Some(old) = self
            .pig
            .as_object_mut()
            .and_then(|pig| pig.remove("inventory"))
        {
            if let Some(old) = old.as_object().filter(|map| !map.is_empty()) {
                let inventory = self
                    .owner
                    .as_object_mut()
                    .unwrap()
                    .entry("inventory")
                    .or_insert_with(|| Value::Object(Default::default()));
                if let Some(current) = inventory.as_object_mut() {
                    for (key, value) in old {
                        let old = value.as_f64().unwrap_or(0.0).floor().max(0.0) as i64;
                        let current_count = current
                            .get(key)
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0)
                            .floor()
                            .max(0.0) as i64;
                        current.insert(key.clone(), Value::from(old.max(current_count)));
                    }
                }
            }
        }
        if let Some(inventory) = self
            .owner
            .get_mut("inventory")
            .and_then(Value::as_object_mut)
        {
            for value in inventory.values_mut() {
                *value = Value::from(value.as_f64().unwrap_or(0.0).floor().max(0.0) as i64);
            }
        }
        let counter = |body: &Value, section: &str, key: &str| {
            body.get(section)
                .and_then(|map| map.get(key))
                .and_then(Value::as_f64)
                .map(|n| n.floor().max(0.0) as i64)
                .unwrap_or(0)
        };
        for key in ["jobs", "plays"] {
            let p = counter(&self.pig, "stats", key);
            let o = counter(&self.owner, "stats", key);
            let value = p.max(o);
            if value > 0 {
                for body in [&mut self.pig, &mut self.owner] {
                    let object = body.as_object_mut().unwrap();
                    let stats = object
                        .entry("stats")
                        .or_insert_with(|| Value::Object(Default::default()));
                    if !stats.is_object() {
                        *stats = Value::Object(Default::default());
                    }
                    stats
                        .as_object_mut()
                        .unwrap()
                        .insert(key.to_string(), Value::from(value));
                }
            }
        }
        for key in ["intel", "charm", "strong"] {
            let p = counter(&self.pig, "traits", key);
            let o = counter(&self.owner, "traits", key);
            let value = p.max(o);
            if value > 0 {
                for body in [&mut self.pig, &mut self.owner] {
                    let object = body.as_object_mut().unwrap();
                    let traits = object
                        .entry("traits")
                        .or_insert_with(|| Value::Object(Default::default()));
                    if !traits.is_object() {
                        *traits = Value::Object(Default::default());
                    }
                    traits
                        .as_object_mut()
                        .unwrap()
                        .insert(key.to_string(), Value::from(value));
                }
            }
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
        if !self.owner.is_object() || !self.pig.is_object() || !self.extensions.is_object() {
            return Err(SaveError::NotObject);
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
    #[error("unrecognized or invalid legacy save document")]
    InvalidDocument,
    #[error("save root and domain bodies must be JSON objects")]
    NotObject,
    #[error("legacy save version {0} is newer than supported ({LEGACY_MAX_VERSION})")]
    LegacyTooNew(u64),
    #[error("unsupported legacy save version {0:?}")]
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
    "unlockedForms",
    "profile",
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

/// Import a legacy flat save or owner document into the native envelope. Unknown data is
/// preserved under `legacy_opaque`; `pending` is intentionally not persisted.
pub fn import_legacy(bytes: &[u8]) -> Result<NativeSave, SaveError> {
    migrate_legacy(bytes, 0)
}

/// Apply the legacy v1..v15 structural migration steps, then split the
/// normalized v15 shape into the native envelope.
pub fn migrate_legacy(bytes: &[u8], _now_ms: i64) -> Result<NativeSave, SaveError> {
    legacy::decode(bytes, false)
}

fn migrate_flat(mut object: serde_json::Map<String, Value>) -> Result<NativeSave, SaveError> {
    let original = object.get("version").and_then(Value::as_u64).unwrap_or(7);
    if original > u64::from(LEGACY_MAX_VERSION) {
        return Err(SaveError::LegacyTooNew(original));
    }
    if original < 4 && !legacy::recognizable(&object) {
        return Err(SaveError::UnsupportedLegacyVersion(Some(original as u16)));
    }
    if !legacy::recognizable(&object) && original < 15 && !object.contains_key("name") {
        return Err(SaveError::InvalidDocument);
    }
    legacy::prepare(&mut object, original);
    legacy::validate_legacy_fields(&object, original)?;
    let mut version = original;
    let mut steps = Vec::new();
    if version < 4 {
        steps.push(format!("v{version}->v4"));
        version = 4;
    }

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
            let explicit_adult = matches!(
                object.get("stage").and_then(Value::as_str),
                Some("middle" | "adult" | "elder")
            );
            let stage = if explicit_adult {
                "middle"
            } else {
                let level = level_on_curve(growth, v9_level_floor, 60);
                if level >= 40 {
                    "middle"
                } else if level >= 10 {
                    "young"
                } else {
                    "piglet"
                }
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
        let mut refund = 0i64;
        if let Some(inventory) = object.get_mut("inventory").and_then(Value::as_object_mut) {
            for &(key, price) in V10_REFUND {
                if let Some(value) = inventory.get(key).and_then(Value::as_f64) {
                    let count = value.max(0.0).floor() as i64;
                    refund = refund.saturating_add(count.saturating_mul(price));
                    inventory.remove(key);
                }
            }
        }
        if refund > 0 {
            let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
            object.insert(
                "coins".to_string(),
                Value::from(coins.saturating_add(refund)),
            );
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
                lessons.insert(into.to_string(), Value::from(current.saturating_add(count)));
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
            let form = if form.as_str() == Some("crown") {
                Value::from("king")
            } else {
                form
            };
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
    let mut save = import_v15_object(&object, original as u16, steps);
    legacy::finish(&mut save);
    Ok(save)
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
mod tests;
