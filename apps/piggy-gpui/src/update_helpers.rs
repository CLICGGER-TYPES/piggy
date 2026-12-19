use crate::*;

mod archive;
mod sources;
pub(crate) use archive::{apply_staged, stage_verified_archive};
pub(crate) use sources::{Sources, parse_mirrors, update_source, web_link};
pub(crate) mod history;
pub(crate) use sources::{
    StableRelease, complete_release_asset, offline_history_releases, release_summary,
};

pub(crate) fn update_read_version_path(root: &Path) -> PathBuf {
    root.join("updates").join("discovery-read-version.json")
}

pub(crate) fn read_update_read_version(root: &Path) -> Option<String> {
    std::fs::read(update_read_version_path(root))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<String>(&bytes).ok())
        .filter(|version| !version.trim().is_empty())
}

pub(crate) fn mark_update_read(root: &Path, version: &str) -> Result<(), String> {
    write_update_json(&update_read_version_path(root), &version)
}

pub(crate) fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    piggy_core::compare_versions(left, right)
}

pub(crate) fn release_status(releases: &[StableRelease], current: &str) -> String {
    match releases.first() {
        Some(latest) => match compare_versions(&latest.version, current) {
            std::cmp::Ordering::Greater => {
                format!("有新版 v{}，可下载完整包升级", latest.version)
            }
            std::cmp::Ordering::Equal if current.contains('-') => "当前为预发布版，暂无更新".into(),
            std::cmp::Ordering::Equal => format!("已是最新稳定版 v{current}"),
            std::cmp::Ordering::Less => format!(
                "当前 v{current} 高于公开最新 v{}；不会提示降级",
                latest.version
            ),
        },
        None => format!("当前版本 v{current}；暂无公开版本列表"),
    }
}

#[cfg(test)]
mod discovery_state_tests {
    use super::*;

    fn release(version: &str) -> StableRelease {
        StableRelease {
            version: version.into(),
            tag: format!("v{version}"),
            url: format!("https://github.com/CLICGGER-TYPES/piggy/releases/tag/v{version}"),
            notes: String::new(),
            assets: Vec::new(),
        }
    }

    #[test]
    fn read_state_persists_the_exact_version() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(read_update_read_version(root.path()), None);
        mark_update_read(root.path(), "0.1.3").unwrap();
        assert_eq!(
            read_update_read_version(root.path()).as_deref(),
            Some("0.1.3")
        );
        mark_update_read(root.path(), "0.1.4").unwrap();
        assert_eq!(
            read_update_read_version(root.path()).as_deref(),
            Some("0.1.4")
        );
    }

    #[test]
    fn current_rc_is_never_labelled_stable() {
        let version = "0.1.5-rc.1";
        assert_eq!(
            release_status(&[release(version)], version),
            "当前为预发布版，暂无更新"
        );
    }

    #[test]
    fn offline_latest_never_recommends_downgrading_the_current_version() {
        let published = [release("0.1.2")];
        assert_eq!(
            release_status(&published, "0.1.3"),
            "当前 v0.1.3 高于公开最新 v0.1.2；不会提示降级"
        );
        assert_eq!(release_status(&published, "0.1.2"), "已是最新稳定版 v0.1.2");
        let newer = [release("0.1.4")];
        assert_eq!(
            release_status(&newer, "0.1.3"),
            "有新版 v0.1.4，可下载完整包升级"
        );
    }
}

impl PiggyPanel {
    pub(crate) fn update_sources(&self) -> Sources {
        Sources {
            proxy: self.view.proxy.clone(),
            ..self.update_sources.clone()
        }
    }
}

/// Trusted Ed25519 key for update manifests.
///
/// Order: environment hex, environment file, `<save>/piggy.update.pub`,
/// `<exe dir>/piggy.update.pub`. Release builds should ship the file next to
/// the panel; the env override exists for local probes.
pub(crate) fn update_public_key() -> Result<String, String> {
    if let Ok(value) = std::env::var("PIGGY_UPDATE_PUBKEY") {
        let value = value.trim();
        if !value.is_empty() {
            return Ok(value.to_string());
        }
    }
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_PUBKEY_FILE") {
        let text =
            std::fs::read_to_string(&path).map_err(|error| format!("读取更新公钥失败：{error}"))?;
        let text = text.trim();
        if !text.is_empty() {
            return Ok(text.to_string());
        }
    }
    let mut candidates = Vec::new();
    if let Some(root) = save_root() {
        candidates.push(root.join("piggy.update.pub"));
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("piggy.update.pub"));
    }
    for path in candidates {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let text = text.trim();
            if !text.is_empty() {
                return Ok(text.to_string());
            }
        }
    }
    Err("未配置更新公钥（piggy.update.pub 或 PIGGY_UPDATE_PUBKEY），拒绝安装".to_string())
}

