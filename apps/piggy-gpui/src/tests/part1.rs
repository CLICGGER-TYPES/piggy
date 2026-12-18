use crate::*;

#[test]
fn home_has_two_pages_of_nine() {
    let panel = PiggyPanel::new();
    assert_eq!(panel.home_pages(), 2);
    assert_eq!(AppKey::ALL.len(), 14);
}

#[test]
fn every_app_has_non_empty_identity() {
    for app in AppKey::ALL {
        assert!(!app.key().is_empty());
        assert!(!app.label().is_empty());
        assert!(!app.emoji().is_empty());
    }
}

#[test]
fn native_save_maps_to_panel_view() {
    let save = piggy_core::save::import_legacy(
            r#"{"version":15,"name":"团子","coins":1234,"xp":5000,"satiety":50,"happiness":60,"cleanliness":70,"health":4,"traits":{"intel":3,"charm":2,"strong":1},"weightG":2400,"inventory":{"apple":3,"soap":1,"unknown":2},"personality":"peppy","birthday":{"month":9,"day":30},"catchphrase":"嘿嘿","motto":"今天也要元气满满！","ageMs":172800000,"lessons":{"chinese":20},"daily":{"signIn":{"index":3}}}"#
                .as_bytes(),
        )
        .unwrap();
    let view = PanelView::from_native(&save);
    assert_eq!(view.name, "团子");
    assert_eq!(view.coins, 1234);
    assert_eq!(view.xp, 5000);
    assert_eq!(view.satiety, 50);
    assert_eq!(view.happiness, 60);
    assert_eq!(view.cleanliness, 70);
    assert_eq!(view.health, 4);
    assert_eq!(view.intel, 3);
    assert_eq!(view.charm, 2);
    assert_eq!(view.strong, 1);
    assert_eq!(view.weight_g, 2400);
    assert_eq!(view.sign_in_day, 4);
    assert_eq!(view.sign_in_cycle, 7);
    assert_eq!(
        view.personality.map(|personality| personality.label),
        Some("元气")
    );
    assert_eq!(view.birthday, Some((9, 30)));
    assert_eq!(view.zodiac.map(|zodiac| zodiac.label), Some("天秤座"));
    assert_eq!(view.catchphrase, "嘿嘿");
    assert_eq!(view.motto, "今天也要元气满满！");
    assert_eq!(view.stage_label, "幼年猪");
    assert_eq!(view.age_days, 2);
    assert_eq!(view.graduations, 2);
    assert!(view.inventory.contains(&("apple".to_string(), 3)));
    assert!(view.inventory.contains(&("soap".to_string(), 1)));
    assert!(view.inventory.contains(&("unknown".to_string(), 2)));
    assert_eq!(view.lessons["chinese"], 20);
}

#[test]
fn imported_interest_certificates_follow_the_active_pig_and_survive_native_readback() {
    let mut save = piggy_core::save::import_legacy(
        r#"{"version":15,"name":"团子","coins":500,"xp":5000,"interests":{"photography":5,"fitness":2}}"#
            .as_bytes(),
    )
    .unwrap();

    // The owner map can contain older/shared data, but it must not grant this
    // resident a certificate that is absent from its own history.
    save.owner["interests"] = serde_json::json!({"photography": 1, "coding": 5});
    let root = tempfile::tempdir().unwrap();
    let store = piggy_core::save::SaveStore::new(root.path());
    store.write_native(&save).unwrap();
    let reopened = store.read_native().unwrap().unwrap();
    let view = PanelView::from_native(&reopened);

    assert_eq!(view.pig_interests["photography"], 5);
    assert_eq!(view.pig_interests["fitness"], 2);
    assert_eq!(view.certificates(), 1);

    let requirement_met = |certificate: &str| {
        let job = JOBS
            .iter()
            .find(|job| job.certificate == Some(certificate))
            .unwrap();
        work_requirements(job, job.level, &view.lessons, &view.pig_interests)
            .into_iter()
            .find(|row| row.label.ends_with("证书"))
            .unwrap()
            .met
    };
    assert!(requirement_met("photography"));
    assert!(!requirement_met("coding"));
}

