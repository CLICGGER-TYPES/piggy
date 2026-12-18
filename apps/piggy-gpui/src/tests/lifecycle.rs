use crate::*;

#[test]
fn online_clock_checkpoint_survives_restart_without_replaying_elapsed_time() {
    let start = 1_800_000_000_000_i64;
    let now = start + 15 * 60_000;
    let dir = tempfile::tempdir().unwrap();
    let store = SaveStore::new(dir.path());
    let mut save = NativeSave::empty();
    save.pig["name"] = "小猪".into();
    save.pig["hatched"] = true.into();
    save.pig["dead"] = false.into();
    save.pig["bornAt"] = start.into();
    save.pig["lastSeenAt"] = start.into();
    save.pig["settledUpTo"] = start.into();
    save.pig["satiety"] = 80.into();
    save.pig["happiness"] = 80.into();
    save.pig["cleanliness"] = 80.into();
    save.pig["timeScale"] = 1.into();
    let day = local_day_key(now);

    // No window or panel exists during either stretch. Recreate only the
    // view at the midpoint, just as a user checking in would do.
    for tick in 1..=60 {
        let at = start + tick * 15_000;
        let report =
            panel::life_actions::advance_online_candidate(&mut save, at - 15_000, at, &day);
        assert_eq!(report.elapsed_ms, 15_000);
        if tick == 30 {
            let opened = PanelView::from_native(&save);
            assert_eq!(opened.xp, 12);
            assert_eq!(opened.satiety, 79);
        }
    }
    assert_eq!(save.owner["daily"]["online"]["onlineMs"], 900_000);
    assert_eq!(save.pig["settledUpTo"], now);
    let view_after_tick = PanelView::from_native(&save);
    assert_eq!(view_after_tick.xp, 25);
    assert_eq!(view_after_tick.cleanliness, 79);
    assert_eq!(view_after_tick.satiety, 79);
    store.write_native(&save).unwrap();

    // Simulate closing and reopening the application from the saved snapshot.
    let mut reopened = store.read_native().unwrap().unwrap();
    let reopened_view = PanelView::from_native(&reopened);
    assert_eq!(reopened_view.satiety, view_after_tick.satiety);
    assert_eq!(reopened_view.cleanliness, view_after_tick.cleanliness);
    assert_eq!(reopened_view.xp, view_after_tick.xp);
    let before_second_tick = reopened.clone();
    let second = settle_offline_with_fishing(&mut reopened, now, false);
    assert_eq!(second.elapsed_ms, 0);
    assert_eq!(reopened, before_second_tick);
}

#[test]
fn petting_improves_next_ticks_without_a_flat_xp_bonus() {
    let dir = tempfile::tempdir().unwrap();
    let mut panel = PiggyPanel::new();
    let mut save = NativeSave::empty();
    let now = 1_800_000_000_000i64;
    save.pig = serde_json::json!({"hatched":true,"satiety":95,"happiness":65,"cleanliness":95,
        "lastSeenAt":now,"settledUpTo":now,"decayRemainder":[0,0,0],"xp":50,"timeScale":1});
    panel.store = Some(SaveStore::new(dir.path()));
    panel.view = PanelView::from_native(&save);
    panel.save = Some(save);
    let _ = panel.pet_from_scene();
    let mut next = panel
        .store
        .as_ref()
        .unwrap()
        .read_native()
        .unwrap()
        .unwrap();
    assert_eq!(next.pig["xp"], 50);
    assert_eq!(next.pig["happiness"], 75);
    let from = next.pig["settledUpTo"].as_i64().unwrap();
    let report = settle_online(&mut next, from + 3_600_000);
    assert_eq!(report.xp_gained, 100);
    assert_eq!(PanelView::from_native(&next).xp, 150);
}
