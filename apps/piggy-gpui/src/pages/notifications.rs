use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn notify_config(&self) -> notify::Config {
        notify::Config {
            enabled: self.view.notify_enabled,
            quiet: notify::QuietMode::parse(&self.view.notify_quiet),
            min_interval_secs: self.view.notify_interval_secs,
        }
    }

    pub(crate) fn notify_event(
        &mut self,
        event: &str,
        summary: &str,
        body: &str,
        cx: &mut Context<Self>,
    ) {
        if !self.notification_enabled(event) {
            return;
        }
        let config = self.notify_config();
        if let notify::Outcome::Fallback(error) = self.notifier.notify(
            event,
            summary,
            body,
            &config,
            self.platform.notify.as_ref(),
            now_ms(),
        ) {
            self.notice = Some(format!("🔔 {summary}：{body}（系统通知失败：{error}）"));
            cx.notify();
        }
    }

    pub(crate) fn check_status_notifications(&mut self, cx: &mut Context<Self>) {
        let current = (self.view.satiety, self.view.happiness);
        let previous = self.status_notify_prev;
        self.status_notify_prev = Some(current);
        if current.0 < 20 && previous.is_none_or(|previous| previous.0 >= 20) {
            self.notify_event(
                notify::EVENT_HUNGRY,
                "🍚 小猪饿了",
                &format!("饱食度只剩 {}%，该喂点东西了。", current.0),
                cx,
            );
        }
        if current.1 < 20 && previous.is_none_or(|previous| previous.1 >= 20) {
            self.notify_event(
                notify::EVENT_UNHAPPY,
                "💔 小猪心情低落",
                &format!("心情只剩 {}%，陪它玩一会儿吧。", current.1),
                cx,
            );
        }
    }
}