#[test]
fn dex_sections_count_unlocked_entries() {
    let mut panel = PiggyPanel::new();
    panel.view.dex = serde_json::json!({
        "forms": {"king": {"count": 1}},
        "skins": {},
        "fish": {"fish_crucian": {"count": 3}},
        "items": {"apple": {"count": 4}},
        "souvenirs": {"shell": {"count": 1}}
    });
    assert_eq!(panel.dex_got(DexSection::Forms), 1);
    assert_eq!(panel.dex_got(DexSection::Skins), 0);
    assert_eq!(panel.dex_got(DexSection::Fish), 1);
    assert_eq!(panel.dex_got(DexSection::Items), 1);
    assert_eq!(panel.dex_got(DexSection::Souvenirs), 1);
    assert_eq!(panel.dex_entries_len(DexSection::Forms), 2);
    assert_eq!(panel.dex_entries_len(DexSection::Skins), 13);
    assert_eq!(panel.dex_entries_len(DexSection::Fish), 100);
    assert_eq!(panel.dex_entries_len(DexSection::Items), 96);
}

#[test]
fn buying_deducts_coins_and_adds_inventory() {
    let mut panel = PiggyPanel::new();
    panel.save = None;
    panel.store = None;
    panel.view.coins = 100;
    panel.view.inventory = Vec::new();
    let message = panel.buy_item("apple", 1);
    assert_eq!(panel.view.coins, 94);
    assert_eq!(panel.view.inventory, vec![("apple".to_string(), 1)]);
    assert!(message.contains("未找到可写入的存档"));

    panel.view.coins = 100;
    panel.view.inventory = Vec::new();
    panel.buy_item("apple", 2);
    assert_eq!(panel.view.coins, 88);
    assert_eq!(panel.view.inventory, vec![("apple".to_string(), 2)]);

    panel.view.coins = 3;
    let message = panel.buy_item("bread", 1);
    assert_eq!(panel.view.coins, 3);
    assert!(message.contains("金币不够"));
}

#[test]
fn souvenir_sale_pays_price_and_removes_one_entry() {
    let list = serde_json::json!([
        {"key": "ginkgo", "emoji": "🍃", "label": "银杏叶", "rarity": "common"},
        {"key": "shell", "emoji": "🐚", "label": "贝壳", "rarity": "common"}
    ]);
    let (coins, next, label, _, price) = sell_souvenir_change(4286, &list, 0).unwrap();
    assert_eq!(label, "银杏叶");
    assert_eq!(price, 30);
    assert_eq!(coins, 4316);
    assert_eq!(next.as_array().unwrap().len(), 1);

    let mut panel = PiggyPanel::new();
    panel.view.coins = 4286;
    panel.view.souvenir_list = next.clone();
    panel.view.souvenirs = 2;
    panel.view.dex = serde_json::json!({"souvenirs": {"ginkgo": {"count": 3}}});
    panel.apply_change(PendingChange::SellSouvenir {
        coins,
        souvenirs: next,
    });
    assert_eq!(panel.view.coins, 4316);
    assert_eq!(panel.view.souvenirs, 1);
    assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 3);
}

#[test]
fn souvenir_sale_accepts_legacy_string_entries() {
    let list = serde_json::json!(["shell", {"key": "ginkgo"}]);
    let (coins, next, label, _, price) = sell_souvenir_change(100, &list, 0).unwrap();
    assert_eq!(label, "一枚海螺");
    assert_eq!(price, 320);
    assert_eq!(coins, 420);
    assert_eq!(next.as_array().unwrap().len(), 1);
}

#[test]
fn souvenir_sale_rejects_missing_entry() {
    assert!(sell_souvenir_change(100, &serde_json::json!([]), 0).is_err());
    assert!(sell_souvenir_change(100, &serde_json::json!([{"key": "ginkgo"}]), 3).is_err());
    assert!(sell_souvenir_change(100, &serde_json::json!([{"key": "not-in-catalog"}]), 0).is_err());
}

