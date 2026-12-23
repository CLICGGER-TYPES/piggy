use super::*;

fn active(slot: &Option<Arc<AtomicBool>>, token: &Arc<AtomicBool>) -> bool {
    slot.as_ref()
        .is_some_and(|current| Arc::ptr_eq(current, token))
        && !token.load(Ordering::SeqCst)
}

fn cancel_active(slot: &mut Option<Arc<AtomicBool>>) -> bool {
    if let Some(token) = slot.take() {
        token.store(true, Ordering::SeqCst);
        true
    } else {
        false
    }
}

impl PiggyPanel {
    pub(super) fn begin_download(&mut self) -> Arc<AtomicBool> {
        let token = Arc::new(AtomicBool::new(false));
        self.update_cancel = Some(token.clone());
        token
    }

    pub(super) fn download_active(&self, token: &Arc<AtomicBool>) -> bool {
        active(&self.update_cancel, token)
    }

    fn clear_download(&mut self) {
        self.update_cancel = None;
        self.update_progress = None;
        self.update_fallback = None;
    }

    pub(crate) fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        if !cancel_active(&mut self.update_cancel) {
            return;
        }
        self.clear_download();
        if self.history_busy {
            self.history_busy = false;
            self.history_switch_status = Some("已取消历史版本下载".into());
        } else {
            self.update_error = None;
            self.update_status = Some("已取消下载".into());
        }
        cx.notify();
    }

    pub(crate) fn start_update_download(
        &mut self,
        manifest: piggy_core::update::UpdateManifest,
        cx: &mut Context<Self>,
    ) {
        if self.update_cancel.is_some() || self.update_checking {
            return;
        }
        self.update_status = Some(format!("准备下载 v{}…", manifest.version));
        self.update_error = None;
        let include_rc = self.include_rc();
        let total = manifest.archive.size;
        self.update_progress = Some((0, total));
        self.update_fallback = None;
        let token = self.begin_download();
        let cancel = token.clone();
        let version = manifest.version.clone();
        let sources = self.update_sources();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = download_update_with_progress(
                &sources,
                &manifest,
                include_rc,
                Some(cancel.clone()),
                Some(tx.clone()),
            )
            .and_then(|path| {
                // Same-version archives share a staging directory. Recheck ownership
                // after waiting so an older task can never replace a newer tree.
                static STAGING: std::sync::Mutex<()> = std::sync::Mutex::new(());
                let _guard = STAGING.lock().unwrap_or_else(|err| err.into_inner());
                if cancel.load(Ordering::SeqCst) {
                    let _ = std::fs::remove_file(path);
                    return Err(DOWNLOAD_CANCELLED.into());
                }
                let staged = stage_verified_archive(
                    &path,
                    &installation_dir()?,
                    &version_key(&manifest.version),
                );
                let _ = std::fs::remove_file(&path);
                if cancel.load(Ordering::SeqCst) {
                    return Err(DOWNLOAD_CANCELLED.into());
                }
                staged
            });
            let event = match result {
                Ok(_) => DownloadEvent::Finished,
                Err(error) if error == DOWNLOAD_CANCELLED => DownloadEvent::Cancelled,
                Err(error) => DownloadEvent::Failed(error),
            };
            let _ = tx.send(event);
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(100)).await;
                if token.load(Ordering::SeqCst) {
                    break;
                }
                // Drain progress bursts without delaying the final event.
                let mut event = match rx.try_recv() {
                    Ok(event) => event,
                    Err(TryRecvError::Empty) => continue,
                    Err(TryRecvError::Disconnected) => {
                        DownloadEvent::Failed("下载线程异常退出".into())
                    }
                };
                while matches!(event, DownloadEvent::Progress(..)) {
                    let Ok(next) = rx.try_recv() else { break };
                    event = next;
                }
                let more = this.update(cx, |state, cx| {
                    if !state.download_active(&token) {
                        return false;
                    }
                    cx.notify();
                    match event {
                        DownloadEvent::Progress(done, total) => {
                            state.update_progress = Some((done, total));
                            state.update_status =
                                Some(download_progress_text(&version, done, total));
                            return true;
                        }
                        DownloadEvent::Restarted(reason) => {
                            state.update_fallback = Some(reason);
                            return true;
                        }
                        _ => {}
                    }
                    state.clear_download();
                    match event {
                        DownloadEvent::Finished => state.restart_for_update(&version, cx),
                        DownloadEvent::Cancelled => state.update_status = Some("已取消下载".into()),
                        DownloadEvent::Failed(error) => {
                            state.update_failures = state.update_failures.saturating_add(1);
                            state.update_error = Some(error.clone());
                            if let Some(root) = save_root() {
                                let _ = write_update_failure(
                                    &root,
                                    state.update_failures,
                                    &version,
                                    &error,
                                );
                            }
                            state.update_status = Some("下载未完成".into());
                        }
                        _ => unreachable!(),
                    }
                    false
                });
                if !matches!(more, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancellation_rejects_late_progress_and_install_even_after_retry() {
        let first = Arc::new(AtomicBool::new(false));
        let mut slot = Some(first.clone());
        assert!(active(&slot, &first));
        let start = std::time::Instant::now();
        assert!(cancel_active(&mut slot));
        assert!(slot.is_none() && first.load(Ordering::SeqCst));
        assert!(start.elapsed() < Duration::from_millis(100));
        let retry = Arc::new(AtomicBool::new(false));
        slot = Some(retry.clone());
        assert!(!active(&slot, &first));
        assert!(active(&slot, &retry));
        // Even an already-queued event with no cancellation flag must match ownership.
        assert!(!active(&slot, &Arc::new(AtomicBool::new(false))));
    }
}
