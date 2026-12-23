use super::*;

impl DesktopPet {
    #[cfg(target_os = "linux")]
    pub(crate) fn rebase_attachment(
        &mut self,
        mut attachment: desktop::PetAttachment,
        actual_origin: (i32, i32),
    ) -> desktop::PetAttachment {
        let actual_origin = (
            actual_origin.0,
            actual_origin.1 + self.native.as_ref().map_or(0, |n| n.sprite_shift()),
        );
        if let (Some(previous), Some(anchor), Some(native)) =
            (self.native_origin, attachment.screen, self.native.as_ref())
        {
            let dx = actual_origin.0 - previous.0;
            let dy = actual_origin.1 - previous.1;
            attachment.screen = Some(native.rebase_anchor(anchor, dx, dy));
            attachment.sprite_screen = attachment
                .sprite_screen
                .map(|anchor| native.rebase_anchor(anchor, dx, dy));
        }
        self.native_origin = Some(actual_origin);
        self.last_attachment = Some(attachment);
        attachment
    }

    pub(in crate::desktop_pet) fn new(
        model: Entity<PiggyPanel>,
        observe: Subscription,
        started: Instant,
        initial_position: Option<(i32, i32)>,
        window: &Window,
        layout: PetLayout,
    ) -> Self {
        let mut life = DesktopLife::new(now_ms() as u64);
        if std::env::var_os("PIGGY_TRACE_ATTACHMENT").is_some()
            && let Ok(delay) = std::env::var("PIGGY_BENCH_PET_WALK_AT_MS")
            && let Ok(delay) = delay.parse()
        {
            life.walk_at(Duration::from_millis(delay));
        }
        Self {
            model,
            _observe: observe,
            started,
            last_feedback: None,
            meal: None,
            show: Default::default(),
            last_dev_walk: None,
            ghost_facing_left: false,
            cached_preview: None,
            last_sprite: None,
            previous_sprite: None,
            next_quiet_frame: None,
            static_wake: false,
            initial_position,
            motion: PetMotion::default(),
            life,
            speech: Bubble::new(started),
            visitor_speech: HashMap::new(),
            moved_on_wayland: false,
            floating_speech: None,
            promote_started: None,
            landing: None,
            art_keys: Default::default(),
            emojis: HashMap::new(),
            press: None,
            petting: Petting::default(),
            hand_frames: None,
            shoo_hand_frames: None,
            native: None,
            native_origin: None,
            wayland: platform::PlatformKind::detect() == platform::PlatformKind::Wayland,
            box_art: SkinMask::for_key(window, "box", BOX_SIZE as u32),
            art_cache: HashMap::new(),
            art_source: None,
            cached_custom: false,
            flight: None,
            toss: Default::default(),
            last_input: None,
            layout,
            visitor_art: HashMap::new(),
            last_attachment: None,
            walk_offset: 0.,
            walk_home: None,
            walk_direction: 1.,
            walked: false,
        }
    }

    pub(in crate::desktop_pet) fn prepare_platform(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if !self.wayland
            && self.native.is_none()
            && (cfg!(windows) || self.started.elapsed() < Duration::from_secs(2))
            && let Some(native) = desktop::native_window(window, cx, "piggy-pet")
        {
            #[cfg(target_os = "linux")]
            let position = self.initial_position.or(Some((
                native.pixels(INITIAL_POSITION.0 as f32),
                native.pixels(INITIAL_POSITION.1 as f32),
            )));
            #[cfg(windows)]
            let position = self.initial_position;
            let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
            self.native_origin = if let Some((x, y)) = position {
                let (dx, dy) = self.layout.offset();
                Some(native.move_pet_to(
                    x.saturating_sub(native.pixels(dx)),
                    y.saturating_sub(native.pixels(dy)),
                    visible,
                    self.layout.height,
                ))
            } else {
                native
                    .origin()
                    .map(|(x, y)| native.move_pet_to(x, y, visible, self.layout.height))
            };
            self.native = Some(native);
            let model = self.model.clone();
            let state = model.read(cx);
            self.prepare_art(&state.view, state.dev.art);
        }
        #[cfg(windows)]
        if let Some(native) = &mut self.native
            && native.update_scale(window)
        {
            let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
            self.native_origin = native
                .origin()
                .map(|(x, y)| native.move_pet_to(x, y, visible, self.layout.height));
            // Keep the same logical grab point when crossing monitors with
            // different DPIs, even before the next client motion event.
            if let Some(press) = &mut self.press
                && let Some((x, y)) = press.pointer
            {
                press.origin = Some((
                    x - native.pixels(f32::from(press.local.x)),
                    y - native.pixels(f32::from(press.local.y)),
                ));
                press.last_pointer = None;
            }
            self.visitor_art.clear();
            let state = self.model.read(cx);
            self.prepare_art(&state.view, state.dev.art);
        }
        if let Some(native) = &mut self.native {
            native.sync_level(self.model.read(cx).view.always_on_top);
        }
        // A fast pointer can leave the sprite between two client motion
        // events. Use the root position from the existing button-state
        // check while held, even when that first motion missed the window.
        if self.press.is_some()
            && let Some((current, down)) = self.native.as_ref().and_then(|n| n.drag_pointer())
        {
            self.follow_pointer(current, cx);
            if !down && self.press.as_ref().is_some_and(|press| press.moved) {
                self.finish_drag(cx);
            }
        }
        self.advance_throw(cx);
    }

