use super::*;
use crate::life;

const START: i64 = 1_800_000_000_000;
const HOUR: i64 = 3_600_000;

fn resident() -> NativeSave {
    let mut save = NativeSave::empty();
    save.pig = json!({
        "hatched": true, "xp": 0, "ageMs":0, "health":5, "lastSeenAt":START,
        "satiety":90, "happiness":90, "cleanliness":90, "timeScale":1,
    });
    save.owner = json!({"inventory":{}, "coins":13});
    save
}

#[test]
fn offline_hours_use_stock_as_thresholds_cross_and_reload_once() {
    let mut save = resident();
    save.pig["satiety"] = json!(30);
    save.pig["cleanliness"] = json!(40);
    save.pig["happiness"] = json!(10);
    save.owner["inventory"] = json!({"apple":8,"soap":2,"watergun":3,"banlangen":2});
    save.pig["illness"] = json!({"chain":0,"stage":1,"progressMs":0,"since":START});
    save.pig["health"] = json!(4);
    let end = START + 8 * HOUR;
    let report = settle_offline(&mut save, end);
    assert!(report.care_summary.contains("苹果"));
    assert!(report.care_summary.contains("香皂"));
    assert!(report.care_summary.contains("水枪"));
    assert_eq!(
        save.owner["inventory"],
        json!({"apple":6,"soap":1,"watergun":2,"banlangen":2})
    );
    assert_eq!(save.pig["illness"]["progressMs"], 8 * HOUR);
    assert_eq!(save.pig["health"], 4);
    assert!(save.pig["satiety"].as_i64().unwrap() > 25);
    assert!(save.pig["cleanliness"].as_i64().unwrap() > 35);
    assert!(save.pig["happiness"].as_i64().unwrap() > 35);
    assert!(save.pig["memories"].to_string().contains("苹果"));
    assert_eq!(save.owner["coins"], 13);
    let mut restored: NativeSave =
        serde_json::from_slice(&serde_json::to_vec(&save).unwrap()).unwrap();
    assert!(!settle_offline(&mut restored, end).changed);
    assert!(!settle_offline(&mut restored, START).changed);
    assert_eq!(restored, save);
}

#[test]
fn empty_bag_and_free_toy_cannot_supply_offline_care() {
    let mut save = resident();
    save.owner["inventory"] = json!({"ball":1, "apple":0});
    save.pig["satiety"] = json!(26);
    save.pig["happiness"] = json!(35);
    let report = settle_offline(&mut save, START + 3 * HOUR);
    assert_eq!(save.pig["satiety"], 12);
    assert_eq!(save.pig["happiness"], 28);
    assert_eq!(save.owner["inventory"], json!({"ball":1,"apple":0}));
    assert!(report.care_summary.contains("没吃的"));
    assert_eq!(save.owner["coins"], 13);
}

#[test]
fn offline_gap_and_item_price_gain_boundaries() {
    let mut save = resident();
    save.pig["satiety"] = json!(0);
    save.owner["inventory"] = json!({"apple":5,"bread":3,"cake":2});
    let mut short = save.clone();
    settle_offline(&mut short, START + 30_000);
    assert_eq!(short.owner, save.owner);
    settle_offline(&mut save, START + 30_001);
    assert_eq!(
        save.owner["inventory"],
        json!({"apple":5,"bread":2,"cake":2})
    );
    assert_eq!(save.pig["satiety"], 32);
    save.pig["satiety"] = json!(25);
    settle_offline(&mut save, START + 2 * 60_000);
    assert_eq!(save.owner["inventory"]["apple"], 4);
    save.pig["satiety"] = json!(0);
    save.owner["inventory"] = json!({"apple":1});
    settle_offline(&mut save, START + 3 * 60_000);
    assert_eq!(save.owner["inventory"], json!({}));
    assert_eq!(save.pig["satiety"], 22);
}

#[test]
fn short_online_ticks_keep_fractions_and_do_not_replay_saves() {
    let mut save = resident();
    for i in 1..=480 {
        let at = START + i * 15_000;
        settle_online(&mut save, at);
        assert_eq!(save.pig["settledUpTo"], at);
        assert_eq!(save.pig["lastSeenAt"], at);
        if i == 100 {
            // An interaction saved between two clock pulses.
            save.pig["lastSeenAt"] = json!(at + 9000);
            save.pig["xp"] = json!(save.pig["xp"].as_i64().unwrap() + 1);
        }
    }
    assert_eq!(save.pig["xp"], 201);
    assert_eq!(save.pig["satiety"], 80);
    assert_eq!(save.pig["happiness"], 85);
    assert_eq!(save.pig["cleanliness"], 83);
    assert_eq!(save.pig["ageMs"], 2 * HOUR);
    let before = save.clone();
    assert!(!settle_offline(&mut save, START + 2 * HOUR).changed);
    assert_eq!(save, before);
}

#[test]
fn delayed_online_tick_preserves_stock_and_uses_health_factor() {
    let mut save = resident();
    save.pig["satiety"] = json!(20);
    save.pig["happiness"] = json!(40);
    save.pig["health"] = json!(3);
    save.pig["illness"] = json!({"chain":0,"stage":2,"progressMs":0,"since":START});
    save.owner["inventory"] = json!({"apple":2});
    let result = settle_online(&mut save, START + HOUR);
    assert_eq!(result.xp_gained, 34); // 100 × 0.7 × 0.7 × 0.70
    assert_eq!(save.owner["inventory"]["apple"], 2);
    assert_eq!(save.pig["satiety"], 15);
    assert!(result.care_summary.is_empty());
}

#[test]
fn away_decay_stops_at_return_and_floor_does_not_raise_low_bars() {
    let mut save = resident();
    save.pig["activity"] =
        json!({"kind":"trip","key":crate::travel::TRIPS[0].key,"endsAt":START+HOUR});
    save.pig["cleanliness"] = json!(10);
    let report = settle_online(&mut save, START + 2 * HOUR);
    assert!(report.trip.is_some());
    assert!(save.pig["activity"].is_null());
    assert_eq!(report.satiety_lost, 12);
    assert_eq!(report.cleanliness_lost, 4);
    assert_eq!(save.pig["cleanliness"], 6);
}

#[test]
fn boxes_dead_residents_and_new_birth_do_not_inherit_elapsed_time() {
    let mut save = resident();
    save.pig["hatched"] = json!(false);
    save.pig["xpRemainder"] = json!(359_999_999);
    assert!(!settle_offline(&mut save, START + HOUR).changed);
    life::hatch(&mut save, START + HOUR).unwrap();
    settle_online(&mut save, START + HOUR + 1000);
    assert_eq!(save.pig["xp"], 0);
    assert_eq!(save.pig["ageMs"], 1000);
    life::die(&mut save, "test", START + HOUR + 1000);
    let before = save.clone();
    assert!(!settle_offline(&mut save, START + HOUR * 6).changed);
    assert_eq!(save, before);
}

#[test]
fn long_absence_is_bounded_and_never_replays_rewards() {
    let mut save = resident();
    let end = START + HOUR * 24 * 450;
    let report = settle_offline(&mut save, end);
    assert!(life::dead(&save));
    assert!(report.xp_gained <= 10 * 24 * 100);
    assert_eq!(save.owner["coins"], 13);
    let after = save.clone();
    assert!(!settle_offline(&mut save, end).changed);
    assert_eq!(save, after);
}
