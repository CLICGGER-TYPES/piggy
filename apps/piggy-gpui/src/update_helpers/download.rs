use super::*;
use std::fs::{File, TryLockError};

#[cfg(test)]
mod tests;

// A stable sidecar lock preserves Range resumption across runs. Never remove
// the lock file: a second opener must lock the same inode, even after a rename.
pub(super) fn lock_part(path: &Path) -> std::io::Result<Option<File>> {
    let file = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("part.lock"))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

struct PartLease {
    path: PathBuf,
    _lock: File,
    cancel: Option<Arc<AtomicBool>>,
}

impl PartLease {
    fn acquire(dir: &Path, version: &str, cancel: Option<Arc<AtomicBool>>) -> Result<Self, String> {
        let mut slot = 0;
        loop {
            let path = if slot == 0 {
                dir.join(format!("piggy-{version}.part"))
            } else {
                dir.join(format!("piggy-{version}.{slot}.part"))
            };
            if let Some(lock) = lock_part(&path).map_err(|e| format!("无法锁定下载文件：{e}"))?
            {
                return Ok(Self {
                    path,
                    _lock: lock,
                    cancel,
                });
            }
            slot += 1;
        }
    }

    fn check(&self) -> Result<(), String> {
        if self
            .cancel
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::SeqCst))
        {
            return Err(DOWNLOAD_CANCELLED.into());
        }
        Ok(())
    }
}

impl Drop for PartLease {
    fn drop(&mut self) {
        if self.check().is_err() {
            remove_part(&self.path);
        }
    }
}

pub(crate) fn download_update_with_progress(
    sources: &Sources,
    manifest: &piggy_core::update::UpdateManifest,
    include_rc: bool,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
) -> Result<PathBuf, String> {
    sources::verify_release(manifest, include_rc)?;
    let root = save_root().ok_or_else(|| "没有可写入的存档目录".to_string())?;
    let dir = root.join("updates");
    std::fs::create_dir_all(&dir).map_err(|error| format!("创建更新目录失败：{error}"))?;
    cleanup_update_temps();
    let agent = sources.download_agent()?;
    let mut error = String::new();
    for (index, url) in sources.downloads(manifest).iter().enumerate() {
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
        match download_from(
            &dir,
            &agent,
            url,
            manifest,
            cancel.clone(),
            progress.clone(),
        ) {
            Ok(path) => return Ok(path),
            Err(e) if e == DOWNLOAD_CANCELLED => return Err(e),
            Err(e) => error = e,
        }
    }
    Err(error)
}

fn download_from(
    dir: &Path,
    agent: &ureq::Agent,
    url: &str,
    manifest: &piggy_core::update::UpdateManifest,
    cancel: Option<Arc<AtomicBool>>,
    progress: Option<Sender<DownloadEvent>>,
) -> Result<PathBuf, String> {
    let expected_size = manifest.archive.size;
    let version = format!(
        "{}-archive",
        safe_version_name(manifest.version.trim_start_matches('v'))
    );
    let lease = PartLease::acquire(dir, &version, cancel.clone())?;
    lease.check()?;
    let temp = lease.path.clone();
    // The lease ends once the transfer finishes. Extraction can outlive it,
    // so a retry must never reuse a path an older extractor will unlink.
    let path = {
        static ARCHIVE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let id = ARCHIVE_ID.fetch_add(1, Ordering::Relaxed);
        temp.with_extension(format!("{}-{id}.bin", std::process::id()))
    };
    let meta_path = part_meta_path(&temp);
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

        lease.check()?;
        let mut request = agent.get(url);
        if resume > 0 {
            request = request.header("Range", format!("bytes={resume}-"));
            if let Some(value) = meta.as_ref().and_then(if_range_value) {
                request = request.header("If-Range", value);
            }
        }
        let response = request.call();
        lease.check()?;
        let mut response = response.map_err(|error| format!("HTTP 请求失败：{error}"))?;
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
        copy_reader(&mut reader, start, truncate)?;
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
        copy_reader(&mut reader, 0, true)?;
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

    lease.check()?;
    let downloaded = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if downloaded != expected_size {
        return Err(format!(
            "下载不完整（{downloaded}/{expected_size} 字节），可重试续传"
        ));
    }
    let bytes = std::fs::read(&temp).map_err(|error| format!("读取更新包失败：{error}"))?;
    // The caller verified this immutable manifest before trying any mirrors.
    // Check each completed transfer against its signed digest and byte count.
    let verified =
        piggy_core::update::verify_artifact(&bytes, expected_size, &manifest.archive.sha256);
    if let Err(error) = verified {
        remove_part(&temp);
        return Err(error);
    }
    lease.check()?;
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
            let read = reader.read(&mut buffer);
            if cancel
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::SeqCst))
            {
                return Err(DOWNLOAD_CANCELLED.into());
            }
            let read = read.map_err(|error| format!("读取更新包失败：{error}"))?;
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
