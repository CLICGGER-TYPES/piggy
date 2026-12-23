//! Keep the guest independent of installed wardrobe packs and the active outfit.
use super::*;
use piggy_core::wardrobe::WardrobeSlot::Base;

macro_rules! guest {
    ($id:literal) => {
        (
            $id,
            include_bytes!(concat!(
                "../../../../assets/wardrobe/base/",
                $id,
                "-idle.png"
            )),
        )
    };
}

pub(super) const BASES: [(&str, &[u8]); 18] = [
    guest!("butter"),
    guest!("calico"),
    guest!("charcoal"),
    guest!("cocoa"),
    guest!("cow"),
    guest!("lavender"),
    guest!("lemon"),
    guest!("matcha"),
    guest!("milk"),
    guest!("mint"),
    guest!("peach"),
    guest!("sakura"),
    guest!("sky"),
    guest!("starry"),
    guest!("strawberry"),
    guest!("tabby"),
    guest!("tangerine"),
    guest!("taro"),
];

fn resident_base(view: &PanelView) -> &str {
    if view.wardrobe.active {
        return view
            .wardrobe
            .equipped
            .get(&Base)
            .map_or("peach", String::as_str);
    }
    // The default piglet, adult forms and all legacy costumes except mint
    // use the peach base. The look resolver handles king/devil precedence.
    let (skin, _) = skin_art::look(view);
    if BASES.iter().any(|(name, _)| *name == skin) {
        skin
    } else {
        "peach"
    }
}

fn pick(resident: &str, previous: Option<usize>, seed: usize) -> usize {
    let mut available =
        (0..BASES.len()).filter(|&index| Some(index) != previous && BASES[index].0 != resident);
    let count = available.clone().count();
    available
        .nth(seed % count)
        .expect("at most two bases excluded")
}

pub(super) fn choose_guest(view: &PanelView, previous: Option<usize>) -> usize {
    let mut bytes = [0; 4];
    let seed = if getrandom::getrandom(&mut bytes).is_ok() {
        u32::from_le_bytes(bytes) as usize
    } else {
        now_ms() as usize
    };
    pick(resident_base(view), previous, seed)
}

#[cfg(test)]
mod tests {
    use super::super::bath_state::ShowState;
    use super::*;

    fn feedback(kind: &str) -> PetFeedback {
        let mut panel = PiggyPanel::new();
        panel.view.quiet = true;
        panel.react_to_care(kind, None);
        panel.desktop_feedback.unwrap()
    }

    #[test]
    fn all_toys_start_a_playdate_even_when_quiet_with_motion_off() {
        let mut panel = PiggyPanel::new();
        panel.view.quiet = true;
        panel.view.anim_intensity = 0;
        let mut count = 0;
        for item in piggy_core::items::ITEMS
            .iter()
            .filter(|i| i.kind == ItemKind::Toy)
        {
            panel.desktop_feedback = None;
            panel.apply_change(PendingChange::Bag {
                item,
                satiety: panel.view.satiety,
                happiness: 100,
                cleanliness: panel.view.cleanliness,
                inventory: Vec::new(),
            });
            let event = panel.desktop_feedback.as_ref().unwrap();
            assert_eq!(event.effect, Some(sound::Effect::Play));
            let mut show = ShowState::default();
            show.advance(&panel.view, false, Some(event), event.started);
            assert!(show.play_sample().is_some(), "toy {count}");
            count += 1;
        }
        assert!(count > 0);
    }

    #[test]
    fn petting_has_the_same_motion_but_never_starts_or_rewinds_play() {
        let mut state = ShowState::default();
        let view = PanelView::demo();
        let pet = feedback("petted");
        let play = feedback("played");
        assert_eq!(pet.state, play.state);
        assert_eq!(pet.effect, Some(sound::Effect::Pet));
        state.advance(&view, false, Some(&pet), pet.started);
        assert!(state.motion().is_none());
        state.advance(&view, false, Some(&play), play.started);
        let (_, guest) = state.play_sample().unwrap();
        state.advance(
            &view,
            false,
            Some(&pet),
            play.started + Duration::from_secs(1),
        );
        assert_eq!(state.play_sample(), Some((1., guest)));
    }

