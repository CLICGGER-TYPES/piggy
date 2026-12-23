use super::*;

#[test]
fn unlock_all_sources_and_free_catalog_parts() {
    let mut state = WardrobeState::default();
    let meta = WardrobePartMeta {
        id: "shop-hat".into(),
        source: WardrobeSource::Shop,
        ..Default::default()
    };
    assert!(state.unlock_part(&meta));
    assert!(state.unlocked_parts.contains("shop-hat"));
    let catalog = WardrobeCatalog {
        parts: BTreeMap::from([(
            "free-face".into(),
            WardrobePartMeta {
                id: "free-face".into(),
                source: WardrobeSource::Free,
                ..Default::default()
            },
        )]),
        ..Default::default()
    };
    catalog.unlock_free_parts(&mut state);
    assert!(state.unlocked_parts.contains("free-face"));
}

#[test]
fn alpha_over_keeps_straight_rgb_and_composes_half_alpha() {
    let mut dst = [0u8, 0, 0, 0];
    alpha_over(&mut dst, &[200, 40, 20, 128]);
    assert_eq!(dst, [200, 40, 20, 128]);
    alpha_over(&mut dst, &[20, 80, 220, 128]);
    assert_eq!(dst[3], 192);
    assert!(dst[0] > 70 && dst[0] < 90);
    assert!(dst[2] > 150 && dst[2] < 180);
}

