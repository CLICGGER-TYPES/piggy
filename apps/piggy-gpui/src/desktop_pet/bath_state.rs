//! A care show outlives the short feedback bubble. Sample once per frame so input,
//! drawing and native shape can never observe different phases of the show.
use super::*;

#[derive(Default)]
pub(super) struct ShowState {
    run: Option<Run>,
    previous_guest: Option<usize>,
    meal_counter: u64,
}

// There is only one slot for a care show. Switching acts replaces the entire
// run (including its clock) without a frame where both scenes can be drawn.
#[derive(Clone, Copy)]
enum Show {
    Bath,
    Play { guest: usize },
    Eat { seed: u64 },
}

impl Show {
    fn duration(self) -> Duration {
        match self {
            Self::Bath => bath::DURATION,
            Self::Eat { .. } => eat::DURATION,
            Self::Play { .. } => play::DURATION,
        }
    }
}

struct Run {
    show: Show,
    started: Instant,
    age: Duration,
    form: String,
    body_class: String,
    skin: String,
    worn: Vec<String>,
    outfit: Option<wardrobe::Slots>,
}

impl ShowState {
    pub(super) fn advance(
        &mut self,
        view: &PanelView,
        grave: bool,
        fresh: Option<&PetFeedback>,
        now: Instant,
    ) {
        if grave || view.dead || !view.hatched {
            self.cancel();
            return;
        }
        if let Some(event) = fresh {
            let show = match event.effect {
                Some(sound::Effect::Feed) => {
                    self.meal_counter = self.meal_counter.wrapping_add(1);
                    Some(Show::Eat {
                        seed: self.meal_counter,
                    })
                }
                Some(sound::Effect::Bathe) => Some(Show::Bath),
                Some(sound::Effect::Play) => {
                    let guest = play_state::choose_guest(view, self.previous_guest);
                    self.previous_guest = Some(guest);
                    Some(Show::Play { guest })
                }
                _ => None,
            };
            if let Some(show) = show {
                self.run = Some(Run {
                    show,
                    started: event.started,
                    age: Duration::ZERO,
                    form: view.form.clone(),
                    body_class: view.body_class.clone(),
                    skin: view.current_skin.clone(),
                    worn: view.worn.clone(),
                    outfit: view.wardrobe.active.then(|| view.wardrobe.equipped.clone()),
                });
            }
        }
        if let Some(run) = &mut self.run {
            run.age = now.saturating_duration_since(run.started);
            if run.form != view.form
                || run.body_class != view.body_class
                || run.skin != view.current_skin
                || run.worn != view.worn
                || run.outfit.as_ref() != view.wardrobe.active.then_some(&view.wardrobe.equipped)
                || run.age >= run.show.duration()
            {
                self.cancel();
            }
        }
    }

    pub(super) fn meal(&self) -> Option<(u64, f32)> {
        let run = self.run.as_ref()?;
        let Show::Eat { seed } = run.show else {
            return None;
        };
        Some((seed, run.age.as_secs_f32()))
    }

    pub(super) fn cancel(&mut self) {
        self.run = None;
    }

    pub(super) fn motion(&self) -> Option<PetMotionState> {
        Some(match self.run.as_ref()?.show {
            Show::Bath => PetMotionState::Bathe,
            Show::Eat { .. } => PetMotionState::Eat,
            Show::Play { .. } => PetMotionState::Play,
        })
    }

    pub(super) fn bath_age(&self) -> Option<Duration> {
        let run = self.run.as_ref()?;
        matches!(run.show, Show::Bath).then_some(run.age)
    }

    pub(super) fn play_sample(&self) -> Option<(f32, usize)> {
        let run = self.run.as_ref()?;
        match run.show {
            Show::Play { guest } => Some((run.age.as_secs_f32(), guest)),
            Show::Bath | Show::Eat { .. } => None,
        }
    }
}

impl DesktopPet {
    pub(super) fn bath_age(&self) -> Option<Duration> {
        self.show.bath_age()
    }

    pub(super) fn play_sample(&self) -> Option<(f32, usize)> {
        self.show.play_sample()
    }

