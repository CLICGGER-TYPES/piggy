use super::*;

pub(super) fn any_activity_is_bubble_quiet<'a>(
    active: impl IntoIterator<Item = &'a str>,
    settings: &Value,
) -> bool {
    active
        .into_iter()
        .any(|key| settings[key].as_bool().unwrap_or(false))
}

impl PiggyPanel {
    pub(crate) fn box_reply(&self) -> Option<&str> {
        self.desktop_feedback
            .as_ref()
            .filter(|reply| reply.started.elapsed() < REACTION_TIME)
            .map(|reply| reply.line.as_str())
    }

    pub(super) fn touch_desktop_pet(&mut self) {
        if !self.view.hatched || self.view.dead {
            return;
        }
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        candidate.pig["lastActiveAt"] = Value::from(now_ms());
        if self.write_candidate(&candidate).is_ok() {
            self.save = Some(candidate);
        }
    }

    pub(super) fn desktop_care(&mut self, contact: &'static str) {
        let now = now_ms();
        if !action_allowed(self.desktop_action_at, now, panel_action_cooldown_ms()) {
            return;
        }
        self.desktop_action_at = now;
        if self.view.dead || !self.view.hatched || self.view.needs_name() {
            return;
        }
        self.talk.contact = Some(contact);
        self.pet_from_scene();
        self.talk.contact = None;
        if let Some(feedback) = &mut self.desktop_feedback
            && feedback.effect == Some(sound::Effect::Pet)
        {
            feedback.contact = Some(contact);
        }
        if self.retry_save.is_some() {
            self.pet_line(
                PetMotionState::Speak,
                "这次没保存下来，在面板里重试吧。".into(),
            );
        }
    }

    pub(crate) fn dev_prop(&mut self, label: &str, icon: &'static str) {
        self.pet_line(PetMotionState::Speak, label.into());
        if let Some(f) = &mut self.desktop_feedback {
            f.prop = Some(icon);
        }
    }

    fn dialogue_line(&mut self, scene: &str) -> String {
        self.talk.script.say(
            scene,
            self.view.personality,
            &self.view.owner_name,
            now_ms() as usize,
        )
    }

    pub(crate) fn try_idle_talk(&mut self, now: Instant, panel_open: bool) -> bool {
        let view = &self.view;
        if self.talk.next.is_some_and(|deadline| now < deadline)
            || !view.hatched
            || view.dead
            || view.needs_name()
            || view.quiet
            || panel_open
            || self.pomodoro.active
            || self.online.host_bubble().is_some()
            || self
                .desktop_feedback
                .as_ref()
                .is_some_and(|f| now.saturating_duration_since(f.started) < SPEECH_TIME)
        {
            return false;
        }
        let activity = if self
            .save
            .as_ref()
            .is_some_and(|save| save.pig["sleeping"] == true)
        {
            Some(Activity::Rest)
        } else if view.work_activity.is_some() {
            Some(Activity::Work)
        } else if view.study_activity.is_some() || view.interest_activity.is_some() {
            Some(Activity::Study)
        } else {
            view.activity.as_ref().map(|_| Activity::Travel)
        };
        let mut active_keys = Vec::new();
        if view.work_activity.is_some() {
            active_keys.push("work");
        }
        if view.study_activity.is_some() || view.interest_activity.is_some() {
            active_keys.push("study");
        }
        if view.activity.is_some() {
            active_keys.push("travel");
        }
        if self
            .save
            .as_ref()
            .is_some_and(|save| save.pig["sleeping"] == true)
        {
            active_keys.push("sleep");
        }
        if any_activity_is_bubble_quiet(active_keys, &self.view.bubble_quiet_activities) {
            return false;
        }
        let scene = Situation {
            satiety: view.satiety,
            happiness: view.happiness,
            cleanliness: view.cleanliness,
            health: if view.needed_cure.is_some() {
                1
            } else {
                view.health
            },
            activity,
            hour: chrono::Local::now().hour() as u8,
        }
        .scene(self.talk.turn);
        let line = self.dialogue_line(scene);
        self.talk.turn = self.talk.turn.wrapping_add(1);
        self.pet_reaction_from(PetMotionState::Speak, &line, None, true);
        if let Some(feedback) = &mut self.desktop_feedback {
            feedback.proactive = true;
        }
        self.talk.next = Some(now + bubble_interval(&self.view.bubble_frequency));
        true
    }

