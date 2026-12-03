//! Update manifest parsing and version comparison.
//!
//! The panel reads a small JSON manifest (local file or future HTTP source) and
//! only reports availability. Downloading/replacing the app stays out of scope.

use serde::Deserialize;

/// Update manifest written by a release job or a local test fixture.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    /// Lowercase hex SHA-256 of the downloadable artifact.
    #[serde(default)]
    pub sha256: Option<String>,
}

/// Return the manifest only when its version is newer than `current`.
pub fn check_manifest(
    bytes: &[u8],
    current: &str,
) -> Result<Option<UpdateManifest>, serde_json::Error> {
    let manifest: UpdateManifest = serde_json::from_slice(bytes)?;
    Ok(is_newer(&manifest.version, current).then_some(manifest))
}

/// Compare dotted versions, with an optional `-prerelease` suffix.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let Some((latest_base, latest_pre)) = split_version(latest) else {
        return false;
    };
    let Some((current_base, current_pre)) = split_version(current) else {
        return false;
    };
    for index in 0..latest_base.len().max(current_base.len()) {
        let left = latest_base.get(index).copied().unwrap_or(0);
        let right = current_base.get(index).copied().unwrap_or(0);
        if left != right {
            return left > right;
        }
    }
    match (latest_pre, current_pre) {
        (None, None) => false,
        (None, Some(_)) => true,
        (Some(_), None) => false,
        (Some(left), Some(right)) => compare_prerelease(left, right).is_gt(),
    }
}

fn split_version(version: &str) -> Option<(Vec<u64>, Option<&str>)> {
    let version = version.trim().trim_start_matches('v');
    let (base, pre) = match version.split_once('-') {
        Some((base, pre)) => (base, Some(pre)),
        None => (version, None),
    };
    let mut parts = Vec::new();
    for part in base.split('.') {
        parts.push(part.parse::<u64>().ok()?);
    }
    (!parts.is_empty()).then_some((parts, pre))
}

fn compare_prerelease(left: &str, right: &str) -> std::cmp::Ordering {
    let left: Vec<&str> = left.split('.').collect();
    let right: Vec<&str> = right.split('.').collect();
    for index in 0..left.len().max(right.len()) {
        match (left.get(index), right.get(index)) {
            (Some(a), Some(b)) => {
                let ordering = compare_token(a, b);
                if ordering.is_ne() {
                    return ordering;
                }
            }
            (Some(_), None) => return std::cmp::Ordering::Greater,
            (None, Some(_)) => return std::cmp::Ordering::Less,
            (None, None) => break,
        }
    }
    std::cmp::Ordering::Equal
}

fn compare_token(left: &str, right: &str) -> std::cmp::Ordering {
    match (left.parse::<u64>(), right.parse::<u64>()) {
        (Ok(a), Ok(b)) => a.cmp(&b),
        (Ok(_), Err(_)) => std::cmp::Ordering::Less,
        (Err(_), Ok(_)) => std::cmp::Ordering::Greater,
        (Err(_), Err(_)) => left.cmp(right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_versions_are_detected() {
        assert!(is_newer("0.1.1", "0.1.0-alpha.0"));
        assert!(is_newer("v0.2.0", "0.1.9"));
        assert!(is_newer("0.1.0", "0.1.0-alpha.0"));
        assert!(is_newer("0.1.0-alpha.10", "0.1.0-alpha.2"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
        assert!(!is_newer("nope", "0.1.0"));
    }

    #[test]
    fn manifest_only_returns_for_newer_versions() {
        let newer =
            br#"{"version":"0.1.1","notes":"fix","url":"https://example.test","sha256":"abc"}"#;
        let manifest = check_manifest(newer, "0.1.0-alpha.0").unwrap().unwrap();
        assert_eq!(manifest.version, "0.1.1");
        assert_eq!(manifest.notes.as_deref(), Some("fix"));
        assert_eq!(manifest.sha256.as_deref(), Some("abc"));

        let same = br#"{"version":"0.1.0-alpha.0"}"#;
        assert!(check_manifest(same, "0.1.0-alpha.0").unwrap().is_none());
        assert!(check_manifest(b"not json", "0.1.0").is_err());
    }
}
