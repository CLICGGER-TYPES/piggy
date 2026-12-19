use super::*;

#[test]
fn prerelease_update_preference_defaults_off_and_round_trips() {
    let mut save = NativeSave::empty();
    assert!(!save.include_prerelease_updates);
    let old_json = serde_json::to_value(&save).unwrap();
    let mut old_json = old_json;
    old_json
        .as_object_mut()
        .unwrap()
        .remove("include_prerelease_updates");
    let old: NativeSave = serde_json::from_value(old_json).unwrap();
    assert!(!old.include_prerelease_updates);
    save.include_prerelease_updates = true;
    let restored: NativeSave = serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    assert!(restored.include_prerelease_updates);
}
use serde_json::json;

#[test]
fn empty_native_save_roundtrips() {
    let save = NativeSave::empty();
    let json = serde_json::to_vec(&save).unwrap();
    let parsed: NativeSave = serde_json::from_slice(&json).unwrap();
    assert_eq!(parsed, save);
    parsed.validate().unwrap();
}

#[test]
fn future_native_schema_is_rejected() {
    let mut save = NativeSave::empty();
    save.schema_version = NATIVE_SCHEMA_VERSION + 1;
    assert!(matches!(save.validate(), Err(SaveError::SchemaTooNew(_))));
}

#[test]
fn unknown_native_format_is_rejected() {
    let mut save = NativeSave::empty();
    save.format = "not-piggy".into();
    assert!(matches!(
        save.validate(),
        Err(SaveError::UnsupportedFormat(_))
    ));
}

#[test]
fn inspects_v15() {
    let info =
        inspect_legacy("{\"version\":15,\"name\":\"猪猪\",\"coins\":500}".as_bytes()).unwrap();
    assert_eq!(info.version, Some(15));
    assert!(info.has_version_field);
    assert_eq!(info.top_level_keys, 3);
}

#[test]
fn treats_missing_version_as_unknown() {
    let info = inspect_legacy("{\"name\":\"猪猪\"}".as_bytes()).unwrap();
    assert_eq!(info.version, None);
    assert!(!info.has_version_field);
}

#[test]
fn rejects_non_object_roots() {
    for bytes in [b"[]".as_slice(), b"null".as_slice(), b"42".as_slice()] {
        assert!(matches!(inspect_legacy(bytes), Err(SaveError::NotObject)));
    }
}

#[test]
fn rejects_future_legacy_version() {
    assert!(matches!(
        inspect_legacy(br#"{"version":16}"#),
        Err(SaveError::LegacyTooNew(16))
    ));
}

#[test]
fn imports_v15_and_splits_owner_pig_opaque() {
    let raw = r#"{
        "version":15,
        "name":"猪猪",
        "coins":500,
        "inventory":{"apple":2},
        "pending":[{"id":1}],
        "economy":{"totals":{"work":{"in":1,"out":0}},"days":[],"fatigue":0.25,"future":42},
        "fishing":{"bag":[],"seq":3,"pending":null,"spot":"pond","futureFish":7},
        "futureTopLevel":{"hello":"world"}
    }"#;
    let save = import_legacy(raw.as_bytes()).unwrap();
    save.validate().unwrap();
    assert_eq!(save.provenance.legacy_version, Some(15));
    assert_eq!(save.owner["coins"], 500);
    assert_eq!(save.owner["inventory"]["apple"], 2);
    assert_eq!(save.owner["economy"]["totals"]["work"]["in"], 1);
    assert_eq!(save.owner["fishing"]["seq"], 3);
    assert_eq!(save.pig["name"], "猪猪");
    assert_eq!(save.pig["economy"]["fatigue"], 0.25);
    assert_eq!(save.pig["fishing"]["spot"], "pond");
    assert_eq!(save.legacy_opaque["futureTopLevel"]["hello"], "world");
    assert_eq!(save.legacy_opaque["economy.future"], 42);
    assert_eq!(save.legacy_opaque["fishing.futureFish"], 7);
    assert!(save.legacy_opaque.get("pending").is_none());
}

