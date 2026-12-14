use super::*;
use piggy_core::{growth, life};
use serde_json::{Map, json};

#[derive(Clone)]
pub(super) enum Action {
    Full,
    Need(&'static str),
    Coins(Option<i64>),
    Traits,
    GiveAll,
    Give(&'static str),
    Kill,
    Revive,
    Adopt,
    Reset,
    Level(u32),
    ResetAge,
    Weight(f64),
    Illness(usize, u8),
    Cure,
    Form(Option<&'static str>),
    Skin(String),
    FinishFocus,
    SkipBite,
    Fish(&'static str),
    SignIn(u8),
    Gifts(u8),
    Birthday,
    FakeUpdate,
    ReadUpdate,
    Extension(&'static str, bool),
    Scale(u8),
    Advance(i64),
    Panel,
    Motion(DesktopMotion),
    Say(&'static [&'static str]),
    TimeTalk,
    Care(&'static str),
    Prop(&'static str),
    Art(Option<&'static str>),
}

const HOUR: i64 = 3_600_000;
pub(super) const DAY: i64 = 24 * HOUR;

fn object(value: &mut Value) -> &mut Map<String, Value> {
    if !value.is_object() {
        *value = json!({});
    }
    value.as_object_mut().expect("initialized object")
}

fn give(save: &mut NativeSave, key: &'static str, count: i64, now: i64) {
    let next = panel::life_actions::item_count(save, key).saturating_add(count);
    object(&mut save.owner["inventory"]).insert(key.into(), next.into());
    for _ in 0..count {
        life::record_dex(save, "items", key, now);
    }
}

fn update_stage(save: &mut NativeSave) {
    let level = growth::level_for(save.pig["xp"].as_i64().unwrap_or(0));
    let stage = match level {
        _ if !life::hatched(save) => "box",
        40.. => "middle",
        10.. => "young",
        _ => "piglet",
    };
    save.pig["stage"] = json!(stage);
}

fn advance(save: &mut NativeSave, now: i64, elapsed: i64) -> OfflineReport {
    // Settle the simulated interval against the real current clock. The next
    // ordinary save, restart and timers can still use wall timestamps.
    let start = now.saturating_sub(elapsed);
    save.pig["lastSeenAt"] = json!(start);
    let scale = save.pig["timeScale"].as_i64().unwrap_or(1).clamp(1, 365);
    if life::hatched(save) && !life::dead(save) {
        let born = save.pig["bornAt"]
            .as_i64()
            .filter(|at| *at > 0)
            .unwrap_or(now);
        let age = save.pig["ageMs"]
            .as_i64()
            .unwrap_or_else(|| now.saturating_sub(born));
        let next_age = age.saturating_add(elapsed.saturating_mul(scale));
        if save.pig["ageForced"].as_bool() == Some(true) {
            save.pig["ageMs"] = json!(next_age);
        } else {
            save.pig["bornAt"] = json!(now.saturating_sub(next_age));
            object(&mut save.pig).remove("ageMs");
        }
    }
    for key in ["startedAt", "endsAt"] {
        if let Some(at) = save.pig["activity"][key].as_i64() {
            save.pig["activity"][key] = json!(at.saturating_sub(elapsed));
        }
    }
    for key in [
        "pomodoroWorkEndsAtMs",
        "pomodoroRestEndsAtMs",
        "diedAt",
        "autoFishAt",
    ] {
        if let Some(at) = save.pig[key].as_i64() {
            save.pig[key] = json!(at.saturating_sub(elapsed));
        }
    }
    let today = local_day_key(now);
    let simulated_day = local_day_key(now.saturating_add(elapsed));
    if today != simulated_day {
        let daily = object(&mut save.owner["daily"]);
        if let Some(sign) = daily.get_mut("signIn").and_then(Value::as_object_mut) {
            sign.insert("lastDay".into(), json!(local_day_key(start)));
        }
        if let Some(online) = daily.get_mut("online").and_then(Value::as_object_mut) {
            online.insert("onlineMs".into(), json!(0));
            online.insert("given".into(), json!(0));
        }
        save.pig["pomodoroDone"] = json!(0);
        save.pig["cakeDay"] = Value::Null;
    }
    let report = piggy_core::offline::settle_offline(save, now);
    update_stage(save);
    if today != simulated_day {
        let entry =
            json!({"day": simulated_day, "body": format!("过了一天。{}", offline_notice(&report))});
        if !save.pig["diary"].is_array() {
            save.pig["diary"] = json!([]);
        }
        let diary = save.pig["diary"].as_array_mut().expect("initialized diary");
        if diary.len() >= 100 {
            diary.drain(..diary.len() - 99);
        }
        diary.push(entry);
    }
    report
}

fn apply_patch(save: &mut NativeSave, action: Action, now: i64) -> Result<String, String> {
    let live = life::hatched(save) && !life::dead(save);
    match action {
        Action::Full => {
            if life::dead(save) {
                return Err("先复活".into());
            }
            for stat in ["satiety", "happiness", "cleanliness"] {
                save.pig[stat] = json!(100);
            }
            save.pig["health"] = json!(5);
            save.pig["illness"] = Value::Null;
        }
        Action::Need(stat) => save.pig[stat] = json!(10),
        Action::Coins(exact) => {
            let have = save.owner["coins"].as_i64().unwrap_or(0);
            save.owner["coins"] = json!(
                exact
                    .unwrap_or_else(|| have.saturating_add(100))
                    .clamp(0, 1_000_000)
            );
        }
        Action::Traits => {
            let traits = object(&mut save.pig["traits"]);
            for key in ["intel", "charm", "strong"] {
                let have = traits.get(key).and_then(Value::as_i64).unwrap_or(0);
                traits.insert(key.into(), json!(have.saturating_add(5)));
            }
        }
        Action::GiveAll => {
            for item in ITEMS.iter().filter(|item| item.price > 0) {
                give(
                    save,
                    item.key,
                    if matches!(item.kind, ItemKind::Promotion | ItemKind::Dress) {
                        1
                    } else {
                        3
                    },
                    now,
                );
            }
        }
        Action::Give(key) => give(save, key, 1, now),
        Action::Kill => {
            if !live {
                return Err("先孵化或复活".into());
            }
            life::die(save, "被开发者按死了", now);
        }
        Action::Revive => life::revive(save, now).map_err(|err| err.zh().to_string())?,
        Action::Adopt => life::adopt_new_resident(save, now).map_err(|err| err.zh().to_string())?,
        Action::Level(0) => {
            save.pig["hatched"] = json!(false);
            save.pig["onboardingDone"] = json!(false);
            save.pig["dead"] = json!(false);
            save.pig["diedAt"] = Value::Null;
            save.pig["illness"] = Value::Null;
            save.pig["activity"] = Value::Null;
            save.pig["health"] = json!(5);
            update_stage(save);
        }
        Action::Level(level) => {
            if life::dead(save) {
                return Err("先复活".into());
            }
            if !life::hatched(save) {
                life::hatch(save, now).map_err(|err| err.zh().to_string())?;
                save.pig["onboardingDone"] = json!(true);
            }
            save.pig["xp"] = json!(growth::xp_for_level(level));
            update_stage(save);
        }
        Action::ResetAge => {
            save.pig["bornAt"] = json!(now);
            object(&mut save.pig).remove("ageMs");
            save.pig["ageForced"] = json!(false);
            save.pig["settledUpTo"] = json!(now);
            update_stage(save);
        }
        Action::Weight(ratio) => {
            let ideal = growth::ideal_weight_g(save.pig["xp"].as_i64().unwrap_or(0));
            save.pig["weightG"] = json!((f64::from(ideal) * ratio).round() as i32);
            let body = object(&mut save.pig["bodyWeight"]);
            body.remove("class");
            body.remove("lockedClass");
        }
        Action::Illness(chain, stage) => {
            if !live {
                return Err("先孵化或复活".into());
            }
            life::catch_illness(save, chain, now).map_err(|err| err.zh().to_string())?;
            save.pig["illness"]["stage"] = json!(stage);
            save.pig["health"] = json!(5 - stage);
        }
        Action::Cure => {
            if !live {
                return Err("先孵化或复活".into());
            }
            save.pig["illness"] = Value::Null;
            save.pig["health"] = json!(5);
        }
        Action::Form(key) => {
            if !live {
                return Err("先孵化或复活".into());
            }
            if let Some(key) = key {
                let adult = growth::xp_for_level(40);
                if save.pig["xp"].as_i64().unwrap_or(0) < adult {
                    save.pig["xp"] = json!(adult);
                }
                life::record_dex(save, "forms", key, now);
            }
            save.pig["form"] = json!(key);
            update_stage(save);
        }
        Action::Skin(key) => {
            set_skin_in_save(save, &key);
            life::record_dex_once(save, "skins", &key, now);
        }
        Action::Fish(key) => {
            let fish = award_manual_fish(save, key, now).ok_or("鱼篓已满")?;
            return Ok(format!("放入鱼篓：{}", fish.label));
        }
        Action::SignIn(day) => {
            let daily = object(&mut save.owner["daily"]);
            let sign = object(daily.entry("signIn").or_insert(Value::Null));
            sign.insert("index".into(), json!(day - 1));
            sign.insert("lastDay".into(), Value::Null);
            sign.insert("cycle7".into(), json!(true));
        }
        Action::Gifts(count) => {
            let daily = object(&mut save.owner["daily"]);
            let online = object(daily.entry("online").or_insert(Value::Null));
            online.insert("unclaimed".into(), count.into());
        }
        Action::Birthday => {
            let today = Local
                .timestamp_millis_opt(now)
                .single()
                .ok_or("无法读取日期")?;
            save.pig["birthday"] = json!({"month": today.month(), "day": today.day()});
            save.pig["cakeDay"] = Value::Null;
        }
        Action::Extension(key, on) => panel::ext_actions::set_extension_state(save, key, on),
        Action::Scale(scale) => update_time_scale_field(save, scale),
        _ => return Err("此动作不修改存档".into()),
    }
    Ok("已保存".into())
}

impl PiggyPanel {
    pub(super) fn run_dev_action(
        &mut self,
        action: Action,
        label: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.dev.enabled {
            return;
        }
        match action {
            Action::FinishFocus if self.pomodoro.active => {
                self.pomodoro_ticker_generation = None;
                self.pomodoro.generation = self.pomodoro.generation.wrapping_add(1);
                self.settle_pomodoro(cx);
                self.start_pomodoro_rest_ticker(cx);
            }
            Action::FinishFocus => {}
            Action::SkipBite => {
                self.reveal_fishing_bite(cx);
            }
            Action::FakeUpdate => {
                self.dev.fake_update = true;
                self.dev.update_read = false;
            }
            Action::ReadUpdate => self.dev.update_read = true,
            Action::Panel => cx.defer(desktop::toggle_panel),
            Action::Motion(clip) => {
                self.dev.art = None;
                self.dev.motion = Some((clip, Instant::now()));
                self.desktop_feedback = None;
                self.desktop_celebration = None;
            }
            Action::Say(lines) => {
                let line = lines[now_ms().rem_euclid(lines.len() as i64) as usize];
                self.say_dev_line(line, cx);
            }
            Action::TimeTalk => {
                if let Some(line) = self.dev_time_line() {
                    self.say_dev_line(line, cx);
                }
            }
            Action::Care(kind) => {
                self.dev.art = None;
                self.dev.motion = None;
                self.react_to_care(kind, (kind == "fed").then_some("🍎"));
            }
            Action::Prop(icon) => {
                self.dev.art = None;
                self.dev.motion = None;
                self.dev_prop(label, icon);
            }
            Action::Art(art) => self.dev.art = art,
            Action::Reset => self.reset_dev_save(),
            other => self.change_dev_save(other, label, cx),
        }
        self.resize_panel(window, cx);
        cx.notify();
    }

    fn say_dev_line(&mut self, line: &str, cx: &Context<Self>) {
        if !self.view.quiet {
            self.dev_feedback(line.replace("[主人]", &self.view.owner_name), cx);
        }
    }

    fn dev_time_line(&mut self) -> Option<&'static str> {
        if self.view.quiet {
            return None;
        }
        let now = Local::now();
        let (scene, line) = match chrono::Timelike::hour(&now) {
            5..=10 => ("早晨", "早上好，[主人]！"),
            11..=13 => ("中午", "中午啦，记得吃饭。"),
            14..=17 => ("下午", "忙了一下午，喝点水吧。"),
            18..=22 => ("傍晚", "天快黑了，今天辛苦啦。"),
            _ => ("深夜", "已经很晚啦，早点休息。"),
        };
        let key = (now.date_naive(), scene);
        if self.dev.time_lines.contains(&key) {
            return None;
        }
        self.dev.time_lines.retain(|(day, _)| *day == key.0);
        self.dev.time_lines.push(key);
        Some(line)
    }

    fn reset_dev_save(&mut self) {
        let result = SaveStore::first_run_save()
            .map_err(|err| err.to_string())
            .and_then(|save| {
                self.write_candidate(&save)?;
                self.view = PanelView::from_native(&save);
                self.save = Some(save);
                self.retry_save = None;
                self.fish_sale_undo.clear();
                self.persist_fish_undo();
                self.reset_dev_resident_views();
                Ok(())
            });
        self.notice = result.err().map(|error| format!("重置失败：{error}"));
    }

    pub(crate) fn reset_dev_resident_views(&mut self) {
        self.route = if self.dev.enabled {
            Route::App(AppKey::Dev)
        } else {
            Route::Home
        };
        self.box_pokes = 0;
        self.fishing_phase = FishingPhase::Idle;
        self.fishing_fight_generation = self.fishing_fight_generation.wrapping_add(1);
        self.offline_report = None;
        self.reload_pomodoro_clock();
        self.dev.art = None;
        self.dev.motion = None;
        self.desktop_feedback = None;
        self.desktop_celebration = None;
    }

    pub(crate) fn reload_pomodoro_clock(&mut self) {
        let generation = self.pomodoro.generation.wrapping_add(1);
        self.pomodoro = pomodoro_from_save(self.save.as_ref(), now_ms());
        self.pomodoro.generation = generation;
        self.pomodoro_ticker_generation = None;
    }

    fn change_dev_save(&mut self, action: Action, label: &str, cx: &mut Context<Self>) {
        if self.retry_save.is_some() {
            return;
        }
        let Some(mut save) = self.save.clone() else {
            self.notice = Some("找不到可以保存的位置".into());
            return;
        };
        let now = now_ms();
        let reset_resident = matches!(action, Action::Adopt | Action::Level(0));
        let extension = match &action {
            Action::Extension(key, on) => Some((*key, *on)),
            _ => None,
        };
        let mut report = None;
        let message = if let Action::Advance(elapsed) = action {
            let result = advance(&mut save, now, elapsed);
            let message = offline_notice(&result);
            report = Some(result);
            message
        } else {
            match apply_patch(&mut save, action, now) {
                Ok(message) => message,
                Err(message) => {
                    self.notice = Some(message);
                    return;
                }
            }
        };
        if reset_resident {
            set_pomodoro_work(&mut save, None, 0, 0);
            clear_pomodoro_rest(&mut save);
        }
        let view = PanelView::from_native(&save);
        let advanced = report.is_some();
        let change = if reset_resident || advanced {
            PendingChange::DevLifecycle {
                view,
                reset_resident,
                offline: report,
            }
        } else if let Some((key, on)) = extension {
            PendingChange::Extension { key, on, view }
        } else {
            PendingChange::View(view)
        };
        if let Err(error) = self.save_change(save, change) {
            self.notice = Some(format!("保存失败，可点重试：{error}"));
            return;
        }
        self.route = Route::App(AppKey::Dev);
        self.notice = None;
        if advanced {
            self.ensure_pomodoro_state(cx);
        }
        if self.notice.is_none() {
            self.dev_feedback(format!("{label} · {message}"), cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000_000;

    fn resident() -> NativeSave {
        let mut save = SaveStore::first_run_save().unwrap();
        apply_patch(&mut save, Action::Level(1), NOW).unwrap();
        save
    }

    fn set(save: &mut NativeSave, action: Action) {
        apply_patch(save, action, NOW).unwrap();
    }

    #[test]
    fn dev_care_money_traits_and_supplies_are_real_save_values() {
        let mut save = resident();
        for stat in ["satiety", "happiness", "cleanliness"] {
            set(&mut save, Action::Need(stat));
            assert_eq!(save.pig[stat], 10);
        }
        set(&mut save, Action::Illness(0, 2));
        set(&mut save, Action::Full);
        assert_eq!(save.pig["satiety"], 100);
        assert_eq!(save.pig["happiness"], 100);
        assert_eq!(save.pig["cleanliness"], 100);
        assert_eq!(save.pig["health"], 5);
        assert!(life::current_illness(&save).is_none());

        set(&mut save, Action::Coins(None));
        assert_eq!(save.owner["coins"], 600);
        set(&mut save, Action::Coins(Some(9999)));
        assert_eq!(save.owner["coins"], 9999);
        set(&mut save, Action::Traits);
        assert_eq!(
            save.pig["traits"],
            json!({"intel":5, "charm":5, "strong":5})
        );
        set(&mut save, Action::GiveAll);
        assert!(
            ITEMS
                .iter()
                .filter(|item| item.price > 0)
                .all(|item| { panel::life_actions::item_count(&save, item.key) > 0 })
        );
        set(&mut save, Action::Give("crown"));
        set(&mut save, Action::Give("contract"));
        assert_eq!(save.owner["inventory"]["crown"], 2);
        assert_eq!(save.owner["inventory"]["contract"], 2);
    }

    #[test]
    fn dev_life_transitions_keep_normal_guards_and_reset_to_a_box() {
        let mut save = SaveStore::first_run_save().unwrap();
        assert!(!life::hatched(&save));
        assert!(apply_patch(&mut save, Action::Kill, NOW).is_err());
        assert!(apply_patch(&mut save, Action::Form(Some("king")), NOW).is_err());
        for (level, stage) in [(1, "piglet"), (10, "young"), (40, "middle"), (60, "middle")] {
            set(&mut save, Action::Level(level));
            assert_eq!(save.pig["stage"], stage);
            assert_eq!(save.pig["xp"], growth::xp_for_level(level));
            assert!(!PanelView::from_native(&save).needs_name());
        }
        set(&mut save, Action::Kill);
        assert!(life::dead(&save));
        assert_eq!(save.pig["diedAt"], NOW);
        assert!(apply_patch(&mut save, Action::Kill, NOW).is_err());
        set(&mut save, Action::Revive);
        assert!(!life::dead(&save));
        assert_eq!(save.pig["health"], 5);
        assert!(apply_patch(&mut save, Action::Revive, NOW).is_err());
        save.pig["petHandEnabled"] = json!(false);
        set(&mut save, Action::Adopt);
        assert!(!life::hatched(&save));
        assert_eq!(save.pig["petHandEnabled"], false);
        set(&mut save, Action::Level(1));
        set(&mut save, Action::Level(0));
        assert_eq!(save.pig["stage"], "box");
        assert!(!life::hatched(&save));
    }

    #[test]
    fn dev_body_illness_form_and_career_skin_use_game_fields() {
        let mut save = resident();
        save.pig["bodyWeight"] = json!({"lockedClass":"fat", "plays":3});
        for (ratio, class) in [(1.0, "normal"), (1.31, "round"), (1.61, "fat")] {
            set(&mut save, Action::Weight(ratio));
            assert_eq!(PanelView::from_native(&save).body_class, class);
            assert_eq!(save.pig["bodyWeight"]["plays"], 3);
        }
        for (chain, stage) in [(0, 1), (0, 2), (1, 1), (2, 1), (3, 1), (4, 1), (0, 4)] {
            set(&mut save, Action::Illness(chain, stage));
            let illness = life::current_illness(&save).unwrap();
            assert_eq!((illness.chain, illness.stage), (chain, stage));
            assert_eq!(save.pig["health"], 5 - stage);
        }
        set(&mut save, Action::Cure);
        assert!(life::current_illness(&save).is_none());
        for key in ["king", "devil"] {
            set(&mut save, Action::Form(Some(key)));
            assert_eq!(save.pig["form"], key);
            assert_eq!(save.pig["xp"], growth::xp_for_level(40));
        }
        set(&mut save, Action::Form(None));
        assert!(save.pig["form"].is_null());
        for skin in ["chef", "astronaut", "custom-example"] {
            set(&mut save, Action::Skin(skin.into()));
            assert_eq!(save.pig["skin"], skin);
        }
        save.pig["ageMs"] = json!(3 * DAY);
        set(&mut save, Action::ResetAge);
        assert!(save.pig["ageMs"].is_null());
        assert_eq!(save.pig["bornAt"], NOW);
    }

    #[test]
    fn dev_daily_fish_time_scale_and_extensions_reuse_normal_views() {
        let mut save = resident();
        let day = local_day_key(NOW);
        life::sign_in(&mut save, &day).unwrap();
        for next in 1..=7 {
            set(&mut save, Action::SignIn(next));
            assert_eq!(life::daily_view(&save, &day).day, next);
            assert!(life::daily_view(&save, &day).can_sign_in);
        }
        for count in [1, 3, 0] {
            set(&mut save, Action::Gifts(count));
            assert_eq!(life::daily_view(&save, &day).unclaimed, i64::from(count));
        }
        for key in ["fish_crucian", "fish_koi", "fish_abyss_king"] {
            set(&mut save, Action::Fish(key));
            assert_eq!(
                save.pig["fishing"]["bag"]
                    .as_array()
                    .unwrap()
                    .last()
                    .unwrap()["key"],
                key
            );
        }
        let date = Local.timestamp_millis_opt(NOW).single().unwrap();
        life::take_cake(&mut save, &day).unwrap();
        set(&mut save, Action::Birthday);
        assert!(life::birthday_today(
            &save,
            date.month() as u8,
            date.day() as u8
        ));
        assert!(!life::cake_taken(&save, &day));
        for scale in [1, 12, 30, 60] {
            set(&mut save, Action::Scale(scale));
            assert_eq!(PanelView::from_native(&save).time_scale, scale);
        }
        set(&mut save, Action::Extension("fishing", false));
        assert_eq!(save.owner["extensions"]["fishing"], false);
        set(&mut save, Action::Extension("fishing", true));
        assert_eq!(save.owner["extensions"]["fishing"], true);
    }

    #[test]
    fn dev_fast_forward_settles_a_shift_and_rolls_diary_sign_in_and_focus_clock() {
        let mut save = resident();
        let day = local_day_key(NOW);
        life::sign_in(&mut save, &day).unwrap();
        save.pig["activity"] = WorkActivity::start(&JOBS[0], NOW, 600).to_value();
        save.pig["pomodoroWorkEndsAtMs"] = json!(NOW + 600_000);
        let report = advance(&mut save, NOW, HOUR);
        assert_eq!(report.elapsed_ms, HOUR);
        assert!(report.work.is_some());
        assert!(save.pig["activity"].is_null());
        assert!(pomodoro_from_save(Some(&save), NOW).work_expired);
        advance(&mut save, NOW, DAY);
        assert!(life::daily_view(&save, &day).can_sign_in);
        assert_eq!(save.pig["diary"].as_array().unwrap().len(), 1);
    }
}