#[test]
fn extension_manifest_merges_without_overriding_and_validates_presets() {
    let root = std::env::temp_dir().join(format!("piggy-wardrobe-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let mut catalog = WardrobeCatalog::default();
    catalog.parts.insert(
        "base".into(),
        WardrobePartMeta {
            id: "base".into(),
            slot: WardrobeSlot::Base,
            label: "Base".into(),
            asset: "base.png".into(),
            ..Default::default()
        },
    );
    let manifest = WardrobeManifest {
        version: 1,
        canvas: [256, 256],
        parts: vec![
            WardrobePartMeta {
                id: "base".into(),
                slot: WardrobeSlot::Base,
                label: "Override".into(),
                asset: "over.png".into(),
                ..Default::default()
            },
            WardrobePartMeta {
                id: "hat".into(),
                slot: WardrobeSlot::Head,
                label: "Hat".into(),
                source: WardrobeSource::Extension,
                asset: "hat.png".into(),
                ..Default::default()
            },
        ],
        presets: vec![
            WardrobePreset {
                id: "valid".into(),
                slots: BTreeMap::from([(WardrobeSlot::Base, "base".into())]),
                ..Default::default()
            },
            WardrobePreset {
                id: "bad".into(),
                slots: BTreeMap::from([(WardrobeSlot::Head, "missing".into())]),
                ..Default::default()
            },
        ],
    };
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    load_manifest_dir(&root, &mut catalog, false);
    assert_eq!(catalog.parts["base"].label, "Base");
    assert!(catalog.parts.contains_key("hat"));
    assert_eq!(
        catalog
            .presets
            .iter()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>(),
        vec!["valid"]
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn composer_rejects_missing_base_and_lru_is_bounded() {
    let composer = WardrobeComposer::new(1);
    let catalog = WardrobeCatalog::default();
    assert!(
        composer
            .compose(&catalog, &BTreeMap::new(), false)
            .is_none()
    );
    assert!(composer.cache.lock().unwrap().entries.is_empty());
}

#[test]
fn composer_composes_png_and_evicts_oldest_lru_entry() {
    let root = std::env::temp_dir().join(format!("piggy-wardrobe-compose-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let asset = root.join("base.png");
    let file = fs::File::create(&asset).unwrap();
    let mut encoder = png::Encoder::new(file, 256, 256);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let mut pixels = vec![0u8; 256 * 256 * 4];
    pixels[..4].copy_from_slice(&[220, 30, 80, 128]);
    writer.write_image_data(&pixels).unwrap();
    drop(writer);
    let part = WardrobePartMeta {
        id: "base".into(),
        slot: WardrobeSlot::Base,
        asset: "base.png".into(),
        ..Default::default()
    };
    let mut catalog = WardrobeCatalog::default();
    catalog.parts.insert(part.id.clone(), part);
    catalog.asset_roots.insert("base".into(), root.clone());
    let slots = BTreeMap::from([(WardrobeSlot::Base, "base".into())]);
    let composer = WardrobeComposer::new(1);
    let idle = composer.compose(&catalog, &slots, false).unwrap();
    assert!(decode_rgba(&idle).is_some());
    let blink = composer.compose(&catalog, &slots, true).unwrap();
    assert!(decode_rgba(&blink).is_some());
    assert_eq!(composer.cache.lock().unwrap().entries.len(), 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn decoder_rejects_invalid_and_oversized_headers_before_decode() {
    assert!(decode_rgba(b"not png").is_none());
    let mut bytes = Vec::new();
    {
        let mut e = png::Encoder::new(Cursor::new(&mut bytes), 65535, 65535);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Sixteen);
        let _ = e.write_header();
    }
    assert!(decode_rgba(&bytes).is_none());
}

#[test]
fn shop_parts_require_an_explicit_unlock_even_inside_a_preset() {
    let mut catalog = WardrobeCatalog::default();
    let mut state = WardrobeState::default();
    let part = WardrobePartMeta {
        id: "peach".into(),
        source: WardrobeSource::Shop,
        price: 30,
        ..Default::default()
    };
    catalog.parts.insert(part.id.clone(), part.clone());
    state.unlocked_parts.clear();
    assert!(!catalog.can_wear(&state));
    state.unlock_part(&part);
    assert!(catalog.can_wear(&state));
}

#[test]
fn classic_saves_grant_all_parts_without_replacing_active_outfits_or_dex_history() {
    use crate::save::NativeSave;
    use serde_json::json;

    for skin in crate::dex_catalog::SKINS {
        let mut save = NativeSave::empty();
        save.pig["skin"] = json!(skin.key);
        save.normalize_compat();
        let state: WardrobeState = serde_json::from_value(save.pig["wardrobe"].clone()).unwrap();
        assert!(state.active);
        assert_eq!(classic_key(&state.equipped), Some(skin.key));
        assert!(
            state
                .equipped
                .values()
                .all(|id| state.unlocked_parts.contains(id))
        );
        assert!(save.owner["dex"]["skins"].get(skin.key).is_none());

        save.pig["skin"] = json!("default");
        save.pig["wardrobe"] = json!({
            "active":true, "equipped":{"Base":"cow","Head":"custom-crown"},
            "unlocked_parts":["cow","custom-crown"], "future":true,
            "saved_outfits":[{"id":"1","label":"奶牛","slots":{"Base":"cow"}}]
        });
        let before = save.pig["wardrobe"].clone();
        save.owner["dex"]["skins"][skin.key] = json!({"firstAt":22,"count":5,"future":true});
        let dex = save.owner["dex"].clone();
        save.normalize_compat();
        let after = save.pig["wardrobe"].clone();
        for field in ["active", "equipped", "future", "saved_outfits"] {
            assert_eq!(after[field], before[field]);
        }
        assert_eq!(save.owner["dex"], dex);
        let state: WardrobeState = serde_json::from_value(after.clone()).unwrap();
        assert_eq!(classic_key(&state.equipped), None);
        assert!(state.unlocked_parts.contains("custom-crown"));
        assert!(
            classic_slots(skin.key)
                .unwrap()
                .values()
                .all(|id| state.unlocked_parts.contains(id))
        );
        save.normalize_compat();
        assert_eq!(save.pig["wardrobe"], after);
    }
    for key in ["default", "custom-pack"] {
        let mut save = NativeSave::empty();
        save.pig["skin"] = json!(key);
        save.normalize_compat();
        assert!(save.pig.get("wardrobe").is_none());
    }
}

#[test]
fn classic_career_parts_and_dex_unlock_only_on_completion() {
    use crate::{offline::settle_due_activity, save::NativeSave};
    use serde_json::json;
    for (key, share) in [("chef", 1.0), ("astronaut", 0.25)] {
        let mut save = NativeSave::empty();
        save.pig["activity"] = json!({"kind":"work","key":key,"endsAt":200,"share":share});
        assert!(settle_due_activity(&mut save, 199).work.is_none());
        assert!(save.owner["dex"]["skins"].get(key).is_none());
        assert!(settle_due_activity(&mut save, 230).work.is_some());
        assert_eq!(
            save.owner["dex"]["skins"][key],
            json!({"count":1,"firstAt":200})
        );
        let state: WardrobeState = serde_json::from_value(save.pig["wardrobe"].clone()).unwrap();
        assert!(!state.active);
        assert!(
            classic_slots(key)
                .unwrap()
                .values()
                .all(|id| state.unlocked_parts.contains(id))
        );
        save.pig["activity"] = json!({"kind":"work","key":key,"endsAt":250});
        assert!(settle_due_activity(&mut save, 260).work.is_some());
        assert_eq!(
            save.owner["dex"]["skins"][key],
            json!({"count":1,"firstAt":200})
        );
    }
}

#[test]
fn official_base_frames_and_classic_presets_compose_with_matching_entitlements() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/wardrobe");
    let mut catalog = WardrobeCatalog::default();
    load_manifest_dir(&root, &mut catalog, true);
    let composer = WardrobeComposer::new(2);
    let check_frames = |slots: &BTreeMap<WardrobeSlot, String>| {
        let idle = composer
            .compose(&catalog, slots, false)
            .unwrap_or_else(|| panic!("idle: {slots:?}"));
        let blink = composer
            .compose(&catalog, slots, true)
            .unwrap_or_else(|| panic!("blink: {slots:?}"));
        assert!(idle != blink, "identical frames: {slots:?}");
    };
    assert_eq!(
        catalog
            .parts
            .values()
            .filter(|p| p.slot == WardrobeSlot::Base)
            .count(),
        18
    );
    for id in [
        "peach",
        "mint",
        "butter",
        "strawberry",
        "lavender",
        "starry",
        "cow",
        "tabby",
        "milk",
        "sakura",
        "matcha",
        "lemon",
        "tangerine",
        "sky",
        "taro",
        "cocoa",
        "charcoal",
        "calico",
    ] {
        let part = &catalog.parts[id];
        assert!(part.blink_asset.is_some());
        if matches!(id, "peach" | "mint" | "milk" | "sakura") {
            assert_eq!((part.source, part.price), (WardrobeSource::Free, 0));
        } else {
            assert_eq!(part.source, WardrobeSource::Shop);
            assert!(part.price > 0);
        }
        check_frames(&BTreeMap::from([(WardrobeSlot::Base, id.to_owned())]));
    }
    for key in [
        "chef",
        "astronaut",
        "detective",
        "angel",
        "pirate",
        "wizard",
    ] {
        let slots = classic_slots(key).unwrap();
        let preset = catalog.presets.iter().find(|p| p.id == key).unwrap();
        assert_eq!(slots, preset.slots);
        for (slot, id) in &slots {
            let part = &catalog.parts[id];
            if *slot == WardrobeSlot::Base {
                continue;
            }
            if matches!(key, "chef" | "astronaut") {
                assert_eq!((part.source, part.price), (WardrobeSource::Career, 0));
            } else if id != "angel_wings" {
                assert_eq!(part.source, WardrobeSource::Shop);
                assert!(part.price > 0);
            }
        }
        check_frames(&slots);
    }
}