    pub(super) fn show_active(&self) -> bool {
        self.show.motion().is_some()
    }

    pub(super) fn show_frame(
        &mut self,
        now: Duration,
        pig: f32,
        state: PetMotionState,
    ) -> motion::Frame {
        // Disarm a press that began just before the panel action was committed.
        self.press = None;
        self.flight = None;
        self.landing = None;
        self.toss.catch();
        self.petting = Petting::default();
        self.promote_started = None;
        self.walk_home = None;
        self.walked = false;
        self.walk_offset = 0.;
        self.life.walk(now, false, 0.);
        self.life.idle(now, false);
        let chewing = self
            .meal
            .as_ref()
            .zip(self.show.meal())
            .is_some_and(|(m, (_, age))| {
                m.times.iter().any(|at| (0.18..0.31).contains(&(age - at)))
                    || (4.58..4.81).contains(&age)
            });
        motion::Frame {
            effect: None,
            celebration: None,
            snap: None,
            idle: None,
            state,
            instant: Instant::now(),
            pose: if chewing { Pose::Blink } else { Pose::Idle },
            mirrored: false,
            stable_x: (self.layout.host_width - pig) * 0.5,
            stable_y: self.layout.baseline - pig,
            transform: Transform::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bathed() -> PetFeedback {
        let mut panel = PiggyPanel::new();
        panel.view.quiet = true;
        panel.react_to_care("bathed", None);
        panel.desktop_feedback.unwrap()
    }

    #[test]
    fn every_bath_item_commits_the_same_feedback_even_in_quiet_mode() {
        use piggy_core::items::ITEMS;
        let mut panel = PiggyPanel::new();
        panel.view.quiet = true;
        let mut count = 0;
        for item in ITEMS.iter().filter(|i| i.kind == ItemKind::Bath) {
            count += 1;
            panel.desktop_feedback = None;
            panel.apply_change(PendingChange::Bag {
                item,
                satiety: panel.view.satiety,
                happiness: panel.view.happiness,
                cleanliness: 100,
                inventory: Vec::new(),
            });
            let feedback = panel.desktop_feedback.as_ref().unwrap();
            assert_eq!(feedback.state, PetMotionState::Bathe);
            assert_eq!(feedback.effect, Some(sound::Effect::Bathe));
        }
        assert!(count > 0);
    }

    #[test]
    fn bath_outlives_feedback_restarts_on_new_event_and_expires_exactly() {
        let mut view = PanelView::demo();
        view.quiet = true;
        view.anim_intensity = 0;
        let mut state = ShowState::default();
        let mut event = bathed();
        let start = event.started;
        state.advance(&view, false, Some(&event), start);
        assert_eq!(state.bath_age(), Some(Duration::ZERO));
        let after = REACTION_TIME + Duration::from_millis(250);
        state.advance(&view, false, None, start + after);
        assert_eq!(state.bath_age(), Some(after));
        event.started += after;
        state.advance(&view, false, Some(&event), event.started);
        assert_eq!(state.bath_age(), Some(Duration::ZERO));
        let end = event.started + bath::DURATION;
        state.advance(&view, false, None, end - Duration::from_nanos(1));
        assert!(state.bath_age().is_some());
        state.advance(&view, false, None, end);
        assert!(state.bath_age().is_none());
    }

    #[test]
    fn death_grave_preview_box_and_form_change_cancel_without_resuming() {
        let event = bathed();
        let start = event.started;
        let view = PanelView::demo();
        for reason in ["dead", "grave", "boxed", "form"] {
            let mut state = ShowState::default();
            state.advance(&view, false, Some(&event), start);
            assert!(state.bath_age().is_some());
            let mut changed = PanelView::demo();
            match reason {
                "dead" => changed.dead = true,
                "boxed" => changed.hatched = false,
                "form" => changed.form.push_str("-new"),
                _ => {}
            }
            let now = start + Duration::from_secs(2);
            state.advance(&changed, reason == "grave", None, now);
            assert!(state.bath_age().is_none(), "{reason}");
            state.advance(&view, false, None, now);
            assert!(state.bath_age().is_none(), "{reason}");
        }
    }
}
