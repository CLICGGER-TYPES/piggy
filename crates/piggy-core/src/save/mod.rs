//! Save-file schema and legacy inspection for the native client.
//!
//! Legacy documents are projected onto the flat state before upgrading.

mod legacy;

mod migration;
pub mod store;
pub use migration::{import_legacy, migrate_legacy};
pub(super) use migration::{migrate_flat, v8_level_floor, v9_level_floor};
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
    #[serde(default)]
    pub farm: crate::farm::Farm,
    #[serde(default)]
    pub mine: crate::mine::Mine,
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
    pub include_prerelease_updates: bool,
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
            include_prerelease_updates: false,
            extensions: Value::Object(Default::default()),
            farm: Default::default(),
            mine: Default::default(),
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
        self.farm.normalize();
        self.mine.normalize();
        if !self.pig.is_object() || !self.owner.is_object() {
            return;
        }
        for field in ["skin", "active_skin"] {
            if let Some(key) = self.pig[field].as_str()
                && crate::skins::compatible_skin(key) != key
            {
                self.pig[field] = Value::from("default");
            }
        }
        crate::wardrobe::migrate_classic_wardrobe(self);
        if self.pig.get("form").and_then(Value::as_str) == Some("crown") {
            self.pig["form"] = Value::from("king");
        }
        if let Some(old) = self
            .pig
            .as_object_mut()
            .and_then(|pig| pig.remove("inventory"))
            && let Some(old) = old.as_object().filter(|map| !map.is_empty())
        {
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
    "active_skin",
    "wardrobe",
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
