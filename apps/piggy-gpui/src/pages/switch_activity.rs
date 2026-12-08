use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn has_activity(&self) -> bool {
        self.view.activity.is_some()
            || self.view.study_activity.is_some()
            || self.view.work_activity.is_some()
            || self.view.interest_activity.is_some()
    }

    pub(crate) fn current_activity_label(&self) -> String {
        if let Some(activity) = &self.view.activity {
            return format!("{} {}", activity.emoji, activity.label);
        }
        if let Some(activity) = &self.view.study_activity {
            return format!("📚 {}", activity.subject_key);
        }
        if let Some(activity) = &self.view.work_activity {
            return format!("💼 {}", activity.job_key);
        }
        if let Some(activity) = &self.view.interest_activity {
            return format!("🎯 {}", activity.interest_key);
        }
        "活动".to_string()
    }

    pub(crate) fn switch_target_label(&self) -> String {
        match self.switch_ask {
            Some(SwitchTarget::Study(subject)) => format!("上{}课", subject.label),
            Some(SwitchTarget::Work(job, short)) => {
                if short {
                    format!("打工短班（{}）", job.label)
                } else {
                    format!("打工（{}）", job.label)
                }
            }
            None => String::new(),
        }
    }

    pub(crate) fn switch_banner(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.switch_ask.is_none() || !self.has_activity() {
            return div().into_any_element();
        }
        let target = self.switch_target_label();
        div()
            .mb(px(6.))
            .p(px(8.))
            .rounded(px(12.))
            .border_2()
            .border_color(rgb(theme::PRIMARY))
            .bg(rgb(theme::PRIMARY_SOFT))
            .child(
                div()
                    .text_size(px(10.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(format!(
                        "猪正在 {}，要结束它改去{}吗？",
                        self.current_activity_label(),
                        target
                    )),
            )
            .child(
                div()
                    .mt(px(3.))
                    .text_size(px(9.))
                    .text_color(rgb(theme::TEXT_2))
                    .child("打工到一半叫回来没有这一班工钱；上课/兴趣课/旅行会退回花的钱。"),
            )
            .child(
                div()
                    .flex()
                    .gap(px(5.))
                    .mt(px(5.))
                    .child(mini_button("switch-go", "改去", true).on_click(
                        cx.listener(|this, _, window, cx| this.finish_switch(window, cx)),
                    ))
                    .child(
                        mini_button("switch-cancel", "算了", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.switch_ask = None;
                                this.notice = Some("继续当前活动。".to_string());
                                cx.notify();
                            },
                        )),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn finish_switch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(target) = self.switch_ask.take() else {
            return;
        };
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let Some(call_off) = piggy_core::activity::call_off(&mut candidate) else {
            self.notice = Some("当前没有活动。".to_string());
            cx.notify();
            return;
        };
        let view = PanelView::from_native(&candidate);
        let refund = call_off.refund;
        if let Err(error) = self.save_change(candidate, PendingChange::View(view)) {
            self.notice = Some(format!("结束活动保存失败，可点重试：{error}"));
            cx.notify();
            return;
        }
        if refund > 0 {
            self.notice = Some(format!("结束了{}，退回 {refund}🪙", call_off.label));
        } else {
            self.notice = Some(format!("结束了{}。", call_off.label));
        }
        match target {
            SwitchTarget::Study(subject) => self.apply_study_lesson(subject, window, cx),
            SwitchTarget::Work(job, short) => self.apply_work_job(job, short, window, cx),
        }
    }
}
