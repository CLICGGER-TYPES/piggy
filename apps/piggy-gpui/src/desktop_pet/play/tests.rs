use super::*;

fn stage(scene: u8, bubble: u8) -> (PetLayout, f32) {
    let mut view = PanelView::demo();
    view.hatched = true;
    view.scene_scale = scene;
    view.bubble_scale = bubble;
    (PetLayout::new(&view, 2), sprite_size(&view))
}

fn sample(age: f32) -> Frame {
    let (layout, pig) = stage(100, 100);
    Frame::sample((age, 0), layout, pig).unwrap()
}

#[test]
fn acts_join_without_teleporting_and_return_home() {
    for (start, act) in [
        (0., Act::Enter),
        (0.65, Act::Chase),
        (2.25, Act::Bump),
        (3.45, Act::Nudge),
        (4.95, Act::Leave),
    ] {
        assert_eq!(cue(start), Some((act, 0.)));
        if start > 0. {
            let prev = sample(start - 0.0001);
            let next = sample(start);
            for (a, b) in [(prev.host, next.host), (prev.friend, next.friend)] {
                assert!(
                    (a.cx - b.cx).abs() < 0.2 && (a.center().1 - b.center().1).abs() < 0.2,
                    "{act:?} {a:?} {b:?}"
                );
                assert_eq!(a.mirrored, b.mirrored);
            }
        }
    }
    assert_eq!(cue(6.4), None);
    let (layout, pig) = stage(250, 50);
    let first = Frame::sample((0., 0), layout, pig).unwrap();
    let last = Frame::sample((6.39999, 0), layout, pig).unwrap();
    assert!(first.friend.alpha < 0.001 && last.friend.alpha < 0.001);
    for a in [first.host, last.host] {
        assert!((a.size - pig).abs() < 0.01);
        assert!((a.cx - layout.host_width * 0.5).abs() < 0.01);
        assert!((a.center().1 + pig * 0.5 - layout.baseline).abs() < 0.01);
    }
    let tired = sample(5.3);
    assert!(tired.friend.squash < 0.);
    assert!(
        tired
            .particles
            .iter()
            .any(|p| p.art == Art::Sweat && p.alpha > 0.8)
    );
    let running = sample(6.13);
    assert!(running.friend.cx < tired.friend.cx && !running.friend.mirrored);
}

#[test]
fn chase_changes_painter_order_and_follows_the_horizontal_tangent() {
    let mut changes = 0;
    let mut host_in_front = true;
    let (layout, _) = stage(100, 100);
    for ms in (660..2240).step_by(10) {
        let age = ms as f32 / 1000.;
        let f = sample(age);
        assert_eq!(f.host.depth, -f.friend.depth);
        let front = f.host.depth > 0.;
        if front != host_in_front {
            changes += 1;
            host_in_front = front;
        }
        if f.host.depth.abs() > 0.55 {
            assert_eq!(f.host.mirrored, f.host.cx > sample(age - 0.004).host.cx);
            assert_ne!(f.host.mirrored, f.friend.mirrored);
            assert_eq!(front, f.host.size > f.friend.size);
            assert_eq!(front, f.host.floor > f.friend.floor);
            assert!(f.layer(layout, !front).is_some() && f.layer(layout, front).is_none());
        }
    }
    assert_eq!(changes, 3);
}

#[test]
fn both_impacts_and_three_nudges_have_contact_recoil_and_a_visible_burst() {
    for start in [2.25, 2.85] {
        let peak = sample(start + 0.435 * 0.6);
        for actor in [peak.host, peak.friend] {
            let (w, h) = actor.dims();
            assert!(w < 0.79 * actor.size && h > 1.21 * actor.size);
        }
        assert!(!peak.host.mirrored && peak.friend.mirrored);
        assert!(peak.host.cx - peak.friend.cx < 0.87 * peak.host.dims().0);
        for art in [Art::Impact, Art::Ring, Art::Heart] {
            assert!(peak.particles.iter().any(|p| p.art == art && p.alpha > 0.5));
        }
        let rebound = sample(start + 0.6 * 0.62);
        assert!(rebound.host.squash < 0. && rebound.host.lift > 5.);
    }
    for (start, len, reverse) in [
        (3.45, 0.375, false),
        (3.825, 0.375, false),
        (4.2, 0.75, true),
    ] {
        let peak = sample(start + 0.425 * len);
        let after = sample(start + 0.65 * len);
        let (pusher, target, jump) = if reverse {
            (peak.host, peak.friend, after.friend)
        } else {
            (peak.friend, peak.host, after.host)
        };
        assert_eq!(pusher.mirrored, !reverse);
        assert_eq!(pusher.mirrored, target.mirrored);
        assert!(pusher.tilt.abs() > 14. && target.squash > 0.18);
        assert!((pusher.cx - target.cx).abs() < 0.44 * (pusher.dims().0 + target.dims().0));
        assert!(jump.lift > 9. && (jump.cx - target.cx).abs() > 6.);
        assert_eq!(jump.cx > target.cx, !reverse);
        for art in [Art::Heart, Art::Ring] {
            assert!(peak.particles.iter().any(|p| p.art == art));
        }
    }
}

