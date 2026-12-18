use crate::*;

#[test]
fn interest_gates_cover_coins_hunger_and_active() {
    assert_eq!(interest_block_reason(100, 40, 50, 4, false), None);
    assert_eq!(
        interest_block_reason(10, 40, 50, 4, false),
        Some("金币不足")
    );
    assert_eq!(interest_block_reason(100, 40, 10, 4, false), Some("太饿了"));
    assert_eq!(interest_block_reason(100, 40, 50, 4, true), Some("学习中"));
}

#[test]
fn study_gates_cover_coins_hunger_and_health() {
    assert_eq!(study_block_reason(100, 60, 50, 4, false, false), None);
    assert_eq!(
        study_block_reason(10, 60, 50, 4, false, false),
        Some("金币不足")
    );
    assert_eq!(
        study_block_reason(100, 60, 10, 4, false, false),
        Some("太饿了")
    );
    assert_eq!(
        study_block_reason(100, 60, 50, 1, false, false),
        Some("健康太弱")
    );
    assert_eq!(
        study_block_reason(100, 60, 50, 4, false, true),
        Some("上课中")
    );
}

#[test]
fn study_start_applies_tuition_and_activity() {
    let activity = StudyActivity::start(&SUBJECTS[0], stage_for_next_lesson(20), 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.coins = 100;
    panel.apply_change(PendingChange::StudyStart {
        coins: 90,
        activity: activity.to_value(),
    });
    assert_eq!(panel.view.coins, 90);
    assert_eq!(
        panel
            .view
            .study_activity
            .as_ref()
            .map(|activity| activity.subject_key.as_str()),
        Some("chinese")
    );
    assert_eq!(panel.view.study_activity.as_ref().unwrap().ends_at, 5_000);
}

#[test]
fn offline_change_clears_study_activity_and_applies_gains() {
    let activity = StudyActivity::start(&SUBJECTS[0], stage_for_next_lesson(20), 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.study_activity = Some(activity);
    let mut settled = NativeSave::empty();
    settled.pig = serde_json::json!({
        "satiety": 45, "happiness": 49, "cleanliness": 70,
        "xp": 321, "ageMs": 86400000, "lessons": {"chinese": 21}, "interests": {},
        "traits": {"intel": 6,"charm": 3, "strong": 1}, "activity": null
    });
    settled.owner = serde_json::json!({
        "coins": 90, "inventory": {"apple":2}, "souvenirs": [], "dex": {}
    });
    panel.apply_change(panel.offline_change_from_candidate(&settled));
    assert_eq!(panel.view.xp, 321);
    assert_eq!(panel.view.age_days, 1);
    assert_eq!(panel.view.inventory, vec![("apple".to_owned(), 2)]);
    assert!(panel.view.study_activity.is_none());
    assert_eq!(panel.view.lessons["chinese"], 21);
    assert_eq!(panel.view.intel, 6);
}

#[test]
fn skin_selection_writes_the_native_skin() {
    let mut save =
        piggy_core::save::import_legacy(r#"{"version":15,"name":"团子","skin":"mint"}"#.as_bytes())
            .unwrap();
    save.pig["wardrobe"] = serde_json::json!({
        "active": true, "equipped": {"Base": "peach", "Head": "crown"},
        "saved_outfits": [{"label": "春日"}]
    });
    set_skin_in_save(&mut save, "chef");
    assert_eq!(save.pig["wardrobe"]["active"], false);
    assert_eq!(save.pig["wardrobe"]["saved_outfits"][0]["label"], "春日");
    assert_eq!(save.pig["skin"], "chef");

    let mut panel = PiggyPanel::new();
    panel.view.wardrobe.active = true;
    panel.apply_change(PendingChange::Skin("default".to_string()));
    assert!(!panel.view.wardrobe.active);
    assert_eq!(panel.view.current_skin, "default");
    assert_eq!(panel.view.skin_emoji(), "🐖");
}

#[test]
fn skin_unlock_uses_dex_and_custom_entries() {
    let mut panel = PiggyPanel::new();
    panel.view.dex = serde_json::json!({"skins": {}});
    assert!(panel.skin_unlocked("default"));
    assert!(panel.skin_unlocked("mint"));
    assert!(!panel.skin_unlocked("astronaut"));
    panel.view.dex = serde_json::json!({"skins": {"astronaut": {"count": 1}}});
    assert!(panel.skin_unlocked("astronaut"));
    panel.view.custom_skins.push(CustomSkin {
        key: "custom-test".to_string(),
        label: "测试".to_string(),
        emoji: "🧪".to_string(),
        description: String::new(),
        author: "测试".to_string(),
        scenes: vec!["idle".to_string()],
    });
    assert!(panel.skin_unlocked("custom-test"));
}

#[test]
fn switching_skins_preserves_unique_unlocks_across_save_reload() {
    let root = tempfile::tempdir().unwrap();
    let store = SaveStore::new(root.path());
    let mut save = store.create_first_run(0).unwrap();
    save.owner["dex"]["skins"] = serde_json::json!({
        "mint": {"firstAt": 100, "count": 9, "unlocked": true, "legacyTag": "kept"},
        "detective": {"firstAt": 200, "count": 5},
        "angel": {"firstAt": 300, "count": 3},
        "chef": {"firstAt": 400, "count": 2},
    });
    save.owner["dex"]["items"]["apple"] = serde_json::json!({"firstAt": 50, "count": 7});
    store.write_native(&save).unwrap();

    let mut panel = PiggyPanel::new();
    panel.store = Some(store.clone());
    panel.save = Some(store.read_native().unwrap().unwrap());
    panel.view = PanelView::from_native(panel.save.as_ref().unwrap());
    assert!(panel.skin_unlocked("chef"));

    for key in [
        "mint",
        "detective",
        "angel",
        "chef",
        "default",
        "mint",
        "detective",
    ] {
        assert!(panel.commit_skin_selection(key).unwrap().is_some());
    }

    let reopened = store.read_native().unwrap().unwrap();
    assert_eq!(reopened.pig["skin"], "detective");
    assert_eq!(reopened.owner["dex"]["skins"]["mint"]["firstAt"], 100);
    assert_eq!(reopened.owner["dex"]["skins"]["mint"]["count"], 9);
    assert_eq!(reopened.owner["dex"]["skins"]["mint"]["legacyTag"], "kept");
    assert_eq!(reopened.owner["dex"]["items"]["apple"]["count"], 7);

    panel.save = Some(reopened.clone());
    panel.view = PanelView::from_native(&reopened);
    assert_eq!(panel.dex_acquired(DexSection::Skins, "mint"), Some(1));
    assert_eq!(panel.dex_acquired(DexSection::Skins, "chef"), Some(1));
    assert!(panel.skin_unlocked("chef"));
    assert_eq!(panel.dex_acquired(DexSection::Items, "apple"), Some(7));
}

#[test]
fn care_items_persist_during_each_activity_without_resetting_it() {
    let now = 1_800_000_000_000;
    let activities = [
        (
            "travel",
            TripActivity::start(&TRIPS[0], now, 600).to_value(),
        ),
        (
            "study",
            StudyActivity::start(&SUBJECTS[0], stage_for_next_lesson(20), now, 600).to_value(),
        ),
        ("work", WorkActivity::start(&JOBS[0], now, 600).to_value()),
        (
            "interest",
            InterestActivity::start(&INTERESTS[0], now, 600).to_value(),
        ),
    ];
    let actions = [
        ("apple", "feeds", BagShelf::Food),
        ("soap", "baths", BagShelf::Bath),
        ("yoyo", "plays", BagShelf::Toy),
    ];

    for (activity_kind, activity) in activities {
        for (item_key, stat, shelf) in actions {
            let root = tempfile::tempdir().unwrap();
            let store = SaveStore::new(root.path());
            let mut save = SaveStore::first_run_save().unwrap();
            save.pig["hatched"] = serde_json::json!(true);
            save.pig["dead"] = serde_json::json!(false);
            save.pig["satiety"] = serde_json::json!(60);
            save.pig["activity"] = activity.clone();
            save.owner["inventory"][item_key] = serde_json::json!(1);
            store.write_native(&save).unwrap();

            let mut panel = PiggyPanel::new();
            panel.store = Some(store.clone());
            panel.save = Some(save.clone());
            panel.view = PanelView::from_native(&save);
            assert!(panel.has_activity(), "{activity_kind}/{item_key}");
            assert_eq!(panel.care_block(Some(BagShelf::Food)), None);
            assert_eq!(panel.care_block(Some(BagShelf::Bath)), None);
            assert_eq!(panel.care_block(Some(BagShelf::Toy)), None);

            panel.open_care_shelf(shelf);
            assert_eq!(panel.route, Route::App(AppKey::Bag));
            assert_eq!(panel.bag_shelf, shelf);
            let message = panel.use_bag_item(item_key);
            assert!(
                message.contains("已保存"),
                "{activity_kind}/{item_key}: {message}"
            );
            assert!(panel.has_activity(), "{activity_kind}/{item_key}");

            let reopened = store.read_native().unwrap().unwrap();
            assert_eq!(
                reopened.pig["activity"], activity,
                "{activity_kind}/{item_key}"
            );
            assert_eq!(reopened.pig["stats"][stat], 1, "{activity_kind}/{item_key}");
            assert_eq!(
                reopened.owner["inventory"][item_key].as_i64().unwrap_or(0),
                0,
                "{activity_kind}/{item_key}"
            );
            let view = PanelView::from_native(&reopened);
            let mut reopened_panel = PiggyPanel::new();
            reopened_panel.view = view;
            assert!(reopened_panel.has_activity(), "{activity_kind}/{item_key}");
        }
    }
}

#[cfg(unix)]
#[test]
fn skin_write_failure_keeps_a_retry_candidate() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!("piggy-skin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SaveStore::new(&root);
    let mut original = NativeSave::empty();
    original.pig = serde_json::json!({"skin": "mint"});
    store.write_native(&original).unwrap();

    let mut panel = PiggyPanel::new();
    panel.save = Some(original.clone());
    panel.store = Some(store);
    panel.view.current_skin = "mint".to_string();
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
    let mut candidate = original;
    set_skin_in_save(&mut candidate, "default");
    let result = panel.save_change(candidate, PendingChange::Skin("default".to_string()));
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(result.is_err());
    assert!(panel.retry_save.is_some());
    assert_eq!(panel.view.current_skin, "mint");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pomodoro_reward_adds_coins_and_clamps_happiness() {
    assert_eq!(pomodoro_reward(100, 50), (108, 56));
    assert_eq!(pomodoro_reward(0, 98), (8, 100));
}

#[test]
fn pomodoro_durations_default_and_test_override() {
    assert_eq!(pomodoro_work_seconds_with(15, None), 900);
    assert_eq!(pomodoro_work_seconds_with(25, None), 1500);
    assert_eq!(pomodoro_work_seconds_with(25, Some(90)), 90);
    assert_eq!(pomodoro_work_seconds_with(25, Some(0)), 1500);
    assert_eq!(pomodoro_break_seconds_with(None), 300);
    assert_eq!(pomodoro_break_seconds_with(Some(30)), 30);
    assert_eq!(pomodoro_break_seconds_with(Some(0)), 300);
    assert_eq!(POMODORO_BREAK_MINUTES, 5);
}

#[test]
fn pomodoro_state_restores_done_and_rest_from_save() {
    let now = 1_800_000_000_000;
    let today = current_day_key(now);
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroDone": 2,
        "pomodoroDay": today,
        "pomodoroRestEndsAtMs": now + 45_000,
        "pomodoroRestRemainingSecs": 60,
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert_eq!(state.done_today, 2);
    let left = state
        .break_ends_at
        .expect("rest should resume")
        .saturating_duration_since(Instant::now())
        .as_secs();
    assert!((44..=46).contains(&left), "rest left={left}");
    assert_eq!(state.break_ends_at_ms, Some(now + 45_000));
}

#[test]
fn pomodoro_state_restores_running_work() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroWorkEndsAtMs": now + 80_000,
        "pomodoroWorkMinutes": 45,
        "pomodoroWorkRemainingSecs": 90,
        "pomodoroRestEndsAtMs": now + 30_000,
        "pomodoroRestRemainingSecs": 60,
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert!(state.active);
    assert_eq!(state.minutes, 45);
    assert_eq!(state.ends_at_ms, Some(now + 80_000));
    assert!(state.break_ends_at.is_none());
    let left = state
        .ends_at
        .expect("work should resume")
        .saturating_duration_since(Instant::now())
        .as_secs();
    assert!((79..=81).contains(&left), "work left={left}");
}

#[test]
fn pomodoro_work_without_end_uses_remaining_seconds() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroWorkMinutes": 15,
        "pomodoroWorkRemainingSecs": 30,
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert!(state.active);
    assert_eq!(state.minutes, 15);
    assert_eq!(state.ends_at_ms, Some(now + 30_000));
    let left = state
        .ends_at
        .expect("work should resume")
        .saturating_duration_since(Instant::now())
        .as_secs();
    assert!((29..=31).contains(&left), "work left={left}");
}

#[test]
fn pomodoro_expired_work_requests_settlement() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroWorkEndsAtMs": now - 1_000,
        "pomodoroWorkMinutes": 25,
        "pomodoroWorkRemainingSecs": 60,
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert!(!state.active);
    assert!(state.work_expired);
    assert_eq!(state.minutes, 25);
    assert!(state.ends_at.is_none());
}

#[test]
fn pomodoro_work_fields_clear_rest_fields() {
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroRestEndsAtMs": 1,
        "pomodoroRestRemainingSecs": 2,
    });
    set_pomodoro_work(&mut save, Some(999), 25, 60);
    assert_eq!(save.pig["pomodoroWorkEndsAtMs"], 999);
    assert_eq!(save.pig["pomodoroWorkMinutes"], 25);
    assert_eq!(save.pig["pomodoroWorkRemainingSecs"], 60);
    assert!(save.pig.get("pomodoroRestEndsAtMs").is_none());
    set_pomodoro_work(&mut save, None, 0, 0);
    assert!(save.pig.get("pomodoroWorkEndsAtMs").is_none());
    assert!(save.pig.get("pomodoroWorkMinutes").is_none());
    assert!(save.pig.get("pomodoroWorkRemainingSecs").is_none());
}

