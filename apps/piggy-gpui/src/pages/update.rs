use crate::update_helpers::*;
use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn include_rc(&self) -> bool {
        self.save
            .as_ref()
            .is_some_and(|save| save.include_prerelease_updates)
    }

    pub(crate) fn toggle_rc(&mut self, cx: &mut Context<Self>) {
        if self.update_progress.is_some()
            || self.staged_archive.is_some()
            || self.update_installed.is_some()
        {
            self.notice = Some("请先取消下载或完成更新".into());
        } else if let Some(mut save) = self.save.clone() {
            save.include_prerelease_updates = !save.include_prerelease_updates;
            match self.write_candidate(&save) {
                Ok(_) => {
                    if let Some(pending) = &mut self.retry_save {
                        pending.candidate.include_prerelease_updates =
                            save.include_prerelease_updates;
                    }
                    self.save = Some(save);
                    self.stable_releases = offline_history_releases();
                    self.release_discovery_available = false;
                    self.release_discovery_refreshing = false;
                    self.start_update_check(cx);
                    self.refresh_release_list(cx);
                }
                Err(error) => self.notice = Some(format!("偏好保存失败：{error}")),
            }
        } else {
            self.notice = Some("请先创建存档".into());
        }
        cx.notify();
    }

    pub(crate) fn start_release_discovery(&mut self, cx: &mut Context<Self>) {
        if self.release_discovery_started {
            return;
        }
        self.release_discovery_started = true;
        cx.spawn(async move |this, cx| {
            loop {
                let _ = this.update(cx, |state, cx| state.refresh_release_list(cx));
                Timer::after(Duration::from_secs(6 * 60 * 60)).await;
            }
        })
        .detach();
    }

    pub(crate) fn refresh_release_list(&mut self, cx: &mut Context<Self>) {
        if self.release_discovery_refreshing {
            return;
        }
        self.release_discovery_refreshing = true;
        let include_rc = self.include_rc();
        let sources = self.update_sources();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(sources.discover_releases(include_rc));
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(150)).await;
                match rx.try_recv() {
                    Ok(Ok(mut releases)) => {
                        for known in update_helpers::offline_history_releases() {
                            if !releases
                                .iter()
                                .any(|release| release.version == known.version)
                            {
                                releases.push(known);
                            }
                        }
                        releases.sort_by(|left, right| {
                            update_helpers::compare_versions(&right.version, &left.version)
                        });
                        let _ = this.update(cx, |state, cx| {
                            if state.include_rc() != include_rc {
                                return;
                            }
                            state.stable_releases = releases;
                            if state.include_rc() != include_rc {
                                return;
                            }
                            state.release_discovery_refreshing = false;
                            state.release_discovery_available = true;
                            if state.update_manifest.is_some()
                                || state.update_progress.is_some()
                                || state.staged_archive.is_some()
                            {
                                cx.notify();
                                return;
                            }
                            state.update_status = Some(update_helpers::release_status(
                                &state.stable_releases,
                                piggy_core::VERSION,
                            ));
                            cx.notify();
                        });
                        break;
                    }
                    Ok(Err(_)) | Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            if state.include_rc() != include_rc {
                                return;
                            }
                            state.release_discovery_refreshing = false;
                            state.release_discovery_available = false;
                            if state.update_manifest.is_some()
                                || state.update_progress.is_some()
                                || state.staged_archive.is_some()
                            {
                                cx.notify();
                                return;
                            }
                            state.update_status =
                                Some("网络暂不可用；可查看内置历史版本和官方入口".into());
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                }
            }
        })
        .detach();
    }

    pub(crate) fn mark_discovery_read(&mut self) {
        let version = self
            .latest_update_release()
            .map(|release| release.version.clone())
            .or_else(|| {
                self.update_manifest
                    .as_ref()
                    .map(|manifest| manifest.version.clone())
            });
        let Some(version) = version else {
            return;
        };
        if self.update_read_version.as_deref() == Some(&version) {
            return;
        }
        if let Some(root) = save_root()
            && update_helpers::mark_update_read(&root, &version).is_ok()
        {
            self.update_read_version = Some(version);
        }
    }

    pub(crate) fn latest_update_release(&self) -> Option<&update_helpers::StableRelease> {
        self.stable_releases.iter().find(|release| {
            update_helpers::compare_versions(&release.version, piggy_core::VERSION)
                == std::cmp::Ordering::Greater
        })
    }

    pub(crate) fn start_history_switch(&mut self, version: String, cx: &mut Context<Self>) {
        if self
            .history_switch_status
            .as_deref()
            .is_some_and(|status| status.starts_with("正在准备"))
        {
            return;
        }
        if !update_helpers::history::supported(&version) {
            self.history_switch_status = Some("此版本仅支持查看官方发布页。".into());
            cx.notify();
            return;
        }
        let Some(root) = save_root() else {
            self.history_switch_status = Some("当前无法创建独立版本目录。".into());
            cx.notify();
            return;
        };
        self.confirm_history_version = None;
        self.history_switch_status = Some(format!("正在准备 v{version} 独立版本…"));
        let (tx, rx) = std::sync::mpsc::channel();
        let launch_version = version.clone();
        std::thread::spawn(move || {
            let _ = tx.send(update_helpers::history::launch(&launch_version, &root));
        });
        let version_for_ui = version.clone();
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(150)).await;
                match rx.try_recv() {
                    Ok(Ok(())) => {
                        let _ = this.update(cx, |state, cx| {
                            state.history_switch_status = Some(format!(
                                "已请求打开 v{version_for_ui} 独立版本；如需返回，请关闭该版本窗口并照常启动当前版。"
                            ));
                            cx.notify();
                        });
                        break;
                    }
                    Ok(Err(error)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.history_switch_status = Some(
                                format!("切换未完成：{error}。当前版本与原存档未更改。"),
                            );
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            state.history_switch_status = Some(
                                "切换进程异常结束；当前版本与原存档未更改。".into(),
                            );
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn start_update_check(&mut self, cx: &mut Context<Self>) {
        if self.update_progress.is_some() {
            return;
        }
        self.update_check_id = self.update_check_id.wrapping_add(1);
        let check_id = self.update_check_id;
        let include_rc = self.include_rc();
        let official_source = update_source() == piggy_core::update::RELEASE_API;
        let sources = self.update_sources();
        self.update_status = Some(
            if official_source {
                "正在检查 GitHub…"
            } else {
                "正在检查自定义源…"
            }
            .to_string(),
        );
        if !self.dev.fake_update {
            self.dev.update_read = false;
        }
        self.update_manifest = None;
        self.update_error = None;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(sources.check(include_rc));
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(150)).await;
                match rx.try_recv() {
                    Ok(result) => {
                        let _ = this.update(cx, |state, cx| {
                            if check_id != state.update_check_id {
                                return;
                            }
                            match result {
                                Ok((source, Some(manifest))) => {
                                    state.update_status = Some(format!(
                                        "{source} · 发现新版本 v{}",
                                        manifest.version
                                    ));
                                    state.update_manifest = Some(manifest);
                                }
                                Ok((source, None)) => {
                                    state.update_status = Some(
                                        if official_source && state.release_discovery_available {
                                            update_helpers::release_status(
                                                &state.stable_releases,
                                                piggy_core::VERSION,
                                            )
                                        } else if state.latest_update_release().is_some() {
                                            let release = state
                                                .latest_update_release()
                                                .expect("checked latest release");
                                            format!("有新版 v{}，可下载完整包升级", release.version)
                                        } else if official_source {
                                            format!(
                                                "{source} · 当前 v{} 无更新",
                                                piggy_core::VERSION
                                            )
                                        } else {
                                            format!("{source} · 暂无可用更新")
                                        },
                                    );
                                    state.update_manifest = None;
                                }
                                Err(_) => {
                                    if !state.release_discovery_refreshing {
                                        state.update_status = Some(if !official_source {
                                            "自定义更新源不可用或清单校验未通过；当前版本未更改"
                                                .into()
                                        } else if state.release_discovery_available {
                                            update_helpers::release_status(
                                                &state.stable_releases,
                                                piggy_core::VERSION,
                                            )
                                        } else {
                                            "网络暂不可用；可查看内置历史版本和官方入口".into()
                                        });
                                    }
                                    state.update_manifest = None;
                                }
                            }
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                    Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            if state.update_check_id != check_id {
                                return;
                            }
                            state.update_status = Some("更新检查线程异常退出".to_string());
                            cx.notify();
                        });
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn start_update_download(
        &mut self,
        manifest: piggy_core::update::UpdateManifest,
        cx: &mut Context<Self>,
    ) {
        if self.update_progress.is_some() {
            return;
        }
        self.update_status = Some(format!("准备下载 v{}…", manifest.version));
        self.update_error = None;
        let archive = manifest.package.is_some();
        let include_rc = self.include_rc();
        let total = manifest
            .package
            .as_ref()
            .map(|p| p.size)
            .or(manifest.size)
            .unwrap_or(0);
        self.update_progress = Some((0, total));
        self.update_fallback = None;
        let cancel = Arc::new(AtomicBool::new(false));
        self.update_cancel = Some(cancel.clone());
        cleanup_update_temps();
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
                if !archive {
                    return Ok(path);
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
                Ok(path) => DownloadEvent::Finished(path),
                Err(error) if error == DOWNLOAD_CANCELLED => DownloadEvent::Cancelled,
                Err(error) => DownloadEvent::Failed(error),
            };
            let _ = tx.send(event);
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(100)).await;
                match rx.try_recv() {
                    Ok(DownloadEvent::Progress(downloaded, total)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = Some((downloaded, total));
                            let mut text = download_progress_text(&version, downloaded, total);
                            if let Some(reason) = &state.update_fallback {
                                text = format!("{reason} · {text}");
                            }
                            state.update_status = Some(text);
                            cx.notify();
                        });
                    }
                    Ok(DownloadEvent::Restarted(reason)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_fallback = Some(reason.clone());
                            state.update_status = Some(reason);
                            cx.notify();
                        });
                    }
                    Ok(DownloadEvent::Finished(path)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            if archive {
                                state.staged_archive = Some(version_key(&version));
                                state.update_status =
                                    Some(format!("v{version} 已验证，重启后生效"));
                                state.update_error = None;
                                cx.notify();
                                return;
                            }
                            match save_root() {
                                Some(root) => match piggy_core::update::install_panel_binary(
                                    &root,
                                    &path,
                                    &version,
                                    now_ms(),
                                ) {
                                    Ok(installed) => {
                                        let installed_version = installed.version.clone();
                                        state.update_installed = Some(installed);
                                        state.update_error = None;
                                        state.update_status = Some(format!(
                                            "已装 v{installed_version} · 校验通过 · 重启生效"
                                        ));
                                    }
                                    Err(error) => {
                                        state.update_failures =
                                            state.update_failures.saturating_add(1);
                                        state.update_error = Some(error.clone());
                                        let count = state.update_failures;
                                        let _ =
                                            write_update_failure(&root, count, &version, &error);
                                        state.update_status =
                                            Some(format!("安装失败（第 {count} 次）：{error}"));
                                    }
                                },
                                None => {
                                    state.update_failures = state.update_failures.saturating_add(1);
                                    state.update_error = Some("没有可写入的存档目录".to_string());
                                    state.update_status = Some(format!(
                                        "安装失败（第 {} 次）：没有可写入的存档目录",
                                        state.update_failures
                                    ));
                                }
                            }
                            cx.notify();
                        });
                        break;
                    }
                    Ok(DownloadEvent::Cancelled) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            state.update_error = Some("下载已取消".to_string());
                            state.update_status = Some("已取消下载，可重新下载安装".to_string());
                            cx.notify();
                        });
                        break;
                    }
                    Ok(DownloadEvent::Failed(error)) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_fallback = None;
                            state.update_failures = state.update_failures.saturating_add(1);
                            state.update_error = Some(error.clone());
                            let count = state.update_failures;
                            if let Some(root) = save_root() {
                                let _ = write_update_failure(&root, count, &version, &error);
                            }
                            state.update_status =
                                Some(format!("第 {count} 次下载未完成，请重试或使用下方备用下载"));
                            cx.notify();
                        });
                        break;
                    }
                    Err(TryRecvError::Empty) => continue,
                    Err(TryRecvError::Disconnected) => {
                        let _ = this.update(cx, |state, cx| {
                            state.update_progress = None;
                            state.update_cancel = None;
                            state.update_error = Some("下载线程异常退出".to_string());
                            state.update_status = Some("下载线程异常退出".to_string());
                            cx.notify();
                        });
                        break;
                    }
                }
            }
        })
        .detach();
    }

    pub(crate) fn cancel_update_download(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = &self.update_cancel {
            cancel.store(true, Ordering::SeqCst);
            self.update_status = Some("正在取消下载…".to_string());
            cx.notify();
        }
    }

    pub(crate) fn start_update_heartbeat(&mut self, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            return;
        };
        let Some(installed) = piggy_core::update::read_installed_update(&root) else {
            return;
        };
        let Ok(current) = std::env::current_exe() else {
            return;
        };
        if current != installed.binary || installed.version != piggy_core::VERSION {
            return;
        }
        cx.spawn(async move |_this, _cx| {
            loop {
                let Some(root) = save_root() else {
                    return;
                };
                let Some(current) = piggy_core::update::read_installed_update(&root) else {
                    return;
                };
                if current.binary != installed.binary {
                    return;
                }
                if piggy_core::update::write_heartbeat(&root, &installed, now_ms()).is_err() {
                    return;
                }
                Timer::after(Duration::from_millis(1_000)).await;
            }
        })
        .detach();
    }

    pub(crate) fn cancel_rollback_retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            self.notice = Some("没有可取消的后台更新重试。".to_string());
            cx.notify();
            return;
        };
        let Some(state) = self.retry_state.clone() else {
            self.notice = Some("没有进行中的后台更新重试。".to_string());
            cx.notify();
            return;
        };
        if self.retry_running {
            let _ = std::fs::write(retry_cancel_path(&root), b"1");
        }
        let _ = std::fs::remove_file(retry_state_path(&root));
        let _ = write_update_json(
            &retry_result_path(&root),
            &UpdateRetryResult {
                ok: false,
                version: state.failed_version.clone(),
                at: now_ms(),
                attempts: state.attempts,
                status: "已取消后台更新重试".to_string(),
            },
        );
        self.retry_state = None;
        self.retry_running = false;
        self.update_status = Some("已取消后台更新重试".to_string());
        self.notice = Some("已取消后台更新重试，可在设置页手动检查更新。".to_string());
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn start_rollback_retry(&mut self, cx: &mut Context<Self>) {
        if !cfg!(test) && !self.panel_lock.owned() {
            return;
        }
        let state = self.retry_state.clone();
        let rollback = self.update_rollback.clone();
        let Some((failed_version, attempts, next_at, resumed)) = state
            .map(|state| (state.failed_version, state.attempts, state.next_at, true))
            .or_else(|| rollback.map(|rollback| (rollback.version, 0, 0, false)))
        else {
            return;
        };
        let Some(root) = save_root() else {
            return;
        };
        if !self.retry_running {
            self.retry_running = true;
            if resumed {
                self.update_status = Some(format!(
                    "后台重试已恢复（第 {} 次）",
                    attempts.saturating_add(1)
                ));
            }
            self.retry_state = Some(UpdateRetryState {
                failed_version: failed_version.clone(),
                attempts,
                next_at,
                status: if resumed {
                    "后台重试已恢复".to_string()
                } else {
                    "等待后台重试".to_string()
                },
            });
            let sources = self.update_sources();
            std::thread::spawn(move || {
                run_update_retry(root, failed_version, attempts, next_at, sources);
            });
        }
        if self.retry_watch_started {
            return;
        }
        self.retry_watch_started = true;
        let Some(root) = save_root() else {
            return;
        };
        cx.spawn(async move |this, cx| {
            let mut last_at = 0i64;
            loop {
                Timer::after(Duration::from_millis(500)).await;
                if let Some(state) = read_update_retry_state(&root) {
                    let _ = this.update(cx, |panel, cx| {
                        panel.retry_state = Some(state.clone());
                        cx.notify();
                    });
                }
                let Some(result) = read_update_retry_result(&root) else {
                    continue;
                };
                if result.at == last_at {
                    continue;
                }
                last_at = result.at;
                let ok = result.ok;
                let version = result.version.clone();
                let status = result.status.clone();
                let _ = this.update(cx, |state, cx| {
                    state.update_status = Some(status.clone());
                    if ok {
                        state.update_installed = piggy_core::update::read_installed_update(&root);
                        state.notice = Some(format!("后台已装稳定版 v{version} · 重启生效"));
                        state.retry_running = false;
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn restart_for_update(&mut self, cx: &mut Context<Self>) {
        if self.staged_archive.is_some() || self.update_installed.is_some() {
            self.online.disconnect();
            self.stop_runtime_for_update();
        }
        if let Some(version) = self.staged_archive.clone() {
            match installation_dir().and_then(|root| apply_staged(&root, &version)) {
                Ok(()) => cx.quit(),
                Err(error) => {
                    self.staged_archive = None;
                    self.update_status = Some(format!("更新未完成：{error}"));
                    self.update_error = Some(error);
                    cx.notify();
                }
            }
            return;
        }
        let Some(installed) = self.update_installed.clone() else {
            self.notice = Some("没有已安装的更新。".to_string());
            cx.notify();
            return;
        };
        let Some(root) = save_root() else {
            self.notice = Some("没有可写入的存档目录".into());
            cx.notify();
            return;
        };
        let _ = piggy_core::update::write_attempt(&root, &installed, now_ms());
        if let Err(error) = launch_update(&root, &installed) {
            let rollback = piggy_core::update::rollback_installed(
                &root,
                &installed,
                now_ms(),
                "新二进制无法启动",
            );
            self.update_installed = None;
            self.update_status = Some(format!("v{} 启动失败，已回滚", installed.version));
            self.notice = Some(match rollback {
                Ok(_) => format!(
                    "更新 v{} 启动失败，已回滚到 v{}",
                    installed.version,
                    piggy_core::VERSION
                ),
                Err(rollback_error) => {
                    format!(
                        "重启到 v{} 失败：{error}；回滚失败：{rollback_error}",
                        installed.version
                    )
                }
            });
        } else {
            cx.quit();
        }
        cx.notify();
    }
}
