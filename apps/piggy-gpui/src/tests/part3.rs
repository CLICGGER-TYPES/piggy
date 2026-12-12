use crate::pages::window_scene::scene_event_kind;
use crate::update_helpers::*;
use crate::*;

#[test]
fn panel_back_closes_bag_pick_before_following_its_source() {
    let mut panel = PiggyPanel::new();
    panel.home_page = 1;
    panel.route = Route::App(AppKey::Bag);
    panel.bag_back = Route::App(AppKey::Status);
    panel.bag_shelf = BagShelf::Food;
    panel.bag_confirm = Some("apple".into());
    assert!(panel.back_one_level());
    assert!(panel.bag_confirm.is_none());
    assert_eq!(panel.route, Route::App(AppKey::Bag));
    assert_eq!(panel.bag_shelf, BagShelf::Food);
    assert!(panel.back_one_level());
    assert_eq!(panel.route, Route::App(AppKey::Status));
    assert!(panel.back_one_level());
    assert_eq!(panel.route, Route::Home);
    assert_eq!(panel.home_page, 1);
    assert!(!panel.back_one_level());
}

#[test]
fn panel_back_returns_through_shop_and_work_layers() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Shop);
    panel.shop_shelf = Some(ShopShelf::Food);
    panel.shop_pick = Some(ShopPick {
        key: "apple".into(),
        quantity: 2,
    });
    assert!(panel.back_one_level());
    assert!(panel.shop_pick.is_none());
    assert!(panel.shop_shelf.is_some());
    assert!(panel.back_one_level());
    assert!(panel.shop_shelf.is_none());
    assert_eq!(panel.route, Route::App(AppKey::Shop));

    panel.route = Route::App(AppKey::Work);
    panel.work_trait = Some("strength");
    panel.work_pick = Some("delivery");
    assert!(panel.back_one_level());
    assert_eq!(panel.work_trait, Some("strength"));
    assert!(panel.work_pick.is_none());
    assert!(panel.back_one_level());
    assert!(panel.work_trait.is_none());
    assert_eq!(panel.route, Route::App(AppKey::Work));
}

#[test]
fn fishing_basket_confirmation_adds_height_and_returns_to_the_bag() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Fishing);
    panel.fishing_basket_back = Some(Route::App(AppKey::Bag));
    let normal = panel.height_for();
    panel.fish_sell_confirm = Some(vec![0, 1]);
    assert_eq!(panel.height_for(), normal + FISH_CONFIRM_HEIGHT);
    assert!(panel.back_one_level());
    assert_eq!(panel.height_for(), normal);
    assert!(panel.back_one_level());
    assert_eq!(panel.route, Route::App(AppKey::Bag));
}

#[test]
fn bag_confirmation_adds_height_up_to_the_scroll_limit() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Bag);
    panel.bag_shelf = BagShelf::Food;
    let normal = panel.height_for();
    panel.bag_confirm = Some("apple".to_string());
    assert!(panel.height_for() > normal);
    assert_eq!(
        panel.height_for(),
        (normal + BAG_CONFIRM_HEIGHT).min(theme::PANEL_HEIGHT)
    );
}

#[test]
fn bag_shelves_cover_the_six_catalog_kinds() {
    let kinds: Vec<_> = BagShelf::ALL
        .iter()
        .filter_map(|shelf| shelf.kind())
        .collect();
    assert_eq!(kinds.len(), 6);
    assert!(kinds.contains(&ItemKind::Medicine));
    assert!(!kinds.contains(&ItemKind::Dress));
    assert!(BagShelf::ALL.contains(&BagShelf::Souvenir));
    assert!(kinds.contains(&ItemKind::Food));
    assert!(kinds.contains(&ItemKind::Bath));
    assert!(kinds.contains(&ItemKind::Toy));
    assert!(kinds.contains(&ItemKind::Bait));
}

