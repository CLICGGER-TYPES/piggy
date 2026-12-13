use crate::update_helpers::*;
use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn start_update_check(&mut self, cx: &mut Context<Self>) {
        if self.update_progress.is_some() {
            return;
        }
        self.update_check_id = self.update_check_id.wrapping_add(1);
        let check_id = self.update_check_id;
        let sources = self.update_sources();
        self.update_status = Some(
            if update_source() == piggy_core::update::RELEASE_API {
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
            let _ = tx.send(sources.check());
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
                                    state.update_status = Some(format!("{source} · 已是最新"));
                                    state.update_manifest = None;
                                }
                                Err(error) => {
                                    state.update_status = Some(error);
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
        let total = manifest.size.unwrap_or(0);
        self.update_progress = Some((0, total));
        self.update_fallback = None;
        let cancel = Arc::new(AtomicBool::new(false));
        self.update_cancel = Some(cancel.clone());
        cleanup_update_temps();
        let version = manifest.version.clone();
        let sources = self.update_sources();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result =
                download_update_with_progress(&sources, &manifest, Some(cancel), Some(tx.clone()));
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
        let Some(installed) = self.update_installed.clone() else {
            self.notice = Some("没有已安装的更新。".to_string());
            cx.notify();
            return;
        };
        if let Some(root) = save_root() {
            let _ = piggy_core::update::write_attempt(&root, &installed, now_ms());
            if let Ok(current) = std::env::current_exe() {
                spawn_update_watchdog(&root, &installed, &current);
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            let error = std::process::Command::new(&installed.binary).exec();
            let rollback = save_root().map(|root| {
                piggy_core::update::rollback_installed(
                    &root,
                    &installed,
                    now_ms(),
                    "新二进制无法启动",
                )
            });
            self.update_installed = None;
            self.update_status = Some(format!("v{} 启动失败，已回滚", installed.version));
            self.notice = Some(match rollback {
                Some(Ok(_)) => format!(
                    "更新 v{} 启动失败，已回滚到 v{}",
                    installed.version,
                    piggy_core::VERSION
                ),
                Some(Err(rollback_error)) => {
                    format!(
                        "重启到 v{} 失败：{error}；回滚失败：{rollback_error}",
                        installed.version
                    )
                }
                None => format!("重启到 v{} 失败：{error}", installed.version),
            });
        }
        #[cfg(not(unix))]
        {
            match std::process::Command::new(&installed.binary).spawn() {
                Ok(_) => std::process::exit(0),
                Err(error) => {
                    self.notice = Some(format!("重启到 v{} 失败：{error}", installed.version));
                }
            }
        }
        cx.notify();
    }
}
