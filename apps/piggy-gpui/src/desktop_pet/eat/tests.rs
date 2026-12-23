use super::*;
use crate::desktop_pet::bath_state::ShowState;
use std::sync::OnceLock;

fn meal() -> &'static Meal {
    static MEAL: OnceLock<Meal> = OnceLock::new();
    MEAL.get_or_init(|| {
        Meal::from_glyph(
            image::load_from_memory(include_bytes!("../../../assets/pigs/scene/eat-crumb.png"))
                .unwrap(),
            17,
        )
    })
}

fn stage(scene: u8, bubble: u8) -> (PetLayout, f32) {
    let mut view = PanelView::demo();
    view.hatched = true;
    view.scene_scale = scene;
    view.bubble_scale = bubble;
    (PetLayout::new(&view, 2), sprite_size(&view))
}

fn sample(age: f32) -> Frame {
    let (layout, pig) = stage(250, 50);
    Frame::sample(age, meal(), layout, pig, 0.895, "piglet").unwrap()
}

#[test]
fn acts_join_at_the_hooves_and_end_at_rest() {
    for (age, act) in [
        (0., Act::Set),
        (0.55, Act::Up),
        (1.05, Act::Biu),
        (1.45, Act::Bite),
        (4.25, Act::Wipe),
        (5.20, Act::Down),
        (5.65, Act::Exit),
    ] {
        assert_eq!(cue(age), Some((act, 0.)));
        if age > 0. {
            let a = sample(age - 0.0001).body;
            let b = sample(age).body;
            assert!((a.cx - b.cx).abs() + (a.cy - b.cy).abs() < 0.15);
        }
    }
    assert_eq!(cue(6.25), None);
    assert_eq!(sample(0.).hit(), sample(6.249).hit());
    assert!(sample(6.249).props.is_empty());
    assert!(sample(0.79).body.cy < sample(1.05).body.cy);
    assert!(sample(5.42).body.cy < sample(5.20).body.cy);
    assert!(sample(0.63).hit().3 < sample(0.).hit().3);
    for (t, w) in [(0., 0.), (0.42, 1.26), (0.75, 0.94), (1., 1.)] {
        assert!((pop(t) - w).abs() < 0.001);
    }
}

#[test]
fn four_contacts_kick_up_crumbs_then_a_clean_wipe() {
    let has = |f: &Frame, a| f.props.iter().any(|p| p.art == a);
    assert!(has(&sample(1.21), Art::Biu));
    for (i, at) in meal().times.iter().enumerate() {
        let before = sample(at - 0.01);
        assert!(has(&before, Art::Food(i)));
        let f = sample(at + 0.05);
        assert!(!has(&f, Art::Food(i)));
        assert_eq!(f.targets()[2].is_some(), i != 3);
        let crumbs = f
            .props
            .iter()
            .filter(|p| matches!(p.art, Art::Star | Art::Crumb))
            .count();
        assert!((2..=4).contains(&crumbs));
        assert!(f.body.cx < sample(at + 0.25).body.cx);
        assert!(f.targets()[3].is_none());
    }
    let f = sample(4.7);
    assert!(f.targets()[2].is_none());
    let (x, y, w, h) = f.targets()[3].unwrap();
    let (_, _, pw, ph) = f.hit();
    assert!((x..=x + w).contains(&(f.body.cx - pw * 0.26)));
    assert!((y..=y + h).contains(&(f.body.cy + ph * 0.095)));
    assert_eq!(sample(5.45).targets().iter().flatten().count(), 2);
}

#[test]
fn quiet_zero_motion_replays_and_switches_in_both_directions() {
    let mut panel = PiggyPanel::new();
    panel.view.quiet = true;
    panel.view.anim_intensity = 0;
    let mut state = ShowState::default();
    let mut last = 0;
    for kind in ["fed", "fed", "bathed", "fed", "played", "fed"] {
        panel.react_to_care(kind, Some("🍉"));
        let event = panel.desktop_feedback.as_ref().unwrap();
        state.advance(&panel.view, false, Some(event), event.started);
        assert_eq!(state.play_sample().is_some(), kind == "played");
        assert_eq!(state.bath_age().is_some(), kind == "bathed");
        assert_eq!(state.meal().is_some(), kind == "fed");
        if let Some((seed, age)) = state.meal() {
            assert_eq!(event.food.as_deref(), Some("🍉"));
            assert_ne!(last, seed);
            last = seed;
            assert_eq!(age, 0.);
            state.advance(
                &panel.view,
                false,
                None,
                event.started + Duration::from_secs(5),
            );
            assert_eq!(state.meal(), Some((seed, 5.)));
        }
    }
    let end = panel.desktop_feedback.as_ref().unwrap().started + DURATION;
    state.advance(&panel.view, false, None, end);
    assert!(state.motion().is_none());
}

#[test]
fn death_box_and_appearance_changes_dismiss_every_prop() {
    let mut panel = PiggyPanel::new();
    panel.view.quiet = true;
    panel.react_to_care("fed", None);
    let e = panel.desktop_feedback.as_ref().unwrap();
    for cause in [
        "death", "grave", "box", "form", "body", "skin", "dress", "outfit",
    ] {
        let mut state = ShowState::default();
        let mut view = PanelView::demo();
        state.advance(&view, false, Some(e), e.started);
        assert!(state.meal().is_some());
        match cause {
            "death" => view.dead = true,
            "box" => view.hatched = false,
            "form" => view.form.push('!'),
            "body" => view.body_class.push('!'),
            "skin" => view.current_skin.push('!'),
            "dress" => view.worn.push("hat".into()),
            "outfit" => view.wardrobe.active = !view.wardrobe.active,
            _ => {}
        }
        state.advance(
            &view,
            cause == "grave",
            None,
            e.started + Duration::from_secs(2),
        );
        state.advance(&panel.view, false, None, e.started + Duration::from_secs(3));
        assert!(state.motion().is_none(), "{cause}");
    }
}

