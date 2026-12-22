use crate::*;
use piggy_core::life;
use piggy_core::motion::PetMotionState;

#[derive(Clone, Copy)]
pub(crate) enum DailyReward {
    SignIn,
    Gift,
    Cake,
}

impl DailyReward {
    pub(crate) fn badge(self) -> (&'static str, &'static str) {
        match self {
            Self::SignIn => ("📅", "签到"),
            Self::Gift => ("🎁", "礼包"),
            Self::Cake => ("🎂", "生日"),
        }
    }

    fn claim(self, save: &mut NativeSave, now: i64) -> Result<String, life::LifeError> {
        match self {
            Self::SignIn => life::sign_in(save, &local_day_key(now)),
            Self::Gift => {
                let mut seed = now as u64;
                life::open_gifts(save, || {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (seed >> 33) as f64 / (1u64 << 31) as f64
                })
            }
            Self::Cake => {
                life::take_cake(save, &local_day_key(now)).map(|()| "🎂 生日快乐！".into())
            }
        }
    }
}

impl PiggyPanel {
    pub(crate) fn claim_daily(&mut self, reward: DailyReward) -> String {
        let Some(mut candidate) = self.save.clone() else {
            return "没有可写入的存档".into();
        };
        let now = now_ms();
        let batch = matches!(reward, DailyReward::Gift) && self.view.daily.unclaimed > 1;
        let message = match reward.claim(&mut candidate, now) {
            Ok(message) => message,
            Err(error) => return error.zh().into(),
        };
        let _ = life::remember(&mut candidate, &message, now);
        let view = PanelView::from_native(&candidate);
        match self.save_change(candidate, PendingChange::View(view)) {
            Ok(_) => {
                match reward {
                    DailyReward::SignIn => self.react_to_care("signIn", None),
                    DailyReward::Gift if batch => {
                        self.pet_line(PetMotionState::Speak, message.clone())
                    }
                    DailyReward::Gift => self.react_to_care("gift", None),
                    DailyReward::Cake => self.react_to_care("pigBirthday", None),
                }
                message
            }
            Err(error) => format!("保存失败，可点重试：{error}"),
        }
    }

