use super::*;
mod daily;
mod hand;

// Source-over blending two partially transparent copies dims even opaque
// body pixels. The paired expressions share a silhouette and must replace
// one another at full opacity, in both directions and for either facing.
pub(super) fn blink_swap(
    previous: &Arc<gpui::RenderImage>,
    current: &Arc<gpui::RenderImage>,
    idle: &SkinMask,
    blink: &SkinMask,
) -> bool {
    (Arc::ptr_eq(previous, &idle.image) && Arc::ptr_eq(current, &blink.image))
        || (Arc::ptr_eq(previous, &blink.image) && Arc::ptr_eq(current, &idle.image))
}

impl Render for DesktopPet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (mut visitors, resized) = self.prepare_surface(window, cx);
        let width = self.layout.width;
        let now = self.started.elapsed();
        let model = self.model.read(cx);
        let view = &model.view;
        piggy_ui::components::use_system_emoji(view.emoji_style == "text");
        let boxed = !view.hatched;
        let dead = view.dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let platform_pending =
            !self.wayland && self.native.is_none() && now < Duration::from_secs(2);
        let progress = activity_progress(view, &model.pomodoro, now_ms());
        let sick = !boxed && !dead && (view.needed_cure.is_some() || view.health <= 1);
        let feedback = model
            .desktop_feedback
            .as_ref()
            .filter(|feedback| feedback.started.elapsed() < REACTION_TIME);
        let pig = sprite_size(view);
        let motion::Frame {
            effect,
            celebration,
            snap,
            idle,
            state,
            instant,
            pose,
            mirrored,
            stable_x,
            stable_y,
            transform,
        } = self.advance_motion(window, cx, now, feedback, progress, sick);
        let layout = self.layout;
        #[cfg(target_os = "linux")]
        let (layout, stable_y) = {
            let shift = self.native.as_ref().map_or(0, |n| n.sprite_shift()) as f32
                / window.platform_scale_factor();
            (
                PetLayout {
                    baseline: layout.baseline + shift,
                    ..layout
                },
                stable_y + shift,
            )
        };
        let eat = self
            .eat
            .as_ref()
            .filter(|fx| !boxed && !dead && fx.active());
        let x = stable_x + transform.x;
        let y = stable_y + transform.y;
        // An import can invalidate the previous resident's sprite between
        // frames. Keep a valid silhouette while the observer refreshes it.
        let mask = if let Some(preview) = self.cached_preview {
            self.art_cache.get(preview).map(|pair| &pair[0])
        } else if boxed {
            None
        } else {
            let key = if dead {
                "soul"
            } else {
                &self.art_keys[pose as usize]
            };
            self.art_cache
                .get(key)
                .map(|pair| &pair[usize::from(mirrored)])
        }
        .unwrap_or(&self.box_art);
        let unit = pig / mask.extent as f32;
        let left = x + mask.left * unit;
        let top = y + mask.top * unit;
        let right = x + mask.right * unit;
        let bottom = y + mask.bottom * unit;
        let center = (left + right) / 2.;
        let origin = if snap.is_some() {
            ((center - x) / pig, (bottom - y) / pig)
        } else {
            SPRITE_PIVOT
        };
        let hand = snap.filter(|_| view.pet_hand_enabled).map(|pose| {
            let frames = self.hand_frames.get_or_insert_with(load_hand_frames);
            let (mut rect, pivot) = hand_geometry(pose, (left, top, right, bottom));
            if let Some((u, v)) = model.device.contact(skin_art::look(view).0) {
                let u = if mirrored { 1. - u } else { u };
                rect.0 += x + u * pig - center;
                rect.1 += y + v * pig - top;
            }
            let frame = &mut frames[pose.frame];
            if let Some(native) = &self.native {
                frame.resize_mask(native.pixels(rect.2).max(1) as u32);
            }
            (frame, rect, pivot, pose.degrees)
        });
        let stable_center = stable_x + pig / 2.;
        let scale = f32::from(view.bubble_scale) / 100.;
        let speech = SpeechStyle::new(scale);
        let hint = boxed.then(|| {
            (
                model.box_prompt(),
                centered_pill(
                    layout.host_width,
                    stable_center,
                    stable_y + pig + 4.,
                    (87. * scale).ceil(),
                    (14. * scale).ceil() + 10.,
                ),
            )
        });
        let chat = model
            .online
            .host_bubble()
            .filter(|line| !line.trim().is_empty());
        // The same chat appears in both windows. When the scene is open
        // its actor timeline owns chat audio, including panel-only launches.
        let scene_open = model.runtime_3d.stage() == runtime_3d::Stage::Open;
        let scene_voices_chat = scene_open && chat.is_some();
        let line = self.speech.advance(
            instant,
            chat,
            model.desktop_feedback.as_ref(),
            dead && !quiet,
            |sound| {
                let silently_proactive = chat.is_none()
                    && model.view.idle_bubble_silent
                    && model
                        .desktop_feedback
                        .as_ref()
                        .is_some_and(|feedback| feedback.proactive);
                if !scene_voices_chat && !silently_proactive {
                    model.chirp(sound);
                }
            },
        );
        let mut typing = motion::advance_visitor_speech(
            &mut self.visitor_speech,
            &mut visitors,
            model,
            instant,
            scene_open,
        );
        let gift = !boxed && !dead && !quiet && !view.needs_name() && view.daily.unclaimed > 0;
        let daily_height = (16. * scale).ceil() + 12.;
        let panel_open = desktop::pet_panel_open(cx);
        let style = view.progress_bar_style;
        let pixels_per_unit = self.native.as_ref().map(|_| window.platform_scale_factor());
        let sprite_screen = self
            .native
            .as_ref()
            .zip(self.native_origin)
            .map(|(native, origin)| native.screen_anchor(origin, stable_x, stable_y, pig, pig));
        let placement = placement::Frame::new(
            sprite_screen,
            pixels_per_unit,
            layout,
            stable_x,
            stable_y,
            pig,
        );
        let progress_layout = placement.progress(progress, style, scale);
        let mut bubble = line.map(|(text, visible)| {
            let bottom = stable_y - 6. - if gift { daily_height + 7. } else { 0. };
            let mut bounds = speech.measure(window, text, stable_center, bottom, layout.host_width);
            bounds.1 = placement.speech_y(bounds, panel_open, boxed, &progress_layout);
            // Reserve the final bounds, so the anchored popup stays put.
            (visible.to_owned(), bounds)
        });
        typing |= self.speech.typing();
        let bubble_alpha = self.speech.opacity(instant, intensity > 0.);
        let daily = if !panel_open && !boxed && !dead && !quiet && !view.needs_name() {
            match (
                view.birthday_today && !view.cake_taken,
                view.daily.unclaimed > 0,
                bubble.is_none(),
            ) {
                (true, _, true) => Some(DailyReward::Cake),
                (_, true, _) => Some(DailyReward::Gift),
                (false, false, true) if view.daily.can_sign_in => Some(DailyReward::SignIn),
                _ => None,
            }
        } else {
            None
        };
        let mut daily = daily.map(|reward| {
            (
                reward,
                centered_pill(
                    layout.host_width,
                    stable_center,
                    stable_y - daily_height - 5.,
                    (44. * scale).ceil() + 24.,
                    daily_height,
                ),
            )
        });
        let fishing = view.auto_fish
            || matches!(
                model.fishing_phase,
                FishingPhase::Waiting(_) | FishingPhase::Bite(_) | FishingPhase::Fight { .. }
            );
        let prop_icon = match (state, effect) {
            _ if boxed || dead => None,
            (PetMotionState::Bathe, _) => Some("🫧"),
            (PetMotionState::Play, Some((sound::Effect::Pet, _))) => Some("❤️"),
            (PetMotionState::Play, Some((sound::Effect::Play, _))) => Some("🎾"),
            (PetMotionState::Sleep, _) => Some("💤"),
            _ => feedback
                .and_then(|f| f.prop)
                .or_else(|| {
                    progress
                        .filter(|p| !matches!(p.kind, ActivityKind::Pomodoro))
                        .map(|p| p.icon)
                })
                .or(fishing.then_some("🎣")),
        };
        let prop = prop_icon.map(|icon| {
            let motion = match progress.map(|p| p.kind) {
                Some(ActivityKind::Trip) => Clip::TripProp,
                Some(ActivityKind::Study) => Clip::StudyProp,
                _ => Clip::Prop,
            }
            .sample(now, intensity);
            let edge = (pig * 0.38).clamp(22., 34.);
            let px = (right + motion.x).min(layout.host_width - edge - 3.);
            (
                icon,
                (px, stable_y + pig * 0.12 + motion.y, edge, edge),
                motion,
            )
        });
        let food = eat.map(|fx| fx.frame(left, top, bottom, pig, intensity));
        let promote = self
            .promote_started
            .filter(|start| {
                intensity > 0. && !quiet && start.elapsed() < Duration::from_millis(1800)
            })
            .map(|start| {
                (
                    start.elapsed(),
                    match view.form.trim_start_matches("pig-") {
                        "king" => "👑",
                        "devil" => "😈",
                        _ => "✨",
                    },
                )
            });
        let dress = if boxed || dead {
            Vec::new()
        } else {
            dress_overlays(
                &view.worn,
                (left, top, right - left, bottom - top),
                mirrored,
            )
        };
        let below = panel_open && !boxed && bubble.is_some();
        let mut progress = progress
            .filter(|_| !below)
            .zip(progress_layout.size)
            .zip(progress_layout.y)
            .map(|((progress, (w, h)), y)| {
                (
                    progress,
                    centered_pill(layout.host_width, stable_center, y, w, h),
                )
            });
        let name = model
            .online
            .client
            .as_ref()
            .and_then(|client| {
                client
                    .room()?
                    .player(&client.session_info()?.player_id)
                    .map(online_player_name)
            })
            .unwrap_or(&view.name)
            .to_owned();
        let show_names = model.device.show_names
            && !boxed
            && model.online.state() == piggy_room_client::client::ConnectionState::Joined;
        let mut nickname = (show_names && !below).then(|| {
            let max_w = (pig + 44.).ceil();
            centered_pill(
                layout.host_width,
                stable_center,
                progress.map_or(layout.baseline + 3., |(_, r)| r.1 + r.3 + 3.),
                name_pill_width(&name, scale, max_w),
                (12. * scale).ceil() + 10.,
            )
        });
        placement.place_overlays(&mut progress, &mut nickname, &mut daily, &mut bubble);
        let mut sparks = if quiet {
            Vec::new()
        } else {
            effect
                .into_iter()
                .chain(celebration)
                .flat_map(|(effect, age)| particles(effect, age, intensity, center, top))
                .collect()
        };
        if let Some(glyph) = feedback.and_then(|feedback| feedback.contact)
            && let Some(first) = sparks.first_mut()
        {
            first.0 = glyph;
        }
        let mut ornaments = Vec::new();
        ornaments.extend(prop);
        if let Some((age, glyph)) = promote {
            ornaments.push((
                glyph,
                (stable_center - 23., stable_y - 13., 46., 46.),
                Clip::Promote.sample(age, intensity),
            ));
            for index in 0..6 {
                let offset = Duration::from_millis(index * 72);
                if let Some(age) = age.checked_sub(offset) {
                    let phase = (age.as_secs_f32() / 1.35).min(1.);
                    let x = 7. + index as f32 * 27. + phase * 9. * intensity;
                    let y = -18. + phase * phase * layout.height * 1.15;
                    ornaments.push((
                        if index % 2 == 0 { glyph } else { "✨" },
                        (x, y, 20., 20.),
                        Transform {
                            degrees: (phase * 45. - 15.) * intensity,
                            opacity: (phase / 0.12).min(1.) * (1. - phase),
                            ..Default::default()
                        },
                    ));
                }
            }
        }
        if sick && intensity > 0. && !quiet {
            let phase = now.as_secs_f32() / 3.2 * std::f32::consts::TAU;
            ornaments.push((
                "🦠",
                (
                    stable_center + phase.cos() * 26.,
                    stable_y + phase.sin() * 8.,
                    13.,
                    13.,
                ),
                Transform {
                    degrees: phase.sin() * 20. * intensity,
                    ..Default::default()
                },
            ));
        }
        if let Some((clip, age)) = idle
            && age < Duration::from_millis(1100)
            && !quiet
        {
            let glyph = match clip {
                Clip::Roll => "💫",
                Clip::Scratch => "〰️",
                Clip::Butterfly => "🦋",
                Clip::Look => "❓",
                Clip::Bubbles => "🫧",
                _ => "✨",
            };
            if clip != Clip::Nap {
                let phase = age.as_secs_f32() / 1.1;
                ornaments.push((
                    glyph,
                    (center + 18., top - 30. * phase, 16., 16.),
                    Transform {
                        opacity: (phase / 0.18).min(1.) * (1. - phase),
                        ..Default::default()
                    },
                ));
            }
        }
        let art = mask.image.clone();
        let previous = self.last_sprite.replace(art.clone());
        if intensity == 0. {
            self.previous_sprite = None;
        } else if let Some(previous) = previous
            && !Arc::ptr_eq(&art, &previous)
        {
            let facing = usize::from(mirrored);
            let eyes_only = self
                .art_cache
                .get(&self.art_keys[Pose::Idle as usize])
                .zip(self.art_cache.get(&self.art_keys[Pose::Blink as usize]))
                .is_some_and(|(idle, blink)| {
                    blink_swap(&previous, &art, &idle[facing], &blink[facing])
                });
            self.previous_sprite = (!eyes_only).then(|| (previous, Instant::now()));
        }
        let mut blend = 1.;
        let mut outgoing = None;
        if let Some((previous, started)) = &self.previous_sprite {
            blend = pose_blend(started.elapsed());
            if blend < 1. {
                outgoing = Some(previous.clone());
            } else {
                self.previous_sprite = None;
            }
        }
        let visitor_frames: Vec<_> = visitors
            .iter()
            .enumerate()
            .map(|(index, visitor)| {
                VisitorFrame::new(
                    visitor,
                    &self.visitor_art[visitor_art_key(visitor)],
                    (index, layout),
                    now,
                    intensity,
                    scale.min(1.2),
                    show_names,
                )
            })
            .collect();
        // The panel can replace the speech popup before the next render. Its
        // first xdg_positioner must already reserve the inline line, because
        // reposition requests before the initial configure are ignored.
        let inline_bottom = bubble
            .as_ref()
            .filter(|_| !boxed)
            .map(|(_, rect)| layout.baseline + 3. + rect.3);
        if self.moved_on_wayland {
            let next = if !panel_open && self.flight.is_none() {
                bubble.take().map(|(text, (_, _, w, h))| FloatingSpeech {
                    style: speech,
                    text,
                    size: size(px(w), px(h)),
                    alpha: bubble_alpha,
                })
            } else {
                None
            };
            if self.floating_speech != next {
                self.floating_speech.clone_from(&next);
                cx.defer(move |cx| desktop::sync_speech(next, cx));
            }
        }
        if let Some(native) = &mut self.native {
            // The Windows native region also clips composition output. Keep
            // the two deliberately painted shadows inside it while leaving
            // the surrounding clear canvas available to the desktop below.
            let painted_shadow = if boxed {
                Some((x + pig * 0.05, y + pig * 0.65 + 3., pig * 0.90, pig * 0.36))
            } else if !dead {
                Some((
                    stable_center - pig * 0.30,
                    layout.baseline - pig * 0.085,
                    pig * 0.60,
                    pig * 0.085,
                ))
            } else {
                None
            };
            let overlays = bubble
                .iter()
                .map(|(_, rect)| *rect)
                .chain(nickname)
                .chain(hint.iter().map(|(_, rect)| *rect))
                .chain(dress.iter().map(|(_, rect)| *rect))
                .chain(progress.iter().map(|(_, rect)| *rect))
                .chain(daily.iter().map(|(_, rect)| *rect))
                .chain(food.iter().map(|f| f.bounds))
                .chain(ornaments.iter().map(|(_, rect, _)| *rect))
                .chain(sparks.iter().map(|(_, rect, _)| *rect))
                .chain(visitor_frames.iter().flat_map(VisitorFrame::overlays))
                .chain(daily.map(|(_, rect)| {
                    // Keep the badge's soft shadow (2px offset, 4px blur)
                    // inside the native clip while preserving its clear margin.
                    (rect.0 - 4., rect.1 - 2., rect.2 + 8., rect.3 + 10.)
                }))
                .chain(painted_shadow);
            native.shape(
                desktop_shape::ShapeSprite {
                    rows: &mask.rows,
                    rect: (x, y, pig, pig),
                    pivot: origin,
                    motion: transform,
                },
                #[cfg(windows)]
                window,
                #[cfg(target_os = "linux")]
                (stable_x, stable_y),
                #[cfg(target_os = "linux")]
                daily
                    .map(|(_, rect)| rect)
                    .into_iter()
                    .chain(bubble.as_ref().map(|(_, r)| *r)),
                overlays,
                hand.as_ref()
                    .map(|(frame, rect, pivot, degrees)| desktop_shape::ShapeSprite {
                        rows: &frame.rows,
                        rect: *rect,
                        pivot: *pivot,
                        motion: Transform {
                            degrees: *degrees,
                            ..Transform::default()
                        },
                    }),
                visitor_frames
                    .iter()
                    .map(|visitor| desktop_shape::ShapeSprite {
                        rows: &visitor.art.rows,
                        rect: visitor.sprite,
                        pivot: SPRITE_PIVOT,
                        motion: visitor.motion,
                    }),
            );
        } else if self.wayland {
            // Blinks use the resting silhouette, and transforms of either
            // the hand or body never change the input rectangle.
            let hit = if pose == Pose::Blink {
                self.art_cache
                    .get(&self.art_keys[Pose::Idle as usize])
                    .map_or(mask, |pair| &pair[usize::from(mirrored)])
            } else {
                mask
            };
            let mut input = [
                Some((
                    stable_x + hit.left * unit,
                    stable_y + hit.top * unit,
                    (hit.right - hit.left) * unit,
                    (hit.bottom - hit.top) * unit,
                )),
                bubble.as_ref().map(|(_, rect)| *rect),
                hint.map(|(_, rect)| rect),
                progress.map(|(_, rect)| rect),
                daily.map(|(_, rect)| rect),
                None,
                None,
                None,
            ];
            // A move may be grabbed right at the edge of the sprite. Keep
            // pointer re-entry possible until the compositor gives it back.
            if self.flight.is_some() {
                input[0] = Some((0., 0., self.layout.width, self.layout.height));
            }
            for (index, visitor) in visitor_frames.iter().enumerate() {
                input[5 + index] = Some(visitor.sprite);
            }
            if self
                .last_input
                .as_ref()
                .is_none_or(|last| input_changed(last, &input))
            {
                let region: Vec<_> = input
                    .into_iter()
                    .enumerate()
                    .filter_map(|(index, rect)| {
                        rect.map(|rect| {
                            input_bounds(
                                rect,
                                if index < 5 { layout.host_width } else { width },
                                layout.height,
                            )
                        })
                    })
                    .collect();
                window.set_input_region(&region);
                self.last_input = Some(input);
            }
        }
        let (anchor_top, speech_bottom) = placement.anchor_bounds(
            INPUT_MARGIN,
            [
                bubble.as_ref().map(|(_, rect)| *rect),
                hint.map(|(_, rect)| rect),
                nickname,
                progress.map(|(_, rect)| rect),
                daily.map(|(_, rect)| rect),
            ]
            .into_iter()
            .flatten(),
            inline_bottom,
        );
        let anchor_bottom = speech_bottom;
        let screen = self
            .native
            .as_ref()
            .zip(self.native_origin)
            .map(|(native, origin)| {
                native.screen_anchor(
                    origin,
                    stable_x,
                    anchor_top,
                    pig,
                    anchor_bottom - anchor_top,
                )
            });
        if screen.is_some() || self.wayland {
            let (inset, height) = popup_geometry(anchor_top, anchor_bottom, layout.height);
            let (_, speech_height) = popup_geometry(anchor_top, speech_bottom, layout.height);
            // Use the resting sprite for the inset, independent of speech.
            let left_inset = layout
                .offset()
                .0
                .min(((layout.host_width - pig) / 2. - INPUT_MARGIN).max(0.))
                .floor();
            if self.wayland {
                window.set_transparent_insets(px(left_inset), px(inset));
                if resized {
                    window.resize(layout.size());
                }
            }
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(height)),
                ),
                speech_anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(speech_height)),
                ),
                screen,
                sprite_screen,
            };
            if self.last_attachment != Some(pet) || !desktop::panel_is_attached(cx) {
                self.last_attachment = Some(pet);
                if self.wayland {
                    // A positioner must be inside the *committed* parent
                    // geometry. Mutter dismisses the popup if we race the
                    // new buffer when growing the pet or its speech margins.
                    cx.on_next_frame(window, move |this, _, cx| {
                        if this.last_attachment == Some(pet) {
                            desktop::update_attachment(pet, cx);
                        }
                    });
                    window.request_animation_frame();
                } else {
                    cx.defer(move |cx| desktop::update_attachment(pet, cx));
                }
            }
        }

        let hand =
            hand.map(|(frame, rect, pivot, angle)| (frame.image.clone(), rect, pivot, angle));
        let visitor_elements: Vec<_> = visitor_frames
            .iter()
            .map(|visitor| visitor.render(cx))
            .collect();
        let ornaments: Vec<_> = ornaments
            .into_iter()
            .map(|(glyph, rect, motion)| {
                let image = self.emoji_art(window, glyph);
                (glyph, rect, motion, image)
            })
            .collect();
        let visitor_reacting = intensity > 0.
            && visitors.iter().any(|visitor| {
                visitor.bubble.is_some() || visitor.reaction_age_secs.is_some_and(|age| age < 0.6)
            });
        self.schedule_frame(
            window,
            cx,
            quiet && !platform_pending && !visitor_reacting,
            typing
                || intensity > 0.
                || platform_pending
                || self.press.is_some()
                || self.flight.is_some()
                || food.is_some(),
        );
        let sprite = |image: Arc<gpui::RenderImage>, opacity: f32| {
            placed((0., 0., layout.host_width, layout.height))
                .opacity(opacity)
                .child(
                    gpui::canvas(
                        |_, _, _| (),
                        move |bounds, (), window, _| {
                            // Flexbox aligns to whole pixels. The canvas leaves the
                            // sprite's origin and scale fractional for GPU sampling.
                            let base = Bounds::new(
                                bounds.origin + point(px(x), px(y)),
                                size(px(pig), px(pig)),
                            );
                            paint_sprite(window, base, image, transform, origin);
                        },
                    )
                    .size_full(),
                )
        };
        let opacity = transform.opacity;
        div()
            .size_full()
            .relative()
            .when(!boxed && !dead, |root| {
                root.child(
                    placed((
                        stable_center - pig * 0.30,
                        layout.baseline - pig * 0.085,
                        pig * 0.60,
                        pig * 0.085,
                    ))
                    .rounded_full()
                    .bg(gpui::rgba(0x39230f25)),
                )
            })
            .when(boxed && (cfg!(windows) || self.native.is_none()), |root| {
                root.child(placed((x, y, pig, pig)).child(box_shadow(pig)))
            })
            .when_some(outgoing, |root, image| {
                root.child(sprite(image, (1. - blend * blend) * opacity))
            })
            .id("pet-surface")
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered && this.flight.as_ref().is_some_and(|f| f.left_window) {
                    this.pointer_returned(cx);
                }
            }))
            .child(sprite(art, blend * opacity))
            .children(food.map(|f| f.render()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.release(cx);
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.release(cx)),
            )
            .on_mouse_move(cx.listener(|this, event, window, cx| this.drag(event, window, cx)))
            .child(
                placed((left - 2., top - 2., right - left + 4., bottom - top + 4.))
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
                    }),
            )
            .children(dress.into_iter().map(|(glyph, rect)| {
                placed(rect)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(emoji_span(glyph, rect.2 * 0.88))
            }))
            .when_some(hand, |root, hand| root.child(hand::layer(hand, layout)))
            .when_some(hint, |root, (line, bounds)| {
                root.child(
                    pill((
                        bounds.0,
                        bounds.1 + Clip::Hint.sample(now, intensity).y,
                        bounds.2,
                        bounds.3,
                    ))
                    .px(px(9.))
                    .py(px(4.))
                    .whitespace_nowrap()
                    .text_size(px(10. * scale))
                    .line_height(px((14. * scale).ceil()))
                    .font_weight(FontWeight::BOLD)
                    .child(emoji_label(line.into(), 10. * scale)),
                )
            })
            .when_some(nickname, |root, rect| {
                root.child(visitor_pill(rect, &name, 1, scale))
            })
            .when_some(bubble, |root, (line, bounds)| {
                root.child(speech.render(bounds, line, bubble_alpha))
            })
            .when_some(progress, |root, (progress, rect)| {
                root.child(activity_pill(progress, rect, style, scale))
            })
            .children(ornaments.into_iter().map(|(glyph, rect, motion, image)| {
                let overlay = placed(rect).opacity(motion.opacity);
                match image {
                    Some(image) => overlay.child(
                        gpui::canvas(
                            |_, _, _| (),
                            move |bounds, (), window, _| {
                                paint_sprite(window, bounds, image.clone(), motion, SPRITE_PIVOT);
                            },
                        )
                        .size_full(),
                    ),
                    None => overlay.child(emoji_span(glyph, rect.2)),
                }
            }))
            .when_some(daily, |root, (reward, bounds)| {
                root.child(self.daily_badge(reward, bounds, now, intensity, scale, cx))
            })
            .children(sparks.into_iter().map(|(glyph, rect, opacity)| {
                placed(rect)
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(opacity)
                    .child(emoji_span(glyph, 12.))
            }))
            .children(visitor_elements)
    }
}
