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
}