#[test]
fn rotated_actors_shadows_and_effects_fit_every_scene_percentage_even_at_screen_edges() {
    for scene in 50..=250 {
        for bubble in [50, 100, 250] {
            let (layout, pig) = stage(scene, bubble);
            for baseline in [pig, layout.baseline, layout.height] {
                let layout = PetLayout { baseline, ..layout };
                for ms in (0..6400).step_by(13) {
                    let f = Frame::sample((ms as f32 * 0.001, 0), layout, pig).unwrap();
                    let inside = |(x, y, w, h): Rect| {
                        assert!(
                            x >= -0.001
                                && y >= -0.001
                                && x + w <= layout.host_width + 0.001
                                && y + h <= layout.height + 0.001,
                            "scene={scene} bubble={bubble} ms={ms} ({x},{y},{w},{h}) host {}x{}",
                            layout.host_width,
                            layout.height
                        );
                    };
                    for actor in [f.host, f.friend] {
                        inside(actor.hit());
                        inside(actor.shadow(1.).rect);
                    }
                    for p in f.particles {
                        inside(p.rect);
                    }
                }
            }
        }
    }
}

#[test]
fn device_shapes_match_the_drawn_guest_and_every_particle_at_fractional_dpi() {
    for scale in [1., 1.25, 2.] {
        for age in [0.18, 1.2, 2.54, 3.63, 4.55, 5.28, 5.98] {
            let frame = sample(age);
            assert_eq!(frame.shapes(scale).count(), 1 + frame.particles.len());
            let drawn =
                std::iter::once(frame.friend.hit()).chain(frame.particles.iter().map(|p| p.rect));
            for (shape, (x, y, w, h)) in frame.shapes(scale).zip(drawn) {
                let rows = shape.project(scale);
                assert!(!rows.is_empty());
                for row in rows {
                    let (l, t) = (row.x as f32, row.y as f32);
                    assert!(l >= x * scale - 1.01 && t >= y * scale - 1.01);
                    assert!(l + row.width as f32 <= (x + w) * scale + 1.01);
                    assert!(t + row.height as f32 <= (y + h) * scale + 1.01);
                }
            }
        }
    }
}

// AABB overlap alone can leave daylight between the lowered snout and
// the raised hindquarters. Probe the actual painted flank at snout height.
#[test]
fn nudges_reach_the_opaque_flank_above_the_hoof_in_both_directions() {
    let src = image::load_from_memory(play_state::BASES[0].1)
        .unwrap()
        .to_rgba8();
    let opaque = |actor: Actor, x: f32, y: f32| {
        let (cx, cy) = actor.center();
        let (sn, cs) = actor.tilt.to_radians().sin_cos();
        let (w, h) = actor.dims();
        let dx = (cs * (x - cx) + sn * (y - cy)) / w;
        let dy = (cs * (y - cy) - sn * (x - cx)) / h;
        let u = 0.5 + if actor.mirrored { -dx } else { dx };
        let v = 0.5 + dy;
        (0.0..1.0).contains(&u)
            && (0.0..1.0).contains(&v)
            && src.get_pixel((u * 256.) as u32, (v * 256.) as u32)[3] > 200
    };
    for (time, reverse) in [
        (3.45 + 0.375 * 0.425, false),
        (3.825 + 0.375 * 0.425, false),
        (4.2 + 0.75 * 0.425, true),
    ] {
        let f = sample(time);
        let (a, b) = if reverse {
            (f.host, f.friend)
        } else {
            (f.friend, f.host)
        };
        let (sn, cs) = a.tilt.to_radians().sin_cos();
        let (w, h) = a.dims();
        let (cx, cy) = a.center();
        // Leading side of the snout, in normalized base-art coordinates.
        let mut contact = 0;
        for ix in 0..15 {
            for iy in 0..11 {
                let dx = (0.32 + ix as f32 * 0.008) * w * if reverse { -1. } else { 1. };
                let dy = (0.035 + iy as f32 * 0.009) * h;
                let x = cx + cs * dx - sn * dy;
                let y = cy + sn * dx + cs * dy;
                if opaque(a, x, y) && opaque(b, x, y) && y < b.center().1 + 0.21 * b.size {
                    contact += 1;
                }
            }
        }
        assert!(contact >= 5, "{time}: {contact} opaque points");
    }
}