#[test]
fn pomodoro_state_resets_done_on_new_day() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroDone": 3,
        "pomodoroDay": "2000-01-01",
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert_eq!(state.done_today, 0);
    assert!(state.break_ends_at.is_none());
}

#[test]
fn pomodoro_rest_without_end_uses_remaining_seconds() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroDay": current_day_key(now),
        "pomodoroRestRemainingSecs": 30,
    });
    let state = pomodoro_from_save(Some(&save), now);
    let left = state
        .break_ends_at
        .expect("rest should resume")
        .saturating_duration_since(Instant::now())
        .as_secs();
    assert!((29..=31).contains(&left), "rest left={left}");
}

#[test]
fn pomodoro_finished_rest_is_not_revived() {
    let now = 1_800_000_000_000;
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({
        "pomodoroDay": current_day_key(now),
        "pomodoroRestEndsAtMs": now - 1_000,
        "pomodoroRestRemainingSecs": 60,
    });
    let state = pomodoro_from_save(Some(&save), now);
    assert!(state.break_ends_at.is_none());
}

#[test]
fn pomodoro_settlement_is_idempotent() {
    let mut state = PomodoroState::default();
    assert!(state.mark_settled());
    assert!(!state.mark_settled());
    assert_eq!(state.done_today, 1);
}

