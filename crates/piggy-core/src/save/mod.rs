//! Save-file schema and legacy inspection for the native client.
//!
//! M0.3 starts with the envelope and safe inspection. Full v4..v15 migration
//! and domain mapping land in follow-up commits.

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
    #[error("save root must be a JSON object")]
    NotObject,
    #[error("legacy save version {0} is newer than supported ({LEGACY_MAX_VERSION})")]
    LegacyTooNew(u64),
    #[error("unsupported native save format: {0}")]
    UnsupportedFormat(String),
    #[error("native save schema version {0} is newer than supported ({NATIVE_SCHEMA_VERSION})")]
    SchemaTooNew(u32),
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
    fn rejects_invalid_json() {
        assert!(matches!(
            inspect_legacy(b"{"),
            Err(SaveError::InvalidJson(_))
        ));
    }
}
