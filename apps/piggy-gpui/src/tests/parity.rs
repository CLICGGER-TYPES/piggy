use crate::*;
use serde_json::json;

#[test]
fn grid_pages_cover_empty_sparse_and_full_catalogues() {
    let mut panel = PiggyPanel::new();
    panel.view.hatched = true;
    panel.view.inventory.clear();
    panel.view.ext_shelves.clear();
    for app in [
        AppKey::Study,
        AppKey::Bag,
        AppKey::Dex,
        AppKey::Travel,
        AppKey::Work,
        AppKey::Shop,
    ] {
        panel.route = Route::App(app);
        assert!(panel.height_for() >= NINE_GRID_HEIGHT);
    }
    for s in ShopShelf::ALL {
        panel.shop_shelf = Some(s);
        assert!(panel.shop_height() >= NINE_GRID_HEIGHT + pager_height(s.items().count()));
    }
    for s in BagShelf::ALL {
        panel.bag_shelf = s;
        assert!(panel.bag_height() >= NINE_GRID_HEIGHT);
    }
    for section in DexSection::ALL {
        panel.route = Route::App(AppKey::Dex);
        panel.dex_section = Some(section);
        assert!(panel.height_for() >= NINE_GRID_HEIGHT);
    }
    panel.route = Route::App(AppKey::Study);
    for stage in piggy_core::school::SCHOOL_STAGES {
        panel.study_stage = Some(stage.key);
        assert!(panel.height_for() >= NINE_GRID_HEIGHT);
    }
    panel.route = Route::App(AppKey::Work);
    for job in JOBS {
        panel.work_trait = Some(job.trait_key);
        assert!(panel.height_for() >= NINE_GRID_HEIGHT);
    }
    panel.route = Route::Home;
    assert!(panel.height_for() >= NINE_GRID_HEIGHT);
    let standard_grid = NINE_GRID_HEIGHT + pages::GRID_FOOTER;
    panel.notice = None;
    panel.wardrobe_shop_open = false;
    panel.shop_shelf = None;
    panel.shop_ext = None;
    panel.shop_pick = None;
    panel.bag_shelf = BagShelf::Overview;
    panel.dex_section = None;
    panel.ext_selected = None;
    for app in [AppKey::Bag, AppKey::Dex, AppKey::Extensions] {
        panel.route = Route::App(app);
        assert_eq!(
            panel.height_for(),
            standard_grid,
            "{app:?} should match standard nine-grid height"
        );
    }
    panel.route = Route::App(AppKey::Shop);
    assert_eq!(panel.height_for(), pages::wardrobe_shop::HEIGHT);
}

#[test]
fn later_cure_is_revealed_in_both_catalogues_and_returns_to_status() {
    let mut panel = PiggyPanel::new();
    let meds = ShopShelf::Medicine.items().collect::<Vec<_>>();
    let index = meds
        .iter()
        .rposition(|m| m.kind == ItemKind::Medicine)
        .unwrap();
    assert!(index >= HOME_PAGE_SIZE);
    panel.view.needed_cure = Some(meds[index].key.into());
    panel.view.inventory = meds.iter().map(|m| (m.key.into(), 1)).collect();
    panel.open_shop_shelf(ShopShelf::Medicine);
    assert_eq!(
        panel.pager.page(Grid::Shop(Some(ShopShelf::Medicine)), 3),
        index / HOME_PAGE_SIZE
    );
    panel.open_care_shelf(BagShelf::Medicine);
    assert_eq!(
        panel.pager.page(Grid::Bag(BagShelf::Medicine), 3),
        index / HOME_PAGE_SIZE
    );
    assert!(panel.back_one_level());
    assert_eq!(panel.route, Route::App(AppKey::Status));
}

#[test]
fn selectors_and_destructive_prompts_close_before_navigation() {
    let mut panel = PiggyPanel::new();
    panel.route = Route::App(AppKey::Extensions);
    panel.extensions_from_settings = true;
    panel.ext_remove = Some("piggybank");
    panel.back_one_level();
    assert_eq!(panel.route, Route::App(AppKey::Extensions));
    assert!(panel.ext_remove.is_none());
    panel.back_one_level();
    assert_eq!(panel.route, Route::App(AppKey::Settings));
    panel.route = Route::App(AppKey::Card);
    panel.avatar_edit = true;
    panel.back_one_level();
    assert!(!panel.avatar_edit);
    assert_eq!(panel.route, Route::App(AppKey::Card));
    panel.personality_picker = true;
    panel.close_card_editors();
    assert!(!panel.personality_picker);
    panel.route = Route::App(AppKey::Fishing);
    panel.fishing_gear = Some(pages::fishing::Gear::Rods);
    panel.back_one_level();
    assert_eq!(panel.route, Route::App(AppKey::Fishing));
    assert_eq!(panel.fishing_gear, None);
}