pub(crate) fn safe_version_name(version: &str) -> String {
    version
        .chars()
        .map(|ch| match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => ch,
            _ => '_',
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct UpdateRetryState {
    pub(crate) failed_version: String,
    pub(crate) attempts: u32,
    pub(crate) next_at: i64,
    pub(crate) status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct UpdateRetryResult {
    pub(crate) ok: bool,
    pub(crate) version: String,
    pub(crate) at: i64,
    pub(crate) attempts: u32,
    pub(crate) status: String,
}

pub(crate) fn retry_state_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-state.json")
}

pub(crate) fn retry_result_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-result.json")
}

pub(crate) fn write_update_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("创建更新目录失败：{error}"))?;
    }
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let bytes =
        serde_json::to_vec_pretty(value).map_err(|error| format!("序列化更新状态失败：{error}"))?;
    std::fs::write(&temp, bytes).map_err(|error| format!("写入更新状态失败：{error}"))?;
    std::fs::rename(&temp, path).map_err(|error| format!("发布更新状态失败：{error}"))
}

pub(crate) fn update_failure_path(root: &Path) -> PathBuf {
    root.join("updates").join("install-failures.json")
}

pub(crate) fn read_update_failures(root: &Path) -> Option<u32> {
    let bytes = std::fs::read(update_failure_path(root)).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    value
        .get("count")
        .and_then(serde_json::Value::as_u64)
        .map(|count| count as u32)
}

pub(crate) fn write_update_failure(
    root: &Path,
    count: u32,
    version: &str,
    error: &str,
) -> Result<(), String> {
    write_update_json(
        &update_failure_path(root),
        &serde_json::json!({
            "count": count,
            "version": version,
            "error": error,
            "at": now_ms(),
        }),
    )
}

