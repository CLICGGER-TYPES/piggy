use super::*;

fn save_with_activity(activity: Value) -> NativeSave {
    let mut save = NativeSave::empty();
    save.pig = json!({
        "activity": activity,
        "xp": 100,
        "lessons": {},
        "interests": {},
        "traits": {},
        "satiety": 50,
        "happiness": 50,
        "cleanliness": 50,
    });
    save.owner = json!({"coins": 100, "souvenirs": [], "dex": {}});
    save
}

#[test]
fn due_study_awards_lesson_and_graduation_xp_once() {
    let mut regular = save_with_activity(json!({
        "kind": "study", "key": "chinese", "stage": "primary", "endsAt": 10
    }));
    settle_due_activity(&mut regular, 10);
    assert_eq!(regular.pig["xp"], 140);
    settle_due_activity(&mut regular, 20);
    assert_eq!(regular.pig["xp"], 140);

    let mut graduation = save_with_activity(json!({
        "kind": "study", "key": "chinese", "stage": "primary", "endsAt": 10
    }));
    graduation.pig["lessons"]["chinese"] = json!(8);
    settle_due_activity(&mut graduation, 10);
    assert_eq!(graduation.pig["xp"], 640);
}

#[test]
fn due_interest_work_and_trip_award_xp_from_their_activity() {
    let mut interest = save_with_activity(json!({
        "kind": "interest", "key": "photography", "endsAt": 10
    }));
    settle_due_activity(&mut interest, 10);
    assert_eq!(interest.pig["xp"], 140);

    let mut work = save_with_activity(json!({
        "kind": "work", "key": "bricks", "endsAt": 10, "share": 0.5
    }));
    let job_minutes = JOBS.iter().find(|job| job.key == "bricks").unwrap().minutes;
    settle_due_activity(&mut work, 10);
    assert_eq!(
        work.pig["xp"],
        100 + (job_minutes as f64 * 0.5 / 60.0 * 25.0).round() as i64
    );

    let trip_minutes = trip_by_key("park").unwrap().minutes;
    let mut trip = save_with_activity(json!({"kind": "trip", "key": "park", "endsAt": 10}));
    settle_due_activity(&mut trip, 10);
    assert_eq!(
        trip.pig["xp"],
        100 + (trip_minutes as f64 / 60.0 * 25.0).round() as i64
    );
}
