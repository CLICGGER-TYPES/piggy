use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn apply_fish_bag_cap(
        &mut self,
        cap: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_fish_bag_cap_field(save, cap);
        }
        let change = PendingChange::FishBagCap(cap);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if fish_over_cap(self.view.fish_bag, cap) => format!(
                "容量已设为 {cap}，当前鱼篓 {} 条超限，先卖鱼（已保存）",
                self.view.fish_bag
            ),
            Ok(_) => format!("鱼篓容量已设为 {cap}（已保存）"),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_quiet(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            update_quiet_field(save, on);
        }
        let change = PendingChange::Quiet(on);
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => {
                if on {
                    "免打扰已开启（已保存）".to_string()
                } else {
                    "免打扰已关闭（已保存）".to_string()
                }
            }
            Err(error) => format!("保存失败：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_notify_change(
        &mut self,
        change: PendingChange,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let PendingChange::NotifyQuiet(value) = &change {
            let (start, end) = notify::quiet_bounds(value);
            self.quiet_start_min = start;
            self.quiet_end_min = end;
            self.sync_quiet_inputs(cx);
        }
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            match &change {
                PendingChange::NotifyEnabled(on) => update_notify_enabled_field(save, *on),
                PendingChange::NotifyQuiet(value) => update_notify_quiet_field(save, value),
                PendingChange::NotifyInterval(seconds) => {
                    update_notify_interval_field(save, *seconds);
                }
                _ => {}
            }
        }
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) => "通知设置已保存".to_string(),
            Err(error) => format!("保存失败：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    #[allow(dead_code)]
    pub(crate) fn apply_extension_toggle(
        &mut self,
        key: &str,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = EXTENSIONS
            .iter()
            .find(|extension| extension.key == key)
            .map(|extension| extension.label)
            .unwrap_or(key);
        let mut values = self.view.extensions.clone();
        if let Some(object) = values.as_object_mut() {
            object.insert(key.to_string(), Value::Bool(on));
        }
        let removed = self.view.extensions_removed.clone();
        let change = PendingChange::Extensions { values, removed };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_extension_enabled_in_save(save, key, on);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!("{label}已{}（已保存）", if on { "开" } else { "关" }),
            Ok(_) => format!(
                "{label}已{}（未找到可写入的存档）",
                if on { "开" } else { "关" }
            ),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    #[allow(dead_code)]
    pub(crate) fn apply_extension_installed(
        &mut self,
        key: &str,
        installed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = EXTENSIONS
            .iter()
            .find(|extension| extension.key == key)
            .map(|extension| extension.label)
            .unwrap_or(key);
        let mut removed = self.view.extensions_removed.clone();
        let mut values = self.view.extensions.clone();
        if installed {
            removed.retain(|entry| entry != key);
            if let Some(object) = values.as_object_mut() {
                object.insert(key.to_string(), Value::Bool(true));
            }
        } else {
            if !removed.iter().any(|entry| entry == key) {
                removed.push(key.to_string());
            }
            if let Some(object) = values.as_object_mut() {
                object.remove(key);
            }
        }
        let change = PendingChange::Extensions { values, removed };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            set_extension_installed_in_save(save, key, installed);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "{label}已{}（已保存）",
                if installed { "安装" } else { "移除" }
            ),
            Ok(_) => format!(
                "{label}已{}（未找到可写入的存档）",
                if installed { "安装" } else { "移除" }
            ),
            Err(error) => format!("保存失败，可点重试：{error}"),
        });
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_autostart(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match self.platform.autostart.set_enabled(on) {
            Ok(()) => {
                self.autostart_enabled = on;
                self.notice = Some(if on {
                    "开机自启已开启（已写入 XDG autostart）".to_string()
                } else {
                    "开机自启已关闭（已删除 autostart 文件）".to_string()
                });
            }
            Err(error) => {
                self.notice = Some(format!("开机自启设置失败：{error}"));
            }
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn ensure_quiet_inputs(
        &mut self,
        cx: &mut Context<Self>,
    ) -> (Entity<TextField>, Entity<TextField>) {
        if self.quiet_start_input.is_none() {
            let text = notify::format_clock(self.quiet_start_min);
            self.quiet_start_input = Some(cx.new(|cx| TextField::new(text, "HH:MM", Some(5), cx)));
        }
        if self.quiet_end_input.is_none() {
            let text = notify::format_clock(self.quiet_end_min);
            self.quiet_end_input = Some(cx.new(|cx| TextField::new(text, "HH:MM", Some(5), cx)));
        }
        (
            self.quiet_start_input.clone().expect("quiet start input"),
            self.quiet_end_input.clone().expect("quiet end input"),
        )
    }

    pub(crate) fn sync_quiet_inputs(&mut self, cx: &mut Context<Self>) {
        let start = notify::format_clock(self.quiet_start_min);
        if let Some(input) = &self.quiet_start_input {
            input.update(cx, |input, cx| input.set_content(start, cx));
        }
        let end = notify::format_clock(self.quiet_end_min);
        if let Some(input) = &self.quiet_end_input {
            input.update(cx, |input, cx| input.set_content(end, cx));
        }
    }

    pub(crate) fn step_quiet_start(&mut self, delta: i32, cx: &mut Context<Self>) {
        let current = self
            .quiet_start_input
            .as_ref()
            .and_then(|input| notify::parse_clock(input.read(cx).content().trim()).ok())
            .unwrap_or(self.quiet_start_min);
        self.quiet_start_min = (current as i32 + delta).rem_euclid(1440) as u32;
        self.sync_quiet_inputs(cx);
        cx.notify();
    }

    pub(crate) fn step_quiet_end(&mut self, delta: i32, cx: &mut Context<Self>) {
        let current = self
            .quiet_end_input
            .as_ref()
            .and_then(|input| notify::parse_clock(input.read(cx).content().trim()).ok())
            .unwrap_or(self.quiet_end_min);
        self.quiet_end_min = (current as i32 + delta).rem_euclid(1440) as u32;
        self.sync_quiet_inputs(cx);
        cx.notify();
    }

    fn quiet_parse_error(&self, label: &str, text: &str) -> String {
        match notify::parse_clock(text) {
            Ok(_) => String::new(),
            Err(error) if error.contains("超出范围") => {
                format!("免打扰{label}时间超出范围（00:00–23:59）")
            }
            Err(_) => format!("免打扰{label}时间格式错误，应为 HH:MM"),
        }
    }

    pub(crate) fn apply_quiet_custom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start_text = self
            .quiet_start_input
            .as_ref()
            .map(|input| input.read(cx).content().trim().to_string())
            .unwrap_or_else(|| notify::format_clock(self.quiet_start_min));
        let end_text = self
            .quiet_end_input
            .as_ref()
            .map(|input| input.read(cx).content().trim().to_string())
            .unwrap_or_else(|| notify::format_clock(self.quiet_end_min));
        let start = match notify::parse_clock(&start_text) {
            Ok(minute) => minute,
            Err(_) => {
                self.notice = Some(self.quiet_parse_error("起始", &start_text));
                cx.notify();
                return;
            }
        };
        let end = match notify::parse_clock(&end_text) {
            Ok(minute) => minute,
            Err(_) => {
                self.notice = Some(self.quiet_parse_error("结束", &end_text));
                cx.notify();
                return;
            }
        };
        if start == end {
            self.notice = Some("免打扰起止时间不能相同".to_string());
            cx.notify();
            return;
        }
        self.quiet_start_min = start;
        self.quiet_end_min = end;
        self.sync_quiet_inputs(cx);
        let value = format!(
            "{}-{}",
            notify::format_clock(start),
            notify::format_clock(end)
        );
        self.apply_notify_change(PendingChange::NotifyQuiet(value.clone()), window, cx);
        if self.notice.as_deref() == Some("通知设置已保存") {
            self.notice = Some(format!("免打扰已设为 {value}（已保存）"));
        }
        cx.notify();
    }
}