    fn life_commit(
        &mut self,
        mut candidate: NativeSave,
        message: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = now_ms();
        let _ = life::remember(&mut candidate, &message, now);
        let view = PanelView::from_native(&candidate);
        match self.save_change(candidate, PendingChange::View(view)) {
            Ok(_) => self.notice = Some(message),
            Err(error) => self.notice = Some(format!("保存失败，可点重试：{error}")),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    fn daily_from_panel(
        &mut self,
        reward: DailyReward,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notice = Some(self.claim_daily(reward));
        self.resize_panel(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.daily_from_panel(DailyReward::SignIn, window, cx);
    }

    pub(crate) fn apply_open_gift(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.daily_from_panel(DailyReward::Gift, window, cx);
    }

    pub(crate) fn apply_cake(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.daily_from_panel(DailyReward::Cake, window, cx);
    }

    pub(crate) fn apply_adopt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        match life::adopt(&mut candidate, now_ms()) {
            Ok(()) => self.life_commit(
                candidate,
                "领养了新的小猪，纸盒在等你 📦".into(),
                window,
                cx,
            ),
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_revive(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        if item_count(&candidate, "soul") <= 0 {
            self.notice = Some("没有还魂丹，可以去商店买或用签到礼包".into());
            cx.notify();
            return;
        }
        match life::revive(&mut candidate, now_ms()) {
            Ok(()) => {
                spend_item(&mut candidate, "soul", 1);
                self.life_commit(candidate, "还魂丹把猪猪叫回来了 ✨".into(), window, cx)
            }
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_doctor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        match life::see_doctor(&mut candidate, now_ms()) {
            Ok(fee) => {
                self.life_commit(candidate, format!("看了医生，花了 {fee} 金币"), window, cx)
            }
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_use_medicine(
        &mut self,
        key: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        if self.view.dead || !self.view.hatched {
            self.notice = Some("猪猪现在不能吃药".into());
            cx.notify();
            return;
        }
        if item_count(&candidate, key) <= 0 {
            self.notice = Some("背包里没有这个".into());
            cx.notify();
            return;
        }
        spend_item(&mut candidate, key, 1);
        match life::medicate(&mut candidate, key, now_ms()) {
            Ok(label) => {
                self.life_commit(candidate, format!("吃了 {label}，病好了 💚"), window, cx)
            }
            Err(life::LifeError::WrongMedicine) => {
                self.life_commit(candidate, "吃错药了，病情加重".into(), window, cx)
            }
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_crown(&mut self, form: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        match life::crown(&mut candidate, form, now_ms()) {
            Ok(()) => self.life_commit(candidate, "加冕完成 👑".into(), window, cx),
            Err(error) => {
                self.notice = Some(if error == life::LifeError::RequirementsNotMet {
                    piggy_core::life::form_info(form)
                        .map(|info| {
                            format!(
                                "尚未满足条件：{}",
                                piggy_core::life::form_missing_requirements(&candidate, info)
                                    .join("、")
                            )
                        })
                        .unwrap_or_else(|| error.zh().into())
                } else {
                    error.zh().into()
                });
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_owner_name(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        match life::set_owner_name(&mut candidate, name) {
            Ok(name) => self.life_commit(candidate, format!("以后叫你「{name}」"), window, cx),
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }

    pub(crate) fn apply_profile_edit(
        &mut self,
        personality: Option<&'static str>,
        month: Option<u8>,
        day: Option<u8>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        let edit = life::ProfileEdit {
            personality,
            month,
            day,
        };
        match life::edit_profile(&mut candidate, edit) {
            Ok(()) => self.life_commit(candidate, "资料已更新".into(), window, cx),
            Err(error) => {
                self.notice = Some(error.zh().into());
                cx.notify();
            }
        }
    }
}

pub(crate) fn item_count(save: &NativeSave, key: &str) -> i64 {
    save.owner
        .get("inventory")
        .and_then(|inventory| inventory.get(key))
        .and_then(Value::as_f64)
        .map(|count| count.floor() as i64)
        .unwrap_or(0)
}

pub(crate) fn spend_item(save: &mut NativeSave, key: &str, count: i64) {
    if let Some(inventory) = save
        .owner
        .get_mut("inventory")
        .and_then(Value::as_object_mut)
    {
        let have = inventory
            .get(key)
            .and_then(Value::as_f64)
            .map(|count| count.floor() as i64)
            .unwrap_or(0);
        inventory.insert(key.to_string(), Value::from((have - count).max(0)));
    }
}

impl PiggyPanel {
    pub(crate) fn start_online_clock(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                // Keep the wall-clock gap below record_online's strict 30s
                // reward window even when the executor wakes a little late.
                Timer::after(Duration::from_secs(15)).await;
                let keep = this
                    .update(cx, |state, cx| {
                        state.tick_online(cx);
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    break;
                }
            }
        })
        .detach();
    }

    fn tick_online(&mut self, cx: &mut Context<Self>) {
        // A failed user save owns the retry slot. Do not let a background
        // checkpoint replace that pending candidate.
        if self.retry_save.is_some() {
            return;
        }
        let now = now_ms();
        let last = self.last_online_poll;
        self.last_online_poll = now;
        if last <= 0 || self.save.is_none() {
            return;
        }
        let day = local_day_key(now);
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        // Passive life settlement belongs to the shared panel entity, not a
        // panel window. Persist its cursor and result on every clock step so
        // a restart cannot replay care or lose elapsed online progress.
        let report = advance_online_candidate(&mut candidate, last, now, &day);
        if self.save.as_ref() == Some(&candidate) && !report.changed {
            return;
        }
        let Some(store) = self.store.as_ref() else {
            return;
        };
        if let Err(error) = store.write_native(&candidate) {
            eprintln!("在线结算存档失败，将在后续操作重试：{error}");
            // Keep the advanced in-memory cursor and accumulated onlineMs so
            // the next checkpoint retries the full snapshot instead of
            // dropping this interval. A later user save can also persist it.
        }
        self.view = PanelView::from_native(&candidate);
        self.save = Some(candidate);
        cx.notify();
    }
}

/// Shared production transition for the window independent clock. Keeping it
/// pure makes restart and persistence behavior testable without a GPUI window.
pub(crate) fn advance_online_candidate(
    candidate: &mut NativeSave,
    last_poll: i64,
    now: i64,
    day: &str,
) -> OfflineReport {
    let report = piggy_core::offline::settle_online(candidate, now);
    piggy_core::life::record_online(candidate, last_poll, now, day);
    report
}