pub(crate) fn read_update_retry_state(root: &Path) -> Option<UpdateRetryState> {
    let bytes = std::fs::read(retry_state_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub(crate) fn read_update_retry_result(root: &Path) -> Option<UpdateRetryResult> {
    let bytes = std::fs::read(retry_result_path(root)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub(crate) fn retry_cancel_path(root: &Path) -> PathBuf {
    root.join("updates").join("retry-cancel")
}

/// Sleep in short chunks so a user cancel is observed promptly.
pub(crate) fn sleep_retry(root: &Path, millis: i64) -> bool {
    let end = now_ms().saturating_add(millis.max(0));
    loop {
        if retry_cancel_path(root).exists() {
            let _ = std::fs::remove_file(retry_cancel_path(root));
            return true;
        }
        let remaining = end.saturating_sub(now_ms());
        if remaining <= 0 {
            return false;
        }
        std::thread::sleep(Duration::from_millis(remaining.min(250) as u64));
    }
}

pub(crate) fn retry_delay_ms(base_ms: i64, attempts: u32) -> i64 {
    let shift = attempts.min(10);
    base_ms.saturating_mul(1i64 << shift).clamp(500, 600_000)
}

pub(crate) fn version_key(version: &str) -> String {
    version.trim().trim_start_matches('v').to_string()
}

/// Background retry after rollback: fetch a signed manifest that is not the
/// version that just failed, download/verify it, and leave a restart prompt.
pub(crate) fn run_update_retry(
    root: PathBuf,
    failed_version: String,
    mut attempts: u32,
    mut next_at: i64,
    sources: Sources,
) {
    let base_ms = std::env::var("PIGGY_UPDATE_RETRY_MS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(5_000)
        .max(500);
    let failed_version = version_key(&failed_version);
    let _ = std::fs::remove_file(retry_cancel_path(&root));
    loop {
        let delay = if next_at > 0 {
            next_at.saturating_sub(now_ms()).max(0)
        } else {
            retry_delay_ms(base_ms, attempts)
        };
        let state = UpdateRetryState {
            failed_version: failed_version.clone(),
            attempts,
            next_at: now_ms().saturating_add(delay),
            status: "等待后台重试".to_string(),
        };
        let _ = write_update_json(&retry_state_path(&root), &state);
        if sleep_retry(&root, delay) {
            return;
        }
        let result = match sources.check(false).map(|(_, m)| m) {
            Ok(Some(manifest)) if manifest.package.is_some() => {
                "已发现完整包，请在设置中确认安装".into()
            }
            Ok(Some(manifest)) if version_key(&manifest.version) != failed_version => {
                if retry_cancel_path(&root).exists() {
                    let _ = std::fs::remove_file(retry_cancel_path(&root));
                    return;
                }
                match download_update_with_progress(&sources, &manifest, false, None, None)
                    .and_then(|path| {
                        if retry_cancel_path(&root).exists() {
                            let _ = std::fs::remove_file(retry_cancel_path(&root));
                            return Err("已取消后台重试".to_string());
                        }
                        piggy_core::update::install_panel_binary(
                            &root,
                            &path,
                            &manifest.version,
                            now_ms(),
                        )
                    }) {
                    Ok(installed) => {
                        let _ = std::fs::remove_file(retry_state_path(&root));
                        let _ = write_update_json(
                            &retry_result_path(&root),
                            &UpdateRetryResult {
                                ok: true,
                                version: installed.version.clone(),
                                at: now_ms(),
                                attempts,
                                status: format!(
                                    "后台已装稳定版 v{} · 校验通过 · 重启生效",
                                    installed.version
                                ),
                            },
                        );
                        return;
                    }
                    Err(error) if error == "已取消后台重试" => return,
                    Err(error) => format!("后台下载 v{} 失败：{error}", manifest.version),
                }
            }
            Ok(Some(manifest)) => {
                format!("更新源仍是启动失败版本 v{}，等待稳定版", manifest.version)
            }
            Ok(None) => "已是最新，继续等待稳定版".to_string(),
            Err(error) => format!("后台检查更新失败：{error}"),
        };
        attempts = attempts.saturating_add(1);
        next_at = now_ms().saturating_add(retry_delay_ms(base_ms, attempts));
        let state = UpdateRetryState {
            failed_version: failed_version.clone(),
            attempts,
            next_at,
            status: result.clone(),
        };
        let _ = write_update_json(&retry_state_path(&root), &state);
        let _ = write_update_json(
            &retry_result_path(&root),
            &UpdateRetryResult {
                ok: false,
                version: failed_version.clone(),
                at: now_ms(),
                attempts,
                status: result,
            },
        );
    }
}

/// Download the artifact, verify its SHA-256, then atomically publish it.
pub(crate) const DOWNLOAD_CANCELLED: &str = "已取消下载";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PartMeta {
    pub(crate) version: String,
    pub(crate) size: u64,
    pub(crate) etag: Option<String>,
    pub(crate) last_modified: Option<String>,
    pub(crate) updated_at: i64,
}

pub(crate) fn part_validators_match(
    meta: &PartMeta,
    etag: Option<&str>,
    last_modified: Option<&str>,
) -> bool {
    if let Some(expected) = &meta.etag {
        return etag == Some(expected.as_str());
    }
    if let Some(expected) = &meta.last_modified {
        return last_modified == Some(expected.as_str());
    }
    false
}

pub(crate) fn if_range_value(meta: &PartMeta) -> Option<&str> {
    meta.etag.as_deref().or(meta.last_modified.as_deref())
}

pub(crate) fn part_meta_path(part: &Path) -> PathBuf {
    let name = part
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("piggy.part");
    part.with_file_name(format!("{name}.meta.json"))
}

pub(crate) fn read_part_meta(path: &Path) -> Option<PartMeta> {
    let bytes = std::fs::read(path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub(crate) fn write_part_meta(path: &Path, meta: &PartMeta) -> Result<(), String> {
    write_update_json(path, meta)
}

pub(crate) fn remove_part(part: &Path) {
    let _ = std::fs::remove_file(part);
    let _ = std::fs::remove_file(part_meta_path(part));
}

pub(crate) enum DownloadEvent {
    Progress(u64, u64),
    Restarted(String),
    Finished(PathBuf),
    Failed(String),
    Cancelled,
}

pub(crate) fn download_progress_text(version: &str, downloaded: u64, total: u64) -> String {
    let percent = if total > 0 {
        downloaded
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(0)
            .min(100)
    } else {
        0
    };
    format!(
        "正在下载 v{version}… {percent}%（{:.1}/{:.1} MB）",
        downloaded as f64 / 1_000_000.,
        total as f64 / 1_000_000.
    )
}

pub(crate) fn cleanup_update_temps() {
    let Some(root) = save_root() else {
        return;
    };
    let dir = root.join("updates");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    let ttl_secs = std::env::var("PIGGY_UPDATE_PART_TTL_SECS")
        .ok()
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(7 * 24 * 60 * 60)
        .max(0);
    let now = now_ms();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("piggy-") && name.contains(".tmp-") {
            let _ = std::fs::remove_file(path);
        } else if name.ends_with(".part") {
            let meta = read_part_meta(&part_meta_path(&path));
            let mtime = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|duration| duration.as_millis() as i64)
                .unwrap_or(0);
            let touched = meta.map(|meta| meta.updated_at).unwrap_or(mtime).max(mtime);
            if ttl_secs > 0 && now.saturating_sub(touched) > ttl_secs.saturating_mul(1000) {
                remove_part(&path);
            }
        } else if name.ends_with(".part.meta.json") {
            let part_name = name.trim_end_matches(".meta.json");
            if !dir.join(part_name).exists() {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

mod download;
pub(crate) use download::download_update_with_progress;

pub(crate) fn installation_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("无法确定安装目录")?;
    let panel = format!("piggy{}", std::env::consts::EXE_SUFFIX);
    if exe.file_name() == Some(std::ffi::OsStr::new(&panel)) {
        return Ok(dir.to_owned());
    }
    // Older binary-only updates run from save-data/updates. Only use the
    // original portable root passed by the parent, never the save folder.
    if let Some(path) = std::env::var_os("PIGGY_UPDATE_PUBKEY_FILE")
        && let Some(parent) = Path::new(&path).parent()
        && parent.join(&panel).is_file()
    {
        return Ok(parent.to_owned());
    }
    Err("无法定位便携安装目录，请使用完整包手动更新".into())
}