#[test]
fn switch_prompts_keep_the_current_activity_until_confirmed() {
    let mut panel = PiggyPanel::new();
    panel.view.hatched = true;
    panel.view.dead = false;
    panel.view.satiety = 0;
    assert_eq!(panel.care_block(Some(BagShelf::Toy)), Some("太饿了"));
    panel.view.work_activity = Some(WorkActivity::start(&JOBS[0], now_ms(), 60));
    assert_eq!(panel.care_block(Some(BagShelf::Food)), None);
    assert_eq!(panel.care_block(Some(BagShelf::Bath)), None);
    assert_eq!(panel.care_block(Some(BagShelf::Toy)), Some("太饿了"));
    assert_eq!(panel.care_block(None), Some("不在家"));
    assert!(panel.activity_banner().unwrap().contains(JOBS[0].label));
    for (route, target) in [
        (Route::App(AppKey::Travel), SwitchTarget::Travel(&TRIPS[0])),
        (Route::Interests, SwitchTarget::Interest(&INTERESTS[0])),
        (Route::App(AppKey::Fishing), SwitchTarget::AutoFishing(30)),
        (Route::App(AppKey::Fishing), SwitchTarget::Fishing),
    ] {
        panel.route = route;
        panel.switch_ask = Some(target);
        assert!(!panel.switch_target_label().is_empty());
        panel.back_one_level();
        assert_eq!(panel.route, route);
        assert!(panel.switch_ask.is_none());
        assert!(panel.view.work_activity.is_some());
    }
    panel.view.dead = true;
    assert_eq!(panel.care_block(Some(BagShelf::Food)), Some("—"));
    panel.view.dead = false;
    panel.view.hatched = false;
    assert_eq!(panel.care_block(Some(BagShelf::Bath)), Some("—"));
}

#[test]
fn last_bait_falls_back_only_to_owned_bait() {
    let mut panel = PiggyPanel::new();
    panel.view.fishing_bait = "bait_worm".into();
    panel.view.inventory = vec![("apple".into(), 8), ("bait_worm".into(), 0)];
    assert_eq!(panel.selected_fishing_bait(), None);
    panel.view.inventory.push(("bait_shrimp".into(), 2));
    assert_eq!(panel.selected_fishing_bait(), Some(("bait_shrimp", 2)));
}

#[test]
fn purchase_use_dex_lock_and_recall_survive_a_real_save() {
    let root =
        std::env::temp_dir().join(format!("piggy-parity-{}-{}", std::process::id(), now_ms()));
    std::fs::create_dir_all(&root).unwrap();
    let mut save = NativeSave::empty();
    save.pig = json!({"hatched":true,"health":5,"name":"测试","bodyWeight":{"class":"round"},"satiety":35});
    save.owner = json!({"coins":10000,"inventory":{"body-lock":1,"body-reset":1},"dex":{}});
    let mut panel = PiggyPanel::new();
    panel.store = Some(SaveStore::new(&root));
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);
    assert!(panel.buy_item("apple", 1).contains("买了"));
    assert!(panel.dex_acquired(DexSection::Items, "apple").is_some());
    let before = panel.view.satiety;
    panel.use_bag_item("apple");
    assert!(panel.view.satiety > before);
    panel.use_bag_item("body-lock");
    assert!(panel.view.body_locked);
    assert_eq!(panel.view.body_class, "round");
    panel.use_bag_item("body-reset");
    assert!(!panel.view.body_locked);
    let trip = TripActivity::start(&TRIPS[0], now_ms(), 60);
    let coins = panel.view.coins;
    panel.save.as_mut().unwrap().pig["activity"] = trip.to_value();
    panel.view.activity = Some(trip);
    assert!(panel.call_off_current());
    assert_eq!(panel.view.coins, coins + TRIPS[0].cost);
    let bytes = std::fs::read(panel.store.as_ref().unwrap().native_path()).unwrap();
    let restored: NativeSave = serde_json::from_slice(&bytes).unwrap();
    assert!(restored.pig["activity"].is_null());
    assert!(restored.owner["dex"]["items"]["apple"].is_object());
    assert!(restored.owner["inventory"]["apple"].is_null());
    assert!(!PanelView::from_native(&restored).body_locked);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn all_settings_sections_go_back_to_the_grid_then_home() {
    let mut panel = PiggyPanel::new();
    for section in [
        SettingsSection::SoundMotion,
        SettingsSection::Appearance,
        SettingsSection::Notifications,
        SettingsSection::SaveSync,
        SettingsSection::SystemNet,
        SettingsSection::Updates,
    ] {
        panel.route = Route::App(AppKey::Settings);
        panel.settings_section = Some(section);
        assert!(panel.back_one_level());
        assert_eq!(panel.route, Route::App(AppKey::Settings));
        assert_eq!(panel.settings_section, None);
        assert_eq!(panel.height_for(), NINE_GRID_HEIGHT);
        assert!(panel.back_one_level());
        assert_eq!(panel.route, Route::Home);
    }
}

#[test]
fn notification_switches_default_on_and_respect_saved_choices() {
    let mut panel = PiggyPanel::new();
    let mut save = NativeSave::empty();
    save.pig =
        json!({"notifyEvents":{"hungry":false,"pomodoro_done":false},"cloudDir":"/tmp/piggy-sync"});
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);
    assert!(!panel.notification_enabled(notify::EVENT_HUNGRY));
    assert!(panel.notification_enabled(notify::EVENT_UNHAPPY));
    assert!(!panel.notification_enabled(notify::EVENT_POMODORO_DONE));
    assert!(panel.notification_enabled(notify::EVENT_POMODORO_REST_DONE));
    assert_eq!(panel.view.cloud_dir, "/tmp/piggy-sync");
}
