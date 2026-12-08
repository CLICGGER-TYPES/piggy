use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_study(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            if this.study_stage.is_some() {
                this.study_stage = None;
            } else {
                this.route = Route::Home;
            }
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        if self.study_stage.is_none() {
            let mut content = panel_content();
            if let Some(message) = self.notice.clone() {
                content = content.child(self.notice_block(message, cx));
            }
            let mut grid = div()
                .grid()
                .grid_cols(3)
                .gap_x(px(8.))
                .gap_y(px(10.))
                .pt(px(4.));
            let lessons = self.view.lessons.as_object();
            for stage in piggy_core::school::SCHOOL_STAGES {
                let done = lessons
                    .map(|map| {
                        SUBJECTS
                            .iter()
                            .filter(|subject| {
                                let count =
                                    map.get(subject.key).and_then(Value::as_u64).unwrap_or(0);
                                stage
                                    .up_to
                                    .map(|up_to| count >= u64::from(up_to))
                                    .unwrap_or(false)
                            })
                            .count()
                    })
                    .unwrap_or(0);
                let color = match stage.key {
                    "primary" => TileColor::Yellow,
                    "middle" => TileColor::Teal,
                    "college" => TileColor::Blue,
                    "graduate" => TileColor::Purple,
                    _ => TileColor::Pink,
                };
                let key = stage.key;
                grid = grid.child(
                    tile(stage.key, stage.emoji, stage.label, color)
                        .id(gpui::SharedString::from(format!("study-stage-tile-{key}")))
                        .child(
                            div()
                                .text_size(px(9.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(theme::TEXT_2))
                                .child(format!("{done}/{} 门毕业", SUBJECTS.len())),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.study_stage = Some(key);
                            this.notice = None;
                            window.resize(size(px(this.panel_width()), px(this.height_for())));
                            cx.notify();
                        })),
                );
            }
            return content
                .child(app_header("📚", "学习", Some("选学段".into()), on_back))
                .child(
                    div()
                        .mb(px(4.))
                        .text_size(px(9.5))
                        .text_color(rgb(theme::TEXT_2))
                        .child("先选学段，再选这一段的课；念完的课会打勾。"),
                )
                .child(grid)
                .into_any_element();
        }
        let selected = self
            .study_stage
            .and_then(piggy_core::school::stage_by_key)
            .unwrap_or(&piggy_core::school::SCHOOL_STAGES[0]);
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
            let next_stage = stage_for_next_lesson(count.min(u64::from(u32::MAX)) as u32);
            let standing =
                piggy_core::school::standing_for(count.min(u64::from(u32::MAX)) as u32, selected);
            let done = standing == piggy_core::school::Standing::Done;
            let current = standing == piggy_core::school::Standing::Current;
            let stage = selected;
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
            let control = if done {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child("✓ 已毕业")
                    .into_any_element()
            } else if !current {
                div()
                    .flex_none()
                    .px(px(6.))
                    .py(px(3.))
                    .rounded(px(50.))
                    .bg(rgb(theme::BG_DISABLED))
                    .text_size(px(9.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT_DISABLED))
                    .child(format!("🔒 {}", next_stage.label))
                    .into_any_element()
            } else if let Some(reason) = study_block_reason(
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
        let switch_banner = self.switch_banner(cx);
        content
            .child(app_header(
                selected.emoji,
                format!("学习 · {}", selected.label),
                Some(format!("{} 分钟 · {}🪙", selected.minutes, selected.tuition).into()),
                on_back,
            ))
            .child(switch_banner)
            .child(active_banner)
            .child(
                div()
                    .mb(px(3.))
                    .text_size(px(9.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(theme::TEXT_2))
                    .child(format!("{total} 节累计 · 这一学段 {} 门课", SUBJECTS.len())),
            )
            .child(interests_row)
            .child(list)
            .into_any_element()
    }
}

impl PiggyPanel {
    pub(crate) fn apply_study_lesson(
        &mut self,
        subject: &'static Subject,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.has_activity() {
            self.switch_ask = Some(SwitchTarget::Study(subject));
            self.notice = Some("猪正在活动，确认是否结束当前活动再上课。".to_string());
            window.resize(size(px(self.panel_width()), px(self.height_for())));
            cx.notify();
            return;
        }
        let count = self
            .view
            .lessons
            .get(subject.key)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let stage = stage_for_next_lesson(count.min(u64::from(u32::MAX)) as u32);
        if let Some(reason) = study_block_reason(
            self.view.coins,
            stage.tuition,
            self.view.satiety,
            self.view.health,
            false,
            self.view.study_activity.is_some(),
        ) {
            self.notice = Some(if reason == "金币不足" {
                format!("{reason}：{} 需要 {}🪙", subject.label, stage.tuition)
            } else {
                reason.to_string()
            });
            cx.notify();
            return;
        }

        let now = now_ms();
        let activity = StudyActivity::start(
            subject,
            stage,
            now,
            activity_duration_seconds(stage.minutes),
        );
        let activity_value = activity.to_value();
        let coins = self.view.coins - stage.tuition;
        let change = PendingChange::StudyStart {
            coins,
            activity: activity_value.clone(),
        };
        let mut candidate = self.save.clone();
        if let Some(save) = candidate.as_mut() {
            if let Some(owner) = save.owner.as_object_mut() {
                owner.insert("coins".to_string(), Value::from(coins));
            }
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), activity_value);
            }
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
        self.notice = Some(match result {
            Ok(_) if has_save => format!(
                "开始上{}第{}节：-{}🪙 · {} 后完成（已保存）",
                subject.label,
                count + 1,
                stage.tuition,
                left
            ),
            Ok(_) => format!(
                "开始上{}第{}节：-{}🪙 · {} 后完成（未找到可写入的存档）",
                subject.label,
                count + 1,
                stage.tuition,
                left
            ),
            Err(error) => format!("上课保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_study_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn start_study_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.study_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.study_generation = self.study_generation.wrapping_add(1);
        let generation = self.study_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.study_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.study_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_study_now(cx);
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

    pub(crate) fn ensure_study_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.study_activity.is_some()
            && self.study_generation == 0
            && self.retry_save.is_none()
        {
            self.start_study_timer(cx);
        }
    }

    pub(crate) fn settle_study_now(&mut self, cx: &mut Context<Self>) {
        self.study_generation = self.study_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(study) = report.study.clone() else {
            self.notice = Some("没有到期的课程。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let message = format!(
            "{}第{}节上完：{}",
            study.subject_label, study.lesson, study.gains
        );
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("课程结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }
}
