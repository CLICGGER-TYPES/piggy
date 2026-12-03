//! Update manifest parsing, version comparison, and panel install marker.
//!
//! The panel downloads and verifies the artifact itself; this module owns the
//! small on-disk marker that tells the next launch which binary to run.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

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

/// Metadata for a panel binary installed under `<save>/updates/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledUpdate {
    pub version: String,
    pub binary: PathBuf,
    pub installed_at: i64,
}

/// `<save>/updates/current.json`; tells the launcher/next panel what to run.
pub fn installed_update_path(root: &Path) -> PathBuf {
    root.join("updates").join("current.json")
}

/// Read the install marker. Corrupt/missing markers are ignored.
pub fn read_installed_update(root: &Path) -> Option<InstalledUpdate> {
    let bytes = fs::read(installed_update_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Install a verified panel binary and atomically publish the marker.
pub fn install_panel_binary(
    root: &Path,
    downloaded: &Path,
    version: &str,
    now_ms: i64,
) -> Result<InstalledUpdate, String> {
    let version = version.trim().trim_start_matches('v');
    if version.is_empty() {
        return Err("更新版本为空".to_string());
    }
    let dir = root.join("updates").join("installed");
    fs::create_dir_all(&dir).map_err(|error| format!("创建更新目录失败：{error}"))?;
    let binary = dir.join(format!("piggy-panel-{}", safe_version_name(version)));
    let temp = binary.with_extension(format!("tmp-{}", std::process::id()));
    fs::copy(downloaded, &temp).map_err(|error| format!("复制更新二进制失败：{error}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o755))
            .map_err(|error| format!("设置执行权限失败：{error}"))?;
    }
    fs::rename(&temp, &binary).map_err(|error| format!("替换更新二进制失败：{error}"))?;
    let installed = InstalledUpdate {
        version: version.to_string(),
        binary,
        installed_at: now_ms,
    };
    let marker = installed_update_path(root);
    let temp_marker = marker.with_extension(format!("tmp-{}", std::process::id()));
    {
        let mut file =
            File::create(&temp_marker).map_err(|error| format!("创建更新标记失败：{error}"))?;
        let bytes = serde_json::to_vec_pretty(&installed)
            .map_err(|error| format!("序列化更新标记失败：{error}"))?;
        file.write_all(&bytes)
            .map_err(|error| format!("写入更新标记失败：{error}"))?;
        file.sync_all()
            .map_err(|error| format!("同步更新标记失败：{error}"))?;
    }
    fs::rename(&temp_marker, &marker).map_err(|error| format!("发布更新标记失败：{error}"))?;
    Ok(installed)
}

/// Whether the next launch should switch to the installed binary.
pub fn should_restart_into(
    installed: &InstalledUpdate,
    current_version: &str,
    current_exe: &Path,
) -> bool {
    installed.binary.exists()
        && installed.binary != current_exe
        && is_newer(&installed.version, current_version)
}

fn safe_version_name(version: &str) -> String {
    version
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => ch,
            _ => '_',
        })
        .collect()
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

    #[test]
    fn install_round_trips_and_sets_executable_marker() {
        let root = std::env::temp_dir().join(format!("piggy-update-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"new-panel").unwrap();
        let installed = install_panel_binary(&root, &payload, "v0.1.1", 42).unwrap();
        assert_eq!(installed.version, "0.1.1");
        assert!(installed.binary.exists());
        assert_eq!(fs::read(&installed.binary).unwrap(), b"new-panel");
        assert_eq!(read_installed_update(&root).unwrap(), installed);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(
                fs::metadata(&installed.binary)
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o111,
                0
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn restart_gate_requires_newer_version_and_different_binary() {
        let root = std::env::temp_dir().join(format!("piggy-update-gate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"new-panel").unwrap();
        let installed = install_panel_binary(&root, &payload, "0.1.1", 42).unwrap();
        let old = root.join("old-panel");
        assert!(should_restart_into(&installed, "0.1.0-alpha.0", &old));
        assert!(!should_restart_into(&installed, "0.1.1", &old));
        assert!(!should_restart_into(&installed, "0.2.0", &old));
        assert!(!should_restart_into(
            &installed,
            "0.1.0-alpha.0",
            &installed.binary
        ));
        fs::remove_file(&installed.binary).unwrap();
        assert!(!should_restart_into(&installed, "0.1.0-alpha.0", &old));
        let _ = fs::remove_dir_all(&root);
    }
}