#[test]
fn imports_v4_structural_chain() {
    let save = import_legacy(
        br#"{"version":4,"name":"pig","coins":60,"xp":10,"stage":"elder","finalForm":"crown","riskMinutes":3,"dialogue":{"open":{}}}"#,
    )
    .unwrap();
    assert_eq!(save.provenance.legacy_version, Some(4));
    assert_eq!(save.owner["coins"], 500);
    assert_eq!(save.pig["hatched"], true);
    assert_eq!(save.pig["stage"], "middle");
    // V9 preserves the old level and progress: 10 v8 XP becomes 122 v9 XP.
    assert_eq!(save.pig["xp"], 122);
    assert_eq!(save.pig["form"], "king");
    assert_eq!(save.pig["isOfflineFeedEnabled"], true);
    assert_eq!(save.pig["criticalDoctorVisits"], 0);
    assert_eq!(save.pig["dialogue"]["open"]["scene"], Value::Null);
    assert!(save.legacy_opaque.get("riskMinutes").is_none());
    assert!(
        save.provenance
            .migration_chain
            .contains(&"v4->v5".to_string())
    );
    assert!(
        save.provenance
            .migration_chain
            .contains(&"v15->native-v1".to_string())
    );
}

#[test]
fn imports_v8_final_form_and_floors_legacy_progress() {
    let save = import_legacy(br#"{"version":8,"name":"pig","xp":1500,"hatched":true,"stage":"elder","finalForm":"crown","inventory":{"crown":1.9},"traits":{"intel":4.9},"stats":{"jobs":3.8,"plays":2.9}}"#).unwrap();
    assert_eq!(save.pig["form"], "king");
    assert_eq!(save.owner["inventory"]["crown"], 1);
    assert_eq!(save.pig["traits"]["intel"], 4);
    assert_eq!(save.pig["stats"]["jobs"], 3);
    assert_eq!(save.owner["stats"]["jobs"], 3);
    assert_eq!(save.pig["stats"]["plays"], 2);
}

#[test]
fn legacy_inventory_and_mirrored_counters_merge_idempotently() {
    let mut save = NativeSave::empty();
    save.owner["inventory"] = json!({"crown": 2, "apple": 1});
    save.pig["inventory"] = json!({"crown": 3, "soap": 4.8});
    save.pig["stats"] = json!({"jobs": 8.9, "plays": 4});
    save.owner["stats"] = json!({"jobs": 3, "plays": 7});
    save.pig["traits"] = json!({"intel": 5.9, "charm": 2});
    save.owner["traits"] = json!({"intel": 3, "charm": 4});
    legacy::finish(&mut save);
    assert_eq!(
        save.owner["inventory"],
        json!({"crown":3,"apple":1,"soap":4})
    );
    assert!(save.pig.get("inventory").is_none());
    assert_eq!(save.pig["stats"]["jobs"], 8);
    assert_eq!(save.owner["stats"]["jobs"], 8);
    assert_eq!(save.pig["stats"]["plays"], 7);
    assert_eq!(save.pig["traits"]["intel"], 5);
    assert_eq!(save.owner["traits"]["charm"], 4);
    let inventory = save.owner["inventory"].clone();
    legacy::finish(&mut save);
    assert_eq!(save.owner["inventory"], inventory);
}

#[test]
fn v4_v8_v15_imported_saves_can_promote_and_native_alias_normalizes_idempotently() {
    for version in [4, 8, 15] {
        let raw = format!(
            r#"{{"version":{version},"name":"pig","xp":10.75,"hatched":true,"stage":"elder","inventory":{{"crown":1.0}},"traits":{{"intel":20,"charm":20,"strong":20}},"stats":{{"jobs":10}}}}"#
        );
        let mut save = import_legacy(raw.as_bytes()).unwrap();
        assert!(
            crate::life::crown(&mut save, "king", 1).is_ok(),
            "version {version}"
        );
        assert_eq!(save.pig["form"], "king");
        assert_eq!(save.owner["inventory"]["crown"], 0);
        if version < 15 {
            assert_eq!(save.pig["stage"], "middle");
        }
    }
    let imported_v15 = import_legacy(br#"{"version":15,"name":"pig","form":"crown"}"#).unwrap();
    assert_eq!(imported_v15.pig["form"], "king");
    let mut native = NativeSave::empty();
    native.pig["form"] = Value::from("crown");
    native.pig["inventory"] = json!({"crown": 1.9, "soap": 2});
    native.owner["inventory"] = json!({"crown": 0, "apple": 1.9});
    native.pig["stats"] = json!({"jobs": 4.8});
    native.owner["stats"] = json!({"jobs": 2});
    native.normalize_compat();
    let inventory = native.owner["inventory"].clone();
    native.normalize_compat();
    assert_eq!(native.pig["form"], "king");
    assert_eq!(
        native.owner["inventory"],
        json!({"crown":1,"soap":2,"apple":1})
    );
    assert_eq!(native.owner["inventory"], inventory);
    assert_eq!(native.pig["stats"]["jobs"], 4);
    assert_eq!(native.owner["stats"]["jobs"], 4);
    let mut malformed = NativeSave::empty();
    malformed.owner = Value::Null;
    malformed.normalize_compat();
    assert!(matches!(malformed.validate(), Err(SaveError::NotObject)));
}

#[test]
fn pin_defaults_on_for_old_saves_and_preserves_explicit_off() {
    let mut old = serde_json::to_value(NativeSave::empty()).unwrap();
    old.as_object_mut().unwrap().remove("always_on_top");
    let mut save: NativeSave = serde_json::from_value(old).unwrap();
    assert!(save.always_on_top);
    save.always_on_top = false;
    let bytes = serde_json::to_vec(&save).unwrap();
    assert!(
        !serde_json::from_slice::<NativeSave>(&bytes)
            .unwrap()
            .always_on_top
    );
}

#[test]
fn rejects_pre_v4_and_defaults_missing_version_to_v7() {
    assert!(matches!(
        import_legacy(br#"{"version":3}"#),
        Err(SaveError::UnsupportedLegacyVersion(Some(3)))
    ));
    let save = import_legacy(br#"{"name":"pig"}"#).unwrap();
    assert_eq!(save.provenance.legacy_version, Some(7));
}

#[test]
fn v9_converts_xp_and_derives_stage() {
    let save = import_legacy(br#"{"version":8,"hatched":true,"xp":100}"#).unwrap();
    assert_eq!(save.pig["xp"], 946);
    assert_eq!(save.pig["stage"], "piglet");
}

#[test]
fn v10_refunds_retired_medicine_and_seeds_counters() {
    let save =
        import_legacy(br#"{"version":9,"coins":100,"inventory":{"med1":2,"med4":1,"apple":3}}"#)
            .unwrap();
    assert_eq!(save.owner["coins"], 420);
    assert_eq!(save.owner["inventory"]["apple"], 3);
    assert!(save.owner["inventory"].get("med1").is_none());
    assert!(save.owner["inventory"].get("med4").is_none());
    assert_eq!(save.pig["outingStreak"], 0);
    assert_eq!(save.pig["restMinutes"], 0);
}

#[test]
fn v11_folds_courses_into_lessons_and_remaps_study() {
    let save = import_legacy(
        br#"{"version":10,"lessons":{"chinese":1},"courses":{"literacy":2,"mathematics":3,"unknown":4},"activity":{"kind":"study","key":"mathematics","stage":"old"}}"#,
    )
    .unwrap();
    assert_eq!(save.pig["lessons"]["chinese"], 3);
    assert_eq!(save.pig["lessons"]["mathematics"], 3);
    assert!(save.pig.get("courses").is_none());
    assert!(save.legacy_opaque.get("courses").is_none());
    assert_eq!(save.pig["activity"]["key"], "mathematics");
    assert!(save.pig["activity"].get("stage").is_none());
}

#[test]
fn rejects_wrong_types_and_missing_v15_name() {
    let bad_coins = br#"{"version":15,"name":"pig","coins":"500"}"#;
    assert!(matches!(
        import_legacy(bad_coins),
        Err(SaveError::InvalidField { field: "coins", .. })
    ));
    let bad_version = br#"{"version":"15","name":"pig","coins":500}"#;
    assert!(matches!(
        import_legacy(bad_version),
        Err(SaveError::InvalidField {
            field: "version",
            ..
        })
    ));
    let no_name = br#"{"version":15,"coins":500}"#;
    assert!(matches!(
        import_legacy(no_name),
        Err(SaveError::InvalidField { field: "name", .. })
    ));
    let bad_inventory = br#"{"version":15,"name":"pig","coins":500,"inventory":[]}"#;
    assert!(matches!(
        import_legacy(bad_inventory),
        Err(SaveError::InvalidField {
            field: "inventory",
            ..
        })
    ));
}

#[test]
fn rejects_invalid_json() {
    assert!(matches!(
        inspect_legacy(b"{"),
        Err(SaveError::InvalidJson(_))
    ));
}
