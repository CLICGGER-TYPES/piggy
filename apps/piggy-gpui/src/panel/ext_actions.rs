use crate::*;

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
            Ok(version) => self.commit_ext(save, format!("已安装 {key} {version}"), cx),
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
            Ok(version) => self.commit_ext(save, format!("已升级 {key} 到 {version}"), cx),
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
            Ok(()) => self.commit_ext(save, format!("已移除 {key}"), cx),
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
        piggy_core::extensions::set_enabled(&mut save, key, on);
        self.commit_ext(
            save,
            if on {
                format!("已启用 {key}")
            } else {
                format!("已停用 {key}")
            },
            cx,
        );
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
                window.resize(size(px(self.panel_width()), px(self.height_for())));
            }
            Err(error) => {
                self.notice = Some(error);
                cx.notify();
            }
        }
    }
}