    pub(in crate::desktop_pet) fn prepare_visitor_art(
        &mut self,
        visitors: &[DesktopVisitor],
        window: &Window,
    ) {
        #[cfg(windows)]
        let extent = (window.platform_scale_factor() * VISITOR_SIZE).round() as u32;
        #[cfg(unix)]
        let extent = VISITOR_SIZE as u32;
        for visitor in visitors {
            let key = visitor_art_key(visitor);
            self.visitor_art
                .entry(key.to_owned())
                .or_insert_with(|| SkinMask::for_key(window, key, extent));
        }
    }

    pub(in crate::desktop_pet) fn schedule_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        quiet: bool,
        animated: bool,
    ) {
        if self.show_active() || (animated && !quiet) {
            self.next_quiet_frame = None;
            window.request_animation_frame();
        } else if animated {
            let now = Instant::now();
            let period = Duration::from_nanos(33_333_333);
            let deadline = self.next_quiet_frame.unwrap_or(now).max(now - period) + period;
            self.next_quiet_frame = Some(deadline);
            Self::wake_for_quiet_frame(window, cx, deadline);
        } else if !self.static_wake {
            // Keep wall-clock activity labels and bubble expiry current in the
            // static setting without drawing at the animation rate.
            self.next_quiet_frame = None;
            self.static_wake = true;
            cx.spawn_in(window, async move |view, cx| {
                Timer::after(Duration::from_secs(1)).await;
                let _ = view.update_in(cx, |pet, _, cx| {
                    pet.static_wake = false;
                    if pet.model.read(cx).view.anim_intensity == 0 {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub(in crate::desktop_pet) fn wake_for_quiet_frame(
        window: &mut Window,
        cx: &mut Context<Self>,
        deadline: Instant,
    ) {
        cx.on_next_frame(window, move |pet, window, cx| {
            if pet.next_quiet_frame != Some(deadline) {
                return;
            }
            if deadline.saturating_duration_since(Instant::now()) <= Duration::from_millis(1) {
                cx.notify();
            } else {
                Self::wake_for_quiet_frame(window, cx, deadline);
            }
        });
    }

    pub(in crate::desktop_pet) fn prepare_art(
        &mut self,
        view: &PanelView,
        preview: Option<&'static str>,
    ) {
        let size = sprite_size(view);
        let extent = self
            .native
            .as_ref()
            .map_or_else(|| size.round() as i32, |native| native.pixels(size))
            .max(1) as u32;
        let (skin, form) = skin_art::look(view);
        let grave = grave::active(view, preview);
        let preview = preview.filter(|_| !grave);
        let source = if grave {
            Some(ArtSource::Grave)
        } else if !view.hatched {
            None
        } else if view.wardrobe.active {
            Some(ArtSource::Wardrobe(view.wardrobe.equipped.clone()))
        } else {
            Some(ArtSource::Pig {
                skin: skin.into(),
                form: form.into(),
            })
        };
        if source != self.art_source {
            self.show.cancel();
            if let (
                Some(ArtSource::Pig { form: before, .. }),
                Some(ArtSource::Pig { form: after, .. }),
            ) = (&self.art_source, &source)
                && before != after
            {
                self.promote_started = Some(Instant::now());
            }
            self.art_cache.clear();
            self.cached_preview = None;
            self.last_input = None;
            self.cached_custom = false;
            match &source {
                None => {}
                Some(ArtSource::Grave) => {
                    self.cache_art("grave".into(), extent);
                    self.cache_art("soul".into(), extent);
                    self.toss.catch();
                }
                Some(ArtSource::Wardrobe(slots)) => self.cache_costume(slots, extent),
                Some(ArtSource::Pig { skin, form }) => {
                    self.cached_custom = custom_skin_path(skin).is_some();
                    for pose in Pose::ALL {
                        let key = if self.cached_custom {
                            skin.clone()
                        } else {
                            skin_art::pet_art(skin, form, pose)
                        };
                        self.art_keys[pose as usize] = key.clone();
                        self.cache_art(key, extent);
                    }
                }
            }
            self.art_source = source;
        }
        if !view.hatched {
            self.box_art.resize_mask(extent);
        }
        if self.cached_preview != preview {
            self.show.cancel();
            if let Some(old) = self.cached_preview
                && !self.art_keys.iter().any(|key| key == old)
            {
                self.art_cache.remove(old);
            }
            if let Some(preview) = preview {
                self.cache_art(preview.into(), extent);
            }
            self.cached_preview = preview;
        }
        for mask in self.art_cache.values_mut().flatten() {
            mask.resize_mask(extent);
        }
    }

    pub(in crate::desktop_pet) fn cache_art(&mut self, key: String, extent: u32) {
        self.art_cache.entry(key).or_insert_with_key(|key| {
            let source = SkinMask::load(key);
            let mirrored = source.fliph();
            [
                SkinMask::from_image(source, extent),
                SkinMask::from_image(mirrored, extent),
            ]
        });
    }

    pub(in crate::desktop_pet) fn begin_drag(
        &mut self,
        position: Point<Pixels>,
        contact: &'static str,
        cx: &mut Context<Self>,
    ) {
        // The pig moves underneath the pointer during a leap. Accept the click
        // on press and never arm a stroke, drag or throw for this gesture.
        if self.show_active() {
            cx.defer(desktop::show_panel);
            return;
        }
        let pointer = self.native.as_ref().and_then(|native| native.pointer());
        let mut samples = flight::VelocitySamples::default();
        if let Some((x, y)) = pointer {
            samples.push(Instant::now(), x as f32, y as f32);
        }
        let caught = self.toss.catch();
        self.flight = None;
        self.landing = None;
        let view = &self.model.read(cx).view;
        if self.art_source != Some(ArtSource::Grave) {
            self.petting.press(
                self.started.elapsed(),
                render::ornaments::has_pests(view),
                view.pet_hand_enabled,
            );
        }
        self.model.update(cx, |state, _| {
            state.talk.next = Some(Instant::now() + bubble_interval(&state.view.bubble_frequency));
            state.touch_desktop_pet();
        });
        if caught {
            self.petting.cancel();
        }
        self.press = Some(Press {
            local: position,
            last_pointer: None,
            pointer,
            samples,
            origin: self.native_origin.filter(|_| caught).or_else(|| {
                self.native.as_ref().and_then(|native| {
                    let (x, y) = native.origin()?;
                    #[cfg(target_os = "linux")]
                    let y = y + native.sprite_shift();
                    Some((x, y))
                })
            }),
            moved: caught,
            last: position,
            stroke_started: Instant::now(),
            stroke_distance: 0.,
            last_pat: None,
            began: Instant::now(),
            last_move: Instant::now(),
            velocity: 0.,
            contact,
        });
        cx.notify();
    }

    pub(in crate::desktop_pet) fn pointer_returned(&mut self, cx: &mut Context<Self>) {
        if land_if_released(&mut self.flight, &mut self.landing, true, Instant::now()) {
            cx.notify();
        }
    }

    pub(in crate::desktop_pet) fn drag(
        &mut self,
        event: &gpui::MouseMoveEvent,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            self.pointer_returned(cx);
            if self.press.as_ref().is_some_and(|p| p.moved) {
                self.finish_drag(cx);
                cx.notify();
            }
            return;
        }
        let Some(press) = self.press.as_mut() else {
            return;
        };
        let was_moved = press.moved;
        if !was_moved && press.motion(event.position, Instant::now()) {
            self.petting.stroke(self.started.elapsed());
            self.model.update(cx, |state, cx| {
                state.desktop_care(press.contact);
                cx.notify();
            });
        }
        if !press.moved {
            return;
        }
        self.petting.cancel();
        if let Some(current) = self.native.as_ref().and_then(|n| n.pointer()) {
            self.follow_pointer(current, cx);
        } else if !was_moved && self.native.is_none() {
            self.moved_on_wayland = self.wayland;
            window.start_window_move();
            self.flight = Some(InteractiveMove {
                started: Instant::now(),
                returned: false,
                left_window: false,
            });
            // Wayland owns the pointer grab for the rest of the move and
            // may consume the release instead of sending it to the pet.
            self.press = None;
        }
        cx.notify();
    }

    pub(in crate::desktop_pet) fn follow_pointer(
        &mut self,
        current: (i32, i32),
        cx: &Context<Self>,
    ) {
        let (Some(press), Some(native)) = (&mut self.press, &self.native) else {
            return;
        };
        let (Some(pointer), Some((x, y))) = (press.pointer, press.origin) else {
            return;
        };
        let (dx, dy) = (current.0 - pointer.0, current.1 - pointer.1);
        if !press.moved {
            if (dx as f32).hypot(dy as f32) < native.pixels(4.) as f32 {
                return;
            }
            press.moved = true;
            self.petting.cancel();
        }
        if press.last_pointer.replace(current) == Some(current) {
            return;
        }
        let now = Instant::now();
        press.samples.push(now, current.0 as f32, current.1 as f32);
        press.velocity = press.samples.velocity(now).0 / native.scale_factor();
        let visible = placement::visible_bounds(self.layout, &self.model.read(cx).view);
        self.native_origin = Some(native.move_pet_to(x + dx, y + dy, visible, self.layout.height));
    }

    pub(in crate::desktop_pet) fn finish_drag(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<&'static str> {
        // A button-up can arrive without a final client motion event.
        if self.press.is_some()
            && let Some(current) = self.native.as_ref().and_then(|n| n.pointer())
        {
            self.follow_pointer(current, cx);
        }
        let press = self.press.take()?;
        self.petting.release(self.started.elapsed());
        if press.moved {
            let velocity = press.samples.velocity(Instant::now());
            if !self.start_throw(velocity, cx) {
                self.save_origin(cx);
                self.landing = Some((Instant::now(), 0.));
            }
            cx.notify();
        }
        (!press.moved && press.last_pat.is_none()).then_some(press.contact)
    }

    pub(in crate::desktop_pet) fn release(&mut self, cx: &mut Context<Self>) {
        self.pointer_returned(cx);
        if let Some(contact) = self.finish_drag(cx) {
            if self.art_source == Some(ArtSource::Grave) {
                cx.defer(desktop::show_panel);
                cx.notify();
                return;
            }
            self.model.update(cx, |state, cx| {
                if state.view.hatched {
                    state.desktop_care(contact);
                } else {
                    state.poke_box();
                }
                cx.notify();
            });
        }
        cx.notify();
    }

    pub(in crate::desktop_pet) fn emoji_art(
        &mut self,
        window: &Window,
        glyph: &'static str,
    ) -> Option<Arc<gpui::RenderImage>> {
        self.emojis
            .entry(glyph)
            .or_insert_with(|| {
                SkinMask::emoji(window, glyph).map(|image| SkinMask::from_image(image, 24).image)
            })
            .clone()
    }

    pub(in crate::desktop_pet) fn walk(
        &mut self,
        now: Duration,
        eligible: bool,
        pig: f32,
        view: &PanelView,
    ) -> Option<(bool, Duration)> {
        let native = self.native.as_ref().zip(self.native_origin);
        let margin = ((self.layout.host_width - pig) * 0.5 - 7.).max(0.);
        let sample = self
            .life
            .walk(now, eligible, if native.is_some() { 300. } else { margin });
        if let Some(sample) = sample {
            if !self.walked {
                self.walk_home = self.native_origin;
                self.walk_direction = native.map_or(-self.walk_direction, |(native, (x, _))| {
                    native.toward_center(x, self.layout.width)
                });
            }
            self.walked = true;
            let offset = sample.distance * self.walk_direction;
            if let Some((native, origin)) = native
                && let Some((home_x, home_y)) = self.walk_home
            {
                let step = native.pixels(offset);
                let desired = home_x + step;
                if origin.0 != desired {
                    let visible = placement::visible_bounds(self.layout, view);
                    self.native_origin =
                        Some(native.move_pet_to(desired, home_y, visible, self.layout.height));
                }
            } else {
                self.walk_offset = offset;
            }
            let left = (self.walk_direction < 0.) != sample.returning;
            return Some((left, sample.age));
        }
        if self.walked
            && eligible
            && let (Some((native, origin)), Some(home)) = (native, self.walk_home)
            && origin != home
        {
            let visible = placement::visible_bounds(self.layout, view);
            self.native_origin =
                Some(native.move_pet_to(home.0, home.1, visible, self.layout.height));
        }
        self.walked = false;
        self.walk_home = None;
        // Wayland has a fixed toplevel origin, so settle the art back within it.
        self.walk_offset *= 0.78;
        if self.walk_offset.abs() < 0.05 {
            self.walk_offset = 0.;
        }
        None
    }
}

pub(crate) fn custom_skin_path(key: &str) -> Option<PathBuf> {
    if !piggy_core::skins::valid_key(key) || skin_art::bytes(key).is_some() {
        return None;
    }
    let path = save_root()?.join("skins").join(key).join("idle.png");
    path.is_file().then_some(path)
}

impl DesktopPet {
    pub(super) fn hit_area(
        rect: Rect,
        (x, y, pig): (f32, f32, f32),
        mirrored: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        placed(rect)
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    let part_x = (f32::from(event.position.x) - x) / pig;
                    let part_y = (f32::from(event.position.y) - y) / pig;
                    let contact =
                        contact_glyph(if mirrored { 1. - part_x } else { part_x }, part_y);
                    this.begin_drag(event.position, contact, cx);
                }),
            )
            .on_mouse_up(MouseButton::Right, |_, _, cx| {
                cx.defer(desktop::toggle_panel)
            })
    }
}