    #[test]
    fn clock_survives_short_feedback_and_runs_through_all_five_acts() {
        let mut state = ShowState::default();
        let mut view = PanelView::demo();
        view.quiet = true;
        view.anim_intensity = 0;
        let event = feedback("played");
        state.advance(&view, false, Some(&event), event.started);
        let (_, guest) = state.play_sample().unwrap();
        for ms in [0, 650, 2250, 3450, 4950, 5550, 6399] {
            let age = Duration::from_millis(ms);
            state.advance(&view, false, None, event.started + age);
            assert_eq!(state.motion(), Some(PetMotionState::Play));
            assert_eq!(state.play_sample(), Some((age.as_secs_f32(), guest)));
            assert!(state.bath_age().is_none());
        }
        state.advance(
            &view,
            false,
            None,
            event.started + Duration::from_millis(6400),
        );
        assert!(state.motion().is_none());
    }

    #[test]
    fn bath_and_play_replace_each_other_and_replay_changes_guest() {
        let mut state = ShowState::default();
        let view = PanelView::demo();
        let mut event = feedback("played");
        state.advance(&view, false, Some(&event), event.started);
        let (_, first) = state.play_sample().unwrap();
        event.started += Duration::from_secs(1);
        state.advance(&view, false, Some(&event), event.started);
        let (age, second) = state.play_sample().unwrap();
        assert_eq!(age, 0.);
        assert_ne!(first, second);
        let mut bath = feedback("bathed");
        bath.started = event.started + Duration::from_secs(1);
        state.advance(&view, false, Some(&bath), bath.started);
        assert_eq!(state.bath_age(), Some(Duration::ZERO));
        assert!(state.play_sample().is_none());
        event.started = bath.started + Duration::from_secs(1);
        state.advance(&view, false, Some(&event), event.started);
        assert!(state.bath_age().is_none());
        assert_eq!(state.play_sample().unwrap().0, 0.);
    }

    #[test]
    fn play_cancels_without_resuming_on_death_preview_box_or_form_change() {
        let event = feedback("played");
        let view = PanelView::demo();
        for reason in ["dead", "grave", "boxed", "form", "body"] {
            let mut state = ShowState::default();
            state.advance(&view, false, Some(&event), event.started);
            assert!(state.play_sample().is_some());
            let mut changed = PanelView::demo();
            match reason {
                "dead" => changed.dead = true,
                "boxed" => changed.hatched = false,
                "form" => changed.form.push_str("-new"),
                "body" => changed.body_class.push_str("-new"),
                _ => {}
            }
            let now = event.started + Duration::from_secs(2);
            state.advance(&changed, reason == "grave", None, now);
            assert!(state.motion().is_none(), "{reason}");
            state.advance(&view, false, None, now);
            assert!(state.play_sample().is_none(), "{reason}");
        }
    }

    #[test]
    fn every_official_outfit_excludes_its_own_color_and_previous_guest() {
        let mut view = PanelView::demo();
        view.wardrobe.active = true;
        for (id, png) in BASES {
            let image = image::load_from_memory(png).unwrap();
            assert_eq!((image.width(), image.height()), (256, 256), "{id}");
            view.wardrobe.equipped.insert(Base, id.to_owned());
            let resident = resident_base(&view);
            assert_eq!(resident, id);
            for previous in 0..BASES.len() {
                for seed in 0..BASES.len() {
                    let index = pick(resident, Some(previous), seed);
                    assert_ne!(index, previous);
                    assert_ne!(BASES[index].0, id);
                }
            }
        }
        view.wardrobe.active = false;
        view.form = "piglet".into();
        for (skin, base) in [("default", "peach"), ("chef", "peach"), ("mint", "mint")] {
            view.current_skin = skin.into();
            assert_eq!(resident_base(&view), base);
        }
        for form in ["pig-king", "pig-devil"] {
            view.form = form.into();
            assert_eq!(resident_base(&view), "peach");
        }
    }
}
