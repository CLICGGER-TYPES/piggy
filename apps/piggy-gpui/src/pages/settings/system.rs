use super::*;

impl PiggyPanel {
    pub(super) fn save_settings(
        &mut self,
        content: PanelFrame,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        let cloud_switch = switch("setting-cloud-save", self.view.cloud_save).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_setting("cloudSave", Value::Bool(!this.view.cloud_save), window, cx);
            }),
        );
        let cloud_sync = mini_button("cloud-sync", "立即同步", true)
            .on_click(cx.listener(|this, _, window, cx| this.sync_cloud_save(window, cx)));
        let cloud_note = if self.view.cloud_last_sync > 0 {
            format!(
                "最近同步：{} · 本地目录",
                format_cloud_time(self.view.cloud_last_sync)
            )
        } else {
            "尚未同步；本地目录副本，不接外部云服务".to_string()
        };

        let backup_count = self
            .store
            .as_ref()
            .and_then(|store| store.backup_files().ok())
            .map(|files| files.len())
            .unwrap_or(0);
        let save_info = match &self.store {
            Some(store) => {
                let path = store.native_path();
                let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
                let schema = self
                    .save
                    .as_ref()
                    .map(|save| save.schema_version)
                    .unwrap_or(0);
                format!(
                    "{} · schema v{} · {:.1} KB · {} 份备份",
                    path.display(),
                    schema,
                    size as f64 / 1024.,
                    backup_count
                )
            }
            None => "没有找到可写入的存档目录".to_string(),
        };
        let clean_backups = mini_button("prune-backups", "清理旧备份", false).on_click(
            cx.listener(|this, _, window, cx| {
                let result = match &this.store {
                    Some(store) => store.prune_backups(10).map_err(|error| error.to_string()),
                    None => Err("没有可清理的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(removed) => format!("清理了 {removed} 份旧备份，保留最近 10 份"),
                    Err(error) => format!("清理失败：{error}"),
                });
                this.resize_panel(window, cx);
                cx.notify();
            }),
        );

        let export_diagnostics = mini_button("export-diagnostics", "导出诊断", false).on_click(
            cx.listener(move |this, _, window, cx| {
                let result = match save_root() {
                    Some(root) => write_diagnostics(
                        &root,
                        this.save.as_ref(),
                        backup_count,
                        this.update_status.as_deref(),
                    )
                    .map(|path| format!("诊断已导出：{}", path.display()))
                    .map_err(|error| error.to_string()),
                    None => Err("没有可写入的存档目录".to_string()),
                };
                this.notice = Some(match result {
                    Ok(message) => message,
                    Err(error) => format!("导出失败：{error}"),
                });
                this.resize_panel(window, cx);
                cx.notify();
            }),
        );
        let archive_actions = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(clean_backups)
            .child(export_diagnostics);

        let dir = self
            .cloud_dir_input
            .get_or_insert_with(|| {
                cx.new(|cx| {
                    TextField::new(
                        self.view.cloud_dir.clone(),
                        "默认使用存档下的 cloud-save",
                        None,
                        cx,
                    )
                })
            })
            .clone();
        let directory = div()
            .flex()
            .gap(px(6.))
            .items_center()
            .child(div().flex_1().min_w_0().child(dir.clone()))
            .child(
                mini_button("cloud-dir-save", "保存", false).on_click(cx.listener(
                    move |this, _, window, cx| {
                        let path = dir.read(cx).content().trim().to_owned();
                        this.apply_setting("cloudDir", path.into(), window, cx);
                    },
                )),
            );
        content
            .child(setting_body_block(
                "存档包",
                "支持旧版 JSON 和 ZIP，导入前自动备份",
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        mini_button("export-save-pack", "导出 ZIP", false)
                            .on_click(cx.listener(|this, _, _, cx| this.export_save_pack(cx))),
                    )
                    .child(
                        mini_button("import-save-pack", "导入存档", true)
                            .on_click(cx.listener(|this, _, _, cx| this.import_save_pack(cx))),
                    ),
            ))
            .child(setting_body_block(
                "云存档（本地目录）",
                cloud_note,
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(cloud_switch)
                    .child(cloud_sync),
            ))
            .child(setting_body_block(
                "同步目录",
                "填写本机目录，留空使用默认位置",
                directory,
            ))
            .child(setting_body_block("存档", save_info, archive_actions).border_b(px(0.)))
    }

    pub(super) fn system_settings(
        &mut self,
        content: PanelFrame,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        let mut time_control = segmented_control();
        for scale in [1u8, 12, 30, 60] {
            time_control = time_control.child(
                segment_button(
                    gpui::SharedString::from(format!("scale-{scale}")),
                    format!("{scale}×"),
                    self.view.time_scale == scale,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_time_scale(scale, window, cx);
                })),
            );
        }

        let offline = switch("setting-offline-feed", self.view.offline_feed).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_offline_feed(!this.view.offline_feed, window, cx);
            },
        ));

        if self.proxy_input.is_none() {
            let seed = self.view.proxy.clone();
            self.proxy_input =
                Some(cx.new(|cx| TextField::new(seed, "http://主机:端口", Some(200), cx)));
        }
        let proxy_input = self.proxy_input.clone().expect("proxy input");
        let proxy_save_input = proxy_input.clone();
        let proxy_control = div()
            .flex()
            .flex_col()
            .gap(px(5.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        mini_button("proxy-direct", "直连", self.view.proxy.is_empty()).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.apply_setting("proxy", Value::from(""), window, cx);
                            }),
                        ),
                    )
                    .child(
                        mini_button(
                            "proxy-local",
                            "本机 7890",
                            self.view.proxy == "http://127.0.0.1:7890",
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.apply_setting(
                                "proxy",
                                Value::from("http://127.0.0.1:7890"),
                                window,
                                cx,
                            );
                        })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(div().flex_1().min_w_0().child(proxy_input))
                    .child(
                        mini_button("proxy-save", "保存", true).on_click(cx.listener(
                            move |this, _, window, cx| {
                                let value = proxy_save_input.read(cx).content().trim().to_string();
                                this.apply_setting("proxy", Value::from(value), window, cx);
                            },
                        )),
                    ),
            );
        let mut fish_cap_control = segmented_control();
        for cap in [20usize, 50, 100, 200] {
            fish_cap_control = fish_cap_control.child(
                segment_button(
                    gpui::SharedString::from(format!("fish-cap-{cap}")),
                    format!("{cap} 条"),
                    self.view.fish_bag_cap == cap,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_fish_bag_cap(cap, window, cx);
                })),
            );
        }

        let events = switch("setting-work-events", self.view.work_events_on).on_click(cx.listener(
            |this, _, window, cx| {
                this.apply_setting(
                    "work_events_on",
                    Value::Bool(!this.view.work_events_on),
                    window,
                    cx,
                );
                this.sync_work_events();
            },
        ));
        let autostart_switch = switch("setting-autostart", self.autostart_enabled).on_click(
            cx.listener(|this, _, window, cx| {
                this.apply_autostart(!this.autostart_enabled, window, cx);
            }),
        );

        content
            .child(setting_switch_block(
                "本机工作事件接口 (dsh / agy / opencode)",
                self.work_events.status(),
                events,
            ))
            .child(setting_switch_block(
                "开机自启",
                "随桌面登录自动启动；可随时关闭",
                autostart_switch,
            ))
            .when(self.view.extension_enabled("fishing"), |content| {
                content.child(
                    setting_body_block("鱼篓容量", "鱼篓最多能放多少条", fish_cap_control)
                        .py(px(7.)),
                )
            })
            .child(setting_body_block(
                "代理",
                "更新/下载使用的 HTTPS 代理",
                proxy_control,
            ))
            .child(setting_body_block("时间倍率", "小猪时间流速", time_control).py(px(7.)))
            .child(setting_switch_block(
                "离线自动照顾",
                "关闭后不自动喂食、洗澡或陪玩",
                offline,
            ))
            .child(setting_switch_block(
                "扩展",
                "已安装的玩法和本地扩展",
                mini_button("settings-extensions", "管理", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.clear_extension_selection();
                        this.extensions_from_settings = true;
                        this.route = Route::App(AppKey::Extensions);
                        this.resize_panel(window, cx);
                        cx.notify();
                    },
                )),
            ))
    }

    pub(super) fn update_settings(
        &mut self,
        content: PanelFrame,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        self.mark_discovery_read();
        if self.update_status.is_none() {
            self.start_update_check(cx);
        }
        let update_status = if self.dev.fake_update && !self.dev.update_read {
            "🔴 发现新版 v9.9.9（调试）".to_string()
        } else {
            self.update_status.clone().unwrap_or_default()
        };
        let check_update = mini_button("check-update", "重新检查", true).on_click(cx.listener(
            |this, _, _, cx| {
                this.start_update_check(cx);
                this.refresh_release_list(cx);
            },
        ));
        let download = self.update_manifest.clone().filter(|manifest| {
            manifest.url.is_some()
                && manifest.sha256.is_some()
                && manifest.size.is_some()
                && manifest.signature.is_some()
        });
        let installed = self.update_installed.clone();
        let retry_active = self.retry_state.is_some();
        let retry_update = self.update_error.is_some()
            && self.update_manifest.is_some()
            && self.update_installed.is_none();
        let downloading = self.update_progress.is_some();
        let mut update_actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .child(check_update);
        if downloading {
            update_actions = update_actions.child(
                mini_button("cancel-update-download", "取消", false)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel_update_download(cx))),
            );
        } else if retry_update {
            let manifest = self.update_manifest.clone().expect("retry manifest");
            update_actions = update_actions.child(
                mini_button("retry-update-install", "重新下载安装", true).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    },
                )),
            );
        } else if retry_active {
            update_actions = update_actions.child(
                mini_button("cancel-update-retry", "取消自动重试", false).on_click(
                    cx.listener(|this, _, window, cx| this.cancel_rollback_retry(window, cx)),
                ),
            );
        }
        if !downloading && let Some(installed) = installed {
            update_actions = update_actions.child(
                mini_button("restart-update", "重启并更新", true)
                    .on_click(cx.listener(|this, _, _, cx| this.restart_for_update(cx))),
            );
            let _ = installed;
        } else if !downloading
            && !retry_update
            && let Some(manifest) = download
        {
            update_actions =
                update_actions.child(mini_button("download-update", "下载更新", false).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    }),
                ));
        }

        let latest_version = self
            .stable_releases
            .first()
            .map(|release| release.version.clone());
        let current_is_newer = latest_version.as_deref().is_some_and(|latest| {
            update_helpers::compare_versions(piggy_core::VERSION, latest)
                == std::cmp::Ordering::Greater
        });
        let history_busy = self
            .history_switch_status
            .as_deref()
            .is_some_and(|status| status.starts_with("正在准备"));
        let mut history_rows = div().flex().flex_col().gap(px(8.)).w_full();
        let current_is_listed = self
            .stable_releases
            .iter()
            .any(|release| release.version == piggy_core::VERSION);
        if !current_is_listed {
            history_rows = history_rows.child(
                div()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .p(px(7.))
                    .text_size(px(12.))
                    .child(format!("v{} · 当前版本", piggy_core::VERSION)),
            );
        }
        for release in self.stable_releases.clone() {
            let current = release.version == piggy_core::VERSION;
            let latest =
                !current_is_newer && latest_version.as_deref() == Some(release.version.as_str());
            let supported = update_helpers::history::supported(&release.version);
            let mut row = div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(theme::BORDER_LIGHT))
                .p(px(7.))
                .child(div().text_size(px(12.)).child(format!(
                    "v{}{}{}",
                    release.version,
                    if current { " · 当前版本" } else { "" },
                    if latest { " · 最新稳定版" } else { "" }
                )));
            if !release.notes.is_empty() {
                row = row.child(
                    div()
                        .text_size(px(10.5))
                        .line_height(px(14.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(update_helpers::release_summary(&release.notes)),
                );
            }
            let version = release.version.clone();
            let version_id = version.replace('.', "-");
            let select_version = version.clone();
            let mut actions = div().flex().flex_wrap().gap(px(5.));
            actions = actions.child(
                mini_button(
                    gpui::SharedString::from(format!(
                        "select-history-{}",
                        version.replace('.', "-")
                    )),
                    if self.selected_history_version.as_deref() == Some(&version) {
                        "已选中"
                    } else {
                        "选择版本"
                    },
                    self.selected_history_version.as_deref() != Some(&version),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected_history_version = Some(select_version.clone());
                    this.confirm_history_version = None;
                    this.history_switch_status = None;
                    cx.notify();
                })),
            );
            actions = actions.child(
                mini_button(
                    gpui::SharedString::from(format!("release-history-page-{version_id}")),
                    "官方发布页",
                    false,
                )
                .on_click(cx.listener({
                    let url = release.url.clone();
                    move |this, _, _, cx| this.open_download_link(&url, cx)
                })),
            );
            for (label, needle) in [("Linux 包", "linux"), ("Windows 包", "windows")] {
                if let Some(link) = update_helpers::complete_release_asset(&release, needle) {
                    let link = link.to_owned();
                    actions = actions.child(
                        mini_button(
                            gpui::SharedString::from(format!(
                                "release-asset-{needle}-{}",
                                release.version.replace('.', "-")
                            )),
                            label,
                            false,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_download_link(&link, cx)),
                        ),
                    );
                }
            }
            if supported && !current && history_busy {
                actions = actions.child(div().text_size(px(10.)).child("切换处理中…"));
            } else if supported && !current {
                actions = actions.child(
                    mini_button(
                        gpui::SharedString::from(format!("prepare-history-version-{version_id}")),
                        "切换体验",
                        true,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.confirm_history_version = Some(version.clone());
                        cx.notify();
                    })),
                );
            }
            row = row.child(actions);
            history_rows = history_rows.child(row);
        }
        let count = self.stable_releases.len() + usize::from(!current_is_listed);
        let mut history = div().flex().flex_col().gap(px(6.)).child(
            mini_button(
                "toggle-release-history",
                if self.history_list_open {
                    "收起历史版本"
                } else {
                    "选择历史版本"
                },
                false,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.history_list_open = !this.history_list_open;
                cx.notify();
            })),
        );
        if self.history_list_open {
            history = history
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(theme::TEXT_2))
                        .child(format!(
                            "{count} 个稳定版本 · 历史体验使用独立存档副本，不覆盖当前进度。"
                        )),
                )
                .child(history_rows);
        }
        if let Some(version) = self.confirm_history_version.clone() {
            history = history.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .rounded(px(8.))
                    .p(px(7.))
                    .child(format!(
                        "再次确认：下载并启动官方 v{version}，创建独立存档副本；不会修改当前版或原进度。返回时关闭旧版窗口，再启动当前版本。"
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(5.))
                            .child(
                                mini_button("launch-history-version", "打开旧版（独立存档）", true)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.start_history_switch(version.clone(), cx)
                                    })),
                            )
                            .child(mini_button("cancel-history-version", "取消", false).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.confirm_history_version = None;
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        if let Some(status) = self.history_switch_status.clone() {
            history = history.child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child(status),
            );
        }

        let (url, label) = self.update_sources.fallback(self.update_manifest.as_ref());
        let copy_url = url.clone();
        let content_width = theme::PANEL_WIDTH - 2. * theme::CONTENT_PAD_X - 4.;
        let latest_release = self
            .stable_releases
            .first()
            .filter(|release| {
                update_helpers::compare_versions(&release.version, piggy_core::VERSION)
                    != std::cmp::Ordering::Less
            })
            .cloned();
        let mut package_links = div().flex().flex_wrap().gap(px(5.));
        if let Some(release) = &latest_release {
            for (label, needle) in [
                ("下载 Linux 完整包", "linux"),
                ("下载 Windows 完整包", "windows"),
            ] {
                if let Some(link) = update_helpers::complete_release_asset(release, needle) {
                    let link = link.to_owned();
                    package_links = package_links.child(
                        mini_button(
                            gpui::SharedString::from(format!(
                                "download-latest-{needle}-{}",
                                release.version.replace('.', "-")
                            )),
                            label,
                            true,
                        )
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.open_download_link(&link, cx)),
                        ),
                    );
                }
            }
        }
        let latest_release_url = latest_release
            .as_ref()
            .map(|release| release.url.clone())
            .unwrap_or_else(|| piggy_core::update::RELEASES.to_owned());
        let latest_release_label = latest_release
            .as_ref()
            .map(|release| format!("🌐 v{} 官方发布页", release.version))
            .unwrap_or_else(|| "🌐 打开 GitHub Releases".into());
        let mut links = div()
            .w(px(content_width))
            .flex()
            .flex_col()
            .gap(px(7.))
            .mt(px(8.))
            .child(package_links)
            .child(
                mini_button("open-pan", "☁️ 夸克网盘备用下载（先核对版本）", true)
                    .h(px(31.))
                    .on_click(cx.listener(move |this, _, _, cx| this.open_download_link(&url, cx))),
            )
            .child(if latest_release.is_some() {
                div().into_any_element()
            } else {
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child("网盘内容可能早于当前运行版本，请先核对版本，避免降级。")
                    .into_any_element()
            })
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::TEXT_2))
                    .child(label),
            )
            .child(
                mini_button("open-releases", latest_release_label, false)
                    .h(px(31.))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_download_link(&latest_release_url, cx)
                    })),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(10.))
                            .line_height(px(14.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(copy_url.replace('/', "/\u{200b}")),
                    )
                    .child(mini_button("copy-pan", "复制", false).on_click(cx.listener(
                        move |this, _, _, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                copy_url.clone(),
                            ));
                            this.notice = Some("备用链接已复制".into());
                            cx.notify();
                        },
                    ))),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .gap(px(5.))
                    .child(
                        mini_button(
                            "update-mirrors",
                            if self.source_editor.is_some() {
                                "收起配置"
                            } else {
                                "配置镜像与网盘"
                            },
                            false,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.source_editor.take().is_none() {
                                this.source_editor = Some((
                                    cx.new(|cx| {
                                        TextField::new(
                                            this.update_sources.mirrors.join(", "),
                                            "镜像目录或 latest.json 网址",
                                            Some(2048),
                                            cx,
                                        )
                                    }),
                                    cx.new(|cx| {
                                        TextField::new(
                                            this.update_sources.pan_url.clone(),
                                            "夸克分享链接或备用下载页",
                                            Some(1024),
                                            cx,
                                        )
                                    }),
                                ));
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        mini_button("update-proxy", "网络代理", false).on_click(cx.listener(
                            |this, _, window, cx| {
                                this.settings_section = Some(SettingsSection::SystemNet);
                                this.reset_scroll();
                                this.resize_panel(window, cx);
                                cx.notify();
                            },
                        )),
                    ),
            );
        if let Some((mirror, pan)) = self.source_editor.clone() {
            // Give the nested GPUI text view a definite width on its first
            // layout, even while the panel is measuring its intrinsic height.
            let field = |label: &'static str, input: Entity<TextField>| {
                div()
                    .flex()
                    .w(px(content_width))
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(rgb(theme::TEXT_BODY))
                            .child(label),
                    )
                    .child(div().flex().w(px(content_width - 32.)).child(input))
            };
            links = links
                .child(
                    div()
                        .text_size(px(10.))
                        .child("多个镜像用逗号分隔，代理模板可用 {url}"),
                )
                .child(field("镜像", mirror))
                .child(field("网盘", pan))
                .child(
                    mini_button("save-mirrors", "保存并重新检查", true)
                        .on_click(cx.listener(|this, _, _, cx| this.save_update_sources(cx))),
                );
        }
        content
            .child(setting_body_block(
                "更新来源",
                format!("当前 v{} · {update_status}", piggy_core::VERSION),
                update_actions,
            ))
            .child(setting_body_block(
                "备用下载",
                "自动更新会依次尝试可用镜像。网盘需手动下载。",
                links,
            ))
            .child(setting_body_block(
                "稳定版本与历史体验",
                "官方稳定版本列表；历史体验会独立下载、校验并使用副本存档。",
                history,
            ))
    }
}
