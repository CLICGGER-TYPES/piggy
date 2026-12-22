use super::*;

#[test]
fn proactive_bubble_frequency_uses_all_four_durations_and_defaults_to_normal() {
    assert_eq!(bubble_interval("frequent"), Duration::from_secs(60));
    assert_eq!(bubble_interval("normal"), Duration::from_secs(180));
    assert_eq!(bubble_interval("occasional"), Duration::from_secs(480));
    assert_eq!(bubble_interval("rare"), Duration::from_secs(1200));
    assert_eq!(bubble_interval("unknown"), TALK_INTERVAL);
}

#[test]
fn activity_quiet_settings_cover_each_activity_and_only_enabled_keys() {
    let settings = serde_json::json!({
        "study": true,
        "work": true,
        "travel": true,
        "sleep": true
    });
    for key in ["study", "work", "travel", "sleep"] {
        assert!(care::any_activity_is_bubble_quiet([key], &settings));
    }
    assert!(care::any_activity_is_bubble_quiet(
        ["study", "work"],
        &settings
    ));
    assert!(!care::any_activity_is_bubble_quiet(
        ["study"],
        &serde_json::json!({"study": false, "work": true})
    ));
}

#[test]
fn silent_proactive_bubbles_remain_silent_while_manual_reactions_are_audible() {
    let mut p = PiggyPanel::new();
    p.view.hatched = true;
    p.view.onboarding_done = true;
    p.view.dead = false;
    p.view.idle_bubble_silent = true;
    p.view.bubble_frequency = "occasional".into();
    assert!(p.try_idle_talk(Instant::now(), false));
    assert!(p.desktop_feedback.as_ref().unwrap().proactive);
    assert!(p.talk.next.unwrap() >= Instant::now() + Duration::from_secs(479));
    p.pet_line(PetMotionState::Speak, "手动互动".into());
    assert!(!p.desktop_feedback.as_ref().unwrap().proactive);
    assert!(p.talk.next.unwrap() >= Instant::now() + Duration::from_secs(479));
}

#[test]
fn manual_reaction_schedule_uses_selected_non_default_frequency() {
    let mut p = PiggyPanel::new();
    p.view.bubble_frequency = "rare".into();
    p.pet_line(PetMotionState::Speak, "手动说话".into());
    assert!(p.talk.next.unwrap() >= Instant::now() + Duration::from_secs(1199));
}

#[test]
fn bubble_preferences_default_and_round_trip_in_nested_settings() {
    let mut save = NativeSave::empty();
    let default_view = PanelView::from_native(&save);
    assert_eq!(default_view.bubble_frequency, "normal");
    assert!(!default_view.idle_bubble_silent);
    assert_eq!(default_view.voice_style, "mixed");

    save.pig["settings"] = serde_json::json!({
        "bubbleFrequency": "rare",
        "idleBubbleSilent": true,
        "bubbleQuietActivities": {"study": true, "sleep": true},
        "voiceStyle": "oink"
    });
    let view = PanelView::from_native(&save);
    assert_eq!(view.bubble_frequency, "rare");
    assert!(view.idle_bubble_silent);
    assert!(view.bubble_quiet_activities["study"].as_bool().unwrap());
    assert!(view.bubble_quiet_activities["sleep"].as_bool().unwrap());
    assert_eq!(view.voice_style, "oink");
}

#[test]
fn speech_headroom_is_outside_window_geometry_at_every_pet_scale() {
    for percent in save::PET_SCALE {
        let top = BASELINE - PIG_SIZE * percent as f32 / 100.;
        let (inset, height) = popup_geometry(top - INPUT_MARGIN, BASELINE, HEIGHT);
        assert!((top - inset - INPUT_MARGIN - desktop_placement::GAP).abs() <= 0.51);
        assert_eq!(inset + height, BASELINE + desktop_placement::GAP);
        assert!(height > 0. && inset + height <= HEIGHT);
    }
    assert_eq!(popup_geometry(151., BASELINE, HEIGHT), (141., 96.));
}