#[cfg(unix)]
#[test]
fn pomodoro_write_failure_keeps_a_retry_candidate() {
    use std::os::unix::fs::PermissionsExt;

    let root = std::env::temp_dir().join(format!("piggy-pomo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SaveStore::new(&root);
    let mut original = NativeSave::empty();
    original.owner = serde_json::json!({"coins": 10});
    original.pig = serde_json::json!({"happiness": 50});
    store.write_native(&original).unwrap();

    let mut panel = PiggyPanel::new();
    panel.save = Some(original.clone());
    panel.store = Some(store);
    panel.view.coins = 10;
    panel.view.happiness = 50;

    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o555)).unwrap();
    let mut candidate = original;
    candidate.owner = serde_json::json!({"coins": 18});
    candidate.pig = serde_json::json!({"happiness": 56});
    let result = panel.save_change(
        candidate,
        PendingChange::Pomodoro {
            coins: 18,
            happiness: 56,
        },
    );
    std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(result.is_err());
    assert!(panel.retry_save.is_some());
    assert_eq!(panel.view.coins, 10);
    assert_eq!(panel.view.happiness, 50);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn pending_changes_apply_to_the_view() {
    let mut panel = PiggyPanel::new();
    panel.apply_change(PendingChange::Pet(88));
    assert_eq!(panel.view.happiness, 88);
    panel.apply_change(PendingChange::TimeScale(30));
    assert_eq!(panel.view.time_scale, 30);
    panel.apply_change(PendingChange::OfflineFeed(false));
    assert!(!panel.view.offline_feed);
    panel.apply_change(PendingChange::Sound(true));
    assert!(panel.view.sound_on);
    panel.apply_change(PendingChange::PanelScale(110));
    assert_eq!(panel.view.panel_scale, 110);
    panel.apply_change(PendingChange::BubbleScale(120));
    assert_eq!(panel.view.bubble_scale, 120);
    panel.apply_change(PendingChange::SceneScale(130));
    assert_eq!(panel.view.scene_scale, 130);
    panel.apply_change(PendingChange::FishBagCap(50));
    assert_eq!(panel.view.fish_bag_cap, 50);
    panel.apply_change(PendingChange::Quiet(true));
    assert!(panel.view.quiet);
    panel.apply_change(PendingChange::Card {
        field: CardField::Name,
        text: "momo".to_string(),
    });
    assert_eq!(panel.view.name, "momo");
}

#[test]
fn extension_helpers_update_save_and_removed_list() {
    let mut save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","extensions":{"pomodoro":true,"fishing":true},"extensionsRemoved":[]}"#.as_bytes(),
        )
        .unwrap();
    set_extension_enabled_in_save(&mut save, "pomodoro", false);
    set_extension_installed_in_save(&mut save, "fishing", false);
    assert_eq!(save.owner["extensions"]["pomodoro"], false);
    assert_eq!(save.owner["extensionsRemoved"][0], "fishing");
    set_extension_installed_in_save(&mut save, "fishing", true);
    assert_eq!(save.owner["extensionsRemoved"].as_array().unwrap().len(), 0);
    assert_eq!(save.owner["extensions"]["fishing"], true);
}