#[test]
fn all_scales_and_edge_baselines_fit_the_host_without_visitors() {
    for scene in 50..=250 {
        for bubble in [50, 100, 250] {
            let (stage, pig) = stage(scene, bubble);
            for (baseline, bottom) in [(pig, 0.88), (stage.baseline, 0.895), (stage.height, 1.)] {
                let layout = PetLayout { baseline, ..stage };
                for ms in (0..6250).step_by(17) {
                    let f = Frame::sample(ms as f32 * 0.001, meal(), layout, pig, bottom, "piglet")
                        .unwrap();
                    for (x, y, w, h) in [f.hit(), f.shadow.rect]
                        .into_iter()
                        .chain(f.props.iter().map(|p| p.bounds()))
                    {
                        assert!(
                            x >= 0.
                                && y >= 0.
                                && x + w <= layout.host_width
                                && y + h <= layout.height,
                            "{scene}/{bubble} {baseline} {ms} {x} {y} {w} {h}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn alpha_shapes_track_all_layers_at_fractional_dpi() {
    for scale in [1., 1.25, 2.] {
        for age in [0.2, 0.77, 1.24, 1.81, 2.53, 3.26, 3.91, 4.8, 5.4, 6.1] {
            let f = sample(age);
            assert_eq!(f.shapes(meal(), scale).count(), f.props.len());
            for (shape, prop) in f.shapes(meal(), scale).zip(&f.props) {
                let rows = shape.project(scale);
                assert!(!rows.is_empty());
                let (x, y, w, h) = prop.bounds();
                for r in rows {
                    assert!(r.x as f32 >= x * scale - 1.1 && r.y as f32 >= y * scale - 1.1);
                    assert!(r.x as f32 + r.width as f32 <= (x + w) * scale + 1.1);
                    assert!(r.y as f32 + r.height as f32 <= (y + h) * scale + 1.1);
                }
            }
        }
    }
}

#[test]
fn every_cut_reaches_the_muzzle_and_releases_crumbs_there() {
    let (layout, pig) = stage(250, 50);
    for form in ["piglet", "fat", "round", "king", "devil"] {
        let mask = SkinMask::from_image(
            image::load_from_memory(skin_art::asset_bytes(&format!("{form}/idle")).unwrap())
                .unwrap(),
            256,
        );
        let frame = |t| Frame::sample(t, meal(), layout, pig, mask.bottom / 256., form).unwrap();
        for (i, &at) in meal().times.iter().enumerate() {
            let f = frame(at - 0.0001);
            let food = f.props.iter().find(|p| p.art == Art::Food(i)).unwrap();
            let (x, y) = food.anchor(meal().contacts[i]);
            let (mx, my) = f.body.anchor(muzzle(form));
            assert!(((x - mx).hypot(y - my)) < 0.065 * pig, "{form}, bite {i}");
            let impact = frame(at);
            let crumb = impact.props.iter().find(|p| p.art == Art::Crumb).unwrap();
            assert!((x - crumb.cx).hypot(y - crumb.cy) < 0.25);
        }
        let wipe = frame(4.71);
        let (mx, my) = wipe.body.anchor(muzzle(form));
        let (x, y, w, h) = wipe.targets()[3].unwrap();
        assert!((x..=x + w).contains(&mx) && (y..=y + h).contains(&my));
    }
}

#[test]
fn all_bases_and_classic_layers_keep_their_own_foot_and_dress_bounds() {
    let (layout, pig) = stage(100, 100);
    let check = |img| {
        let mask = SkinMask::from_image(img, 256);
        let f = Frame::sample(1.45, meal(), layout, pig, mask.bottom / 256., "piglet").unwrap();
        let (_, y, _, h) = f.dress_bounds(&mask);
        let (_, top, _, height) = f.targets()[1].unwrap();
        assert!((y + h - (top + height * 0.19)).abs() < 0.01);
    };
    for (_, bytes) in play_state::BASES {
        check(image::load_from_memory(bytes).unwrap());
    }
    for skin in [
        "mint",
        "chef",
        "astronaut",
        "angel",
        "detective",
        "pirate",
        "wizard",
    ] {
        let slots = piggy_core::wardrobe::classic_slots(skin).unwrap();
        for blink in [false, true] {
            let data = crate::pages::skins::composer()
                .compose(crate::pages::skins::catalog(), &slots, blink)
                .unwrap();
            check(image::load_from_memory(&data).unwrap());
        }
    }
}

#[test]
fn every_committed_bag_food_passes_its_actual_glyph_even_at_full_satiety() {
    let mut panel = PiggyPanel::new();
    panel.view.quiet = true;
    panel.view.anim_intensity = 0;
    let mut count = 0;
    for item in piggy_core::items::ITEMS
        .iter()
        .filter(|item| item.kind == ItemKind::Food)
    {
        panel.desktop_feedback = None;
        panel.apply_change(PendingChange::Bag {
            item,
            satiety: 100,
            happiness: panel.view.happiness,
            cleanliness: panel.view.cleanliness,
            inventory: Vec::new(),
        });
        let event = panel.desktop_feedback.as_ref().unwrap();
        assert_eq!(event.effect, Some(sound::Effect::Feed));
        assert_eq!(event.food.as_deref(), Some(item.emoji));
        assert!(!item.emoji.is_empty());
        count += 1;
    }
    assert!(count > 0);
}