#[test]
fn scene_events_follow_committed_actions() {
    let panel = PiggyPanel::new();
    assert_eq!(scene_event_kind(&PendingChange::Pet(80)), Some("petted"));
    let bag = PendingChange::Bag {
        item: item_by_key("apple").unwrap(),
        satiety: panel.view.satiety.saturating_add(1),
        happiness: panel.view.happiness,
        cleanliness: panel.view.cleanliness,
        inventory: Vec::new(),
    };
    assert_eq!(scene_event_kind(&bag), Some("fed"));
    let bath = PendingChange::Bag {
        item: item_by_key("soap").unwrap(),
        satiety: panel.view.satiety,
        happiness: panel.view.happiness,
        cleanliness: panel.view.cleanliness.saturating_add(1),
        inventory: Vec::new(),
    };
    assert_eq!(scene_event_kind(&bath), Some("bathed"));
    assert_eq!(
        scene_event_kind(&PendingChange::Skin("sakura".to_string())),
        Some("dressed")
    );
}

#[test]
fn panel_action_cooldown_blocks_rapid_pings() {
    assert!(action_allowed(0, 1_000, 800));
    assert!(!action_allowed(1_000, 1_500, 800));
    assert!(!action_allowed(1_000, 1_799, 800));
    assert!(action_allowed(1_000, 1_800, 800));
    assert!(!action_allowed(1_000, 900, 800));
    assert!(action_allowed(1_000, 1_100, 0));
}

