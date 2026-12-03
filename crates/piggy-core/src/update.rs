//! Update manifest parsing, version comparison, and panel install marker.
//!
//! The panel downloads and verifies the artifact itself; this module owns the
//! small on-disk marker that tells the next launch which binary to run.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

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
    /// Exact artifact size in bytes.
    #[serde(default)]
    pub size: Option<u64>,
    /// Hex Ed25519 signature over the canonical manifest payload.
    #[serde(default)]
    pub signature: Option<String>,
}

/// Canonical bytes signed by a release manifest.
pub fn manifest_payload(version: &str, size: u64, sha256: &str) -> Vec<u8> {
    format!(
        "piggy-update-v1|{}|{size}|{}",
        version.trim().trim_start_matches('v'),
        sha256.trim().to_ascii_lowercase()
    )
    .into_bytes()
}

/// Verify the manifest signature with a trusted Ed25519 public key (hex).
pub fn verify_manifest_signature(
    manifest: &UpdateManifest,
    public_key_hex: &str,
) -> Result<(), String> {
    let size = manifest
        .size
        .ok_or_else(|| "更新清单缺少大小".to_string())?;
    let sha256 = manifest
        .sha256
        .as_deref()
        .ok_or_else(|| "更新清单缺少 SHA-256".to_string())?;
    let signature = manifest
        .signature
        .as_deref()
        .ok_or_else(|| "更新清单缺少签名".to_string())?;
    let public =
        from_hex(public_key_hex.trim()).ok_or_else(|| "更新公钥不是合法 hex".to_string())?;
    let public: [u8; 32] = public
        .try_into()
        .map_err(|_| "更新公钥长度不是 32 字节".to_string())?;
    let verifying = VerifyingKey::from_bytes(&public).map_err(|_| "更新公钥无效".to_string())?;
    let sig = from_hex(signature.trim()).ok_or_else(|| "更新签名不是合法 hex".to_string())?;
    let sig = Signature::from_slice(&sig).map_err(|_| "更新签名长度不是 64 字节".to_string())?;
    verifying
        .verify_strict(&manifest_payload(&manifest.version, size, sha256), &sig)
        .map_err(|_| "更新清单签名校验失败".to_string())
}

/// Verify the downloaded bytes against the signed size and SHA-256.
pub fn verify_artifact(
    bytes: &[u8],
    expected_size: u64,
    expected_sha256: &str,
) -> Result<(), String> {
    if bytes.len() as u64 != expected_size {
        return Err(format!(
            "更新包大小不符：清单 {expected_size} 字节，实际 {} 字节",
            bytes.len()
        ));
    }
    if !sha256_hex(bytes).eq_ignore_ascii_case(expected_sha256.trim()) {
        return Err("更新包 SHA-256 校验失败，已丢弃".to_string());
    }
    Ok(())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    let mut index = 0;
    while index < text.len() {
        let byte = u8::from_str_radix(&text[index..index + 2], 16).ok()?;
        bytes.push(byte);
        index += 2;
    }
    Some(bytes)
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
        let newer = br#"{"version":"0.1.1","notes":"fix","url":"https://example.test","sha256":"abc","size":123,"signature":"dead"}"#;
        let manifest = check_manifest(newer, "0.1.0-alpha.0").unwrap().unwrap();
        assert_eq!(manifest.version, "0.1.1");
        assert_eq!(manifest.notes.as_deref(), Some("fix"));
        assert_eq!(manifest.sha256.as_deref(), Some("abc"));
        assert_eq!(manifest.size, Some(123));
        assert_eq!(manifest.signature.as_deref(), Some("dead"));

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

    fn signed_manifest() -> (UpdateManifest, String) {
        use ed25519_dalek::Signer;
        let key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
        let size = 5u64;
        let sha = sha256_hex(b"hello");
        let signature = key.sign(&manifest_payload("0.1.1", size, &sha)).to_bytes();
        let manifest = UpdateManifest {
            version: "0.1.1".to_string(),
            notes: None,
            url: Some("https://example.test/piggy".to_string()),
            sha256: Some(sha),
            size: Some(size),
            signature: Some(hex(&signature)),
        };
        (manifest, hex(&key.verifying_key().to_bytes()))
    }

    fn hex(bytes: &[u8]) -> String {
        let mut out = String::new();
        for byte in bytes {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    #[test]
    fn manifest_signature_binds_version_size_and_sha() {
        let (manifest, public) = signed_manifest();
        assert!(verify_manifest_signature(&manifest, &public).is_ok());
        assert!(verify_manifest_signature(&manifest, &public.to_uppercase()).is_ok());

        let mut tampered = manifest.clone();
        tampered.version = "0.1.2".to_string();
        assert!(verify_manifest_signature(&tampered, &public).is_err());

        let mut tampered = manifest.clone();
        tampered.size = Some(6);
        assert!(verify_manifest_signature(&tampered, &public).is_err());

        let mut tampered = manifest;
        tampered.sha256 = Some("00".repeat(32));
        assert!(verify_manifest_signature(&tampered, &public).is_err());
    }

    #[test]
    fn manifest_signature_requires_size_sha_and_signature() {
        let (manifest, public) = signed_manifest();
        let mut missing = manifest.clone();
        missing.size = None;
        assert!(verify_manifest_signature(&missing, &public).is_err());
        let mut missing = manifest.clone();
        missing.sha256 = None;
        assert!(verify_manifest_signature(&missing, &public).is_err());
        let mut missing = manifest;
        missing.signature = None;
        assert!(verify_manifest_signature(&missing, &public).is_err());
    }

    #[test]
    fn artifact_size_and_sha_are_enforced() {
        let digest = sha256_hex(b"hello");
        assert!(verify_artifact(b"hello", 5, &digest).is_ok());
        assert!(verify_artifact(b"hello", 5, &digest.to_uppercase()).is_ok());
        assert!(verify_artifact(b"hello!", 5, &digest).is_err());
        assert!(verify_artifact(b"hello", 6, &digest).is_err());
        assert_eq!(
            digest,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }
}
