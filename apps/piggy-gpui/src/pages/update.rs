use crate::update_helpers::*;
use crate::*;
use gpui::prelude::*;

mod download;

impl PiggyPanel {
    pub(crate) fn include_rc(&self) -> bool {
        self.save
            .as_ref()
            .is_some_and(|save| save.include_prerelease_updates)
    }

    pub(crate) fn toggle_rc(&mut self, cx: &mut Context<Self>) {
        if self.update_progress.is_some() {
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
                    self.history_filter = Default::default();
                    self.history_page = 0;
                    self.confirm_history_version = None;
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
                            state.release_discovery_refreshing = false;
                            state.release_discovery_available = true;
                            if state.update_checking
                                || state.update_check_failed
                                || state.update_manifest.is_some()
                                || state.update_progress.is_some()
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
                            if state.update_checking
                                || state.update_check_failed
                                || state.update_manifest.is_some()
                                || state.update_progress.is_some()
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
        if self.update_cancel.is_some() {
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
        self.history_busy = true;
        let cancel = self.begin_download();
        let worker_cancel = cancel.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let result = update_helpers::history::launch(&version, &root, &worker_cancel);
            let _ = tx.send(result.map(|()| version));
        });
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_millis(100)).await;
                if cancel.load(Ordering::SeqCst) {
                    break;
                }
                let result = match rx.try_recv() {
                    Err(TryRecvError::Empty) => continue,
                    Ok(Ok(version)) => format!("已打开 v{version}，关闭后可返回当前版"),
                    _ => "未能打开历史版本，请检查网络或手动下载。原存档未更改。".into(),
                };
                let _ = this.update(cx, |state, cx| {
                    if state.download_active(&cancel) {
                        state.history_busy = false;
                        state.update_cancel = None;
                        state.history_switch_status = Some(result);
                        cx.notify();
                    }
                });
                break;
            }
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn start_update_check(&mut self, cx: &mut Context<Self>) {
        if self.update_progress.is_some() {
            return;
        }
        self.update_checking = true;
        self.update_check_failed = false;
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
                            state.update_checking = false;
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
                                            format!("有新版 v{}，可在下方手动下载", release.version)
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
                                    state.update_check_failed = true;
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
                            state.update_checking = false;
                            state.update_check_failed = true;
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

    fn restart_for_update(&mut self, version: &str, cx: &mut Context<Self>) {
        // A failed save may have appeared while downloading. Don't discard it on restart.
        if self.retry_save.is_some() {
            self.notice = Some("请先重试保存，再更新".into());
            return;
        }
        self.online.disconnect();
        self.stop_runtime_for_update();
        match installation_dir().and_then(|root| apply_staged(&root, &version_key(version))) {
            Ok(()) => cx.quit(),
            Err(error) => {
                self.update_status = Some(format!("更新未完成：{error}"));
                self.update_error = Some(error);
                cx.notify();
            }
        }
    }
}
