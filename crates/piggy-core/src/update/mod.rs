//! Archive-only update manifests and release signature verification.

use ed25519_dalek::{Signature, VerifyingKey};
use serde::Deserialize;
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
        self.assets
            .iter()
            .find(|a| a.name == "latest.json")
            .map(|a| a.browser_download_url.as_str())
    }
}

/// Update manifest written by a release job or a local test fixture.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct UpdateManifest {
    pub version: String,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(flatten)]
    pub archive: PackageManifest,
    #[serde(default)]
    pub installer: Option<PackageManifest>,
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
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PackageManifest {
    pub kind: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
    pub signature: String,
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
    let package = &manifest.archive;
    verify_artifact(bytes, package.size, &package.sha256)?;
    verify_package_signature(manifest, public_key_hex, include_prerelease)
}

/// Verify package metadata and its Ed25519 signature before downloading bytes.
pub fn verify_package_signature(
    manifest: &UpdateManifest,
    public_key_hex: &str,
    include_prerelease: bool,
) -> Result<(), String> {
    validate_packages(manifest)?;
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
    for package in std::iter::once(&manifest.archive).chain(manifest.installer.iter()) {
        let sig = from_hex(package.signature.trim()).ok_or("更新包签名不是合法 hex")?;
        let sig = Signature::from_slice(&sig).map_err(|_| "更新包签名长度不是 64 字节")?;
        verifying
            .verify_strict(&package_payload(manifest, package), &sig)
            .map_err(|_| "更新包签名校验失败")?;
    }
    Ok(())
}

fn validate_packages(m: &UpdateManifest) -> Result<(), String> {
    let valid = |p: &PackageManifest, kind: &str, extensions: &[&str]| {
        let path = p.url.split(['?', '#']).next().unwrap_or_default();
        let name = path.rsplit('/').next().unwrap_or_default();
        p.kind == kind
            && !name.starts_with("piggy-update-")
            && extensions.iter().any(|ext| name.ends_with(ext))
            && p.size > 0
            && p.signature.len() == 128
            && p.signature.bytes().all(|b| b.is_ascii_hexdigit())
            && p.sha256.len() == 64
            && p.sha256.bytes().all(|b| b.is_ascii_hexdigit())
    };
    if !valid(&m.archive, "archive", &[".zip", ".tar.gz"]) {
        return Err("更新清单缺少有效的完整安装包".into());
    }
    if m.installer
        .as_ref()
        .is_some_and(|p| !valid(p, "installer", &[".exe"]))
    {
        return Err("Windows 安装包无效".into());
    }
    Ok(())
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
    let indexed = document.get("platforms").is_some();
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
    if selected.get("package").is_some() {
        return Err(serde::de::Error::custom("ambiguous update package"));
    }
    let manifest: UpdateManifest = serde_json::from_value(selected)?;
    validate_packages(&manifest).map_err(serde::de::Error::custom)?;
    if indexed {
        let path = manifest
            .archive
            .url
            .split(['?', '#'])
            .next()
            .unwrap_or_default();
        let matches = match platform {
            "windows-x86_64" => path.ends_with(".zip"),
            "linux-x86_64" => path.ends_with(".tar.gz") && manifest.installer.is_none(),
            _ => false,
        };
        if !matches {
            return Err(serde::de::Error::custom("archive/platform mismatch"));
        }
    }
    let Some((_, prerelease)) = split_version(&manifest.version) else {
        return Err(serde::de::Error::custom("invalid update version"));
    };
    let inferred = if prerelease.is_some() {
        "prerelease"
    } else {
        "stable"
    };
    if manifest.channel.as_deref() != Some(inferred) {
        return Err(serde::de::Error::custom("channel/version mismatch"));
    }
    let expected = format!("v{}", manifest.version.trim_start_matches('v'));
    if manifest.tag.as_deref() != Some(&expected) {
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

#[cfg(test)]
mod tests;
