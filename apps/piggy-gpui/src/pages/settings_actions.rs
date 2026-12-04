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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn apply_autostart(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match autostart::set_enabled(on) {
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
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn apply_quiet_custom(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let start = self.quiet_start_min % 1440;
        let end = self.quiet_end_min % 1440;
        if start == end {
            self.notice = Some("免打扰起止时间不能相同".to_string());
            cx.notify();
            return;
        }
        let value = format!(
            "{:02}:{:02}-{:02}:{:02}",
            start / 60,
            start % 60,
            end / 60,
            end % 60
        );
        self.apply_notify_change(PendingChange::NotifyQuiet(value.clone()), window, cx);
        self.notice = Some(format!("免打扰已设为 {value}（已保存）"));
        cx.notify();
    }
}
