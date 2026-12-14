use super::*;

impl DesktopPet {
    pub(super) fn daily_badge(
        &self,
        reward: DailyReward,
        bounds: Rect,
        now: Duration,
        intensity: f32,
        scale: f32,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let (icon, label) = reward.badge();
        let y = Clip::Hint.sample(now.mul_f32(2. / 3.), intensity).y;
        pill((bounds.0, bounds.1 + y, bounds.2, bounds.3))
            .id("desktop-daily")
            .cursor_pointer()
            .border_2()
            .bg(rgb(theme::BG_INPUT))
            .shadow(vec![theme::soft_shadow()])
            .px(px(9.))
            .py(px(4.))
            .whitespace_nowrap()
            .gap(px(4.))
            .text_size(px(11. * scale))
            .line_height(px((16. * scale).ceil()))
            .font_weight(FontWeight::BOLD)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| {
                this.model.update(cx, |model, cx| {
                    let last = model.desktop_feedback.as_ref().map(|f| f.started);
                    let message = model.claim_daily(reward);
                    if last == model.desktop_feedback.as_ref().map(|f| f.started) {
                        model.pet_line(PetMotionState::Speak, message);
                    }
                    cx.notify();
                });
            }))
            .child(emoji_span(icon, 13. * scale))
            .child(label)
    }
}