impl PiggyPanel {
    pub(crate) fn notification_enabled(&self, event: &str) -> bool {
        self.save
            .as_ref()
            .and_then(|save| save.pig["notifyEvents"][event].as_bool())
            .unwrap_or(true)
    }

    pub(super) fn toggle_notification(
        &mut self,
        event: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut events = self
            .save
            .as_ref()
            .and_then(|save| save.pig["notifyEvents"].as_object())
            .cloned()
            .unwrap_or_default();
        events.insert(event.into(), Value::Bool(!self.notification_enabled(event)));
        self.apply_setting("notifyEvents", Value::Object(events), window, cx);
    }

    pub(crate) fn apply_setting(
        &mut self,
        key: &'static str,
        value: Value,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档".to_string());
            cx.notify();
            return;
        };
        if key == "always_on_top" {
            candidate.always_on_top = value.as_bool().unwrap_or(candidate.always_on_top);
        } else if key == "sfx_on" {
            candidate.sfx_on = value.as_bool().unwrap_or(candidate.sfx_on);
        } else if key == "progress_bar_style" {
            candidate.progress_bar_style =
                serde_json::from_value(value).unwrap_or(candidate.progress_bar_style);
        } else if key == "voice_on" {
            candidate.voice_on = value.as_bool().unwrap_or(candidate.voice_on);
        } else if key == "work_events_on" {
            candidate.work_events_on = value.as_bool().unwrap_or(candidate.work_events_on);
        } else if let Some(pig) = candidate.pig.as_object_mut() {
            pig.insert(key.to_string(), value.clone());
        }
        let view = PanelView::from_native(&candidate);
        let result = self.save_change(candidate, PendingChange::View(view));
        self.notice = match result {
            Ok(_)
                if matches!(
                    self.settings_section,
                    Some(SettingsSection::SoundMotion | SettingsSection::Appearance)
                ) =>
            {
                None
            }
            Ok(_) => Some("设置已保存".into()),
            Err(error) => Some(format!("设置保存失败，可点重试：{error}")),
        };
        if key == "clickOutsideCollapse" && self.notice.is_none() {
            desktop::refresh_dismissal(cx);
        }
        if key == "sfx_on" {
            self.play_sound(sound::Effect::Click);
        }
        if key == "fullscreen" && self.view.fullscreen != window.is_fullscreen() {
            window.toggle_fullscreen();
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn export_save_pack(&mut self, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            self.notice = Some("没有可写入的存档目录".to_string());
            cx.notify();
            return;
        };
        let path = std::env::var("PIGGY_SAVE_EXPORT_PATH")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| root.join(format!("piggy-save-{}.zip", now_ms())));
        match piggy_core::save::transfer::export_pack(&root, now_ms()) {
            Ok(bytes) => match std::fs::write(&path, bytes) {
                Ok(_) => self.notice = Some(format!("存档已导出：{}", path.display())),
                Err(error) => self.notice = Some(format!("导出失败：{error}")),
            },
            Err(error) => self.notice = Some(format!("导出失败：{}", error.zh())),
        }
        cx.notify();
    }

    pub(crate) fn import_save_pack(&mut self, cx: &mut Context<Self>) {
        if let Ok(path) = std::env::var("PIGGY_SAVE_IMPORT_PATH") {
            self.apply_import_path(std::path::Path::new(&path), cx);
            return;
        }
        let receiver = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择 piggy 存档 ZIP".into()),
        });
        cx.spawn(async move |this, cx| {
            let path = match receiver.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Ok(None)) => None,
                _ => None,
            };
            if let Some(path) = path {
                let _ = this.update(cx, |this, cx| this.apply_import_path(&path, cx));
            }
        })
        .detach();
    }

    fn apply_import_path(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) => {
                self.notice = Some(format!("导入失败：读不到 ZIP（{error}）"));
                cx.notify();
                return;
            }
        };
        let imported = match piggy_core::save::transfer::validate_pack(&bytes) {
            Ok(imported) => imported,
            Err(error) => {
                self.notice = Some(format!("导入失败：{}", error.zh()));
                cx.notify();
                return;
            }
        };
        let Some(root) = save_root() else {
            self.notice = Some("导入失败：没有存档目录".to_string());
            cx.notify();
            return;
        };
        match piggy_core::save::transfer::apply_pack(&root, &imported, now_ms()) {
            Ok(_) => match std::fs::read(root.join("piggy.save.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<NativeSave>(&bytes).ok())
            {
                Some(save) => {
                    self.view = PanelView::from_native(&save);
                    self.save = Some(save);
                    self.cloud_dir_input = None;
                    self.proxy_input = None;
                    self.notice = Some("存档导入成功，已重新读取".to_string());
                }
                None => self.notice = Some("导入已写入，但重新读取失败".to_string()),
            },
            Err(error) => self.notice = Some(format!("导入失败：{}", error.zh())),
        }
        cx.notify();
    }

    pub(crate) fn sync_cloud_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = save_root() else {
            self.notice = Some("没有存档目录".to_string());
            cx.notify();
            return;
        };
        let dir = if self.view.cloud_dir.trim().is_empty() {
            root.join("cloud-save")
        } else {
            std::path::PathBuf::from(self.view.cloud_dir.trim())
        };
        match piggy_core::save::transfer::sync_cloud(&root, &dir, now_ms()) {
            Ok(path) => {
                self.apply_setting("cloudLastSync", Value::from(now_ms()), window, cx);
                self.notice = Some(format!(
                    "已同步到本地云目录：{}（重启/离线仍保留）",
                    path.parent().unwrap_or(&dir).display()
                ));
            }
            Err(error) => self.notice = Some(format!("云同步失败：{}", error.zh())),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }
}