#[test]
fn margins_keep_extreme_scales_inside_the_host_and_input_region() {
    let mut view = PanelView::demo();
    for pet in [50, 100, 180, 220, 250] {
        for bubble in [70, 100, 185, 220] {
            view.scene_scale = pet;
            view.bubble_scale = bubble;
            let layout = PetLayout::new(&view, 3);
            let pig = sprite_size(&view);
            let x = (layout.host_width - pig) / 2.;
            let y = layout.baseline - pig;
            let hit = input_bounds((x, y, pig, pig), layout.host_width, layout.height);
            assert!(hit.left() > px(0.) && hit.right() < px(layout.host_width));
            assert!(hit.contains(&point(px(x + pig / 2.), px(y + pig / 2.))));
            let speech = SpeechStyle::new(f32::from(bubble) / 100.);
            assert!(speech.max_width + 6. <= layout.host_width);
            assert!(y > speech.limit + 20.);
            let (inset, h) = popup_geometry(
                y - INPUT_MARGIN,
                layout.baseline + speech.limit + 3.,
                layout.height,
            );
            assert!(inset + h <= layout.height && inset < y);
            assert_eq!(layout.width, layout.host_width + 3. * VISITOR_SLOT);
        }
    }
}

#[test]
fn idle_talk_repeats_and_yields_to_quiet_care_and_chat() {
    let mut p = PiggyPanel::new();
    p.view.hatched = true;
    p.view.onboarding_done = true;
    p.view.dead = false;
    p.view.quiet = false;
    let now = Instant::now();
    assert!(p.try_idle_talk(now, false));
    assert!(!p.try_idle_talk(now + TALK_INTERVAL - Duration::from_secs(1), false));
    let next = now + TALK_INTERVAL;
    p.view.quiet = true;
    assert!(!p.try_idle_talk(next, false));
    p.view.quiet = false;
    p.view.dead = true;
    assert!(!p.try_idle_talk(next, false));
    p.view.dead = false;
    p.view.hatched = false;
    assert!(!p.try_idle_talk(next, false));
    p.view.hatched = true;
    assert!(!p.try_idle_talk(next, true));
    assert!(p.try_idle_talk(next, false));
    p.online.speak_locally("我", "在吗".into());
    assert!(!p.try_idle_talk(next + TALK_INTERVAL, false));
}

#[test]
fn actual_food_is_preserved_even_when_stats_are_full() {
    let mut panel = PiggyPanel::new();
    panel.view.hatched = true;
    panel.view.sound_on = false;
    panel.view.satiety = 100;
    panel.view.inventory = vec![("bread".into(), 1)];
    panel.use_bag_item("bread");
    assert_eq!(
        panel
            .desktop_feedback
            .as_ref()
            .and_then(|fx| fx.food.as_deref()),
        Some("🍞")
    );
    panel.apply_change(PendingChange::FishAction {
        coins: 0,
        satiety: 100,
        happiness: 100,
        fish_list: serde_json::json!([]),
        food: Some("🐟".into()),
    });
    assert_eq!(
        panel
            .desktop_feedback
            .as_ref()
            .and_then(|fx| fx.food.as_deref()),
        Some("🐟")
    );
}

#[test]
fn compositor_release_lands_once_even_after_a_long_drag_or_quick_flick() {
    let now = Instant::now();
    let start = || {
        Some(InteractiveMove {
            started: now,
            returned: false,
            left_window: true,
        })
    };
    let mut flight = start();
    let mut landing = None;
    let held = now + Duration::from_secs(2);
    assert!(!land_if_released(&mut flight, &mut landing, false, held));
    assert!(land_if_released(&mut flight, &mut landing, true, held));
    assert!(flight.is_none());
    assert!(!land_if_released(
        &mut flight,
        &mut landing,
        true,
        held + Duration::from_millis(10)
    ));
    assert_eq!(landing, Some((held, 0.)));
    flight = start();
    assert!(!land_if_released(
        &mut flight,
        &mut landing,
        true,
        now + Duration::from_millis(20)
    ));
    assert!(land_if_released(
        &mut flight,
        &mut landing,
        false,
        now + Duration::from_millis(50)
    ));
}

