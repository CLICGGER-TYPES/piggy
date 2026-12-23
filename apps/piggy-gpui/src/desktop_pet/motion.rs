use super::*;

use crate::desktop_visuals::ActivityProgress;

pub(super) struct Frame {
    pub effect: Option<(sound::Effect, Duration)>,
    pub celebration: Option<(sound::Effect, Duration)>,
    pub snap: Option<SnapPose>,
    pub idle: Option<(Clip, Duration)>,
    pub state: PetMotionState,
    pub instant: Instant,
    pub pose: Pose,
    pub mirrored: bool,
    pub stable_x: f32,
    pub stable_y: f32,
    pub transform: Transform,
}

impl DesktopPet {
    pub(super) fn prepare_surface(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Vec<DesktopVisitor>, bool) {
        self.prepare_platform(window, cx);
        let model = self.model.read(cx);
        let visitors = model.online.desktop_visitors();
        let layout = PetLayout::new(&model.view, visitors.len());
        let resized = self.layout != layout;
        if resized {
            if let (Some(native), Some((x, y))) = (&self.native, self.native_origin) {
                let (old_x, old_y) = self.layout.offset();
                let (new_x, new_y) = layout.offset();
                let visible = super::placement::visible_bounds(layout, &model.view);
                self.native_origin = Some(native.move_pet_to(
                    x + native.pixels(old_x - new_x),
                    y + native.pixels(old_y - new_y),
                    visible,
                    layout.height,
                ));
            }
            self.layout = layout;
            self.last_input = None;
            if !self.wayland {
                window.resize(layout.size());
            }
        }
        self.prepare_visitor_art(&visitors, window);

        (visitors, resized)
    }