#[test]
fn extensions_pending_change_updates_the_view() {
    let mut panel = PiggyPanel::new();
    panel.apply_change(PendingChange::Extensions {
        values: serde_json::json!({"pomodoro": false, "fishing": true}),
        removed: vec!["fishing".to_string()],
    });
    assert_eq!(panel.view.extensions["pomodoro"], false);
    assert_eq!(panel.view.extensions["fishing"], true);
    assert_eq!(panel.view.extensions_removed, vec!["fishing".to_string()]);
}

#[test]
fn settings_update_the_native_pig_fields() {
    let mut save = piggy_core::save::import_legacy(
        r#"{"version":15,"name":"团子","timeScale":1,"isOfflineFeedEnabled":true}"#.as_bytes(),
    )
    .unwrap();
    update_time_scale_field(&mut save, 30);
    update_offline_feed_field(&mut save, false);
    update_sound_field(&mut save, true);
    update_panel_scale_field(&mut save, 110);
    update_bubble_scale_field(&mut save, 120);
    update_scene_scale_field(&mut save, 130);
    update_fish_bag_cap_field(&mut save, 50);
    update_quiet_field(&mut save, true);
    assert_eq!(save.pig["timeScale"], 30.0);
    assert_eq!(save.pig["isOfflineFeedEnabled"], false);
    assert_eq!(save.pig["soundOn"], true);
    assert_eq!(save.pig["panelScale"], 110);
    assert_eq!(save.pig["bubbleScale"], 120);
    assert_eq!(save.pig["sceneScale"], 130);
    assert_eq!(save.pig["fishBagCap"], 50);
    assert_eq!(save.pig["quiet"], true);
}

