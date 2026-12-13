use crate::*;

pub(crate) fn set_extension_state(save: &mut NativeSave, key: &str, on: bool) {
    piggy_core::extensions::set_enabled(save, key, on);
    if !on {
        match key {
            "pomodoro" => {
                set_pomodoro_work(save, None, 0, 0);
                clear_pomodoro_rest(save);
            }
            "fishing" => {
                save.pig["autoFish"] = Value::Bool(false);
                save.pig["autoFishAt"] = Value::from(0);
                save.pig["autoFishEvery"] = Value::from(0);
            }
            _ => {}
        }
    }
}

fn extension_label(key: &str) -> &str {
    piggy_core::extensions::extension_by_key(key).map_or(key, |ext| ext.label)
}

impl PiggyPanel {
    fn commit_ext(&mut self, candidate: NativeSave, message: String, cx: &mut Context<Self>) {
        let view = PanelView::from_native(&candidate);
        self.notice = Some(
            match self.save_change(candidate, PendingChange::View(view)) {
                Ok(_) => message,
                Err(error) => format!("扩展保存失败，可点重试：{error}"),
            },
        );
        cx.notify();
    }

    pub(crate) fn apply_ext_install(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Some(mut save) = self.save.clone() else {
            self.notice = Some("没有可写入的存档".to_string());
            cx.notify();
            return;
        };
        match piggy_core::extensions::install(&mut save, key) {
            Ok(version) => self.commit_ext(
                save,
                format!("已安装「{}」v{version}", extension_label(key)),
                cx,
            ),
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_ext_upgrade(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Some(mut save) = self.save.clone() else {
            return;
        };
        match piggy_core::extensions::upgrade(&mut save, key) {
            Ok(version) => self.commit_ext(
                save,
                format!("「{}」已升级到 v{version}", extension_label(key)),
                cx,
            ),
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_ext_remove(&mut self, key: &'static str, cx: &mut Context<Self>) {
        let Some(mut save) = self.save.clone() else {
            return;
        };
        match piggy_core::extensions::remove(&mut save, key) {
            Ok(()) => self.commit_ext(save, format!("已卸载「{}」", extension_label(key)), cx),
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_ext_toggle(&mut self, key: &'static str, on: bool, cx: &mut Context<Self>) {
        let Some(mut save) = self.save.clone() else {
            return;
        };
        set_extension_state(&mut save, key, on);
        let view = PanelView::from_native(&save);
        self.notice = Some(
            match self.save_change(save, PendingChange::Extension { key, on, view }) {
                Ok(_) => format!(
                    "已{}「{}」",
                    if on { "启用" } else { "停用" },
                    extension_label(key)
                ),
                Err(error) => format!("扩展保存失败，可点重试：{error}"),
            },
        );
        cx.notify();
    }

    pub(crate) fn sync_disabled_extension(&mut self, key: &str, on: bool) {
        if !on {
            match key {
                "pomodoro" => self.reload_pomodoro_clock(),
                "fishing" => {
                    self.fishing_phase = FishingPhase::Idle;
                    self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
                    self.auto_fish_generation = self.auto_fish_generation.wrapping_add(1);
                }
                _ => {}
            }
        }
    }

    pub(crate) fn apply_ext_buy(
        &mut self,
        extension: &'static str,
        item: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut save) = self.save.clone() else {
            return;
        };
        match piggy_core::extensions::buy_item(&mut save, extension, item) {
            Ok(balance) => {
                self.commit_ext(save, format!("买入 {item}，余额 {balance}"), cx);
                self.resize_panel(window, cx);
            }
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }
}
