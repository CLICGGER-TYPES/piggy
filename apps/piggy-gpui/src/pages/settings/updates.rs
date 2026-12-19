use super::*;

impl PiggyPanel {
    pub(super) fn update_settings(
        &mut self,
        content: PanelFrame,
        cx: &mut Context<Self>,
    ) -> PanelFrame {
        self.mark_discovery_read();
        if self.update_check_id == 0 {
            self.start_update_check(cx);
        }
        let update_status = if self.dev.fake_update && !self.dev.update_read {
            "🔴 发现新版 v9.9.9（调试）".to_string()
        } else {
            self.update_status.clone().unwrap_or_default()
        };
        let rc = self.include_rc();
        let rc_switch = switch("include-rc-updates", rc)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_rc(cx)));
        let check_update = mini_button("check-update", "检查更新", self.update_manifest.is_none())
            .on_click(cx.listener(|this, _, _, cx| {
                this.start_update_check(cx);
                this.refresh_release_list(cx);
            }));
        let download = self.update_manifest.clone().filter(|manifest| {
            manifest.package.is_some()
                || manifest.url.is_some()
                    && manifest.sha256.is_some()
                    && manifest.size.is_some()
                    && manifest.signature.is_some()
        });
        let ready = self.update_installed.is_some() || self.staged_archive.is_some();
        let retry_active = self.retry_state.is_some();
        let retry_update = self.update_error.is_some() && self.update_manifest.is_some() && !ready;
        let downloading = self.update_progress.is_some();
        let mut update_actions = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.))
            .when(!ready && !downloading, |buttons| {
                buttons.child(check_update)
            });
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
        if !downloading && ready {
            update_actions = update_actions.child(
                mini_button("restart-update", "立即重启完成更新", true)
                    .on_click(cx.listener(|this, _, _, cx| this.restart_for_update(cx))),
            );
        } else if !downloading
            && !retry_update
            && let Some(manifest) = download
        {
            update_actions = update_actions.child(
                mini_button("download-update", "一键更新 (保留存档)", true).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.start_update_download(manifest.clone(), cx);
                    },
                )),
            );
        }

        let (badge, bg, color) = if ready {
            ("待重启", 0xdaf3df, 0x256142)
        } else if downloading {
            ("下载中", 0xe2efff, 0x245682)
        } else if self.update_error.is_some() {
            ("需重试", 0xffedda, 0x8c4b28)
        } else if self.update_manifest.is_some() || self.latest_update_release().is_some() {
            ("有新版", 0xffe3ec, 0x913957)
        } else if update_status.contains("正在检查") {
            ("检查中", 0xe2efff, 0x245682)
        } else if self.release_discovery_available {
            ("已是最新", 0xdaf3df, 0x256142)
        } else {
            ("离线", 0xeeeeee, 0x555555)
        };
        let summary = div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(7.))
            .py(px(9.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight(700.))
                            .text_color(rgb(theme::TEXT))
                            .child(format!("当前 v{}", piggy_core::VERSION)),
                    )
                    .child(
                        div()
                            .rounded(px(10.))
                            .px(px(8.))
                            .py(px(2.))
                            .text_size(px(10.))
                            .bg(rgb(bg))
                            .text_color(rgb(color))
                            .child(badge),
                    ),
            )
            .child(
                div()
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .text_color(rgb(theme::TEXT_2))
                    .child(update_status),
            )
            .when_some(self.update_progress, |body, (done, total)| {
                let fraction = (done as f32 / total.max(1) as f32).clamp(0., 1.);
                body.child(
                    div()
                        .w_full()
                        .h(px(6.))
                        .rounded(px(3.))
                        .bg(rgb(theme::BORDER_LIGHT))
                        .child(
                            div()
                                .h_full()
                                .w(gpui::relative(fraction))
                                .rounded(px(3.))
                                .bg(rgb(0xe27395)),
                        ),
                )
            })
            .child(update_actions);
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
                    if latest && release.version.contains('-') {
                        " · 最新预发布版"
                    } else if latest {
                        " · 最新稳定版"
                    } else {
                        ""
                    }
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
                            "{count} 个版本 · 历史体验使用独立存档副本，不覆盖当前进度。"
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
                            false,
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
                mini_button("open-pan", "夸克网盘 · 备用下载", false)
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
            .child(summary)
            .child(setting_switch_block(
                "接收 RC 预发布版更新",
                if rc {
                    "同时检查稳定版与候选版"
                } else {
                    "仅检查稳定版"
                },
                rc_switch,
            ))
            .child(setting_body_block(
                "手动下载",
                "自动更新失败时可用，请先核对版本。",
                links,
            ))
            .child(setting_body_block(
                "版本与历史体验",
                "历史体验使用独立下载的版本和存档副本。",
                history,
            ))
    }
}