#[test]
fn card_edits_update_the_native_pig_object() {
    let mut save = piggy_core::save::import_legacy(
        r#"{"version":15,"name":"团子","catchphrase":"嘿嘿","motto":"旧签名"}"#.as_bytes(),
    )
    .unwrap();
    update_card_field(&mut save, CardField::Name, "momo");
    update_card_field(&mut save, CardField::Catchphrase, "yay");
    update_card_field(&mut save, CardField::Motto, "新签名");
    assert_eq!(save.pig["name"], "momo");
    assert_eq!(save.pig["catchphrase"], "yay");
    assert_eq!(save.pig["motto"], "新签名");
}

#[test]
fn card_field_limits_match_the_old_profile() {
    assert_eq!(CardField::Name.max_chars(), 5);
    assert_eq!(CardField::Catchphrase.max_chars(), 6);
    assert_eq!(CardField::Motto.max_chars(), 24);
}

#[test]
fn using_food_updates_stats_and_consumes_inventory() {
    let mut panel = PiggyPanel::new();
    panel.view.satiety = 50;
    panel.view.happiness = 10;
    panel.view.inventory = vec![("apple".to_string(), 2)];
    let message = panel.use_bag_item("apple");
    assert_eq!(panel.view.satiety, 72);
    assert_eq!(panel.view.happiness, 13);
    assert_eq!(panel.view.inventory, vec![("apple".to_string(), 1)]);
    assert!(message.contains("饱食 +22"));
    panel.use_bag_item("apple");
    assert!(panel.view.inventory.is_empty());

    panel.view.inventory = vec![("ball".to_string(), 1)];
    panel.use_bag_item("ball");
    assert_eq!(panel.view.inventory, vec![("ball".to_string(), 1)]);
}

