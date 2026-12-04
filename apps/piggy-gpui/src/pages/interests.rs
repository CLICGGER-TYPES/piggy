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
