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

pub const RELEASE_API: &str = "https://api.github.com/repos/CLICGGER-TYPES/piggy/releases/latest";
pub const RELEASES: &str = "https://github.com/CLICGGER-TYPES/piggy/releases";

/// GitHub's releases endpoint is an index, never a trusted manifest.
#[derive(Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

impl GithubRelease {
    pub fn manifest_url(&self) -> Option<&str> {
        ["latest.json", "piggy.update.json"]
            .into_iter()
            .find_map(|name| {
                self.assets
                    .iter()
                    .find(|a| a.name == name)
                    .map(|a| a.browser_download_url.as_str())
            })
    }
}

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
    /// Official releases carry `stable` or the opt-in `prerelease` channel.
    #[serde(default)]
    pub channel: Option<String>,
    /// Release tag, e.g. `v0.1.1`; must match `version`.
    #[serde(default)]
    pub tag: Option<String>,
    /// Alternative artifact URLs, in priority order. All must verify against
    /// the same signed digest and size. Browser links are never installed.
    #[serde(default)]
    pub mirrors: Vec<String>,
    #[serde(default)]
    pub pan_url: Option<String>,
    #[serde(default)]
    pub pan_label: Option<String>,
    /// Optional complete portable archive; older manifests omit this field.
    #[serde(default)]
    pub package: Option<PackageManifest>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PackageManifest {
    pub kind: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub signature: String,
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

/// Canonical package signature bytes, bound to the release identity and archive digest.
pub fn package_payload(manifest: &UpdateManifest, package: &PackageManifest) -> Vec<u8> {
    format!(
        "piggy-package-v1|{}|{}|{}|{}|{}|{}|{}",
        manifest.version.trim().trim_start_matches('v'),
        manifest.channel.as_deref().unwrap_or(""),
        manifest.tag.as_deref().unwrap_or(""),
        package.kind.trim(),
        package.size,
        package.sha256.trim().to_ascii_lowercase(),
        package.url.trim()
    )
    .into_bytes()
}

/// Verify downloaded archive bytes and their Ed25519 signature.
pub fn verify_package(
    manifest: &UpdateManifest,
    bytes: &[u8],
    public_key_hex: &str,
    include_prerelease: bool,
) -> Result<(), String> {
    let package = manifest
        .package
        .as_ref()
        .ok_or_else(|| "更新清单缺少完整安装包".to_string())?;
    verify_artifact(bytes, package.size, &package.sha256)?;
    verify_package_signature(manifest, public_key_hex, include_prerelease)
}

/// Verify package metadata and its Ed25519 signature before downloading bytes.
pub fn verify_package_signature(
    manifest: &UpdateManifest,
    public_key_hex: &str,
    include_prerelease: bool,
) -> Result<(), String> {
    let package = manifest
        .package
        .as_ref()
        .ok_or_else(|| "更新清单缺少完整安装包".to_string())?;
    if package.kind != "archive" {
        return Err("更新包类型无效".to_string());
    }
    if !matches!(manifest.channel.as_deref(), Some("stable" | "prerelease")) {
        return Err("更新清单 channel 无效".to_string());
    }
    let Some((_, prerelease)) = split_version(&manifest.version) else {
        return Err("更新版本无效".to_string());
    };
    if prerelease.is_some() && !include_prerelease {
        return Err("未启用预发布版更新".into());
    }
    if (manifest.channel.as_deref() == Some("prerelease")) != prerelease.is_some() {
        return Err("更新清单 channel/version 不匹配".to_string());
    }
    let expected = format!("v{}", manifest.version.trim_start_matches('v'));
    if manifest.tag.as_deref() != Some(expected.as_str()) {
        return Err("更新清单 tag/version 不匹配".to_string());
    }
    let public =
        from_hex(public_key_hex.trim()).ok_or_else(|| "更新公钥不是合法 hex".to_string())?;
    let public: [u8; 32] = public
        .try_into()
        .map_err(|_| "更新公钥长度不是 32 字节".to_string())?;
    let verifying = VerifyingKey::from_bytes(&public).map_err(|_| "更新公钥无效".to_string())?;
    let sig =
        from_hex(package.signature.trim()).ok_or_else(|| "更新包签名不是合法 hex".to_string())?;
    let sig = Signature::from_slice(&sig).map_err(|_| "更新包签名长度不是 64 字节".to_string())?;
    verifying
        .verify_strict(&package_payload(manifest, package), &sig)
        .map_err(|_| "更新包签名校验失败".to_string())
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
    if !text.is_ascii() || !text.len().is_multiple_of(2) {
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
    check_manifest_with_prerelease(bytes, current, false)
}

/// Check for a newer release, admitting prereleases only on explicit opt-in.
pub fn check_manifest_with_prerelease(
    bytes: &[u8],
    current: &str,
    include_prerelease: bool,
) -> Result<Option<UpdateManifest>, serde_json::Error> {
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    select_manifest(bytes, current, &platform, include_prerelease)
}

// One signed index serves both platforms. Never fall back to a different
// OS when a multi-platform release omits the requested architecture.
fn select_manifest(
    bytes: &[u8],
    current: &str,
    platform: &str,
    include_prerelease: bool,
) -> Result<Option<UpdateManifest>, serde_json::Error> {
    let mut document: serde_json::Value = serde_json::from_slice(bytes)?;
    let selected = if let Some(platforms) = document.get_mut("platforms") {
        platforms
            .get_mut(platform)
            .ok_or_else(|| {
                <serde_json::Error as serde::de::Error>::custom("missing release platform")
            })?
            .take()
    } else {
        document
    };
    let manifest: UpdateManifest = serde_json::from_value(selected)?;
    let Some((_, prerelease)) = split_version(&manifest.version) else {
        return Err(serde::de::Error::custom("invalid update version"));
    };
    let inferred = if prerelease.is_some() {
        "prerelease"
    } else {
        "stable"
    };
    if let Some(channel) = manifest.channel.as_deref()
        && channel != inferred
    {
        return Err(serde::de::Error::custom("channel/version mismatch"));
    }
    if let Some(tag) = manifest.tag.as_deref()
        && tag.trim_start_matches('v') != manifest.version.trim_start_matches('v')
    {
        return Err(serde::de::Error::custom("tag/version mismatch"));
    }
    if prerelease.is_some() && !include_prerelease {
        return Ok(None);
    }
    Ok(is_newer(&manifest.version, current).then_some(manifest))
}

#[cfg(test)]
fn check_manifest_for(
    bytes: &[u8],
    current: &str,
    platform: &str,
) -> Result<Option<UpdateManifest>, serde_json::Error> {
    select_manifest(bytes, current, platform, false)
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
    let binary = dir.join(format!(
        "piggy-panel-{}{}",
        safe_version_name(version),
        std::env::consts::EXE_SUFFIX
    ));
    #[cfg(windows)]
    let binary =
        std::path::absolute(binary).map_err(|error| format!("解析更新路径失败：{error}"))?;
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
mod tests;
