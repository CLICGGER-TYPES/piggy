use super::*;

use super::*;

#[test]
fn trip_and_souvenir_tables_match_the_old_data() {
    assert_eq!(TRIPS.len(), 15);
    assert_eq!(
        TRIPS.iter().map(|trip| trip.souvenirs.len()).sum::<usize>(),
        52
    );
    assert_eq!(TRIPS[0].souvenirs[0].key, "ginkgo");
    assert_eq!(TRIPS[0].souvenirs[0].price, 30);
    assert!(souvenir_by_key("shell").is_some());
}

#[test]
fn picks_are_from_the_trip_catalog() {
    for seed in 0..20 {
        let pick = pick_souvenir(&TRIPS[0], seed);
        assert!(TRIPS[0].souvenirs.iter().any(|entry| entry.key == pick.key));
    }
}

#[test]
fn recall_refund_is_proportional_to_unused_time() {
    let activity = TripActivity::start(&TRIPS[0], 0, 100);
    assert_eq!(
        activity.recall_refund(0),
        TripRefund {
            coins: 15,
            happiness: 5,
            satiety: 3
        }
    );
    assert_eq!(
        activity.recall_refund(50_000),
        TripRefund {
            coins: 8,
            happiness: 3,
            satiety: 2
        }
    );
    assert_eq!(activity.recall_refund(99_000), TripRefund::default());
    assert_eq!(activity.recall_refund(100_000), TripRefund::default());
    assert_eq!(activity.recall_refund(120_000), TripRefund::default());
}

#[test]
fn trip_activity_round_trips_and_accepts_old_saves() {
    let activity = TripActivity::start(&TRIPS[0], 1_000, 4);
    assert_eq!(activity.ends_at, 5_000);
    assert_eq!(activity.seconds_left(3_000), 2);
    assert!(!activity.is_due(4_999));
    assert!(activity.is_due(5_000));
    assert_eq!(
        TripActivity::from_value(&activity.to_value()),
        Some(activity)
    );

    let legacy = json!({"kind": "trip", "key": "park", "startedAt": 0});
    let parsed = TripActivity::from_value(&legacy).unwrap();
    assert_eq!(parsed.label, "公园");
    assert_eq!(parsed.ends_at, 15 * 60_000);
    assert!(TripActivity::from_value(&json!({"kind": "work"})).is_none());
    assert!(TripActivity::from_value(&json!({})).is_none());
    assert!(
        TripActivity::from_value(&json!({"kind": "trip", "key": "unknown", "endsAt": 1})).is_none()
    );
}
