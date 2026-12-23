use super::*;

#[test]
fn stored_outfit_round_trips_across_classic_switch_and_deletion() {
    let dir = tempfile::tempdir().unwrap();
    let store = SaveStore::new(dir.path());
    let mut panel = PiggyPanel::new();
    let mut save = store.create_first_run(0).unwrap();
    save.owner["coins"] = serde_json::json!(500);
    panel.store = Some(store.clone());
    panel.view = PanelView::from_native(&save);
    panel.view.coins = 500;
    panel.save = Some(save);
    let mut state = panel.view.wardrobe.clone();
    assert!(!state.active);
    assert!(!state.unlocked_parts.contains("palette"));
    let mut coins = panel.view.coins;
    let purchase = catalog()
        .buy_wardrobe_part(&mut state, &mut coins, "palette")
        .unwrap();
    assert_eq!(purchase.cost, 65);
    let slot = catalog().parts["palette"].slot;
    state.equipped.insert(slot, "palette".into());
    state.set_active(true);
    panel.save_wardrobe_trade(state.clone(), coins).unwrap();
    assert_eq!(panel.view.coins, 435);
    assert!(panel.view.wardrobe.unlocked_parts.contains("palette"));
    assert_eq!(
        panel.view.wardrobe.equipped.get(&slot).map(String::as_str),
        Some("palette")
    );
    assert!(wardrobe_thumbnail(&panel.view.wardrobe.equipped).is_some());
    assert_eq!(
        PanelView::from_native(&store.read_native().unwrap().unwrap()).wardrobe,
        state
    );
    state = panel.view.wardrobe.clone();
    state.active = true;
    state.equipped.insert(WardrobeSlot::Head, "beret".into());
    state.saved_outfits.push(SavedWardrobeOutfit {
        id: "mine".into(),
        label: "春游".into(),
        slots: state.equipped.clone(),
    });
    assert!(panel.commit_wardrobe(state.clone()).unwrap());
    let read = || PanelView::from_native(&store.read_native().unwrap().unwrap()).wardrobe;
    assert_eq!(read(), state);
    let mut bad = state.clone();
    bad.equipped.insert(WardrobeSlot::Head, "bow".into());
    assert!(panel.commit_wardrobe(bad).is_err());
    assert_eq!(read(), state);
    panel.commit_skin_selection("default").unwrap();
    let mut saved = read();
    assert!(!saved.active);
    saved.equipped = saved.saved_outfits.remove(0).slots;
    saved.active = true;
    panel.commit_wardrobe(saved.clone()).unwrap();
    assert_eq!(read(), saved);
    assert!(read().saved_outfits.is_empty());
}

#[test]
fn legacy_worn_shop_part_is_migrated_and_persisted_on_skin_switch() {
    let dir = tempfile::tempdir().unwrap();
    let store = SaveStore::new(dir.path());
    let mut save = store.create_first_run(0).unwrap();
    save.pig["wardrobe"] = serde_json::json!({
        "active": true,
        "equipped": {"Base": "peach", "Prop": "palette"},
        "unlocked_parts": ["peach"],
        "saved_outfits": []
    });
    let mut panel = PiggyPanel::new();
    panel.store = Some(store.clone());
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);

    assert!(panel.view.wardrobe.ownership_migrated);
    assert!(panel.view.wardrobe.active);
    assert!(panel.view.wardrobe.unlocked_parts.contains("palette"));
    panel.commit_skin_selection("default").unwrap();

    let saved = PanelView::from_native(&store.read_native().unwrap().unwrap()).wardrobe;
    assert!(saved.ownership_migrated);
    assert!(saved.unlocked_parts.contains("palette"));
    assert_eq!(
        saved.equipped.get(&WardrobeSlot::Prop).map(String::as_str),
        Some("palette")
    );
}

#[test]
fn buy_and_wear_commits_once_and_rejects_unfunded_or_repeat_clicks() {
    let dir = tempfile::tempdir().unwrap();
    let store = SaveStore::new(dir.path());
    let mut panel = PiggyPanel::new();
    let mut save = store.create_first_run(0).unwrap();
    let part = &catalog().parts["palette"];
    save.owner["coins"] = serde_json::json!(0);
    panel.store = Some(store.clone());
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save.clone());
    let initial = panel.view.wardrobe.clone();
    assert!(panel.buy_and_wear(part).is_err());
    assert_eq!(panel.view.wardrobe, initial);
    assert_eq!(panel.view.coins, 0);
    save.owner["coins"] = serde_json::json!(500);
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);
    panel.buy_and_wear(part).unwrap();
    assert!(panel.buy_and_wear(part).is_err());
    let after = PanelView::from_native(&store.read_native().unwrap().unwrap());
    assert_eq!(after.coins, 435);
    assert!(after.wardrobe.active);
    assert_eq!(after.wardrobe.equipped.get(&part.slot), Some(&part.id));
    assert_eq!(after.wardrobe, panel.view.wardrobe);
}

