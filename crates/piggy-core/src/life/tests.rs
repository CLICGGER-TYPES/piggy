use super::*;

#[test]
fn unique_dex_acquisition_is_idempotent_and_keeps_metadata() {
    let mut s = save();
    s.owner["dex"]["skins"]["chef"] = json!({
        "firstAt": 123,
        "count": 9,
        "unlocked": true,
        "migrationTag": {"source": "legacy"}
    });
    record_dex_once(&mut s, "skins", "chef", 456);
    record_dex_once(&mut s, "skins", "chef", 789);
    record_dex_once(&mut s, "skins", "mint", 900);

    assert_eq!(s.owner["dex"]["skins"]["chef"]["firstAt"], 123);
    assert_eq!(s.owner["dex"]["skins"]["chef"]["count"], 1);
    assert!(
        s.owner["dex"]["skins"]["chef"]["unlocked"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(
        s.owner["dex"]["skins"]["chef"]["migrationTag"]["source"],
        "legacy"
    );
    assert_eq!(s.owner["dex"]["skins"]["mint"]["firstAt"], 900);
    assert_eq!(s.owner["dex"]["skins"]["mint"]["count"], 1);

    record_dex(&mut s, "items", "apple", 1);
    record_dex(&mut s, "items", "apple", 2);
    assert_eq!(s.owner["dex"]["items"]["apple"]["count"], 2);
}

fn save() -> NativeSave {
    let mut save = NativeSave::empty();
    save.owner = json!({"coins": 1000, "inventory": {"apple": 1}, "daily": {}});
    save.pig = json!({
        "name": "团子", "hatched": true, "dead": false, "health": 5,
        "satiety": 80, "happiness": 80, "cleanliness": 80,
        "stage": "piglet", "personality": "peppy",
        "catchphrase": "嘿嘿", "motto": "今天也要元气满满！",
        "traits": {"intel": 20, "charm": 20, "strong": 20},
        "stats": {"jobs": 10}, "memories": []
    });
    save
}

#[test]
fn migrate_keeps_old_values_and_adds_b1_fields() {
    let mut s = save();
    s.pig["memories"] = json!(["a", "b"]);
    migrate(&mut s);
    assert_eq!(s.pig["memories"], json!(["a", "b"]));
    assert_eq!(s.pig["dialogue"]["ownerName"], "主人");
    assert_eq!(s.owner["daily"]["signIn"]["cycle7"], true);
    assert_eq!(s.pig["profileEdits"], 1);

    let mut dead = save();
    dead.pig["dead"] = json!(true);
    dead.pig["stage"] = json!("young");
    migrate(&mut dead);
    assert_eq!(dead.pig["stage"], "young");
    assert_eq!(dead.pig["health"], 0);
}

#[test]
fn owner_name_and_profile_edit_are_bounded() {
    let mut s = save();
    assert_eq!(set_owner_name(&mut s, "  大爹  ").unwrap(), "大爹");
    assert!(
        set_owner_name(&mut s, "123456789012345")
            .unwrap()
            .chars()
            .count()
            == 12
    );
    assert_eq!(
        edit_profile(
            &mut s,
            ProfileEdit {
                personality: Some("lazy"),
                month: Some(2),
                day: Some(29)
            }
        )
        .unwrap(),
        ()
    );
    assert_eq!(s.pig["personality"], "lazy");
    assert_eq!(s.pig["birthday"], json!({"month": 2, "day": 29}));
    assert_eq!(
        edit_profile(
            &mut s,
            ProfileEdit {
                personality: None,
                month: Some(2),
                day: Some(30)
            }
        ),
        Err(LifeError::BadDate)
    );
}

#[test]
fn remember_caps_to_eight_entries() {
    let mut s = save();
    for i in 0..10 {
        remember(&mut s, &format!("m{i}"), 0).unwrap();
    }
    let memories = memories(&s);
    assert_eq!(memories.len(), MEMORY_LIMIT);
    assert!(memories[0].ends_with("m2"));
    assert!(memories[7].ends_with("m9"));
}

#[test]
fn sign_in_advances_and_refuses_twice() {
    let mut s = save();
    let msg = sign_in(&mut s, "2026-12-08").unwrap();
    assert!(msg.contains("第 1 天"));
    assert_eq!(s.owner["coins"], 1000);
    assert_eq!(s.owner["inventory"]["apple"], 4);
    assert_eq!(s.owner["inventory"]["soap"], 2);
    assert_eq!(sign_in(&mut s, "2026-12-08"), Err(LifeError::Signed));
    sign_in(&mut s, "2026-12-09").unwrap();
    assert_eq!(s.owner["coins"], 1100);
    assert_eq!(daily_view(&s, "2026-12-09").day, 3);
}

#[test]
fn online_gift_accrues_and_opens() {
    let mut s = save();
    let mut last = 1_000_000;
    for _ in 0..120 {
        record_online(&mut s, last, last + 30_000, "2026-12-08");
        last += 30_000;
    }
    assert_eq!(daily_view(&s, "2026-12-08").unclaimed, 1);
    assert!(open_gift(&mut s, 0.0).unwrap().starts_with("在线礼包："));
    assert_eq!(daily_view(&s, "2026-12-08").unclaimed, 0);
    assert_eq!(open_gift(&mut s, 0.0), Err(LifeError::NoGift));
}

#[test]
fn online_gifts_claim_entire_batch_once_and_merge_items() {
    let mut s = save();
    s.owner["daily"]["online"] = json!({"unclaimed": 3, "claimed": 4});
    let mut rolls = [0.0, 0.70, 0.10].into_iter();
    let receipt = open_gifts(&mut s, || rolls.next().unwrap()).unwrap();
    let apple = item_by_key("apple").unwrap().label;
    assert_eq!(
        receipt,
        format!("一次性领取了 3 份在线礼包：🪙 30 + {apple} ×2")
    );
    assert_eq!(s.owner["coins"], 1030);
    assert_eq!(s.owner["inventory"]["apple"], 3);
    assert_eq!(s.owner["daily"]["online"]["unclaimed"], 0);
    assert_eq!(s.owner["daily"]["online"]["claimed"], 7);
    let after = s.owner.clone();
    assert_eq!(
        open_gifts(&mut s, || panic!("already claimed")),
        Err(LifeError::NoGift)
    );
    assert_eq!(s.owner, after);
}

#[test]
fn online_gift_coins_are_summed_in_the_receipt() {
    let mut s = save();
    s.owner["daily"]["online"] = json!({"unclaimed": 3});
    let mut rolls = [0.70, 0.8, 0.45].into_iter();
    let receipt = open_gifts(&mut s, || rolls.next().unwrap()).unwrap();
    assert!(receipt.contains("🪙 110"));
    assert_eq!(s.owner["coins"], 1110);
    assert_eq!(s.owner["inventory"]["soap"], 1);
    assert_eq!(s.owner["daily"]["online"]["claimed"], 3);
}

#[test]
fn hatch_and_adopt_round_trip() {
    let mut s = save();
    s.pig["hatched"] = json!(false);
    s.pig["stage"] = json!("box");
    hatch(&mut s, 10).unwrap();
    assert!(hatched(&s));
    s.pig["dead"] = json!(true);
    s.pig["stage"] = json!("grave");
    assert!(adopt(&mut s, 20).is_ok());
    assert!(!hatched(&s));
    assert_eq!(s.pig["stage"], "box");
    assert_eq!(s.pig["traits"]["intel"], 20);
}

#[test]
fn illness_progresses_to_death_and_revive() {
    let mut s = save();
    s.pig["stage"] = json!("young");
    catch_illness(&mut s, 0, 100).unwrap();
    assert_eq!(s.pig["health"], 4);
    advance_illness(&mut s, STAGE_MS[0], false, 0.99, 200);
    assert_eq!(current_illness(&s).unwrap().stage, 2);
    advance_illness(&mut s, STAGE_MS[1], false, 0.99, 300);
    advance_illness(&mut s, STAGE_MS[2], false, 0.99, 400);
    advance_illness(&mut s, STAGE_MS[3], false, 0.99, 500);
    assert!(dead(&s));
    s.owner["inventory"]["soul"] = json!(1);
    revive(&mut s, 600).unwrap();
    assert!(!dead(&s));
    assert_eq!(s.pig["health"], 5);
    assert_eq!(s.pig["stage"], "young");
}

#[test]
fn medicine_and_doctor_heal() {
    let mut s = save();
    catch_illness(&mut s, 0, 100).unwrap();
    assert_eq!(medicate(&mut s, "banlangen", 200).unwrap(), "板蓝根");
    assert!(current_illness(&s).is_none());
    catch_illness(&mut s, 1, 300).unwrap();
    let fee = doctor_fee(&s).unwrap();
    let before = s.owner["coins"].as_i64().unwrap();
    assert_eq!(see_doctor(&mut s, 400).unwrap(), fee);
    assert_eq!(s.owner["coins"], before - fee);
    assert!(current_illness(&s).is_none());
}

#[test]
fn birthday_cake_is_visual_and_once_per_day() {
    let mut s = save();
    s.pig["birthday"] = json!({"month": 12, "day": 8});
    assert!(birthday_today(&s, 12, 8));
    assert!(!birthday_today(&s, 12, 9));
    assert!(!cake_taken(&s, "2026-12-08"));
    take_cake(&mut s, "2026-12-08").unwrap();
    assert!(cake_taken(&s, "2026-12-08"));
    assert_eq!(take_cake(&mut s, "2026-12-08"), Err(LifeError::Empty));
    assert_eq!(s.owner["coins"], 1000);
    take_cake(&mut s, "2026-12-09").unwrap();
}

#[test]
fn crown_requires_item_and_requirements() {
    let mut s = save();
    s.owner["inventory"]["contract"] = json!(1);
    assert_eq!(crown(&mut s, "king", 5), Err(LifeError::Empty));
    s.pig["stage"] = json!("middle");
    s.owner["inventory"]["crown"] = json!(1);
    assert!(crown(&mut s, "king", 10).is_ok());
    assert_eq!(s.pig["form"], "king");
    assert_eq!(s.owner["inventory"]["crown"], 0);
    s.owner["inventory"]["crown"] = json!(1);
    assert_eq!(crown(&mut s, "king", 15), Err(LifeError::AlreadyForm));
    s.pig["traits"]["intel"] = json!(0);
    s.owner["inventory"]["crown"] = json!(1);
    assert_eq!(
        crown(&mut s, "devil", 20),
        Err(LifeError::RequirementsNotMet)
    );

    let mut d = save();
    d.pig["stage"] = json!("middle");
    d.pig["stats"]["plays"] = json!(20);
    d.owner["inventory"]["contract"] = json!(1);
    assert!(crown(&mut d, "devil", 30).is_ok());
    assert_eq!(d.pig["form"], "devil");
    assert_eq!(d.owner["inventory"]["contract"], 0);
}

#[test]
fn mirrored_progress_reads_max_then_writes_both_sides_without_resurrection() {
    let mut save = save();
    save.pig["stats"]["jobs"] = json!(8);
    save.owner["stats"]["jobs"] = json!(5);
    bump_stat(&mut save, "jobs", -3);
    assert_eq!(stat_count(&save, "jobs"), 5);
    assert_eq!(save.pig["stats"]["jobs"], 5);
    assert_eq!(save.owner["stats"]["jobs"], 5);

    save.pig["traits"]["intel"] = json!(7);
    save.owner["traits"]["intel"] = json!(3);
    bump_trait(&mut save, "intel", -2);
    assert_eq!(trait_count(&save, "intel"), 5);
    assert_eq!(save.pig["traits"]["intel"], 5);
    assert_eq!(save.owner["traits"]["intel"], 5);
    bump_trait(&mut save, "intel", 1);
    assert_eq!(trait_count(&save, "intel"), 6);
    assert_eq!(save.pig["traits"]["intel"], 6);
    assert_eq!(save.owner["traits"]["intel"], 6);
}

#[test]
fn form_missing_requirements_reports_only_actual_gaps_and_level_40_is_adult() {
    let mut save = save();
    let king = form_info("king").unwrap();
    save.pig["stage"] = json!("middle");
    save.pig["traits"]["intel"] = json!(18);
    save.pig["stats"]["jobs"] = json!(8);
    save.owner["stats"]["jobs"] = json!(8);
    assert_eq!(
        form_missing_requirements(&save, king),
        vec!["智力还差 2点".to_string(), "打工还差 2次".to_string()]
    );
    save.pig["stage"] = json!("piglet");
    save.pig["xp"] = json!(crate::growth::xp_for_level(40) as f64 + 0.9);
    save.pig["traits"]["intel"] = json!(20);
    save.pig["stats"]["jobs"] = json!(10);
    assert!(form_missing_requirements(&save, king).is_empty());
}