#[test]
fn scene_ping_sequence_is_read_from_json() {
    let root = std::env::temp_dir().join(format!(
        "piggy-ping-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("piggy.scene-ping.json");
    std::fs::write(
        &path,
        r#"{"seq":42,"kind":"feed","ts":42,"nonce":"n","sig":"abc"}"#,
    )
    .unwrap();
    assert_eq!(
        read_ping_from(&path),
        Some((
            42,
            "feed".to_string(),
            42,
            "n".to_string(),
            "abc".to_string()
        ))
    );
    std::fs::write(&path, r#"{"seq":43}"#).unwrap();
    assert_eq!(read_ping_from(&path), None);
    std::fs::write(&path, "not json").unwrap();
    assert_eq!(read_ping_from(&path), None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn coin_history_buckets_switch_day_week_month() {
    let now = 1_700_000_000_000i64;
    let day = 86_400_000i64;
    let mut save = piggy_core::save::NativeSave::empty();
    save.owner = serde_json::json!({
        "coins": 0,
        "stats": {"coinHistory": [
            {"at": now, "delta": 100},
            {"at": now, "delta": -20},
            {"at": now - 8 * day, "delta": 200},
            {"at": now - 40 * day, "delta": 300},
            {"at": now - 100 * day, "delta": 400}
        ]}
    });
    let daily = coin_history_buckets(&Some(save.clone()), StatsRange::Day, now);
    assert_eq!(daily.len(), 7);
    assert_eq!(daily.iter().map(|(_, i, _)| i).sum::<i64>(), 100);
    assert_eq!(daily.iter().map(|(_, _, e)| e).sum::<i64>(), 20);

    let weekly = coin_history_buckets(&Some(save.clone()), StatsRange::Week, now);
    assert_eq!(weekly.len(), 8);
    assert_eq!(weekly.iter().map(|(_, i, _)| i).sum::<i64>(), 600);

    let monthly = coin_history_buckets(&Some(save.clone()), StatsRange::Month, now);
    assert_eq!(monthly.len(), 6);
    assert_eq!(monthly.iter().map(|(_, i, _)| i).sum::<i64>(), 1000);
}

#[test]
fn coin_stats_record_income_and_expense() {
    let mut previous = piggy_core::save::NativeSave::empty();
    previous.owner = serde_json::json!({"coins": 100, "stats": {"coinsEarned": 50}});
    let mut spent = previous.clone();
    spent.owner["coins"] = serde_json::json!(80);
    record_coin_stats(&mut spent, &Some(previous.clone()), 100, 111);
    assert_eq!(spent.owner["stats"]["coinIncome"], 50);
    assert_eq!(spent.owner["stats"]["coinExpense"], 20);

    let mut earned = previous;
    earned.owner["coins"] = serde_json::json!(130);
    record_coin_stats(&mut earned, &Some(spent.clone()), 80, 222);
    assert_eq!(earned.owner["stats"]["coinIncome"], 100);
    assert_eq!(earned.owner["stats"]["coinExpense"], 20);
    assert_eq!(earned.owner["stats"]["coinHistory"][0]["delta"], -20);
    assert_eq!(earned.owner["stats"]["coinHistory"][1]["delta"], 50);
}

#[test]
fn update_retry_state_round_trips() {
    let root = std::env::temp_dir().join(format!("piggy-retry-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let state = UpdateRetryState {
        failed_version: "0.1.3".to_string(),
        attempts: 2,
        next_at: 1234,
        status: "等待后台重试".to_string(),
    };
    write_update_json(&retry_state_path(&root), &state).unwrap();
    assert_eq!(read_update_retry_state(&root).unwrap(), state);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn if_range_prefers_etag_then_last_modified() {
    let mut meta = PartMeta {
        version: "0.1.1".to_string(),
        size: 10,
        etag: Some("\"abc\"".to_string()),
        last_modified: Some("Wed, 01 Jan 2026 00:00:00 GMT".to_string()),
        updated_at: 0,
    };
    assert_eq!(if_range_value(&meta), Some("\"abc\""));
    meta.etag = None;
    assert_eq!(if_range_value(&meta), Some("Wed, 01 Jan 2026 00:00:00 GMT"));
    meta.last_modified = None;
    assert_eq!(if_range_value(&meta), None);
}

#[test]
fn part_validators_detect_changed_server_file() {
    let meta = PartMeta {
        version: "0.1.1".to_string(),
        size: 10,
        etag: Some("\"abc\"".to_string()),
        last_modified: Some("Wed, 01 Jan 2026 00:00:00 GMT".to_string()),
        updated_at: 0,
    };
    assert!(part_validators_match(&meta, Some("\"abc\""), None));
    assert!(!part_validators_match(&meta, Some("\"def\""), None));
    assert!(!part_validators_match(&meta, None, None));
    let mut fallback = meta.clone();
    fallback.etag = None;
    assert!(part_validators_match(
        &fallback,
        None,
        Some("Wed, 01 Jan 2026 00:00:00 GMT")
    ));
    let mut none = meta;
    none.etag = None;
    none.last_modified = None;
    assert!(!part_validators_match(&none, None, None));
}

#[test]
fn download_progress_text_reports_percent_and_megabytes() {
    let text = download_progress_text("0.1.1", 20_000_000, 40_000_000);
    assert!(text.contains("50%"));
    assert!(text.contains("20.0/40.0 MB"));
    assert!(download_progress_text("0.1.1", 0, 0).contains("0%"));
}

#[test]
fn update_failure_count_round_trips() {
    let root = std::env::temp_dir().join(format!("piggy-update-fail-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    write_update_failure(&root, 2, "0.1.1", "SHA-256 校验失败").unwrap();
    assert_eq!(read_update_failures(&root), Some(2));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn update_retry_backoff_grows_and_caps() {
    assert_eq!(retry_delay_ms(1_000, 0), 1_000);
    assert_eq!(retry_delay_ms(1_000, 1), 2_000);
    assert_eq!(retry_delay_ms(1_000, 4), 16_000);
    assert_eq!(retry_delay_ms(1_000, 10), 600_000);
    assert_eq!(retry_delay_ms(1_000, 100), 600_000);
    assert_eq!(retry_delay_ms(1, 0), 500);
}

#[test]
fn new_save_goes_from_three_pokes_to_a_persisted_name_and_compact_home() {
    let root = std::env::temp_dir().join(format!("piggy-box-{}-{}", std::process::id(), now_ms()));
    let store = SaveStore::new(&root);
    let save = store.create_first_run(now_ms()).unwrap();
    let mut panel = PiggyPanel::new();
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);
    panel.store = Some(store);
    panel.route = Route::Home;
    assert!(!panel.view.hatched && !panel.view.onboarding_done);
    assert_eq!(panel.box_prompt(), "👆 戳三下");
    assert_eq!(panel.height_for(), BOX_HEIGHT);
    assert!(!panel.poke_box());
    assert_eq!(panel.box_prompt(), "👆 再戳两下");
    assert!(!panel.poke_box());
    assert_eq!(panel.box_prompt(), "👆 再戳一下");
    assert!(
        !panel
            .store
            .as_ref()
            .unwrap()
            .read_native()
            .unwrap()
            .unwrap()
            .pig["hatched"]
            .as_bool()
            .unwrap()
    );
    assert!(panel.poke_box());
    assert_eq!(panel.route, Route::Onboarding);
    assert!(panel.view.needs_name());
    assert_eq!(panel.height_for(), NAMING_HEIGHT);
    assert!(!panel.poke_box());
    let mut candidate = panel
        .store
        .as_ref()
        .unwrap()
        .read_native()
        .unwrap()
        .unwrap();
    assert!(PanelView::from_native(&candidate).needs_name());
    update_onboarding_field(&mut candidate, "糯米");
    let view = PanelView::from_native(&candidate);
    panel
        .save_change(candidate, PendingChange::View(view))
        .unwrap();
    assert_eq!(panel.route, Route::Home);
    assert_eq!(panel.height_for(), HOME_HEIGHT);
    panel.view.quiet = true;
    assert_eq!(panel.height_for(), HOME_HEIGHT);
    let saved = panel
        .store
        .as_ref()
        .unwrap()
        .read_native()
        .unwrap()
        .unwrap();
    assert_eq!(saved.pig["name"], "糯米");
    assert_eq!(saved.pig["hatched"], true);
    assert_eq!(saved.pig["onboardingDone"], true);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn hatched_old_save_without_a_naming_marker_opens_normally_and_adoption_restarts_the_box() {
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({"name": "火腿", "skin": "mint", "hatched": true, "dead": true});
    let view = PanelView::from_native(&save);
    assert!(view.onboarding_done && !view.needs_name());
    assert_eq!(view.name, "火腿");
    piggy_core::life::adopt(&mut save, now_ms()).unwrap();
    assert_eq!(save.pig["onboardingDone"], false);
    let view = PanelView::from_native(&save);
    assert!(!view.hatched && !view.needs_name());
}

#[test]
fn startup_save_creates_first_run_native() {
    let root = std::env::temp_dir().join(format!(
        "piggy-first-run-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let store = SaveStore::new(&root);
    let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
    let save = save.unwrap();
    assert_eq!(save.owner["coins"], 500);
    assert_eq!(save.owner["inventory"]["apple"], 3);
    assert!(notice.is_none());
    assert!(store.native_path().exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn startup_save_imports_legacy_and_preserves_source() {
    let root = std::env::temp_dir().join(format!(
        "piggy-legacy-import-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let legacy = r#"{"version":15,"name":"旧档猪猪","coins":321}"#.as_bytes();
    std::fs::write(root.join("state.json"), legacy).unwrap();
    let store = SaveStore::new(&root);
    let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
    assert!(save.is_some());
    assert!(notice.unwrap().contains("已从旧版"));
    assert_eq!(std::fs::read(root.join("state.json")).unwrap(), legacy);
    assert!(store.native_path().exists());
    let (roundtrip, notice) = load_startup_save(Some(&store), false, 1_700_000_000_001);
    assert!(roundtrip.is_some());
    assert!(notice.is_none());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn startup_save_recovers_corrupt_native_from_backup() {
    let root = std::env::temp_dir().join(format!(
        "piggy-recover-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let store = SaveStore::new(&root);
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({"name": "备份猪", "satiety": 70});
    save.owner = serde_json::json!({"coins": 222});
    std::fs::create_dir_all(store.backup_dir()).unwrap();
    std::fs::write(
        store.backup_dir().join("piggy.save-v1-1000.json"),
        serde_json::to_vec(&save).unwrap(),
    )
    .unwrap();
    std::fs::write(store.native_path(), b"{broken").unwrap();

    let (loaded, notice) = load_startup_save(Some(&store), true, 2_000);
    let loaded = loaded.unwrap();
    assert_eq!(loaded.pig["name"], "备份猪");
    assert!(notice.unwrap().contains("已从备份恢复"));
    assert_eq!(store.read_native().unwrap().unwrap().owner["coins"], 222);
    let corrupt = std::fs::read_dir(store.backup_dir())
        .unwrap()
        .filter_map(|entry| entry.ok())
        .any(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("piggy.save-corrupt")
        });
    assert!(corrupt);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn startup_save_keeps_legacy_when_import_fails() {
    let root = std::env::temp_dir().join(format!(
        "piggy-legacy-fail-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("state.json"), b"not json").unwrap();
    let store = SaveStore::new(&root);
    let (save, notice) = load_startup_save(Some(&store), true, 1_700_000_000_000);
    assert!(save.is_none());
    assert!(notice.unwrap().contains("旧档导入失败"));
    assert!(!store.native_path().exists());
    assert_eq!(std::fs::read(root.join("state.json")).unwrap(), b"not json");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn window_position_round_trips_through_the_save() {
    let mut save = piggy_core::save::NativeSave::empty();
    save.pig = serde_json::json!({"name": "团子"});
    update_window_position_field(&mut save, 350, 180);
    let root = std::env::temp_dir().join(format!(
        "piggy-window-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("piggy.save.json");
    std::fs::write(&path, serde_json::to_vec(&save).unwrap()).unwrap();
    assert_eq!(read_window_position(&path), Some((350.0, 180.0)));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn diagnostics_report_contains_schema_and_version() {
    let root = std::env::temp_dir().join(format!(
        "piggy-diag-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let save = piggy_core::save::NativeSave::empty();
    let path = write_diagnostics(&root, Some(&save), 3, Some("已是最新")).unwrap();
    let report: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(report["version"], piggy_core::VERSION);
    assert_eq!(report["save_schema"], save.schema_version);
    assert_eq!(report["backups"], 3);
    assert_eq!(report["update_status"], "已是最新");
    assert!(report.get("pig").is_none());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn status_hints_follow_thresholds() {
    let mut panel = PiggyPanel::new();
    panel.view.satiety = 20;
    panel.view.happiness = 10;
    panel.view.cleanliness = 40;
    panel.view.health = 5;
    panel.view.max_health = 5;
    assert_eq!(panel.status_hints().len(), 2);
    panel.view.satiety = 80;
    panel.view.happiness = 80;
    assert!(panel.status_hints().is_empty());
}

#[test]
fn status_history_samples_are_throttled_and_bucketed() {
    let mut save = piggy_core::save::NativeSave::empty();
    save.pig = serde_json::json!({"satiety": 60, "happiness": 70, "cleanliness": 80});
    record_status_sample(&mut save, 1_000_000);
    record_status_sample(&mut save, 1_000_000 + 60_000);
    assert_eq!(
        save.owner["stats"]["statusHistory"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    save.pig["satiety"] = serde_json::json!(40);
    record_status_sample(&mut save, 1_000_000 + 2 * 60_000);
    assert_eq!(
        save.owner["stats"]["statusHistory"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let history = status_history_hourly(&Some(save), 1_000_000 + 2 * 60_000).unwrap();
    assert_eq!(history.len(), 24);
    assert_eq!(history[23], [40, 70, 80]);
}

#[test]
fn offline_decay_text_summarizes_elapsed_and_loss() {
    let report = OfflineReport {
        elapsed_ms: 90 * 60_000,
        satiety_lost: 7,
        happiness_lost: 3,
        ..Default::default()
    };
    let text = offline_decay_text(&report).unwrap();
    assert!(text.contains("1h30m"));
    assert!(text.contains("饱食 -7"));
}

#[test]
fn status_height_grows_only_when_a_notice_is_shown() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Status);
    assert_eq!(panel.height_for(), STATUS_HEIGHT);
    panel.view.quiet = true;
    assert_eq!(panel.height_for(), STATUS_HEIGHT);
    panel.view.daily.can_sign_in = false;
    assert_eq!(panel.height_for(), STATUS_HEIGHT);
    panel.notice = Some("x".to_string());
    assert_eq!(panel.height_for(), STATUS_HEIGHT + NOTICE_HEIGHT);
}

#[test]
fn home_badges_show_status_alerts() {
    let mut panel = PiggyPanel::new();
    assert_eq!(panel.home_tile_badge(AppKey::Status), None);
    panel.view.illness = Some(piggy_core::life::IllnessView {
        chain: 0,
        stage: 1,
        name: "感冒",
        emoji: "🤧",
        cure_key: "banlangen",
        cure_label: "板蓝根",
        cure_emoji: "🌿",
        cure_price: 30,
        stage_index: 1,
    });
    assert_eq!(panel.home_tile_badge(AppKey::Status), Some("生病"));
    panel.view.dead = true;
    assert_eq!(panel.home_tile_badge(AppKey::Status), Some("走了"));
    panel.view.dead = false;
    panel.view.illness = None;
    panel.view.activity = Some(piggy_core::travel::TripActivity::start(
        &piggy_core::travel::TRIPS[0],
        0,
        60,
    ));
    assert_eq!(panel.home_tile_badge(AppKey::Status), Some("在外面"));
    panel.update_manifest =
        Some(serde_json::from_value(serde_json::json!({"version": "9.9.9"})).unwrap());
    assert_eq!(panel.home_tile_badge(AppKey::Settings), Some("!"));
}

#[test]
fn home_wheel_steps_pages_and_clamps() {
    let mut panel = PiggyPanel::new();
    let pages = panel.home_pages();
    assert!(pages > 1);
    panel.home_page = 0;
    assert!(panel.home_page_step(1));
    assert_eq!(panel.home_page, 1);
    assert!(panel.home_page_step(-1));
    assert_eq!(panel.home_page, 0);
    assert!(!panel.home_page_step(-1));
    assert_eq!(panel.home_page, 0);
}

#[test]
fn dead_pig_refuses_bag_items() {
    let mut panel = PiggyPanel::new();
    panel.view.dead = true;
    panel.view.inventory = vec![("apple".to_string(), 2)];
    assert!(panel.use_bag_items("apple", 1).contains("不能"));
    panel.view.dead = false;
    panel.view.hatched = false;
    assert!(panel.use_bag_items("apple", 1).contains("不能"));
}

#[test]
fn achievements_section_counts_earned_badges() {
    let mut panel = PiggyPanel::new();
    panel.view.achievements = piggy_core::achievements::ACHIEVEMENTS
        .iter()
        .map(|def| piggy_core::achievements::AchievementView {
            def,
            acquired: def.key == "first-meal",
            progress: if def.key == "first-meal" { 1 } else { 0 },
            first_at: None,
            recovered: false,
        })
        .collect();
    assert_eq!(panel.dex_got(DexSection::Achievements), 1);
    assert_eq!(
        panel.dex_entries_len(DexSection::Achievements),
        piggy_core::achievements::ACHIEVEMENTS.len()
    );
}

#[test]
fn dress_purchase_needs_level_and_is_unique() {
    let mut panel = PiggyPanel::new();
    panel.save = None;
    panel.store = None;
    panel.view.coins = 20_000;
    panel.view.xp = 0;
    panel.view.inventory.clear();
    let message = panel.buy_item("scarf", 1);
    assert!(message.contains("买了"));
    assert!(panel.view.inventory.iter().any(|(key, _)| key == "scarf"));
    let again = panel.buy_item("scarf", 1);
    assert!(again.contains("已经拥有"));
    let wings = panel.buy_item("wings", 1);
    assert!(wings.contains("需要 Lv.50"));
}

#[test]
fn b4_settings_round_trip_through_view() {
    let mut save = NativeSave::empty();
    save.owner = serde_json::json!({"coins": 1});
    save.pig = serde_json::json!({
        "name": "团子", "hatched": true, "health": 5,
        "volume": 0, "animIntensity": 150, "emojiStyle": "text",
        "clickOutsideCollapse": true, "desktopWalk": true, "fullscreen": true,
        "proxy": "http://127.0.0.1:7890",
        "cloudSave": true, "cloudDir": "/tmp/piggy-cloud", "cloudLastSync": 123
    });
    let view = PanelView::from_native(&save);
    assert_eq!(view.volume, 0);
    assert_eq!(view.anim_intensity, 150);
    assert_eq!(view.emoji_style, "text");
    assert!(view.click_outside);
    assert!(view.desktop_walk);
    assert!(view.always_on_top);
    save.always_on_top = false;
    assert!(!PanelView::from_native(&save).always_on_top);
    assert!(view.fullscreen);
    assert_eq!(view.proxy, "http://127.0.0.1:7890");
    assert!(view.cloud_save);
    assert_eq!(view.cloud_dir, "/tmp/piggy-cloud");
    assert_eq!(view.cloud_last_sync, 123);
}

#[test]
fn empty_purchasable_bag_shelves_map_to_shop_and_reserve_button_height() {
    assert_eq!(BagShelf::Food.shop_shelf(), Some(ShopShelf::Food));
    assert_eq!(BagShelf::Bath.shop_shelf(), Some(ShopShelf::Bath));
    assert_eq!(BagShelf::Toy.shop_shelf(), Some(ShopShelf::Toy));
    assert_eq!(BagShelf::Medicine.shop_shelf(), Some(ShopShelf::Medicine));
    assert_eq!(BagShelf::Promotion.shop_shelf(), Some(ShopShelf::Promotion));
    assert_eq!(BagShelf::Fish.shop_shelf(), None);
    assert_eq!(BagShelf::Bait.shop_shelf(), Some(ShopShelf::Bait));
    assert_eq!(BagShelf::Overview.shop_shelf(), None);
    assert_eq!(BagShelf::Diary.shop_shelf(), None);
    assert_eq!(BagShelf::Souvenir.shop_shelf(), None);

    let mut panel = PiggyPanel::new();
    panel.view.inventory.clear();
    panel.bag_shelf = BagShelf::Food;
    assert_eq!(panel.bag_height(), NINE_GRID_HEIGHT);
    panel.bag_shelf = BagShelf::Souvenir;
    panel.view.souvenir_list = Value::Array(Vec::new());
    assert_eq!(panel.bag_height(), NINE_GRID_HEIGHT);

    // Every menu/grid panel guarantees at least 3x3 height even when short or empty.
    for route in [
        Route::App(AppKey::Shop),
        Route::App(AppKey::Bag),
        Route::App(AppKey::Work),
        Route::App(AppKey::Study),
        Route::App(AppKey::Dex),
        Route::Interests,
    ] {
        panel.route = route;
        assert!(
            panel.height_for() >= NINE_GRID_HEIGHT,
            "{route:?} fell below 3x3 height: {}",
            panel.height_for()
        );
    }
}

#[test]
fn care_bag_shelves_show_stats_and_shop_groups_revive_with_medicine() {
    assert_eq!(
        BagShelf::ALL
            .into_iter()
            .filter(|shelf| shelf.shows_stats())
            .collect::<Vec<_>>(),
        [
            BagShelf::Food,
            BagShelf::Bath,
            BagShelf::Toy,
            BagShelf::Medicine
        ],
    );
    assert_eq!(
        ShopShelf::ALL.map(ShopShelf::label),
        ["食物", "洗浴", "玩具", "鱼饵", "药品", "晋升"]
    );
    assert!(ShopShelf::Medicine.contains(ItemKind::Revive));
    assert!(ShopShelf::Promotion.contains(ItemKind::Promotion));
}

#[test]
fn pet_hand_defaults_on_and_reads_a_persisted_preference() {
    let mut save = NativeSave::empty();
    assert!(PanelView::from_native(&save).pet_hand_enabled);
    save.pig["petHandEnabled"] = Value::Bool(false);
    let bytes = serde_json::to_vec(&save).unwrap();
    let restored = serde_json::from_slice(&bytes).unwrap();
    assert!(!PanelView::from_native(&restored).pet_hand_enabled);
}