#[test]
fn bag_quantity_stepping_clamps_to_inventory() {
    let mut panel = PiggyPanel::new();
    panel.view.inventory = vec![("apple".to_string(), 5)];
    panel.bag_confirm = Some("apple".to_string());
    panel.bag_confirm_qty = 1;
    panel.adjust_bag_confirm_qty(100);
    assert_eq!(panel.bag_confirm_qty, 5);
    panel.adjust_bag_confirm_qty(-100);
    assert_eq!(panel.bag_confirm_qty, 1);
    panel.bag_confirm = None;
    panel.adjust_bag_confirm_qty(1);
    assert_eq!(panel.bag_confirm_qty, 1);
}

#[test]
fn bag_batch_use_clamps_inventory_and_effects() {
    let mut panel = PiggyPanel::new();
    panel.view.inventory = vec![("apple".to_string(), 3)];
    panel.view.satiety = 10;
    panel.view.happiness = 10;
    let message = panel.use_bag_items("apple", 5);
    assert!(message.contains("×3"));
    assert_eq!(panel.view.satiety, 76);
    assert_eq!(panel.view.happiness, 19);
    assert!(panel.view.inventory.iter().all(|(key, _)| key != "apple"));
}

#[test]
fn fish_undo_stack_round_trips_and_prunes_expired() {
    let dir = std::env::temp_dir().join(format!("piggy-undo-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("undo.json");
    let now = now_ms();
    let snapshot = NativeSave::empty();
    let stack = vec![
        FishSaleUndo {
            snapshot: snapshot.clone(),
            at: now - 40_000,
            count: 1,
            coins: 2,
        },
        FishSaleUndo {
            snapshot,
            at: now - 1_000,
            count: 2,
            coins: 4,
        },
    ];
    write_fish_undo_stack(&path, &stack).unwrap();
    let loaded = read_fish_undo_stack(&path, now);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].count, 2);
    assert_eq!(loaded[0].coins, 4);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn fish_over_cap_detects_reduced_capacity() {
    assert!(fish_over_cap(30, 20));
    assert!(!fish_over_cap(20, 20));
    assert!(!fish_over_cap(10, 20));
}

#[test]
fn fish_undo_window_is_30_seconds() {
    assert!(fish_undo_available(1_000, 31_000));
    assert!(!fish_undo_available(1_000, 31_001));
}
