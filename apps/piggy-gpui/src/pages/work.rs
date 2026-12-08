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
            let blocked = work_block_reason(
                job,
                level,
                &self.view.lessons,
                &self.view.interests,
                self.view.satiety,
                self.view.health,
            );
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
                let mut buttons = div().flex().flex_none().flex_col().gap(px(3.)).child(
                    mini_button(
                        gpui::SharedString::from(format!("work-{}", job.key)),
                        "上工",
                        true,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_work_job(job, false, window, cx);
                    })),
                );
                if job.minutes > 10 {
                    let share = 10.0 / job.minutes as f64;
                    let coins = ((job.coins as f64) * share).round().max(1.0) as i64;
                    buttons = buttons.child(
                        mini_button(
                            gpui::SharedString::from(format!("work-short-{}", job.key)),
                            format!("短班 10 分钟 · {coins}🪙"),
                            false,
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                this.apply_work_job(job, true, window, cx);
                            },
                        )),
                    );
                }
                buttons.into_any_element()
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
            .child(self.switch_banner(cx))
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

impl PiggyPanel {
    pub(crate) fn apply_work_job(
        &mut self,
        job: &'static Job,
        short: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_activity() {
            self.switch_ask = Some(SwitchTarget::Work(job, short));
            self.notice = Some("猪正在活动，确认是否结束当前活动再上工。".to_string());
            window.resize(size(px(self.panel_width()), px(self.height_for())));
            cx.notify();
            return;
        }
        let level = piggy_core::growth::level_for(self.view.xp);
        if let Some(reason) = work_block_reason(
            job,
            level,
            &self.view.lessons,
            &self.view.interests,
            self.view.satiety,
            self.view.health,
        ) {
            self.notice = Some(reason);
            cx.notify();
            return;
        }
        let now = now_ms();
        let nominal = if short {
            job.minutes.min(10)
        } else {
            job.minutes
        };
        let share = if short && job.minutes > 0 {
            (nominal as f64 / job.minutes as f64).clamp(0.01, 1.0)
        } else {
            1.0
        };
        let activity =
            WorkActivity::start_share(job, now, activity_duration_seconds(nominal), share);
        let activity_value = activity.to_value();
        let change = PendingChange::WorkStart {
            activity: activity_value.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(pig) = candidate.as_mut().and_then(|save| save.pig.as_object_mut()) {
            pig.insert("activity".to_string(), activity_value);
        }
        let has_save = candidate.is_some();
        let result = match candidate {
            Some(candidate) => self.save_change(candidate, change),
            None => {
                self.apply_change(change);
                Ok(false)
            }
        };
        let succeeded = result.is_ok();
        let left = format_clock(activity.seconds_left(now));
        let coins = ((job.coins as f64) * share).round().max(1.0) as i64;
        let satiety = ((job.satiety as f64) * share).round() as i64;
        let cleanliness = ((job.cleanliness as f64) * share).round() as i64;
        let label = if short {
            format!("{}（短班 {nominal} 分钟）", job.label)
        } else {
            job.label.to_string()
        };
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "开始{label}：{} 后收工 · 预计 +{coins}🪙 · 饱食{satiety} · 清洁{cleanliness}（已保存）",
                left
            ),
            Ok(_) => format!(
                "开始{label}：{} 后收工 · 预计 +{coins}🪙 · 饱食{satiety} · 清洁{cleanliness}（未找到可写入的存档）",
                left
            ),
            Err(error) => format!("上工保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_work_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn start_work_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.work_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.work_generation = self.work_generation.wrapping_add(1);
        let generation = self.work_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.work_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.work_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_work_now(cx);
                            cx.notify();
                            false
                        } else {
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    pub(crate) fn ensure_work_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.work_activity.is_some()
            && self.work_generation == 0
            && self.retry_save.is_none()
        {
            self.start_work_timer(cx);
        }
    }

    pub(crate) fn settle_work_now(&mut self, cx: &mut Context<Self>) {
        self.work_generation = self.work_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(work) = report.work.clone() else {
            self.notice = Some("没有到期的班次。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let message = format!(
            "{}收工：+{}🪙 · 饱食{} · 清洁{}",
            work.job_label, work.coins, work.satiety, work.cleanliness
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("收工结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }
}