#[test]
fn preview_status_never_lists_equipped_names_or_custom_skin_labels() {
    let mut state = WardrobeState::default();
    assert_eq!(preview_status(&state, "default"), "素颜默认");
    assert_eq!(
        preview_status(&state, "原味粉桃、爱心小腮红、迷你礼帽"),
        "导入外观"
    );
    state.set_active(true);
    assert_eq!(preview_status(&state, "mint"), "素颜默认");
    for (slot, name) in SLOTS {
        state.equipped.insert(slot, name.into());
    }
    assert_eq!(preview_status(&state, "mint"), "已搭 6 件");
    for preset in &catalog().presets {
        state.equipped.clone_from(&preset.slots);
        assert!(preview_status(&state, "default").chars().count() <= 6);
    }
}

#[test]
fn wardrobe_and_shop_fit_their_compact_viewports_even_with_stale_measurements() {
    let mut panel = PiggyPanel::new();
    panel.measured_height = Some(theme::PANEL_HEIGHT);
    for (app, range) in [(AppKey::Skins, 445. ..=465.), (AppKey::Shop, 372. ..=390.)] {
        panel.route = Route::App(app);
        let height = panel.height_for();
        assert!(range.contains(&height));
        for tab in [0, 2, 1, 0] {
            panel.wardrobe_tab = tab;
            panel.wardrobe_shop_open = tab != 0;
            panel.wardrobe_shop_page = tab;
            panel.panel_location = Some(panel.location());
            for page in [0, 1, 0] {
                panel.change_wardrobe_page(page);
                panel.wardrobe_shop_pager = page;
                panel.view.wardrobe.active = page == 0;
                assert_eq!(panel.height_for(), height);
            }
        }
    }
}

#[test]
fn acquired_sets_have_one_dex_entry_and_switch_as_layers_across_restarts() {
    let dir = tempfile::tempdir().unwrap();
    let store = SaveStore::new(dir.path());
    let mut save = store.create_first_run(0).unwrap();
    let mut panel = PiggyPanel::new();
    panel.view = PanelView::from_native(&save);
    assert!(!panel.skin_unlocked("pirate"));
    for skin in SKINS {
        piggy_core::life::record_dex_once(&mut save, "skins", skin.key, 123);
    }
    panel.view = PanelView::from_native(&save);
    panel.store = Some(store.clone());
    panel.save = Some(save);
    for skin in SKINS {
        let slots = piggy_core::wardrobe::classic_slots(skin.key).unwrap();
        let entries = panel.collection_entries(DexSection::Skins);
        assert_eq!(
            entries
                .iter()
                .filter(|e| e.key == skin.key && e.unlocked)
                .count(),
            1
        );
        panel.commit_skin_selection(skin.key).unwrap();
        assert!(panel.skin_in_use(skin.key));
        let reopened = store.read_native().unwrap().unwrap();
        let view = PanelView::from_native(&reopened);
        assert!(view.wardrobe.active);
        assert_eq!(view.wardrobe.equipped, slots);
        assert_eq!(view.wardrobe, panel.view.wardrobe);
        assert_eq!(reopened.owner["dex"]["skins"][skin.key]["firstAt"], 123);
    }
    let mut mixed = panel.view.wardrobe.clone();
    mixed.equipped.insert(WardrobeSlot::Base, "milk".into());
    panel.commit_wardrobe(mixed.clone()).unwrap();
    let reopened = store.read_native().unwrap().unwrap();
    assert_eq!(reopened.pig["skin"], "default");
    assert_eq!(PanelView::from_native(&reopened).wardrobe, mixed);
    panel.commit_skin_selection("default").unwrap();
    assert!(panel.skin_in_use("default"));
}

#[test]
fn every_official_piece_and_preset_has_a_grid_preview() {
    let official = piggy_core::wardrobe::load_official_wardrobe_catalog();
    for part in official.parts.values() {
        assert!(part_thumbnail(part).is_some(), "{}", part.id);
    }
    for preset in &official.presets {
        assert!(wardrobe_thumbnail(&preset.slots).is_some(), "{}", preset.id);
    }
}
