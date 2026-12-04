use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_study(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let lessons = self.view.lessons.as_object();
        let total: u64 = SUBJECTS
            .iter()
            .map(|subject| {
                lessons
                    .and_then(|map| map.get(subject.key))
                    .and_then(Value::as_u64)
                    .unwrap_or(0)
            })
            .sum();

        let active_banner: AnyElement = if let Some(activity) = self.view.study_activity.clone() {
            let subject = SUBJECTS
                .iter()
                .find(|subject| subject.key == activity.subject_key);
            let label = subject.map(|subject| subject.label).unwrap_or("课程");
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
                .child(format!("📚 上课中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let mut list = div().flex().flex_col();
        for subject in SUBJECTS {
            let count = lessons
                .and_then(|map| map.get(subject.key))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let stage = stage_for_next_lesson(count.min(u64::from(u32::MAX)) as u32);
            let color = match subject.primary_trait {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let gain = format!("+{} {}", stage.gain, trait_label(subject.primary_trait));
            let secondary = subject
                .secondary_trait
                .filter(|_| stage.secondary_gain > 0)
                .map(|trait_key| format!(" / +{} {}", stage.secondary_gain, trait_label(trait_key)))
                .unwrap_or_default();
            let control = if let Some(reason) = study_block_reason(
                self.view.coins,
                stage.tuition,
                self.view.satiety,
                self.view.health,
                false,
                self.view.study_activity.is_some(),
            ) {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(if reason == "金币不足" {
                        format!("差{}🪙", (stage.tuition - self.view.coins).max(0))
                    } else {
                        reason.to_string()
                    })
                    .into_any_element()
            } else {
                mini_button(
                    gpui::SharedString::from(format!("study-{}", subject.key)),
                    "上课",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_study_lesson(subject, window, cx);
                }))
                .into_any_element()
            };

            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(5.))
                    .border_b(px(1.5))
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .border_dashed()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(34.))
                            .rounded(px(10.))
                            .bg(rgb(color.hex()))
                            .shadow(vec![theme::tile_shadow(2.)])
                            .child(div().text_size(px(18.)).child(subject.emoji)),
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
                                    .child(subject.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{}{} · {} 分钟 · {}🪙",
                                        stage.emoji, stage.label, stage.minutes, stage.tuition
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
                                    .text_size(px(11.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(theme::TEXT))
                                    .child(format!("{count} 节")),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!("{gain}{secondary}")),
                            ),
                    )
                    .child(control),
            );
        }

        let interests_row = div()
            .flex()
            .justify_between()
            .items_center()
            .mb(px(4.))
            .child(
                div()
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("🎯 {} 门兴趣课", INTERESTS.len())),
            )
            .child(
                mini_button("study-interests", "兴趣课", false).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.notice = None;
                        this.route = Route::Interests;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    },
                )),
            );
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "📚",
                "学习",
                Some(format!("{total} 节 · {}🪙", self.view.coins).into()),
                on_back,
            ))
            .child(active_banner)
            .child(interests_row)
            .child(list)
    }
}