    pub(super) fn advance_motion(
        &mut self,
        window: &mut Window,
        cx: &Context<Self>,
        now: Duration,
        feedback: Option<&PetFeedback>,
        progress: Option<ActivityProgress>,
        sick: bool,
    ) -> Frame {
        let model = self.model.read(cx);
        let view = &model.view;
        let layout = self.layout;
        let dead = self.art_source == Some(ArtSource::Grave);
        let boxed = !view.hatched && !dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let resting = self.press.is_none()
            && model.save.as_ref().is_some_and(|save| {
                save.pig["sleeping"].as_bool() == Some(true)
                    || save.pig["energy"]
                        .as_f64()
                        .is_some_and(|energy| energy <= 0.2)
            });

        let fresh = feedback.filter(|f| self.last_feedback != Some(f.started));
        if let Some(event) = fresh {
            self.last_feedback = Some(event.started);
        }
        self.show.advance(view, dead, fresh, Instant::now());
        eat::sync_meal(&mut self.meal, self.show.meal(), fresh, window);
        if self.show.meal().is_some() && self.meal.is_none() {
            // No colour glyphs at all: leave input responsive.
            self.show.cancel();
        }
        if let Some(state) = self.show.motion() {
            return self.show_frame(now, sprite_size(view), state);
        }
        if let Some(feedback) = fresh.filter(|f| {
            !matches!(
                f.effect,
                Some(sound::Effect::Bathe | sound::Effect::Play | sound::Effect::Feed)
            )
        }) {
            self.motion.react(
                feedback.state,
                now,
                MOTION_TIME.saturating_sub(feedback.started.elapsed()),
            );
        }
        let effect = feedback.and_then(|feedback| {
            feedback
                .effect
                .filter(|effect| {
                    !matches!(
                        effect,
                        sound::Effect::Bathe | sound::Effect::Play | sound::Effect::Feed
                    )
                })
                .map(|effect| (effect, feedback.started.elapsed()))
        });
        let celebration = model
            .desktop_celebration
            .map(|start| (sound::Effect::LevelUp, start.elapsed()));
        let pig = sprite_size(view);
        let feedback_allows_snap =
            effect.is_none() || effect.is_some_and(|(effect, _)| effect == sound::Effect::Pet);
        if boxed
            || dead
            || resting
            || quiet
            || view.needs_name()
            || progress.is_some()
            || !feedback_allows_snap
            || celebration.is_some_and(|(_, age)| age < Duration::from_millis(950))
        {
            self.petting.cancel();
        }
        let dragging = self.is_flying()
            || self.flight.is_some()
            || self.press.as_ref().is_some_and(|p| p.moved);
        self.petting.advance(now, dragging);
        let preview = model
            .device
            .preview
            .filter(|start| start.elapsed() < Duration::from_secs(2))
            .filter(|_| {
                model.route == Route::App(AppKey::Settings)
                    && model.settings_section == Some(SettingsSection::SoundMotion)
                    && desktop::pet_panel_open(cx)
            });
        let snap = if dead {
            None
        } else if let Some(start) = preview {
            let mut sample = PetSnap::default();
            sample.press(Duration::ZERO);
            sample.sample(start.elapsed(), intensity.max(0.5))
        } else {
            self.petting.pose(now, intensity)
        };
        let direct_pat = feedback.is_some_and(|feedback| feedback.contact.is_some());
        let home_idle = !boxed
            && !dead
            && !view.needs_name()
            && !resting
            && !sick
            && progress.is_none()
            && feedback.is_none()
            && !dragging
            && self.dizzy_age().is_none()
            && self.press.is_none()
            && snap.is_none()
            && intensity > 0.;
        let own_time = home_idle && !desktop::pet_panel_open(cx);
        let forced_motion = model
            .dev
            .motion
            .filter(|_| !dead)
            .map(|(clip, start)| (clip, start, start.elapsed()));
        let forced_walk = forced_motion
            .filter(|(clip, _, age)| *clip == Clip::Walk && *age < Duration::from_secs(6));
        if let Some((_, start, _)) = forced_walk
            && self.last_dev_walk != Some(start)
        {
            self.last_dev_walk = Some(start);
            self.life.walk_at(now);
        }
        let walk = self.walk(
            now,
            !dragging && (forced_walk.is_some() || (own_time && view.desktop_walk && !quiet)),
            pig,
            view,
        );
        let forced_idle = forced_motion
            .filter(|(clip, _, age)| *clip != Clip::Walk && *age < clip.idle_duration())
            .map(|(clip, _, age)| (clip, age));
        let idle = forced_idle.or_else(|| self.life.idle(now, own_time && walk.is_none()));
        let sleeping = resting || idle.is_some_and(|(clip, _)| clip == Clip::Nap);
        let blink = self
            .life
            .blink(now, home_idle && walk.is_none() && idle.is_none());
        let frame = self.motion.advance(now, walk.is_some(), sleeping, sick);
        let instant = Instant::now();
        if let Some(flight) = &mut self.flight {
            let hovered = window.is_window_hovered();
            let returned = flight.left_window && hovered;
            flight.left_window |= !hovered;
            land_if_released(&mut self.flight, &mut self.landing, returned, instant);
        }
        let pose = if blink && self.flight.is_none() {
            Pose::Blink
        } else {
            Pose::Idle
        };
        let mirrored = walk.is_some_and(|(left, _)| !left);
        if dead {
            self.walk_offset = 0.;
            return Frame {
                effect: None,
                celebration: None,
                snap: None,
                idle: None,
                state: frame.state,
                instant,
                pose: Pose::Idle,
                mirrored: false,
                stable_x: (layout.host_width - pig) * 0.5,
                stable_y: layout.baseline - pig,
                transform: Transform::default(),
            };
        }
        let stable_x = (layout.host_width - pig) * 0.5 + self.walk_offset;
        let stable_y = layout.baseline - pig - if boxed { 17. } else { 0. };
        let royal = skin_art::look(view).1 == "king";
        let animation = match effect {
            _ if forced_idle.is_some() => forced_idle,
            Some((sound::Effect::Poke(count), age)) => {
                Some((Clip::Poke, if count == 1 { age / 2 } else { age }))
            }
            Some((sound::Effect::Pet, age)) if !direct_pat => Some((Clip::Pet, age)),
            Some((sound::Effect::Feed, _)) => None,
            Some((sound::Effect::Play, age)) => Some((Clip::Play, age)),
            Some((sound::Effect::Hatch, age)) => Some((Clip::Jump, age)),
            _ if boxed => Some((Clip::Box, now)),
            _ if let Some((_, age)) = walk => Some((Clip::Walk, age)),
            _ if let Some(progress) = progress => Some((
                match (progress.kind, royal) {
                    (ActivityKind::Study | ActivityKind::Pomodoro, true) => Clip::KingStudy,
                    (ActivityKind::Work, true) => Clip::KingWork,
                    (ActivityKind::Trip, true) => Clip::KingWalk,
                    (ActivityKind::Study | ActivityKind::Pomodoro, false) => Clip::Read,
                    (ActivityKind::Trip, false) => Clip::Trip,
                    _ => Clip::Type,
                },
                now,
            )),
            _ if sick => Some((Clip::Sick, now)),
            _ if let Some((_, age)) = celebration
                && age < Duration::from_millis(950) =>
            {
                Some((Clip::Jump, age))
            }
            _ if view.satiety <= 15 => Some((Clip::Scratch, now / 5)),
            _ => idle,
        };
        let mut transform = animation.map_or_else(
            || {
                let (y, sx, sy) = breathing(
                    now,
                    Duration::from_millis(if sleeping { 3600 } else { 1800 }),
                    intensity,
                );
                Transform {
                    y,
                    sx,
                    sy,
                    ..Default::default()
                }
            },
            |(clip, age)| clip.sample(age, intensity),
        );
        if self.is_flying() {
            let (_, tilt, squash) = self.flight_pose();
            let stretch = self.toss.stretch();
            transform = Transform {
                degrees: tilt.to_degrees() * intensity,
                sx: 1. + (0.18 * squash - stretch) * intensity,
                sy: 1. + (stretch - 0.18 * squash) * intensity,
                ..Default::default()
            };
        } else if let Some(snap) = snap {
            transform = snap.body;
        } else if let Some(press) = &self.press {
            transform = hold_transform(
                press.began.elapsed(),
                press.moved,
                press.velocity,
                intensity,
            );
        } else if let Some(flight) = &self.flight {
            transform = hold_transform(flight.started.elapsed(), true, 0., intensity);
        } else if let Some((started, velocity)) = self.landing
            && started.elapsed() < Duration::from_millis(750)
        {
            transform = release_transform(started.elapsed(), velocity, intensity);
        }

        Frame {
            effect,
            celebration,
            snap,
            idle,
            state: frame.state,
            instant,
            pose,
            mirrored,
            stable_x,
            stable_y,
            transform,
        }
    }
}

pub(super) fn advance_visitor_speech(
    voices: &mut HashMap<String, Typewriter>,
    visitors: &mut [DesktopVisitor],
    model: &PiggyPanel,
    instant: Instant,
    scene_open: bool,
) -> bool {
    let mut typing = false;
    voices.retain(|id, _| visitors.iter().any(|v| &v.player_id == id));
    for visitor in visitors {
        let Some(text) = &mut visitor.bubble else {
            voices.remove(&visitor.player_id);
            continue;
        };
        let speech = voices.entry(visitor.player_id.clone()).or_default();
        speech.update(Some(text), instant, |sound| {
            if !scene_open {
                model.chirp(sound);
            }
        });
        typing |= speech.typing();
        if let Some(visible) = speech.visible_tail(15) {
            visible.clone_into(text);
        } else {
            visitor.bubble = None;
        }
    }
    typing
}