impl PiggyPanel {
    pub(super) fn save_update_sources(&mut self, cx: &mut Context<Self>) {
        let Some((mirrors, pan)) = &self.source_editor else {
            return;
        };
        let config = update_helpers::Sources {
            mirrors: update_helpers::parse_mirrors(mirrors.read(cx).content()),
            pan_url: pan.read(cx).content().trim().to_owned(),
            ..Default::default()
        };
        match config.save() {
            Ok(()) => {
                self.update_sources = config;
                self.source_editor = None;
                self.notice = Some("更新来源已保存".into());
                self.start_update_check(cx);
            }
            Err(message) => self.notice = Some(message),
        }
        cx.notify();
    }

    pub(super) fn open_download_link(&mut self, link: &str, cx: &mut Context<Self>) {
        if !update_helpers::web_link(link) {
            self.notice = Some("下载链接无效，请检查设置".into());
            cx.notify();
            return;
        }
        #[cfg(target_os = "linux")]
        {
            let link = link.to_owned();
            cx.spawn(async move |this, cx| {
                let opened = cx
                    .background_executor()
                    .spawn(async move {
                        std::process::Command::new("xdg-open")
                            .arg(link)
                            .status()
                            .is_ok_and(|status| status.success())
                    })
                    .await;
                if !opened {
                    let _ = this.update(cx, |state, cx| {
                        state.notice = Some("无法启动浏览器，请复制链接手动打开".into());
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        #[cfg(not(target_os = "linux"))]
        cx.open_url(link);
    }
}
