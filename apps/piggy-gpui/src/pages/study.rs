use crate::*;
use gpui::prelude::*;
use piggy_core::school::{SCHOOL_STAGES, Standing, standing_for};

fn stage_color(key: &str) -> TileColor {
    match key {
        "primary" => TileColor::Yellow,
        "middle" => TileColor::Teal,
        "college" => TileColor::Blue,
        "graduate" => TileColor::Purple,
        _ => TileColor::Pink,
    }
}

impl PiggyPanel {
    pub(crate) fn render_study(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.switch_ask = None;
            if this.study_stage.take().is_none() {
                this.route = Route::Home;
            }
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let stage = self.study_stage.and_then(piggy_core::school::stage_by_key);
        let (icon, title, info) = stage.map_or(("📚", "学习", None), |stage| {
            (
                stage.emoji,
                stage.label,
                Some(
                    format!(
                        "{} 分钟 · {} 🪙 · +{}",
                        stage.minutes, stage.tuition, stage.gain
                    )
                    .into(),
                ),
            )
        });
        let mut content = panel_content().child(app_header(icon, title, info, on_back));
        content = content.child(self.switch_banner(cx));
        if let Some(activity) = &self.view.study_activity {
            let label = SUBJECTS
                .iter()
                .find(|subject| subject.key == activity.subject_key)
                .map_or("课程", |subject| subject.label);
            let left = format_clock(activity.seconds_left(now_ms()));
            content = content.child(activity_strip("📚", format!("上课中 · {label} · {left}")));
        }

        let lesson_count = |key: &str| {
            self.view
                .lessons
                .get(key)
                .and_then(Value::as_u64)
                .unwrap_or(0)
                .min(u64::from(u32::MAX)) as u32
        };
        let mut grid = tile_grid();
        if let Some(stage) = stage {
            for subject in SUBJECTS {
                let lessons = lesson_count(subject.key);
                let standing = standing_for(lessons, stage);
                let locked = standing == Standing::Ahead;
                let blocked = study_block_reason(
                    self.view.coins,
                    stage.tuition,
                    self.view.satiety,
                    self.view.health,
                    false,
                    self.view.study_activity.is_some(),
                );
                let note = match standing {
                    Standing::Done => "✓ 已毕业".to_string(),
                    Standing::Ahead => format!("🔒 {}", stage_for_next_lesson(lessons).label),
                    Standing::Current => blocked
                        .as_ref()
                        .map(ToString::to_string)
                        .unwrap_or_else(|| format!("{lessons} 节 · +{}", stage.gain)),
                };
                let mut course = app_tile(
                    subject.key,
                    subject.emoji,
                    subject.label,
                    stage_color(stage.key),
                    TileStyle {
                        small: true,
                        dim: locked,
                        note: Some(note.into()),
                        ..Default::default()
                    },
                )
                .id(gpui::SharedString::from(format!(
                    "study-subject-{}",
                    subject.key
                )));
                if standing == Standing::Current && blocked.is_none() {
                    course = course.on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_study_lesson(subject, window, cx);
                    }));
                }
                grid = grid.child(course);
            }
        } else {
            for stage in SCHOOL_STAGES {
                let locked = SUBJECTS.iter().all(|subject| {
                    standing_for(lesson_count(subject.key), stage) == Standing::Ahead
                });
                let emoji = match stage.key {
                    "college" => "🏛️",
                    _ => stage.emoji,
                };
                grid = grid.child(
                    app_tile(
                        stage.key,
                        emoji,
                        stage.label,
                        stage_color(stage.key),
                        TileStyle {
                            locked,
                            count: Some(
                                SUBJECTS
                                    .iter()
                                    .filter(|subject| {
                                        standing_for(lesson_count(subject.key), stage)
                                            == Standing::Done
                                    })
                                    .count() as i64,
                            ),
                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!(
                        "study-stage-{}",
                        stage.key
                    )))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.study_stage = Some(stage.key);
                        this.notice = None;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
                );
            }
            grid = grid.child(
                tile("study-interests", "🎯", "兴趣", TileColor::Orange)
                    .id("study-interests")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.notice = None;
                        this.route = Route::Interests;
                        window.resize(size(px(this.panel_width()), px(this.height_for())));
                        cx.notify();
                    })),
            );
        }
        content.child(grid).into_any_element()
    }
}

pub(super) fn activity_strip(icon: &'static str, text: String) -> Div {
    div()
        .flex_none()
        .mb(px(6.))
        .px(px(9.))
        .py(px(6.))
        .rounded(px(12.))
        .border_1()
        .border_color(rgb(theme::PRIMARY))
        .bg(rgb(theme::PRIMARY_SOFT))
        .text_size(px(10.))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(theme::TEXT))
        .child(icon_label(icon, text, 11.))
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