#[test]
fn souvenir_sale_write_failure_keeps_a_retry_candidate() {
    let root = std::env::temp_dir().join(format!("piggy-sale-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let store = SaveStore::new(&root);
    let mut original = NativeSave::empty();
    original.owner = serde_json::json!({
        "coins": 4286,
        "souvenirs": [{"key": "ginkgo", "emoji": "🍃", "label": "银杏叶", "rarity": "common"}],
        "stats": {"sales": 0}
    });
    store.write_native(&original).unwrap();

    let mut panel = PiggyPanel::new();
    panel.save = Some(original.clone());
    panel.store = Some(store);
    panel.view.coins = 4286;
    panel.view.souvenir_list = original.owner["souvenirs"].clone();
    panel.view.souvenirs = 1;
    // A regular file in place of the profile directory fails on both platforms.
    let backup = root.with_extension("backup");
    std::fs::rename(&root, &backup).unwrap();
    std::fs::write(&root, []).unwrap();
    let mut candidate = original;
    candidate.owner["coins"] = serde_json::json!(4316);
    candidate.owner["souvenirs"] = serde_json::json!([]);
    candidate.owner["stats"]["sales"] = serde_json::json!(1);
    let result = panel.save_change(
        candidate,
        PendingChange::SellSouvenir {
            coins: 4316,
            souvenirs: serde_json::json!([]),
        },
    );
    std::fs::remove_file(&root).unwrap();
    std::fs::rename(backup, &root).unwrap();

    assert!(result.is_err());
    assert!(panel.retry_save.is_some());
    assert_eq!(panel.view.coins, 4286);
    assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn travel_gates_check_coins_requirements_and_needs() {
    let park = TRIPS.iter().find(|trip| trip.key == "park").unwrap();
    assert_eq!(travel_block_reason(park, 100, 50, 4, false, false), None);
    assert_eq!(
        travel_block_reason(park, 10, 50, 4, false, false),
        Some("差5🪙".to_string())
    );
    assert_eq!(
        travel_block_reason(park, 100, 10, 4, false, false),
        Some("太饿了".to_string())
    );
    let space = TRIPS
        .iter()
        .find(|trip| trip.key == "spacestation")
        .unwrap();
    assert_eq!(
        travel_block_reason(space, 10000, 50, 4, false, false),
        Some("需 当过宇航员".to_string())
    );
    assert_eq!(travel_block_reason(space, 10000, 50, 4, true, false), None);
    assert_eq!(
        travel_block_reason(park, 100, 50, 4, false, true),
        Some("旅途中".to_string())
    );
}

#[test]
fn travel_change_updates_stats_and_souvenir_count() {
    let mut panel = PiggyPanel::new();
    panel.apply_change(PendingChange::Travel {
        coins: 4286,
        happiness: 71,
        satiety: 46,
        souvenirs: serde_json::json!([{"key": "ginkgo", "count": 1}]),
        dex: serde_json::json!({"souvenirs": {"ginkgo": {"count": 3}}}),
        activity: None,
    });
    assert_eq!(panel.view.coins, 4286);
    assert_eq!(panel.view.happiness, 71);
    assert_eq!(panel.view.satiety, 46);
    assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
    assert_eq!(panel.view.souvenirs, 1);
    assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 3);
}

#[test]
fn auto_fish_toggle_updates_view_state() {
    let mut panel = PiggyPanel::new();
    panel.apply_change(PendingChange::AutoFish {
        on: true,
        at: 5_000,
        every: 6_000,
    });
    assert!(panel.view.auto_fish);
    assert_eq!(panel.view.auto_fish_at, 5_000);
    assert_eq!(panel.view.auto_fish_every, 6_000);
    panel.apply_change(PendingChange::AutoFish {
        on: false,
        at: 0,
        every: 0,
    });
    assert!(!panel.view.auto_fish);
}

#[test]
fn manual_fish_catch_updates_dex_and_bag_count() {
    let mut panel = PiggyPanel::new();
    panel.view.fish_bag = 0;
    panel.apply_change(PendingChange::FishCatch {
        dex: serde_json::json!({"fish": {"fish_crucian": {"count": 4}}}),
        fish_list: serde_json::json!([{"key": "fish_crucian"}]),
    });
    assert_eq!(panel.view.fish_bag, 1);
    assert_eq!(panel.view.dex["fish"]["fish_crucian"]["count"], 4);
}

#[test]
fn bait_purchase_updates_coins_and_inventory() {
    let mut panel = PiggyPanel::new();
    panel.view.coins = 100;
    panel.view.inventory = vec![("bait_worm".to_string(), 1)];
    panel.apply_change(PendingChange::BaitBuy {
        coins: 75,
        inventory: vec![("bait_worm".to_string(), 6)],
    });
    assert_eq!(panel.view.coins, 75);
    assert_eq!(panel.view.inventory[0].1, 6);
}

#[test]
fn spot_purchase_updates_view() {
    let mut panel = PiggyPanel::new();
    panel.view.coins = 2_000;
    panel.apply_change(PendingChange::Spot {
        key: "lake".to_string(),
        coins: 500,
        owned: vec!["lake".to_string(), "river".to_string()],
    });
    assert_eq!(panel.view.fishing_spot, "lake");
    assert_eq!(panel.view.coins, 500);
    assert_eq!(panel.view.owned_spots, vec!["lake", "river"]);
}

#[test]
fn rod_and_bait_selection_update_view() {
    let mut panel = PiggyPanel::new();
    panel.view.coins = 1_000;
    panel.apply_change(PendingChange::Rod {
        level: 2,
        coins: 200,
        owned: vec![1, 2],
    });
    assert_eq!(panel.view.fishing_rod, 2);
    assert_eq!(panel.view.coins, 200);
    assert_eq!(panel.view.owned_rods, vec![1, 2]);
    panel.apply_change(PendingChange::BaitSelect("bait_shrimp".to_string()));
    assert_eq!(panel.view.fishing_bait, "bait_shrimp");
}

#[test]
fn bait_use_updates_inventory() {
    let mut panel = PiggyPanel::new();
    panel.view.inventory = vec![("bait_worm".to_string(), 5)];
    panel.apply_change(PendingChange::BaitUsed {
        inventory: vec![("bait_worm".to_string(), 4)],
    });
    assert_eq!(panel.view.inventory[0].1, 4);
}

#[test]
fn fish_action_updates_coins_stats_and_bag() {
    let mut panel = PiggyPanel::new();
    panel.view.coins = 100;
    panel.view.satiety = 20;
    panel.view.happiness = 50;
    panel.apply_change(PendingChange::FishAction {
        food: None,
        coins: 120,
        satiety: 30,
        happiness: 52,
        fish_list: serde_json::json!([{"key": "fish_sturgeon"}]),
    });
    assert_eq!(panel.view.coins, 120);
    assert_eq!(panel.view.satiety, 30);
    assert_eq!(panel.view.happiness, 52);
    assert_eq!(panel.view.fish_bag, 1);
    assert_eq!(panel.view.fish_list.as_array().unwrap().len(), 1);
}

#[test]
fn auto_fish_catch_updates_dex_and_bag_count() {
    let mut panel = PiggyPanel::new();
    panel.view.fish_bag = 2;
    panel.apply_change(PendingChange::AutoFishCatch {
            dex: serde_json::json!({"fish": {"fish_crucian": {"count": 1}}}),
            at: 9_000,
            fish_list: serde_json::json!([{"key": "fish_crucian"}, {"key": "fish_carp"}, {"key": "fish_loach"}]),
        });
    assert_eq!(panel.view.fish_bag, 3);
    assert_eq!(panel.view.auto_fish_at, 9_000);
    assert_eq!(panel.view.dex["fish"]["fish_crucian"]["count"], 1);
}

#[test]
fn offline_change_applies_stats_and_souvenirs() {
    let mut panel = PiggyPanel::new();
    panel.view.happiness = 50;
    panel.view.satiety = 50;
    panel.view.coins = 100;
    panel.view.cleanliness = 40;
    let mut settled = NativeSave::empty();
    settled.pig = serde_json::json!({
        "satiety": 52, "happiness": 47, "cleanliness": 46,
        "xp": 321, "ageMs": 86400000, "lessons": {"chinese": 21}, "interests": {},
        "traits": {"intel": 4,"charm": 2, "strong": 1}, "activity": null
    });
    settled.owner = serde_json::json!({
        "coins": 140, "inventory": {"apple":2}, "souvenirs": [{"key": "ginkgo"}], "dex": {"souvenirs": {"ginkgo": {"count": 1}}}
    });
    panel.apply_change(panel.offline_change_from_candidate(&settled));
    assert_eq!(panel.view.xp, 321);
    assert_eq!(panel.view.age_days, 1);
    assert_eq!(panel.view.inventory, vec![("apple".to_owned(), 2)]);
    assert_eq!(panel.view.coins, 140);
    assert_eq!(panel.view.happiness, 47);
    assert_eq!(panel.view.satiety, 52);
    assert_eq!(panel.view.cleanliness, 46);
    assert_eq!(panel.view.lessons["chinese"], 21);
    assert_eq!(panel.view.intel, 4);
    assert_eq!(panel.view.souvenirs, 1);
    assert_eq!(panel.view.dex["souvenirs"]["ginkgo"]["count"], 1);
    assert!(panel.view.activity.is_none());
}

#[test]
fn travel_recall_change_returns_stats_and_keeps_souvenirs() {
    let activity = TripActivity::start(&TRIPS[0], 0, 100);
    let refund = activity.recall_refund(50_000);
    assert_eq!(refund.coins, 8);
    assert_eq!(refund.happiness, 3);
    assert_eq!(refund.satiety, 2);

    let mut panel = PiggyPanel::new();
    panel.view.coins = 1_000;
    panel.view.happiness = 50;
    panel.view.satiety = 50;
    panel.view.activity = Some(activity);
    panel.view.souvenir_list = serde_json::json!([{"key": "ginkgo"}]);
    panel.view.souvenirs = 1;
    panel.apply_change(PendingChange::Travel {
        coins: 1_008,
        happiness: 47,
        satiety: 52,
        souvenirs: panel.view.souvenir_list.clone(),
        dex: serde_json::json!({}),
        activity: None,
    });
    assert_eq!(panel.view.coins, 1_008);
    assert_eq!(panel.view.happiness, 47);
    assert_eq!(panel.view.satiety, 52);
    assert!(panel.view.activity.is_none());
    assert_eq!(panel.view.souvenirs, 1);
}

#[test]
fn travel_change_applies_and_clears_the_activity() {
    let activity = TripActivity::start(&TRIPS[0], 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.apply_change(PendingChange::Travel {
        coins: 4_591,
        happiness: 76,
        satiety: 43,
        souvenirs: serde_json::json!([]),
        dex: serde_json::json!({}),
        activity: Some(activity.to_value()),
    });
    assert_eq!(
        panel.view.activity.as_ref().map(|entry| entry.key.as_str()),
        Some("park")
    );
    assert_eq!(panel.view.activity.as_ref().unwrap().seconds_left(3_000), 2);
    panel.apply_change(PendingChange::Travel {
        coins: 4_591,
        happiness: 76,
        satiety: 43,
        souvenirs: serde_json::json!([{"key": "ginkgo"}]),
        dex: serde_json::json!({"souvenirs": {"ginkgo": {"count": 1}}}),
        activity: None,
    });
    assert!(panel.view.activity.is_none());
    assert_eq!(panel.view.souvenir_list.as_array().unwrap().len(), 1);
}

#[test]
fn work_gates_check_level_lessons_and_satiety() {
    let bricks = JOBS.iter().find(|job| job.key == "bricks").unwrap();
    assert_eq!(
        work_block_reason(
            bricks,
            1,
            &serde_json::json!({}),
            &serde_json::json!({}),
            50,
            4
        ),
        None
    );
    assert_eq!(
        work_block_reason(
            bricks,
            1,
            &serde_json::json!({}),
            &serde_json::json!({}),
            50,
            1
        ),
        Some("健康太弱".to_string())
    );
    let chef = JOBS.iter().find(|job| job.key == "chef").unwrap();
    assert!(
        work_block_reason(
            chef,
            6,
            &serde_json::json!({}),
            &serde_json::json!({}),
            50,
            4
        )
        .unwrap()
        .contains("Lv.12")
    );
    assert_eq!(
        work_block_reason(
            chef,
            12,
            &serde_json::json!({}),
            &serde_json::json!({}),
            10,
            4
        ),
        Some("太饿了".to_string())
    );
}

#[test]
fn work_details_include_each_met_and_missing_gate() {
    let job = JOBS.iter().find(|job| job.key == "chef").unwrap();
    let rows = work_requirements(job, job.level, &serde_json::json!({}), &Value::Null);
    assert!(rows[0].met);
    assert_eq!(rows[0].label, "需 Lv.12");
    assert_eq!(
        rows.len(),
        1 + job.lessons.len() + usize::from(job.certificate.is_some())
    );
    assert!(
        rows[1..]
            .iter()
            .all(|row| !row.met && !row.progress.is_empty())
    );
}

#[test]
fn work_start_records_the_shift_without_paying_early() {
    let activity = WorkActivity::start(&JOBS[0], 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.coins = 4_607;
    panel.view.satiety = 50;
    panel.view.cleanliness = 70;
    panel.apply_change(PendingChange::WorkStart {
        activity: activity.to_value(),
    });
    assert_eq!(panel.view.coins, 4_607);
    assert_eq!(panel.view.satiety, 50);
    assert_eq!(panel.view.cleanliness, 70);
    assert_eq!(
        panel
            .view
            .work_activity
            .as_ref()
            .map(|activity| activity.job_key.as_str()),
        Some(JOBS[0].key)
    );
    assert_eq!(panel.view.work_activity.as_ref().unwrap().ends_at, 5_000);
}

#[test]
fn offline_change_clears_work_activity_and_applies_pay() {
    let activity = WorkActivity::start(&JOBS[0], 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.work_activity = Some(activity);
    let mut settled = NativeSave::empty();
    settled.pig = serde_json::json!({
        "satiety": 44, "happiness": 79, "cleanliness": 66,
        "xp": 321, "ageMs": 86400000, "lessons": {}, "interests": {},
        "traits": {"intel": 9,"charm": 4, "strong": 1}, "activity": null
    });
    settled.owner = serde_json::json!({
        "coins": 4_647, "inventory": {"apple":2}, "souvenirs": [], "dex": {}
    });
    panel.apply_change(panel.offline_change_from_candidate(&settled));
    assert_eq!(panel.view.xp, 321);
    assert_eq!(panel.view.age_days, 1);
    assert_eq!(panel.view.inventory, vec![("apple".to_owned(), 2)]);
    assert!(panel.view.work_activity.is_none());
    assert_eq!(panel.view.coins, 4_647);
    assert_eq!(panel.view.satiety, 44);
    assert_eq!(panel.view.cleanliness, 66);
}

#[test]
fn interest_start_applies_tuition_and_activity() {
    let activity = InterestActivity::start(&INTERESTS[0], 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.coins = 100;
    panel.apply_change(PendingChange::InterestStart {
        coins: 60,
        activity: activity.to_value(),
    });
    assert_eq!(panel.view.coins, 60);
    assert_eq!(
        panel
            .view
            .interest_activity
            .as_ref()
            .map(|activity| activity.interest_key.as_str()),
        Some(INTERESTS[0].key)
    );
    assert_eq!(
        panel.view.interest_activity.as_ref().unwrap().ends_at,
        5_000
    );
}

#[test]
fn offline_change_applies_interest_counts_and_clears_activity() {
    let activity = InterestActivity::start(&INTERESTS[0], 1_000, 4);
    let mut panel = PiggyPanel::new();
    panel.view.interest_activity = Some(activity);
    let mut settled = NativeSave::empty();
    settled.pig = serde_json::json!({
        "satiety": 46, "happiness": 53, "cleanliness": 70,
        "xp": 321, "ageMs": 86400000, "lessons": {}, "interests": {"photography": 5},
        "traits": {"intel": 9,"charm": 6, "strong": 1}, "activity": null
    });
    settled.owner = serde_json::json!({
        "coins": 60, "inventory": {"apple":2}, "souvenirs": [], "dex": {}
    });
    panel.apply_change(panel.offline_change_from_candidate(&settled));
    assert_eq!(panel.view.xp, 321);
    assert_eq!(panel.view.age_days, 1);
    assert_eq!(panel.view.inventory, vec![("apple".to_owned(), 2)]);
    assert!(panel.view.interest_activity.is_none());
    assert_eq!(panel.view.pig_interests["photography"], 5);
    assert_eq!(panel.view.certificates(), 1);
    assert_eq!(panel.view.charm, 6);
}
