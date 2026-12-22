use super::*;
use crate::motion::desktop::Transform;
use crate::motion::pet_snap::HandKind;
fn ms(t: u64) -> Duration {
    Duration::from_millis(t)
}

#[test]
fn two_open_palm_sweeps_then_a_full_pat_even_on_early_release() {
    let mut p = Petting::default();
    p.press(ms(0), true, true);
    p.release(ms(35));
    for (i, frame) in [0, 1, 2, 1, 0, 1].into_iter().enumerate() {
        let pose = p.pose(ms(40 + 80 * i as u64), 1.).unwrap();
        assert_eq!(pose.hand_kind, HandKind::Shoo);
        assert_eq!(pose.frame, frame);
        assert_eq!(pose.body, Transform::default());
        if frame != 1 {
            let direction = frame as f32 - 1.;
            assert!(pose.hand_x * direction > 10.);
            assert!((8.0..=12.).contains(&(pose.degrees * direction)));
        }
    }
    let before = p.pose(WAVE - ms(1), 1.).unwrap();
    let at = p.pose(WAVE, 1.).unwrap();
    assert_eq!(before.hand_kind, HandKind::Shoo);
    assert_eq!(at.hand_kind, HandKind::Pet);
    assert_eq!(at.frame, 0);
    assert!((before.degrees - at.degrees).abs() < 0.5);
    assert!((before.hand_y - at.hand_y).abs() < 0.5);
    assert!(before.hand_x.abs() < 1.);
    assert_eq!(at.body, Transform::default());
    assert!(p.pose(WAVE + ms(120), 1.).unwrap().body.sy < 0.9);
    assert!(p.pose(WAVE + ms(300), 1.).is_none());
}

#[test]
fn clean_or_no_hand_press_immediately_and_only_visible_pests_scatter() {
    for pests in [false, true] {
        let mut p = Petting::default();
        p.press(ms(100), pests, !pests);
        let pose = p.pose(ms(100), 1.).unwrap();
        assert_eq!(pose.hand_kind, HandKind::Pet);
        assert!(pose.body.sy < 0.91);
        assert_eq!(p.pest_pose(ms(440)).is_none(), pests);
    }
}

#[test]
fn scatter_accelerates_then_waits_for_release_and_drifts_home() {
    let mut p = Petting::default();
    p.press(ms(0), true, true);
    let mid = p.pest_pose(ms(170)).unwrap();
    assert_eq!((mid.opacity, mid.outward), (0.5, 0.25));
    assert!(p.pest_pose(ms(340)).is_none());
    assert!(p.pest_pose(ms(10000)).is_none());
    p.release(ms(10000));
    assert!(p.pest_pose(ms(14499)).is_none());
    let returning = p.pest_pose(ms(14800)).unwrap();
    assert_eq!(returning.opacity, 0.5);
    assert!(returning.outward > 0.);
    let home = p.pest_pose(ms(15100)).unwrap();
    assert_eq!((home.outward, home.opacity), (0., 1.));
    p.press(ms(15100), true, true);
    assert_eq!(p.pose(ms(15100), 1.).unwrap().body, Transform::default());
}

#[test]
fn repeat_skips_shoo_extends_clear_and_can_interrupt_return_without_a_jump() {
    let mut p = Petting::default();
    p.press(ms(0), true, true);
    p.release(ms(100));
    p.press(ms(4100), true, true);
    assert!(p.pose(ms(4100), 1.).unwrap().body.sy < 0.91);
    p.release(ms(4200));
    assert!(p.pest_pose(ms(8699)).is_none());
    let opacity = p.pest_pose(ms(8900)).unwrap().opacity;
    p.press(ms(8900), true, true);
    assert_eq!(p.pest_pose(ms(8900)).unwrap().opacity, opacity);
}

#[test]
fn drag_cancels_pat_and_keeps_pests_away_without_building_warmth() {
    let mut p = Petting::default();
    p.press(ms(0), true, true);
    p.cancel();
    p.advance(ms(9000), true);
    p.release(ms(9001));
    assert!(p.pose(ms(9001), 1.).is_none());
    assert!(p.pest_pose(ms(13200)).is_none());
    assert_eq!(p.hearts(ms(9001)).count(), 0);
}

#[test]
fn two_clicks_start_a_light_converging_flurry_then_each_heart_fades() {
    let mut p = Petting::default();
    for start in [0, 300] {
        p.press(ms(start), false, true);
        p.release(ms(start + 50));
        p.advance(ms(start + 50), false);
        assert_eq!(p.hearts(ms(start + 50)).count(), usize::from(start > 0));
    }
    let first = |at| p.hearts(ms(at)).next().unwrap();
    let early = first(650);
    let late = first(1650);
    assert!(early.x.abs() > late.x.abs() && early.y > late.y);
    assert!(early.opacity > 0.95 && late.opacity < 0.2);
    p.advance(ms(1500), false);
    assert!((2..=3).contains(&p.hearts(ms(1500)).count()));
    p.advance(ms(4900), false);
    assert_eq!(p.hearts(ms(4900)).count(), 0);
}

#[test]
fn sustained_petting_ramps_up_then_bubbles_for_about_four_seconds() {
    let mut p = Petting::default();
    p.press(ms(0), true, true);
    for time in (0..=5000).step_by(10) {
        p.advance(ms(time), false);
        let count = p.hearts(ms(time)).count();
        if time < 970 {
            assert_eq!(count, 0);
        }
        assert!(count <= 7);
    }
    p.release(ms(5000));
    for (at, min, max) in [(5000, 6, 7), (7000, 2, 5), (8500, 1, 3), (9500, 0, 0)] {
        p.advance(ms(at), false);
        assert!((min..=max).contains(&p.hearts(ms(at)).count()));
        assert!(p.hearts(ms(at)).all(|h| (11.0..=18.0).contains(&h.size)));
    }
}

#[test]
fn strokes_feed_the_flurry_and_a_later_single_click_stays_quiet() {
    let mut p = Petting::default();
    p.press(ms(0), false, true);
    p.stroke(ms(50));
    p.stroke(ms(300));
    p.advance(ms(600), false);
    assert_eq!(p.heart_headroom(ms(600)), 1.);
    assert_eq!(p.hearts(ms(600)).count(), 1);
    p.release(ms(650));
    p.advance(ms(5200), false);
    p.press(ms(5300), false, true);
    p.release(ms(5340));
    assert_eq!(p.heart_headroom(ms(5400)), 0.);
    assert_eq!(p.hearts(ms(5400)).count(), 0);
}
