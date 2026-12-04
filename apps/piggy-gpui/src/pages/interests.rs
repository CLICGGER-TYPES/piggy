use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_interests(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::App(AppKey::Study);
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let counts = self.view.pig_interests.as_object();
        let total: u64 = INTERESTS
            .iter()
            .map(|interest| {
                counts
                    .and_then(|map| map.get(interest.key))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            })
            .sum();
        let active_banner: AnyElement = if let Some(activity) = self.view.interest_activity.clone()
        {
            let interest = INTERESTS
                .iter()
                .find(|interest| interest.key == activity.interest_key);
            let label = interest.map(|interest| interest.label).unwrap_or("兴趣课");
            let left = activity.seconds_left(now_ms());
            let status = if left == 0 {
                "结算中…".to_string()
            } else {
                format!("{} 后下课", format_clock(left))
            };
            div()
                .mb(px(6.))
                .px(px(9.))
                .py(px(7.))
                .rounded(px(12.))
                .border_2()
                .border_color(rgb(theme::PRIMARY))
                .bg(rgb(theme::PRIMARY_SOFT))
                .text_size(px(10.))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(format!("🎨 兴趣课中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };

        let mut list = div().flex().flex_col();
        for interest in INTERESTS {
            let times = counts
                .and_then(|map| map.get(interest.key))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let color = match interest.trait_key {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let blocked = if self.view.interest_activity.is_some() {
                Some("学习中".to_string())
            } else if self.view.activity.is_some()
                || self.view.study_activity.is_some()
                || self.view.work_activity.is_some()
            {
                Some("活动中".to_string())
            } else {
                interest_block_reason(
                    self.view.coins,
                    interest.cost,
                    self.view.satiety,
                    self.view.health,
                    false,
                )
                .map(|reason| {
                    if reason == "金币不足" {
                        format!("差{}🪙", (interest.cost - self.view.coins).max(0))
                    } else {
                        reason.to_string()
                    }
                })
            };
            let control = if let Some(reason) = blocked {
                div()
                    .flex_none()
                    .max_w(px(76.))
                    .truncate()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(reason)
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("interest-{}", interest.key)),
                    "开班",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_interest_course(interest, window, cx);
                }))
                .into_any_element()
            };
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(4.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(32.))
                            .rounded(px(10.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(17.)).child(interest.emoji)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(interest.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} +{} · {} 分钟 · {}🪙",
                                        piggy_core::school::trait_label(interest.trait_key),
                                        interest.gain,
                                        interest.minutes,
                                        interest.cost
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("{times}/{CERTIFICATE_AFTER}")),
                            )
                            .child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(if times >= u64::from(CERTIFICATE_AFTER) {
                                        "📜 已拿证"
                                    } else {
                                        "未拿证"
                                    }),
                            ),
                    )
                    .child(control),
            );
        }

        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "🎯",
                "兴趣课",
                Some(format!("{} 门 · 已学 {total} 次", INTERESTS.len()).into()),
                on_back,
            ))
            .child(active_banner)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("开班扣学费，下课后加属性；满 5 次拿证。"),
            )
            .child(list)
    }
}
