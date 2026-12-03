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
    /// Release channel. Official updates must be `stable`.
    #[serde(default)]
    pub channel: Option<String>,
    /// Release tag, e.g. `v0.1.1`; must match `version`.
    #[serde(default)]
    pub tag: Option<String>,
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

/// Canonical bytes for a published stable manifest (v2).
pub fn stable_manifest_payload(
    version: &str,
    size: u64,
    sha256: &str,
    channel: &str,
    tag: &str,
) -> Vec<u8> {
    format!(
        "piggy-update-v2|{}|{size}|{}|{}|{}",
        version.trim().trim_start_matches('v'),
        sha256.trim().to_ascii_lowercase(),
        channel.trim(),
        tag.trim()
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
    let payload = if manifest.channel.is_some() || manifest.tag.is_some() {
        stable_manifest_payload(
            &manifest.version,
            size,
            sha256,
            manifest.channel.as_deref().unwrap_or(""),
            manifest.tag.as_deref().unwrap_or(""),
        )
    } else {
        manifest_payload(&manifest.version, size, sha256)
    };
    verifying
        .verify_strict(&payload, &sig)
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
    let _ = fs::remove_file(attempt_path(root));
    let _ = fs::remove_file(health_path(root));
    let _ = fs::remove_file(heartbeat_path(root));
    let _ = fs::remove_file(clean_exit_path(root));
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

/// One launch attempt of an installed update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateAttempt {
    pub version: String,
    pub binary: PathBuf,
    pub at: i64,
}

/// Written by the updated binary after it reaches its first usable frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateHealth {
    pub version: String,
    pub binary: PathBuf,
    pub healthy_at: i64,
}

/// Foreground heartbeat from the updated panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateHeartbeat {
    pub version: String,
    pub binary: PathBuf,
    pub at: i64,
}

/// Written when the updated panel exits cleanly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCleanExit {
    pub version: String,
    pub binary: PathBuf,
    pub at: i64,
}

/// Written after a failed launch so the old binary can explain the rollback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateRollback {
    pub version: String,
    pub at: i64,
    pub reason: String,
}

fn attempt_path(root: &Path) -> PathBuf {
    root.join("updates").join("attempt.json")
}

fn health_path(root: &Path) -> PathBuf {
    root.join("updates").join("healthy.json")
}

fn rollback_path(root: &Path) -> PathBuf {
    root.join("updates").join("rollback.json")
}

fn heartbeat_path(root: &Path) -> PathBuf {
    root.join("updates").join("heartbeat.json")
}

fn clean_exit_path(root: &Path) -> PathBuf {
    root.join("updates").join("clean-exit.json")
}

