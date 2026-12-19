use super::*;
use serde_json::json;

#[test]
fn empty_shelves_are_still_reachable_and_only_the_free_ball_is_lit() {
    let mut panel = PiggyPanel::new();
    panel.save = None;
    panel.view.inventory.clear();
    panel.view.fish_bag = 0;
    panel.view.souvenir_list = json!([]);
    panel.view.ext_shelves.clear();
    let shelves = panel.bag_categories().collect::<Vec<_>>();
    assert_eq!(
        shelves
            .iter()
            .copied()
            .map(BagShelf::label)
            .collect::<Vec<_>>(),
        ["食物", "洗浴", "玩具", "药品", "晋升", "日记", "纪念品"]
    );
    for shelf in shelves {
        let style = panel.bag_category_style(shelf);
        assert_eq!(style.count, None);
        assert_eq!(style.dim, shelf != BagShelf::Toy);
        if let Some(shop) = shelf.shop_shelf() {
            assert_eq!((shelf.label(), shelf.emoji()), (shop.label(), shop.emoji()));
            assert!(shop.items().next().is_some());
            panel.open_shop_shelf(shop);
            assert_eq!(panel.shop_shelf, Some(shop));
            assert_eq!(panel.route, Route::App(AppKey::Shop));
        }
    }
    let (ball, n) = panel.bag_items(BagShelf::Toy).next().unwrap();
    assert!(ball.default);
    assert_eq!(n, 0);
    panel.view.hatched = true;
    panel.view.dead = false;
    panel.view.satiety = 0;
    panel.view.happiness = 30;
    assert!(panel.use_bag_item(ball.key).contains("太饿"));
    assert_eq!(panel.view.happiness, 30);
    panel.view.satiety = 100;
    panel.use_bag_item(ball.key);
    assert_eq!(panel.view.happiness, 42);
    assert!(panel.view.inventory.is_empty());
}

#[test]
fn prescribed_medication_has_a_tag_only_when_owned_in_bag() {
    let mut panel = PiggyPanel::new();
    let promotion = ShopShelf::Promotion.items().next().unwrap();
    panel.view.inventory = vec![
        ("soul".into(), 2),
        ("body-fat".into(), 3),
        (promotion.key.into(), 1),
        ("scarf".into(), 8),
    ];
    panel.view.needed_cure = Some("banlangen".into());
    assert!(ShopShelf::Medicine.needs_cure(&panel.view, false));
    assert_eq!(panel.bag_category_style(BagShelf::Medicine).badge, None);
    panel.view.inventory.push(("banlangen".into(), 1));
    let style = panel.bag_category_style(BagShelf::Medicine);
    assert_eq!(style.count, Some(6));
    assert_eq!(style.badge, Some("需要"));
    assert_eq!(panel.bag_shelf_count(BagShelf::Promotion), 1);
    for item in ITEMS.iter() {
        let shelves = BagShelf::ALL
            .into_iter()
            .filter(|s| s.contains(item.kind))
            .count();
        assert_eq!(
            shelves,
            usize::from(item.kind != ItemKind::Dress),
            "{}",
            item.key
        );
    }
}

#[test]
fn old_extension_data_survives_without_exposing_unreleased_shortcuts() {
    let mut save = NativeSave::empty();
    piggy_core::extensions::install(&mut save, "piggybank").unwrap();
    // An older release could install the farm placeholder.
    save.owner["extVersions"]["farm"] = json!("1.0.0");
    save.owner["extData"]["farm"] = json!({"legacy": true});
    save.pig["fishing"] = json!({"bag":[{"key":"tuna"}],"rod":"basic"});
    save.pig["autoFish"] = json!(true);
    save.pig["autoFishAt"] = json!(1);
    let mut old = serde_json::to_value(&save).unwrap();
    for key in ["voice_on", "work_events_on"] {
        old.as_object_mut().unwrap().remove(key);
    }
    let mut loaded: NativeSave = serde_json::from_value(old).unwrap();
    let mut panel = PiggyPanel::new();
    panel.view = PanelView::from_native(&loaded);
    assert!(panel.view.voice_on && panel.view.work_events_on);
    assert_eq!(
        panel
            .view
            .ext_catalog
            .iter()
            .map(|e| e.key)
            .collect::<Vec<_>>(),
        ["pomodoro", "farm", "mine"]
    );
    assert!(panel.home_apps().any(|app| app == AppKey::Pomodoro));
    assert!(!panel.home_apps().any(|app| app == AppKey::Fishing));
    assert!(
        !panel
            .bag_categories()
            .any(|s| matches!(s, BagShelf::Fish | BagShelf::Wallet | BagShelf::Bait))
    );
    assert!(panel.view.ext_shelves.is_empty());
    settle_offline_with_fishing(&mut loaded, 10_000, panel.view.extension_enabled("fishing"));
    let roundtrip: NativeSave =
        serde_json::from_slice(&serde_json::to_vec(&loaded).unwrap()).unwrap();
    assert_eq!(save.pig["fishing"], roundtrip.pig["fishing"]);
    assert_eq!(save.pig["autoFishAt"], roundtrip.pig["autoFishAt"]);
    assert_eq!(save.owner["extData"], roundtrip.owner["extData"]);
    assert_eq!(save.owner["extVersions"], roundtrip.owner["extVersions"]);
    assert_eq!(save.owner["extensions"], roundtrip.owner["extensions"]);
}

#[test]
fn diary_sorts_dates_and_keeps_care_only_pages_separate() {
    let mut save = NativeSave::empty();
    save.pig["diary"] = json!([
        {"day":"2026-01-02","text":"旧日记"},
        {"day":"2026-01-03","body":"","text":"不要重复","careNotes":["洗澡",null,""]},
        {"day":"2026-01-01","body":""}
    ]);
    let mut panel = PiggyPanel::new();
    panel.save = Some(save);
    let entries = panel.bag_diary();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].day, "2026-01-03");
    assert!(entries[0].body.is_empty());
    assert_eq!(entries[0].notes, ["洗澡"]);
    assert_eq!(entries[1].body, "旧日记");
    panel.route = Route::App(AppKey::Bag);
    panel.bag_shelf = BagShelf::Diary;
    panel.bag_diary_index = Some(0);
    assert!(panel.back_one_level());
    assert_eq!(panel.bag_shelf, BagShelf::Diary);
    assert_eq!(panel.bag_diary_index, None);
}
