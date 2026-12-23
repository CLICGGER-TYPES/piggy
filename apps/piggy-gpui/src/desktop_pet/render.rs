use super::*;
mod attachment;
pub(super) mod blink;
mod daily;
mod dizzy;
mod hand;
pub(super) mod ornaments;
mod region;
pub(super) mod shadow;

impl Render for DesktopPet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (mut visitors, resized) = self.prepare_surface(window, cx);
        let now = self.started.elapsed();
        let model = self.model.read(cx);
        let view = &model.view;
        piggy_ui::components::use_system_emoji(view.emoji_style == "text");
        let dead = self.art_source == Some(ArtSource::Grave);
        let boxed = !view.hatched && !dead;
        let quiet = view.quiet;
        let intensity = f32::from(view.anim_intensity) / 100.;
        let platform_pending =
            !self.wayland && self.native.is_none() && now < Duration::from_secs(2);
        let progress = activity_progress(view, &model.pomodoro, now_ms()).filter(|_| !dead);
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
            mut transform,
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
        let bath = self
            .bath_age()
            .and_then(|age| bath::Frame::sample(age, layout, pig));
        let play = self
            .play_sample()
            .and_then(|sample| play::Frame::sample(sample, layout, pig));
        let mirrored = play.as_ref().map_or(mirrored, |f| f.host.mirrored);
        let eat = self.dining_frame(layout, pig);
        let targets = eat.as_ref().map_or([None; 4], eat::Frame::targets);
        let performing = bath.is_some() || play.is_some() || eat.is_some();
        let flying = self.is_flying();
        let (height, _, squash) = self.flight_pose();
        let dizzy = self
            .dizzy_age()
            .filter(|_| !boxed && !dead && !performing && intensity > 0.)
            .map(|age| {
                dizzy::Frame::sample(
                    age,
                    pig,
                    stable_x + pig * 0.5,
                    stable_y,
                    intensity,
                    &mut transform,
                )
            });
        let ghosts = || dizzy.iter().flat_map(|frame| frame.ghosts);
        let dizzy_particles = || {
            dizzy
                .iter()
                .flat_map(|frame| frame.orbit)
                .filter(dizzy::Particle::visible)
        };
        let show_pose = bath
            .as_ref()
            .map(|f| f.pose(pig))
            .or_else(|| play.as_ref().map(|f| f.host.pose(pig)))
            .or_else(|| eat.as_ref().map(|f| f.pose(pig)));
        let (x, y) = if let Some((x, y, pose)) = show_pose {
            transform = pose;
            (x, y)
        } else {
            (stable_x + transform.x, stable_y + transform.y)
        };
        // An import can invalidate the previous resident's sprite between
        // frames. Keep a valid silhouette while the observer refreshes it.
        let mask = if let Some(preview) = self
            .cached_preview
            .filter(|_| play.is_none() && eat.is_none())
        {
            self.art_cache.get(preview).map(|pair| &pair[0])
        } else if boxed {
            None
        } else {
            let key = body_key(&self.art_keys, pose, dead);
            self.art_cache
                .get(key)
                .map(|pair| &pair[usize::from(mirrored)])
        }
        .unwrap_or(&self.box_art);
        let spirit = self.art_cache.get("soul").filter(|_| dead).map(|pair| {
            let flight =
                grave::Orbit::sample(now, layout, (x, y, pig, pig), &mut self.ghost_facing_left);
            (flight, &pair[usize::from(flight.mirrored)])
        });
        let unit = pig / mask.extent as f32;
        let left = x + mask.left * unit;
        let top = y + mask.top * unit;
        let right = x + mask.right * unit;
        let bottom = y + mask.bottom * unit;
        let center = (left + right) / 2.;
        let origin = if performing {
            (0.5, 0.5)
        } else if snap.is_some() {
            ((center - x) / pig, (bottom - y) / pig)
        } else {
            SPRITE_PIVOT
        };
        let hand = snap.filter(|_| view.pet_hand_enabled).map(|pose| {
            let frames: &mut [SkinMask] = match pose.hand_kind {
                HandKind::Pet => self.hand_frames.get_or_insert_with(load_hand_frames),
                HandKind::Shoo => self
                    .shoo_hand_frames
                    .get_or_insert_with(load_shoo_hand_frames),
            };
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
        let held = !dead && (self.flight.is_some() || self.press.as_ref().is_some_and(|p| p.moved));
        let guest_shadow = play.as_ref().map(play::Frame::shadow);
        let contact = if let Some(frame) = &eat {
            Some(frame.shadow())
        } else if let Some(frame) = &play {
            Some(frame.host.shadow(mask.bottom / mask.extent as f32))
        } else if let Some(frame) = &bath {
            shadow::Contact::bath(frame, mask.bottom / mask.extent as f32)
        } else {
            (!boxed).then(|| {
                shadow::Contact::new(
                    stable_center,
                    stable_y + mask.bottom * unit,
                    pig,
                    held,
                    height,
                    squash,
                )
            })
        };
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
            view.dead && !quiet,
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
        let mut bubble = line.filter(|_| !performing).map(|(text, visible)| {
            let hearts = self.petting.heart_headroom(now) * pig * 0.68;
            let badges = if gift { daily_height + 7. } else { 0. };
            let bottom = stable_y - 6. - badges.max(hearts);
            let mut bounds = speech.measure(window, text, stable_center, bottom, layout.host_width);
            bounds.1 = placement.speech_y(bounds, panel_open, boxed, &progress_layout);
            // Reserve the final bounds, so the anchored popup stays put.
            (visible.to_owned(), bounds)
        });
        typing |= self.speech.typing();
        let bubble_alpha = self.speech.opacity(instant, intensity > 0.);
        let daily = if !performing && !panel_open && !boxed && !dead && !quiet && !view.needs_name()
        {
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
            _ if performing || boxed || dead => None,
            (PetMotionState::Bathe, _) => None,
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

        let dress = if boxed || dead {
            Vec::new()
        } else {
            dress_overlays(
                &view.worn,
                bath.as_ref()
                    .map(|f| f.dress_bounds(mask))
                    .or_else(|| play.as_ref().map(|f| f.host.dress_bounds(mask)))
                    .or_else(|| eat.as_ref().map(|f| f.dress_bounds(mask)))
                    .unwrap_or((left, top, right - left, bottom - top)),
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
        if let Some(frame) = &dizzy {
            frame.clear_head(
                stable_y,
                [
                    progress.as_mut().map(|(_, r)| r),
                    nickname.as_mut(),
                    daily.as_mut().map(|(_, r)| r),
                    bubble.as_mut().map(|(_, r)| r),
                ],
            );
        }
        let mut sparks = if quiet || performing {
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
        if let Some(promotion) =
            ornaments::promotion(self.promote_started.filter(|_| !performing), view)
        {
            ornaments::promote(
                &mut ornaments,
                promotion,
                stable_center,
                stable_y,
                layout.height,
                intensity,
            );
        }
        if !performing && !boxed && !dead && intensity > 0. && !quiet {
            if let Some(pose) = self.petting.pest_pose(now) {
                ornaments.extend(ornaments::orbit(
                    view,
                    now,
                    stable_center,
                    stable_y,
                    pig,
                    pose,
                ));
            }
            ornaments.extend(
                self.petting
                    .hearts(now)
                    .map(|heart| ornaments::heart(heart, center, top, pig)),
            );
        }
        if !quiet && let Some((clip, age)) = idle {
            ornaments.extend(ornaments::idle_icon(clip, age, center, top));
        }
        let art = mask.image.clone();
        let previous = self.last_sprite.replace(art.clone());
        if performing || dead || intensity == 0. {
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
                    blink::blink_swap(&previous, &art, &idle[facing], &blink[facing])
                });
            self.previous_sprite = (!eyes_only).then(|| (previous, Instant::now()));
        }
        let (blend, outgoing) = blink::sprite_blend(&mut self.previous_sprite);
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
            let next = if !panel_open && self.flight.is_none() && !flying {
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
        let show_hit = bath
            .as_ref()
            .map(|frame| frame.hit)
            .or_else(|| play.as_ref().map(|f| f.host.hit()))
            .or_else(|| eat.as_ref().map(eat::Frame::hit));
        let friend_hit = play.as_ref().map(|f| f.friend.hit());
        let native_scale = window.platform_scale_factor();
        if let Some(native) = &mut self.native {
            // The Windows native region also clips composition output. Keep
            // the two deliberately painted shadows inside it while leaving
            // the surrounding clear canvas available to the desktop below.
            let painted_shadow = if boxed {
                Some((x + pig * 0.05, y + pig * 0.65 + 3., pig * 0.90, pig * 0.36))
            } else {
                contact.map(|c| c.rect)
            };
            let sprite_shape = || desktop_shape::ShapeSprite {
                rows: &mask.rows,
                rect: (x, y, pig, pig),
                pivot: origin,
                motion: transform,
            };
            let overlays = bubble
                .iter()
                .map(|(_, rect)| *rect)
                .chain(nickname)
                .chain(hint.iter().map(|(_, rect)| *rect))
                .chain(dress.iter().map(|(_, rect)| *rect))
                .chain(progress.iter().map(|(_, rect)| *rect))
                .chain(daily.iter().map(|(_, rect)| *rect))
                .chain(ornaments.iter().map(|(_, rect, _)| *rect))
                .chain(sparks.iter().map(|(_, rect, _)| *rect))
                .chain(visitor_frames.iter().flat_map(VisitorFrame::overlays))
                .chain(daily.map(|(_, rect)| {
                    // Keep the badge's soft shadow (2px offset, 4px blur)
                    // inside the native clip while preserving its clear margin.
                    (rect.0 - 4., rect.1 - 2., rect.2 + 8., rect.3 + 10.)
                }))
                .chain(painted_shadow)
                .chain(guest_shadow.map(|s| s.rect))
                .chain(dizzy_particles().map(dizzy::Particle::clip))
                .chain(
                    ghosts().flat_map(|g| g.clip(sprite_shape(), window.platform_scale_factor())),
                );
            native.shape(
                sprite_shape(),
                #[cfg(windows)]
                window,
                #[cfg(target_os = "linux")]
                (!performing).then_some((stable_x, stable_y)),
                #[cfg(target_os = "linux")]
                daily
                    .map(|(_, rect)| rect)
                    .into_iter()
                    .chain(bubble.as_ref().map(|(_, r)| *r))
                    .chain(show_hit)
                    .chain(friend_hit)
                    .chain(targets.into_iter().flatten()),
                overlays,
                hand.as_ref()
                    .map(hand::shape)
                    .into_iter()
                    .chain(bath.iter().flat_map(|f| f.shapes(native_scale)))
                    .chain(play.iter().flat_map(|f| f.shapes(native_scale)))
                    .chain(
                        eat.iter()
                            .zip(&self.meal)
                            .flat_map(|(f, m)| f.shapes(m, native_scale)),
                    ),
                visitor_frames
                    .iter()
                    .map(|visitor| desktop_shape::ShapeSprite {
                        rows: &visitor.art.rows,
                        rect: visitor.sprite,
                        pivot: SPRITE_PIVOT,
                        motion: visitor.motion,
                    })
                    .chain(
                        spirit
                            .into_iter()
                            .map(|(flight, mask)| flight.shape(mask, pig)),
                    ),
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
                friend_hit.or_else(|| spirit.map(|(flight, _)| flight.rect)),
                targets[0],
                targets[1],
                targets[2],
                targets[3],
            ];
            if let Some(hit) = show_hit {
                input[0] = Some(hit);
            }
            region::set_pet_input(
                &mut self.last_input,
                window,
                layout,
                self.flight.is_some() || flying,
                input,
                &visitor_frames,
            );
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
        let ghost_rect = spirit.map(|(flight, _)| flight.rect);
        let (behind, ahead) =
            spirit.map_or((None, None), |(flight, mask)| flight.layers(mask, layout));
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
                ornaments::render((glyph, rect, motion), image)
            })
            .collect();
        self.attach_panel(
            attachment::Anchor {
                layout,
                sprite_screen,
                stable_x,
                pig,
                anchor_top,
                speech_bottom,
                resized,
            },
            window,
            cx,
        );
        let visitor_reacting = intensity > 0.
            && visitors.iter().any(|visitor| {
                visitor.bubble.is_some() || visitor.reaction_age_secs.is_some_and(|age| age < 0.6)
            });
        let animating = performing || flying || dizzy.is_some();
        self.schedule_frame(
            window,
            cx,
            quiet && !platform_pending && !visitor_reacting && !animating,
            dead || typing
                || intensity > 0.
                || platform_pending
                || self.press.is_some()
                || animating
                || self.flight.is_some(),
        );
        let sprite = |image, opacity, dx, dy| {
            body_layer(
                image,
                (x + dx, y + dy, pig, pig),
                layout,
                transform,
                origin,
                opacity,
            )
        };
        let opacity = transform.opacity;
        div()
            .size_full()
            .relative()
            .children(
                eat.iter()
                    .zip(&self.meal)
                    .flat_map(|(f, m)| f.layers(layout, m, false)),
            )
            .when_some(guest_shadow, |root, s| root.child(s.render()))
            .when_some(contact, |root, shadow| root.child(shadow.render()))
            .children(bath.iter().flat_map(bath::Frame::behind))
            .children(ghosts().map(|g| sprite(art.clone(), g.alpha * opacity, g.x, g.y)))
            .when(boxed && (cfg!(windows) || self.native.is_none()), |root| {
                root.child(placed((x, y, pig, pig)).child(box_shadow(pig)))
            })
            .when_some(outgoing, |root, image| {
                root.child(sprite(image, (1. - blend * blend) * opacity, 0., 0.))
            })
            .id("pet-surface")
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if *hovered && this.flight.as_ref().is_some_and(|f| f.left_window) {
                    this.pointer_returned(cx);
                }
            }))
            .children(behind)
            .children(play.iter().filter_map(|f| f.layer(layout, false)))
            .child(sprite(art, blend * opacity, 0., 0.))
            .children(ahead)
            .children(
                eat.iter()
                    .zip(&self.meal)
                    .flat_map(|(f, m)| f.layers(layout, m, true)),
            )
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
            .children(
                [
                    show_hit.or(Some((
                        left - 2.,
                        top - 2.,
                        right - left + 4.,
                        bottom - top + 4.,
                    ))),
                    ghost_rect,
                    friend_hit,
                ]
                .into_iter()
                .flatten()
                .chain(targets.into_iter().flatten())
                .map(|rect| Self::hit_area(rect, (x, y, pig), mirrored, cx)),
            )
            .children(dress.into_iter().map(|(glyph, rect)| {
                placed(rect)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(emoji_span(glyph, rect.2 * 0.88))
            }))
            .children(play.iter().filter_map(|f| f.layer(layout, true)))
            .children(play.iter().flat_map(|f| f.effects(layout)))
            .children(bath.iter().flat_map(bath::Frame::ahead))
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
            .children(ornaments)
            .children(dizzy_particles().map(dizzy::Particle::render))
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