    pub(crate) fn react_to_care(&mut self, kind: &str, food: Option<&str>) {
        let scene = match (kind, self.talk.contact) {
            ("petted", Some("🐾")) => Some("petFeet"),
            ("petted", Some("🌀")) => Some("petTail"),
            ("petted", Some("💦")) => Some("petNose"),
            ("petted", Some("〰️")) => Some("petEars"),
            ("petted", Some("❤️")) => Some("petHead"),
            ("petted", Some("😆")) => Some("petBelly"),
            ("petted", Some(_)) => Some("petBack"),
            _ => dialogue::event_scene(kind),
        };
        let line = if let Some(scene) = scene {
            self.dialogue_line(scene)
        } else if let Some(line) = dialogue::event_line(kind) {
            line.to_owned()
        } else {
            return;
        };
        let (state, effect) = match kind {
            "fed" => (PetMotionState::Eat, sound::Effect::Feed),
            "bathed" => (PetMotionState::Bathe, sound::Effect::Bathe),
            "petted" => (PetMotionState::Play, sound::Effect::Pet),
            "played" => (PetMotionState::Play, sound::Effect::Play),
            _ => {
                self.pet_line(PetMotionState::Speak, line);
                return;
            }
        };
        self.play_sound(effect);
        self.pet_reaction(state, &line, Some(effect));
        if let Some(feedback) = &mut self.desktop_feedback {
            feedback.food = food.map(str::to_owned);
        }
    }

    pub(crate) fn pet_celebration(&mut self, leveled: bool) {
        self.desktop_celebration = Some(Instant::now());
        if leveled {
            // Keep the action (and its exact food sprite) that earned the level.
            let line = self.dialogue_line("levelup");
            if let Some(f) = self
                .desktop_feedback
                .as_mut()
                .filter(|f| f.started.elapsed() < MOTION_TIME)
            {
                f.line = line;
            } else {
                self.pet_line(PetMotionState::Speak, line);
            }
        } else if self
            .desktop_feedback
            .as_ref()
            .is_none_or(|reaction| reaction.started.elapsed() > MOTION_TIME)
        {
            self.pet_line(PetMotionState::Speak, "有新收获啦！".into());
        }
    }

    pub(crate) fn pet_line(&mut self, state: PetMotionState, line: String) {
        self.pet_reaction(state, &line, None);
    }

    pub(crate) fn pet_reaction(
        &mut self,
        state: PetMotionState,
        line: &str,
        effect: Option<sound::Effect>,
    ) {
        self.pet_reaction_from(state, line, effect, false);
    }
    fn pet_reaction_from(
        &mut self,
        state: PetMotionState,
        line: &str,
        effect: Option<sound::Effect>,
        proactive: bool,
    ) {
        if !self.view.quiet
            && !(proactive && self.view.idle_bubble_silent)
            && let Some(sink) = &mut self.voice_sink
        {
            sink.on_voice_event(&VoiceEvent::PetLine(line.to_owned()));
        }
        self.talk.next = Some(Instant::now() + bubble_interval(&self.view.bubble_frequency));
        self.desktop_feedback = Some(PetFeedback {
            state,
            line: line.to_owned(),
            started: Instant::now(),
            effect,
            contact: None,
            food: None,
            prop: None,
            proactive,
        });
    }

    pub(crate) fn persist_pet_position(&mut self, x: i32, y: i32) {
        let Some(mut candidate) = self.save.clone() else {
            return;
        };
        if let Some(pig) = candidate.pig.as_object_mut() {
            pig.insert("desktopPetX".into(), Value::from(x));
            pig.insert("desktopPetY".into(), Value::from(y));
        }
        stamp_last_seen(&mut candidate);
        match self.write_candidate(&candidate) {
            Ok(_) => self.save = Some(candidate),
            Err(error) => {
                eprintln!("保存桌宠位置失败：{error}");
                self.pet_line(PetMotionState::Speak, "这次没记住位置。".into());
            }
        }
    }
}