pub fn read_attempt(root: &Path) -> Option<UpdateAttempt> {
    let bytes = fs::read(attempt_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_health(root: &Path) -> Option<UpdateHealth> {
    let bytes = fs::read(health_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_heartbeat(root: &Path) -> Option<UpdateHeartbeat> {
    let bytes = fs::read(heartbeat_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_clean_exit(root: &Path) -> Option<UpdateCleanExit> {
    let bytes = fs::read(clean_exit_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_rollback(root: &Path) -> Option<UpdateRollback> {
    let bytes = fs::read(rollback_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Read and remove the one-shot rollback notice.
pub fn take_rollback(root: &Path) -> Option<UpdateRollback> {
    let rollback = read_rollback(root)?;
    let _ = fs::remove_file(rollback_path(root));
    Some(rollback)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("创建更新状态目录失败：{error}"))?;
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|error| format!("序列化更新状态失败：{error}"))?;
    fs::write(&temp, bytes).map_err(|error| format!("写入更新状态失败：{error}"))?;
    fs::rename(&temp, path).map_err(|error| format!("发布更新状态失败：{error}"))
}

pub fn write_attempt(root: &Path, installed: &InstalledUpdate, now_ms: i64) -> Result<(), String> {
    write_json(
        &attempt_path(root),
        &UpdateAttempt {
            version: installed.version.clone(),
            binary: installed.binary.clone(),
            at: now_ms,
        },
    )
}

pub fn write_heartbeat(
    root: &Path,
    installed: &InstalledUpdate,
    now_ms: i64,
) -> Result<(), String> {
    write_json(
        &heartbeat_path(root),
        &UpdateHeartbeat {
            version: installed.version.clone(),
            binary: installed.binary.clone(),
            at: now_ms,
        },
    )
}

pub fn mark_clean_exit(
    root: &Path,
    installed: &InstalledUpdate,
    now_ms: i64,
) -> Result<(), String> {
    write_json(
        &clean_exit_path(root),
        &UpdateCleanExit {
            version: installed.version.clone(),
            binary: installed.binary.clone(),
            at: now_ms,
        },
    )
}

pub fn clean_exit_matches(
    installed: &InstalledUpdate,
    clean: &UpdateCleanExit,
    since_ms: i64,
) -> bool {
    installed.version == clean.version && installed.binary == clean.binary && clean.at >= since_ms
}

pub fn mark_healthy(root: &Path, installed: &InstalledUpdate, now_ms: i64) -> Result<(), String> {
    write_json(
        &health_path(root),
        &UpdateHealth {
            version: installed.version.clone(),
            binary: installed.binary.clone(),
            healthy_at: now_ms,
        },
    )
}

pub fn health_matches(installed: &InstalledUpdate, health: &UpdateHealth) -> bool {
    installed.version == health.version && installed.binary == health.binary
}

/// A launch was attempted, the grace period elapsed, and no health arrived.
pub fn rollback_due(
    installed: &InstalledUpdate,
    attempt: Option<&UpdateAttempt>,
    health: Option<&UpdateHealth>,
    now_ms: i64,
    grace_ms: i64,
) -> bool {
    let Some(attempt) = attempt else {
        return false;
    };
    if attempt.version != installed.version || attempt.binary != installed.binary {
        return false;
    }
    if health.is_some_and(|health| health_matches(installed, health)) {
        return false;
    }
    now_ms.saturating_sub(attempt.at) >= grace_ms.max(0)
}

/// Disable the installed update, keep the failed binary for inspection, and
/// publish a one-shot notice for the old panel.
pub fn rollback_installed(
    root: &Path,
    installed: &InstalledUpdate,
    now_ms: i64,
    reason: &str,
) -> Result<UpdateRollback, String> {
    let failed_dir = root.join("updates").join("failed");
    fs::create_dir_all(&failed_dir).map_err(|error| format!("创建回滚目录失败：{error}"))?;
    if installed.binary.exists() {
        let name = installed
            .binary
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("piggy-panel");
        let failed = failed_dir.join(format!("{name}-{now_ms}"));
        fs::rename(&installed.binary, &failed)
            .map_err(|error| format!("移动失败更新包失败：{error}"))?;
    }
    let _ = fs::remove_file(installed_update_path(root));
    let _ = fs::remove_file(attempt_path(root));
    let _ = fs::remove_file(health_path(root));
    let _ = fs::remove_file(heartbeat_path(root));
    let _ = fs::remove_file(clean_exit_path(root));
    let rollback = UpdateRollback {
        version: installed.version.clone(),
        at: now_ms,
        reason: reason.to_string(),
    };
    write_json(&rollback_path(root), &rollback)?;
    Ok(rollback)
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
            channel: None,
            tag: None,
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
    fn stable_manifest_signature_binds_channel_and_tag() {
        use ed25519_dalek::Signer;
        let key = ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]);
        let size = 5u64;
        let sha = sha256_hex(b"hello");
        let signature = key
            .sign(&stable_manifest_payload(
                "0.1.1", size, &sha, "stable", "v0.1.1",
            ))
            .to_bytes();
        let manifest = UpdateManifest {
            version: "0.1.1".to_string(),
            notes: None,
            url: Some("https://example.test/piggy".to_string()),
            sha256: Some(sha),
            size: Some(size),
            signature: Some(hex(&signature)),
            channel: Some("stable".to_string()),
            tag: Some("v0.1.1".to_string()),
        };
        let public = hex(&key.verifying_key().to_bytes());
        assert!(verify_manifest_signature(&manifest, &public).is_ok());
        let mut tampered = manifest.clone();
        tampered.channel = Some("beta".to_string());
        assert!(verify_manifest_signature(&tampered, &public).is_err());
        let mut tampered = manifest;
        tampered.tag = Some("v0.1.2".to_string());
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

    #[test]
    fn attempt_health_and_rollback_state_round_trip() {
        let root = std::env::temp_dir().join(format!("piggy-update-state-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"new-panel").unwrap();
        let installed = install_panel_binary(&root, &payload, "0.1.1", 10).unwrap();
        write_attempt(&root, &installed, 20).unwrap();
        mark_healthy(&root, &installed, 30).unwrap();
        assert_eq!(read_attempt(&root).unwrap().version, "0.1.1");
        assert_eq!(read_health(&root).unwrap().version, "0.1.1");
        assert!(health_matches(&installed, &read_health(&root).unwrap()));

        let rollback = rollback_installed(&root, &installed, 40, "启动超时").unwrap();
        assert_eq!(rollback.version, "0.1.1");
        assert!(!installed.binary.exists());
        assert!(read_installed_update(&root).is_none());
        assert!(read_attempt(&root).is_none());
        assert!(read_health(&root).is_none());
        assert_eq!(take_rollback(&root).unwrap().reason, "启动超时");
        assert!(read_rollback(&root).is_none());
        let failed = fs::read_dir(root.join("updates").join("failed"))
            .unwrap()
            .count();
        assert_eq!(failed, 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rollback_waits_for_grace_and_health() {
        let root = std::env::temp_dir().join(format!("piggy-update-grace-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"new-panel").unwrap();
        let installed = install_panel_binary(&root, &payload, "0.1.1", 10).unwrap();
        let attempt = UpdateAttempt {
            version: "0.1.1".to_string(),
            binary: installed.binary.clone(),
            at: 1000,
        };
        assert!(!rollback_due(&installed, None, None, 20_000, 10_000));
        assert!(!rollback_due(
            &installed,
            Some(&attempt),
            None,
            10_999,
            10_000
        ));
        assert!(rollback_due(
            &installed,
            Some(&attempt),
            None,
            11_000,
            10_000
        ));
        let health = UpdateHealth {
            version: "0.1.1".to_string(),
            binary: installed.binary.clone(),
            healthy_at: 10_500,
        };
        assert!(!rollback_due(
            &installed,
            Some(&attempt),
            Some(&health),
            20_000,
            10_000
        ));
        let other = UpdateHealth {
            version: "0.1.2".to_string(),
            binary: installed.binary.clone(),
            healthy_at: 10_500,
        };
        assert!(rollback_due(
            &installed,
            Some(&attempt),
            Some(&other),
            20_000,
            10_000
        ));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn heartbeat_and_clean_exit_round_trip() {
        let root = std::env::temp_dir().join(format!("piggy-update-hb-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"new-panel").unwrap();
        let installed = install_panel_binary(&root, &payload, "0.1.3", 10).unwrap();
        write_heartbeat(&root, &installed, 20).unwrap();
        assert_eq!(read_heartbeat(&root).unwrap().at, 20);
        mark_clean_exit(&root, &installed, 30).unwrap();
        let clean = read_clean_exit(&root).unwrap();
        assert!(clean_exit_matches(&installed, &clean, 10));
        assert!(!clean_exit_matches(&installed, &clean, 31));

        rollback_installed(&root, &installed, 40, "崩溃").unwrap();
        assert!(read_heartbeat(&root).is_none());
        assert!(read_clean_exit(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn install_clears_previous_heartbeat_and_clean_marker() {
        let root = std::env::temp_dir().join(format!("piggy-update-clear-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let payload = root.join("payload.bin");
        fs::write(&payload, b"v1").unwrap();
        let old = install_panel_binary(&root, &payload, "0.1.3", 10).unwrap();
        write_heartbeat(&root, &old, 20).unwrap();
        mark_clean_exit(&root, &old, 21).unwrap();
        fs::write(&payload, b"v2").unwrap();
        let _ = install_panel_binary(&root, &payload, "0.1.3", 30).unwrap();
        assert!(read_heartbeat(&root).is_none());
        assert!(read_clean_exit(&root).is_none());
        let _ = fs::remove_dir_all(&root);
    }
}
