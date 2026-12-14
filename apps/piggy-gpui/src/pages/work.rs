use crate::*;
use gpui::prelude::*;

const JOB_TRAITS: [(&str, &str, &str, TileColor); 3] = [
    ("strong", "💪", "武力", TileColor::Orange),
    ("charm", "✨", "魅力", TileColor::Pink),
    ("intel", "🧠", "智力", TileColor::Blue),
];

impl PiggyPanel {
    pub(crate) fn render_work(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(Self::back_click);
        let category = JOB_TRAITS
            .iter()
            .find(|(key, _, _, _)| Some(*key) == self.work_trait);
        let (icon, label) =
            category.map_or(("💼", "打工"), |(_, icon, label, _)| (*icon, *label));
        let mut content = self
            .panel_frame(cx)
            .header(app_header(icon, label, None, on_back));
        content = content.child(self.switch_banner(cx));
        if let Some(activity) = &self.view.work_activity {
            let label = JOBS
                .iter()
                .find(|job| job.key == activity.job_key)
                .map_or("班次", |job| job.label);
            let left = format_clock(activity.seconds_left(now_ms()));
            content = content.child(super::study::activity_strip(
                "💼",
                format!("打工中 · {label} · {left}"),
            ));
        }

        let mut grid = Tiles::default();
        if let Some(&(key, _, _, color)) = category {
            let jobs = JOBS.iter().filter(|job| job.trait_key == key);
            let selected = jobs.clone().find(|job| self.work_pick == Some(job.key));
            for job in jobs {
                let locked = self.work_requirement(job).is_some();
                let preview = super::hover::Preview::new(
                    format!(
                        "{} {} · {}",
                        job.emoji,
                        job.label,
                        piggy_core::jobs::trait_label(key)
                    ),
                    vec![
                        format!("{} 分钟 · 报酬 +{} 金币", job.minutes, job.coins),
                        format!("饱食 {:+} · 清洁 {:+}", job.satiety, job.cleanliness),
                        self.work_blocker(job)
                            .unwrap_or_else(|| "条件都够了，点一下查看班次".into()),
                    ],
                );
                grid = grid.child(
                    app_tile(
                        job.key,
                        job.emoji,
                        job.label,
                        color,
                        TileStyle {
                            small: true,
                            locked,
                            selected: selected == Some(job),

                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!("work-job-{}", job.key)))
                    .tooltip(preview.tooltip())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.work_pick = (this.work_pick != Some(job.key)).then_some(job.key);
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            content = content.child(self.paged_tiles(Grid::Work(self.work_trait), grid, cx));
            if let Some(job) = selected {
                content = content.child(self.work_detail(job, cx));
            }
        } else {
            for (key, icon, label, color) in JOB_TRAITS {
                let score = match key {
                    "strong" => self.view.strong,
                    "charm" => self.view.charm,
                    _ => self.view.intel,
                };
                let count = JOBS
                    .iter()
                    .filter(|job| job.trait_key == key && self.work_blocker(job).is_none())
                    .count();
                grid = grid.child(
                    app_tile(
                        key,
                        icon,
                        label,
                        color,
                        TileStyle {
                            count: Some(count as i64),
                            ..Default::default()
                        },
                    )
                    .id(gpui::SharedString::from(format!("work-trait-{}", key)))
                    .tooltip(
                        super::hover::Preview::summary(
                            icon,
                            label,
                            format!("当前{label} {score} · 可接 {count} 个班次"),
                        )
                        .tooltip(),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.work_trait = Some(key);
                        this.work_pick = None;
                        this.notice = None;
                        this.resize_panel(window, cx);
                        cx.notify();
                    })),
                );
            }
            content = content.child(self.paged_tiles(Grid::Work(self.work_trait), grid, cx));
        }
        content
    }

    fn work_blocker(&self, job: &Job) -> Option<String> {
        work_block_reason(
            job,
            piggy_core::growth::level_for(self.view.xp),
            &self.view.lessons,
            &self.view.pig_interests,
            self.view.satiety,
            self.view.health,
        )
    }

    fn work_requirement(&self, job: &Job) -> Option<String> {
        work_block_reason(
            job,
            piggy_core::growth::level_for(self.view.xp),
            &self.view.lessons,
            &self.view.pig_interests,
            100,
            5,
        )
    }

    fn work_detail(&self, job: &'static Job, cx: &mut Context<Self>) -> Div {
        let blocked = self.work_blocker(job);
        let ready = blocked.is_none();
        let title = format!(
            "{} · {}",
            job.label,
            if ready {
                "条件都够了"
            } else {
                "还差这些"
            }
        );
        let requirements = work_requirements(
            job,
            piggy_core::growth::level_for(self.view.xp),
            &self.view.lessons,
            &self.view.pig_interests,
        );
        let mut detail = div()
            .flex_none()
            .mt(px(8.))
            .px(px(9.))
            .py(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_color(rgb(theme::BORDER_LIGHT))
            .bg(rgb(theme::BG_CONTENT))
            .flex()
            .flex_col()
            .gap(px(4.))
            .text_size(px(10.))
            .child(
                div()
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(theme::TEXT))
                    .child(icon_label(job.emoji, title, 11.)),
            )
            .children(requirements.into_iter().map(|row| {
                let (message, color) = if row.met {
                    (format!("✓ {}", row.label), 0x417746)
                } else {
                    (format!("✗ {}（{}）", row.label, row.progress), 0x9b4738)
                };
                div().text_color(rgb(color)).child(message)
            }))
            .child(inline_label(
                format!(
                    "{} 分钟 · {} 🪙 · 🍚 饱食 {} · 🫧 清洁 {}",
                    job.minutes, job.coins, job.satiety, job.cleanliness
                ),
                10.,
            ));
        if let Some(reason) = blocked.filter(|_| self.work_requirement(job).is_none()) {
            detail = detail.child(div().text_color(rgb(0x9b4738)).child(reason));
        }
        for (id, icon, label, short) in [
            ("work-start", "💼", "出发", false),
            ("work-short", "⏱️", "短班 · 10 分钟", true),
        ] {
            if short && job.minutes <= 10 {
                continue;
            }
            let action = if ready {
                button(id, icon, label)
                    .h(px(28.))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.apply_work_job(job, short, window, cx)
                    }))
                    .into_any_element()
            } else {
                div()
                    .h(px(28.))
                    .rounded(px(14.))
                    .border_1()
                    .border_color(rgb(theme::BORDER_LIGHT))
                    .bg(rgb(theme::BG))
                    .text_color(rgb(theme::TEXT_2))
                    .opacity(0.65)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_label(icon, label, 11.))
                    .into_any_element()
            };
            detail = detail.child(action);
        }
        detail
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
            self.request_switch(SwitchTarget::Work(job, short), window, cx);
            return;
        }
        let level = piggy_core::growth::level_for(self.view.xp);
        if let Some(reason) = work_block_reason(
            job,
            level,
            &self.view.lessons,
            &self.view.pig_interests,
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
        self.resize_panel(window, cx);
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