#[test]
fn a_stroke_accumulates_without_starting_a_drag_then_drag_uses_net_distance() {
    let t = Instant::now();
    let start = point(px(10.), px(12.));
    let mut press = Press {
        local: start,
        pointer: None,
        last_pointer: None,
        samples: Default::default(),
        origin: None,
        moved: false,
        last: start,
        stroke_started: t,
        stroke_distance: 0.,
        last_pat: None,
        began: t,
        last_move: t,
        velocity: 0.,
        contact: "❤️",
    };
    let mut pats = 0;
    for i in 0..100 {
        let x = if i % 2 == 0 { 13.5 } else { 6.5 };
        pats += usize::from(press.motion(point(px(x), px(12.)), t + Duration::from_millis(i * 5)));
    }
    assert_eq!(pats, 1);
    assert!(!press.moved);
    assert!(!press.motion(point(px(13.), px(15.)), t + Duration::from_millis(501)));
    assert!(press.moved);
}

#[test]
fn desktop_pet_position_is_independent_and_old_saves_can_omit_it() {
    let mut save = NativeSave::empty();
    save.pig = serde_json::json!({"windowX": 50, "windowY": 90});
    assert_eq!(position(Some(&save)), None);
    save.pig["desktopPetX"] = 100.into();
    save.pig["desktopPetY"] = 200.into();
    assert_eq!(position(Some(&save)), Some((100, 200)));
}

#[test]
fn input_region_only_updates_for_movement_or_visible_overlay_changes() {
    let resting = [Some((45., 28., 72., 60.)), None, None, None, None];
    let mut moved = resting;
    moved[0] = Some((48.5, 31.5, 72., 60.));
    assert!(!input_changed(&resting, &moved));
    moved[0] = Some((49., 28., 72., 60.));
    assert!(input_changed(&resting, &moved));
    let mut bubble = resting;
    bubble[1] = Some((35., 4., 92., 20.));
    assert!(input_changed(&resting, &bubble));
    assert!(input_changed(&bubble, &resting));
}

#[test]
fn speech_reserves_whole_lines_and_padding_at_all_scales() {
    for scale in [0.7, 0.8, 1., 1.2, 1.8, 2.2] {
        let style = SpeechStyle::new(scale);
        let mut view = PanelView::demo();
        view.scene_scale = 250;
        view.bubble_scale = (100. * scale).round() as u8;
        let layout = PetLayout::new(&view, 0);
        let bottom = layout.baseline - sprite_size(&view) - 6. - ((16. * scale).ceil() + 19.);
        for center in [25., layout.width / 2., layout.width - 25.] {
            for (w, n) in [(20., 1), (120., 2), (2200., 40)] {
                let (x, y, width, height) = style.bounds(w, n, center, bottom, layout.width);
                assert!(x >= 3. && x + width <= layout.width - 3.);
                assert!(y >= 3. && (y + height - bottom).abs() <= 0.51);
                assert!(height <= style.limit);
                assert_eq!((height - 2. * style.y - 4.) % style.line, 0.);
                assert!(width >= 2. * style.x + 4. + 20.);
                if n <= 2 {
                    assert_eq!(height, n as f32 * style.line + 2. * style.y + 4.);
                }
            }
        }
    }
}
#[test]
fn visitor_pills_and_timer_fit_without_spilling_into_neighboring_slots() {
    for scale in [0.8_f32, 1., 1.2] {
        for slot in 0..3 {
            let left = WIDTH + slot as f32 * VISITOR_SLOT;
            let [name, chat, reaction] = visitor_bounds(left, "小猪", scale, BASELINE);
            for r in [name, chat, reaction] {
                assert!(r.0 > left && r.0 + r.2 < left + VISITOR_SLOT);
                assert!(r.1 >= 0. && r.1 + r.3 < HEIGHT);
            }
            assert!(chat.1 + chat.3 < reaction.1);
            assert!(reaction.1 + reaction.3 < BASELINE - VISITOR_SIZE);
            assert!(name.1 > BASELINE);
            assert_eq!(chat.3 - 10., 3. * (12. * scale).ceil());
        }
        let h = (12. * scale).ceil() + 10.;
        assert!(BASELINE + 2. * h + 5. <= HEIGHT);
    }
}

