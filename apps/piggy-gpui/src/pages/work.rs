use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_work(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.route = Route::Home;
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let filter = self.work_trait;
        let filtered: Vec<_> = JOBS
            .iter()
            .filter(|job| {
                filter
                    .map(|trait_key| job.trait_key == trait_key)
                    .unwrap_or(true)
            })
            .collect();

        let mut chips = div().flex().gap(px(4.)).mb(px(6.));
        let filters: [(Option<&'static str>, &'static str, &'static str); 4] = [
            (None, "💼", "全部"),
            (Some("strong"), "💪", "武力"),
            (Some("charm"), "✨", "魅力"),
            (Some("intel"), "🧠", "智力"),
        ];
        for (trait_key, emoji, label) in filters {
            let selected = filter == trait_key;
            chips = chips.child(
                filter_chip(
                    gpui::SharedString::from(format!("work-filter-{label}")),
                    emoji,
                    label,
                    None,
                    selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.work_trait = trait_key;
                    cx.notify();
                })),
            );
        }

        let mut list = div().flex().flex_col();
        let level = piggy_core::growth::level_for(self.view.xp);
        for job in filtered.iter() {
            let job = *job;
            let color = match job.trait_key {
                "intel" => TileColor::Blue,
                "charm" => TileColor::Pink,
                _ => TileColor::Orange,
            };
            let blocked = if self.view.work_activity.is_some() {
                Some("打工中".to_string())
            } else if self.view.study_activity.is_some()
                || self.view.activity.is_some()
                || self.view.interest_activity.is_some()
            {
                Some("活动中".to_string())
            } else {
                work_block_reason(
                    job,
                    level,
                    &self.view.lessons,
                    &self.view.interests,
                    self.view.satiety,
                    self.view.health,
                )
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
                    gpui::SharedString::from(format!("work-{}", job.key)),
                    "上工",
                    true,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.apply_work_job(job, window, cx);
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
                            .child(div().text_size(px(18.)).child(job.emoji)),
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
                                    .child(job.label),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(job.requirements),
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
                                    .child(format!("+{} 🪙", job.coins)),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!(
                                        "{} 分钟 · {}",
                                        job.minutes,
                                        job_trait_label(job.trait_key)
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child(format!("🍚{} · 🫧{}", job.satiety, job.cleanliness)),
                            ),
                    )
                    .child(control),
            );
        }

        let active_banner: AnyElement = if let Some(activity) = self.view.work_activity.clone() {
            let job = JOBS.iter().find(|job| job.key == activity.job_key);
            let label = job.map(|job| job.label).unwrap_or("班次");
            let left = activity.seconds_left(now_ms());
            let status = if left == 0 {
                "结算中…".to_string()
            } else {
                format!("{} 后收工", format_clock(left))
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
                .child(format!("💼 打工中 · {label} · {status}"))
                .into_any_element()
        } else {
            div().into_any_element()
        };
        let mut content = panel_content();
        if let Some(message) = self.notice.clone() {
            content = content.child(self.notice_block(message, cx));
        }
        content
            .child(app_header(
                "💼",
                "打工",
                Some(format!("{} 职业 · {}🪙", JOBS.len(), self.view.coins).into()),
                on_back,
            ))
            .child(active_banner)
            .child(chips)
            .child(
                div()
                    .mb(px(4.))
                    .text_size(px(9.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("上工计时收工后写回金币 / 饱食 / 清洁。"),
            )
            .child(list)
    }
}
