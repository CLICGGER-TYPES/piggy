use crate::*;
use gpui::prelude::*;

impl PiggyPanel {
    pub(crate) fn render_interests(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let on_back = cx.listener(|this, _, window, cx| {
            this.notice = None;
            this.switch_ask = None;
            this.route = Route::App(AppKey::Study);
            window.resize(size(px(this.panel_width()), px(this.height_for())));
            cx.notify();
        });
        let mut content = panel_content().child(app_header(
            "🎯",
            "兴趣",
            Some(format!("上满 {CERTIFICATE_AFTER} 次拿证").into()),
            on_back,
        ));
        content = content.child(self.switch_banner(cx));
        if let Some(activity) = &self.view.interest_activity {
            let label = INTERESTS
                .iter()
                .find(|entry| entry.key == activity.interest_key)
                .map_or("兴趣课", |entry| entry.label);
            let left = format_clock(activity.seconds_left(now_ms()));
            content = content.child(super::study::activity_strip(
                "🎯",
                format!("正在学{label} · {left}"),
            ));
        }
        let mut grid = tile_grid();
        for interest in INTERESTS {
            let times = self
                .view
                .pig_interests
                .get(interest.key)
                .and_then(Value::as_u64)
                .unwrap_or(0);
            let blocked = interest_block_reason(
                self.view.coins,
                interest.cost,
                self.view.satiety,
                self.view.health,
                self.view.interest_activity.is_some(),
            );
            let badge = if times >= u64::from(CERTIFICATE_AFTER) {
                "📜".to_string()
            } else {
                format!("{times}/{CERTIFICATE_AFTER}")
            };
            let tile = app_tile(
                interest.key,
                interest.emoji,
                interest.label,
                TileColor::Orange,
                TileStyle {
                    small: true,
                    dim: blocked == Some("金币不足"),
                    progress_badge: Some(badge.into()),
                    note: Some(format!("{} 分 · {} 🪙", interest.minutes, interest.cost).into()),
                    ..Default::default()
                },
            )
            .id(gpui::SharedString::from(format!(
                "interest-course-{}",
                interest.key
            )))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.apply_interest_course(interest, window, cx)
            }));
            grid = grid.child(tile);
        }
        content.child(grid)
    }
}

impl PiggyPanel {
    pub(crate) fn apply_interest_course(
        &mut self,
        interest: &'static Interest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view.activity.is_some()
            || self.view.study_activity.is_some()
            || self.view.work_activity.is_some()
            || self.view.interest_activity.is_some()
        {
            self.notice = Some("活动中，先结束当前活动。".to_string());
            window.resize(size(px(self.panel_width()), px(self.height_for())));
            cx.notify();
            return;
        }
        if let Some(reason) = interest_block_reason(
            self.view.coins,
            interest.cost,
            self.view.satiety,
            self.view.health,
            false,
        ) {
            self.notice = Some(if reason == "金币不足" {
                format!("{}：{} 需要 {}🪙", reason, interest.label, interest.cost)
            } else {
                reason.to_string()
            });
            window.resize(size(px(self.panel_width()), px(self.height_for())));
            cx.notify();
            return;
        }
        let now = now_ms();
        let activity =
            InterestActivity::start(interest, now, activity_duration_seconds(interest.minutes));
        let activity_value = activity.to_value();
        let coins = self.view.coins - interest.cost;
        let change = PendingChange::InterestStart {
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
                "开始学{}：-{}🪙 · {} 后下课（已保存）",
                interest.label, interest.cost, left
            ),
            Ok(_) => format!(
                "开始学{}：-{}🪙 · {} 后下课（未找到可写入的存档）",
                interest.label, interest.cost, left
            ),
            Err(error) => format!("开班保存失败，可点重试：{error}"),
        });
        if succeeded {
            self.start_interest_timer(cx);
        }
        window.resize(size(px(self.panel_width()), px(self.height_for())));
        cx.notify();
    }

    pub(crate) fn start_interest_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.interest_activity.is_none() || self.retry_save.is_some() {
            return;
        }
        self.interest_generation = self.interest_generation.wrapping_add(1);
        let generation = self.interest_generation;
        cx.spawn(async move |this, cx| {
            loop {
                Timer::after(Duration::from_secs(1)).await;
                let keep_going = this
                    .update(cx, |state, cx| {
                        if state.interest_generation != generation {
                            return false;
                        }
                        let Some(activity) = state.view.interest_activity.clone() else {
                            return false;
                        };
                        if activity.is_due(now_ms()) {
                            state.settle_interest_now(cx);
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

    pub(crate) fn ensure_interest_timer(&mut self, cx: &mut Context<Self>) {
        if self.view.interest_activity.is_some()
            && self.interest_generation == 0
            && self.retry_save.is_none()
        {
            self.start_interest_timer(cx);
        }
    }

    pub(crate) fn settle_interest_now(&mut self, cx: &mut Context<Self>) {
        self.interest_generation = self.interest_generation.wrapping_add(1);
        let Some(mut candidate) = self.save.clone() else {
            self.notice = Some("没有可写入的存档。".to_string());
            cx.notify();
            return;
        };
        let report = settle_due_activity(&mut candidate, now_ms());
        let Some(interest) = report.interest.clone() else {
            self.notice = Some("没有到期的兴趣课。".to_string());
            cx.notify();
            return;
        };
        let change = self.offline_change_from_candidate(&candidate);
        let mut message = format!(
            "{}下课：{} +{}",
            interest.label, interest.trait_label, interest.gain
        );
        if interest.certified {
            message.push_str(&format!("，拿到{}", interest.certificate));
        }
        self.notice = Some(match self.save_change(candidate, change) {
            Ok(_) => format!("{message}（已保存）"),
            Err(error) => format!("下课结算保存失败，可点重试：{error}"),
        });
        cx.notify();
    }
}