#[test]
fn name_pill_width_fits_short_and_long_names() {
    let short = name_pill_width("c", 1.0, 116.);
    let medium = name_pill_width("小猪团子", 1.0, 116.);
    let long = name_pill_width("超级无敌宇宙第一可爱小猪猪", 1.0, 116.);
    assert!(
        short <= 36.,
        "single-char pill should stay compact: {short}"
    );
    assert!(short < medium && medium < long);
    assert_eq!(long, 116.);
}

#[cfg(windows)]
#[test]
fn windows_emoji_pixels_and_box_silhouette() {
    use piggy_ui::components::{bundled_emoji, emoji_image};

    const ICONS: &str = "📦 🪦 🍎 🏠 🏡 🍅 ⚙️ 🌐 ❤️ 🗣️ 🖥️ ✏️ 🏗️ 🧼 🎾 📚 💼 🧳 🎨 👩‍💻 🏳️‍🌈";
    struct Samples;
    impl Render for Samples {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mut samples = div().flex().flex_col().child(paper_box(88.));
            for system in [false, true] {
                piggy_ui::components::use_system_emoji(system);
                samples = samples.child(emoji_label(ICONS.into(), 20.));
            }
            samples
        }
    }

    fn has_color(bytes: &[u8]) -> bool {
        bytes
            .chunks_exact(4)
            .any(|p| p[3] > 0 && (p[0] != p[1] || p[1] != p[2]))
    }

    // GPUI draws the root view when opening the window. Exercise the actual
    // Windows text system, image cache and atlas without requiring focus.
    Application::try_new().unwrap().run(|cx| {
        cx.open_window(
            WindowOptions {
                show: false,
                focus: false,
                ..Default::default()
            },
            |window, cx| {
                for glyph in ICONS
                    .split_whitespace()
                    .chain(AppKey::ALL.map(AppKey::emoji))
                {
                    let sprite =
                        SkinMask::emoji(window, glyph).unwrap_or_else(|| panic!("{glyph}"));
                    assert!(
                        has_color(sprite.as_rgba8().unwrap()),
                        "missing sprite color for {glyph}"
                    );
                    for system in [false, true] {
                        let icon = emoji_image(window, cx, &glyph.into(), 24., system)
                            .unwrap_or_else(|| panic!("missing {glyph} (system={system})"));
                        assert!(
                            has_color(icon.as_bytes(0).unwrap()),
                            "missing icon color for {glyph} (system={system})"
                        );
                    }
                }
                // A fallback pig also has an alpha mask. Require the actual
                // carton pixels and check the hit area at the shipped size.
                let mask = SkinMask::for_key(window, "box", BOX_SIZE as u32);
                assert_eq!(
                    mask.source.as_rgba8().unwrap(),
                    &bundled_emoji("📦").unwrap()
                );
                assert!(has_color(mask.image.as_bytes(0).unwrap()));
                let edge = mask.extent as i16;
                let center = edge / 2;
                assert!(mask.rows.len() > center as usize);
                assert!(
                    mask.rows
                        .iter()
                        .any(|r| r.y == center && (r.x..r.x + r.width as i16).contains(&center))
                );
                assert!(
                    mask.rows
                        .iter()
                        .all(|r| r.width > 0 && (0..edge).contains(&r.y))
                );
                cx.new(|_| Samples)
            },
        )
        .unwrap();
        cx.quit();
    });
}

