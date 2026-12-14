use crate::*;

mod sources;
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
    let parse = |version: &str| {
        version
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parse(left).cmp(&parse(right))
}

pub(crate) fn release_status(releases: &[StableRelease], current: &str) -> String {
    match releases.first() {
        Some(latest) => match compare_versions(&latest.version, current) {
            std::cmp::Ordering::Greater => {
                format!("有新版 v{}，可下载完整包升级", latest.version)
            }
            std::cmp::Ordering::Equal => format!("已是最新稳定版 v{current}"),
            std::cmp::Ordering::Less => format!(
                "当前 v{current} 高于公开最新 v{}；不会提示降级",
                latest.version
            ),
        },
        None => format!("当前版本 v{current}；暂无公开稳定版本列表"),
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
        let result = match sources.check().map(|(_, m)| m) {
            Ok(Some(manifest)) if version_key(&manifest.version) != failed_version => {
                if retry_cancel_path(&root).exists() {
                    let _ = std::fs::remove_file(retry_cancel_path(&root));
                    return;
                }
                match download_update_with_progress(&sources, &manifest, None, None).and_then(
                    |path| {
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
                    },
                ) {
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

pub(crate) fn download_update_with_progress(
    sources: &Sources,
    manifest: &piggy_core::update::UpdateManifest,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
) -> Result<PathBuf, String> {
    sources::verify_stable(manifest)?;
    let mut error = String::new();
    for (index, url) in sources.downloads(manifest)?.iter().enumerate() {
        if cancel.as_ref().is_some_and(|c| c.load(Ordering::SeqCst)) {
            return Err(DOWNLOAD_CANCELLED.into());
        }
        if index > 0
            && let Some(tx) = &progress
        {
            let _ = tx.send(DownloadEvent::Restarted(format!(
                "正在尝试下载镜像 {index}"
            )));
        }
        match download_from(sources, url, manifest, cancel.clone(), progress.clone()) {
            Ok(path) => return Ok(path),
            Err(e) if e == DOWNLOAD_CANCELLED => return Err(e),
            Err(e) => error = e,
        }
    }
    Err(error)
}

fn download_from(
    sources: &Sources,
    url: &str,
    manifest: &piggy_core::update::UpdateManifest,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
) -> Result<PathBuf, String> {
    let expected = manifest
        .sha256
        .as_deref()
        .ok_or_else(|| "清单未提供 SHA-256".to_string())?;
    let expected_size = manifest.size.ok_or_else(|| "清单未提供大小".to_string())?;
    let version = safe_version_name(manifest.version.trim_start_matches('v'));
    let root = save_root().ok_or_else(|| "没有可写入的存档目录".to_string())?;
    let dir = root.join("updates");
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建更新目录失败：{error}"))?;
    let path = dir.join(format!("piggy-{version}.bin"));
    let temp = dir.join(format!("piggy-{version}.part"));
    let meta_path = part_meta_path(&temp);
    cleanup_update_temps();
    let mut meta = read_part_meta(&meta_path);
    let mut resume = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if resume > expected_size {
        remove_part(&temp);
        resume = 0;
        meta = None;
    }
    let mut restart_reason: Option<String> = None;
    if resume > 0
        && meta
            .as_ref()
            .is_none_or(|meta| meta.version != version || meta.size != expected_size)
    {
        remove_part(&temp);
        resume = 0;
        meta = None;
        restart_reason = Some("断点校验信息缺失，已整包重下".to_string());
    }

    if url.starts_with("http://") || url.starts_with("https://") {
        let agent = sources.agent(120)?;
        if resume > 0 {
            let validators = meta
                .as_ref()
                .and_then(|meta| meta.etag.clone().or_else(|| meta.last_modified.clone()));
            if validators.is_none() {
                remove_part(&temp);
                resume = 0;
                restart_reason = Some("断点缺少 ETag/Last-Modified，已整包重下".to_string());
            } else {
                match agent.head(url).call() {
                    Ok(head) => {
                        let head_etag = head
                            .headers()
                            .get("etag")
                            .and_then(|value| value.to_str().ok())
                            .map(str::to_string);
                        let head_modified = head
                            .headers()
                            .get("last-modified")
                            .and_then(|value| value.to_str().ok())
                            .map(str::to_string);
                        let changed = meta.as_ref().is_some_and(|meta| {
                            !part_validators_match(
                                meta,
                                head_etag.as_deref(),
                                head_modified.as_deref(),
                            )
                        });
                        if changed {
                            remove_part(&temp);
                            resume = 0;
                            restart_reason = Some("服务端文件已变化，已丢弃断点重下".to_string());
                        }
                    }
                    Err(_) => {
                        remove_part(&temp);
                        resume = 0;
                        restart_reason = Some("无法校验断点，已整包重下".to_string());
                    }
                }
            }
        }
        if let (Some(reason), Some(tx)) = (&restart_reason, &progress) {
            let _ = tx.send(DownloadEvent::Restarted(reason.clone()));
        }

        let mut request = agent.get(url);
        if resume > 0 {
            request = request.header("Range", format!("bytes={resume}-"));
            if let Some(value) = meta.as_ref().and_then(if_range_value) {
                request = request.header("If-Range", value);
            }
        }
        let mut response = request
            .call()
            .map_err(|error| format!("HTTP 请求失败：{error}"))?;
        let status = response.status().as_u16();
        let response_etag = response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        let response_modified = response
            .headers()
            .get("last-modified")
            .and_then(|value| value.to_str().ok())
            .map(str::to_string);
        if resume > 0 && status == 206 {
            if let Some(meta) = &meta
                && let Some(etag) = &meta.etag
                && response_etag.as_deref() != Some(etag.as_str())
            {
                remove_part(&temp);
                return Err("服务端文件已变化，已丢弃断点，请重试".to_string());
            }
        } else if resume > 0 && status == 200 {
            let changed = meta.as_ref().is_some_and(|meta| {
                !part_validators_match(meta, response_etag.as_deref(), response_modified.as_deref())
            });
            remove_part(&temp);
            resume = 0;
            restart_reason = Some(if changed {
                "服务端文件已变化，已整包重下".to_string()
            } else {
                "服务器不支持 Range，已整包重下".to_string()
            });
            if let Some(tx) = &progress {
                let _ = tx.send(DownloadEvent::Restarted(restart_reason.clone().unwrap()));
            }
        } else if status != 200 && status != 206 {
            return Err(format!("HTTP 状态异常：{status}"));
        }
        let start = if status == 206 { resume } else { 0 };
        let truncate = status != 206;
        if resume == 0 || status == 200 {
            meta = Some(PartMeta {
                version: version.clone(),
                size: expected_size,
                etag: response_etag.clone(),
                last_modified: response_modified.clone(),
                updated_at: now_ms(),
            });
            if let Some(meta) = &meta {
                let _ = write_part_meta(&meta_path, meta);
            }
        } else if let Some(meta) = &mut meta {
            meta.updated_at = now_ms();
            let _ = write_part_meta(&meta_path, meta);
        }

        let throttle_ms = update_throttle_ms();
        let copy_reader = make_copy_reader(
            &temp,
            cancel.clone(),
            progress.clone(),
            expected_size,
            throttle_ms,
        );
        let mut reader = response.body_mut().as_reader();
        if let Err(error) = copy_reader(&mut reader, start, truncate) {
            if error == DOWNLOAD_CANCELLED {
                remove_part(&temp);
            }
            return Err(error);
        }
    } else {
        if resume > 0 {
            remove_part(&temp);
        }
        let mut reader =
            std::fs::File::open(url).map_err(|error| format!("读取更新包失败：{error}"))?;
        let throttle_ms = update_throttle_ms();
        let copy_reader = make_copy_reader(
            &temp,
            cancel.clone(),
            progress.clone(),
            expected_size,
            throttle_ms,
        );
        if let Err(error) = copy_reader(&mut reader, 0, true) {
            if error == DOWNLOAD_CANCELLED {
                remove_part(&temp);
            }
            return Err(error);
        }
        meta = Some(PartMeta {
            version: version.clone(),
            size: expected_size,
            etag: None,
            last_modified: None,
            updated_at: now_ms(),
        });
        if let Some(meta) = &meta {
            let _ = write_part_meta(&meta_path, meta);
        }
    }

    let downloaded = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if downloaded != expected_size {
        return Err(format!(
            "下载不完整（{downloaded}/{expected_size} 字节），可重试续传"
        ));
    }
    let bytes = std::fs::read(&temp).map_err(|error| format!("读取更新包失败：{error}"))?;
    if let Err(error) = piggy_core::update::verify_artifact(&bytes, expected_size, expected) {
        remove_part(&temp);
        return Err(error);
    }
    std::fs::rename(&temp, &path).map_err(|error| format!("落盘更新包失败：{error}"))?;
    let _ = std::fs::remove_file(part_meta_path(&temp));
    Ok(path)
}

pub(crate) fn update_throttle_ms() -> u64 {
    std::env::var("PIGGY_UPDATE_TEST_THROTTLE_MS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0)
        .min(1_000)
}

pub(crate) fn make_copy_reader(
    temp: &Path,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
    expected_size: u64,
    throttle_ms: u64,
) -> impl Fn(&mut dyn Read, u64, bool) -> Result<u64, String> + '_ {
    move |reader, start, truncate| {
        let mut out = if truncate {
            std::fs::File::create(temp).map_err(|error| format!("创建下载临时文件失败：{error}"))?
        } else {
            std::fs::OpenOptions::new()
                .append(true)
                .open(temp)
                .map_err(|error| format!("打开断点临时文件失败：{error}"))?
        };
        let mut downloaded = start;
        let mut chunks = 0u64;
        let mut buffer = [0u8; 65_536];
        loop {
            if cancel
                .as_ref()
                .is_some_and(|cancel| cancel.load(Ordering::SeqCst))
            {
                return Err(DOWNLOAD_CANCELLED.to_string());
            }
            let read = reader
                .read(&mut buffer)
                .map_err(|error| format!("读取更新包失败：{error}"))?;
            if read == 0 {
                break;
            }
            if downloaded.saturating_add(read as u64) > expected_size {
                return Err("更新包超过签名大小，已中止".into());
            }
            out.write_all(&buffer[..read])
                .map_err(|error| format!("写入更新包失败：{error}"))?;
            downloaded = downloaded.saturating_add(read as u64);
            chunks = chunks.saturating_add(1);
            if let Some(tx) = &progress
                && (chunks.is_multiple_of(32) || downloaded >= expected_size)
            {
                let _ = tx.send(DownloadEvent::Progress(
                    downloaded.min(expected_size),
                    expected_size,
                ));
            }
            if throttle_ms > 0 {
                std::thread::sleep(Duration::from_millis(throttle_ms));
            }
        }
        out.sync_all()
            .map_err(|error| format!("同步更新包失败：{error}"))?;
        if let Some(tx) = &progress {
            let _ = tx.send(DownloadEvent::Progress(
                downloaded.min(expected_size),
                expected_size,
            ));
        }
        Ok(downloaded)
    }
}