#[test]
fn blink_frames_keep_the_same_canvas_and_sprite_center() {
    type ImageMetrics = ((u32, u32), (u32, u32, u32, u32), (f64, f64));

    fn measurements(key: &str) -> ImageMetrics {
        let image = SkinMask::load(key).to_rgba8();
        let (width, height) = image.dimensions();
        let mut bounds = (width, height, 0, 0);
        let (mut mass, mut x_mass, mut y_mass) = (0_f64, 0_f64, 0_f64);
        for (x, y, pixel) in image.enumerate_pixels() {
            let alpha = f64::from(pixel[3]);
            if alpha == 0. {
                continue;
            }
            bounds.0 = bounds.0.min(x);
            bounds.1 = bounds.1.min(y);
            bounds.2 = bounds.2.max(x + 1);
            bounds.3 = bounds.3.max(y + 1);
            mass += alpha;
            x_mass += f64::from(x) * alpha;
            y_mass += f64::from(y) * alpha;
        }
        assert!(mass > 0., "{key} must not be a transparent frame");
        ((width, height), bounds, (x_mass / mass, y_mass / mass))
    }

    let idle = measurements("piglet/idle");
    let blink = measurements("piglet/blink");
    assert_eq!(
        idle.0, blink.0,
        "pose changes must preserve canvas dimensions"
    );
    assert!(idle.1.2 > idle.1.0 && idle.1.3 > idle.1.1);
    assert!(blink.1.2 > blink.1.0 && blink.1.3 > blink.1.1);
    assert_eq!(
        idle.1, blink.1,
        "blink must preserve the full body silhouette"
    );
    assert!((idle.2.0 - blink.2.0).abs() <= 1.);
    assert!((idle.2.1 - blink.2.1).abs() <= 1.);

    let idle_pixels = SkinMask::load("piglet/idle").to_rgba8();
    let blink_pixels = SkinMask::load("piglet/blink").to_rgba8();
    let mut changed_bounds = (256, 256, 0, 0);
    for (x, y, idle) in idle_pixels.enumerate_pixels() {
        if *idle != *blink_pixels.get_pixel(x, y) {
            changed_bounds.0 = changed_bounds.0.min(x);
            changed_bounds.1 = changed_bounds.1.min(y);
            changed_bounds.2 = changed_bounds.2.max(x + 1);
            changed_bounds.3 = changed_bounds.3.max(y + 1);
        }
    }
    assert!(changed_bounds.0 >= 35 && changed_bounds.2 <= 168);
    assert!(changed_bounds.1 >= 90 && changed_bounds.3 <= 132);
}

#[test]
fn opening_and_closing_the_eyes_skip_full_body_crossfade_in_both_facings() {
    let pair = |key| {
        let source = SkinMask::load(key);
        let mirrored = source.fliph();
        [
            SkinMask::from_image(source, 128),
            SkinMask::from_image(mirrored, 128),
        ]
    };
    let idle = pair("piglet/idle");
    let blink = pair("piglet/blink");
    for side in 0..2 {
        let (a, b) = (&idle[side], &blink[side]);
        assert!(render::blink::blink_swap(&a.image, &b.image, a, b));
        assert!(render::blink::blink_swap(&b.image, &a.image, a, b));
        assert!(!render::blink::blink_swap(
            &idle[1 - side].image,
            &b.image,
            a,
            b
        ));
        assert_eq!(
            (a.left, a.top, a.right, a.bottom),
            (b.left, b.top, b.right, b.bottom)
        );
    }
}

#[test]
fn shoo_hand_has_three_padded_poses_and_a_feathered_wrist() {
    let frames = load_shoo_hand_frames();
    assert_eq!(frames.len(), 3);
    for frame in frames {
        let rgba = frame.source.as_rgba8().unwrap();
        assert_eq!(rgba.dimensions(), (256, 256));
        assert!(rgba.pixels().filter(|p| p[3] > 200).count() > 8000);
        assert!(
            rgba.enumerate_pixels()
                .all(|(x, y, p)| { p[3] == 0 || ((8..248).contains(&x) && (8..255).contains(&y)) })
        );
        assert_eq!(rgba[(128, 243)][3], 255);
        assert!((1..255).contains(&rgba[(128, 250)][3]));
    }
}
