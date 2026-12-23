use super::*;
use std::f32::consts::PI;

type Ornament = (&'static str, Rect, Transform);

#[derive(Clone, Copy)]
struct HoverSlot {
    left: f32,
    top: f32,
    period_scale: f32,
    delay: f32,
    reverse: bool,
    amp_x: f32,
    amp_y: f32,
}

// Mirrors the legacy dsh-piggy CSS `dp-fly` irregular hovering around the
// head/ears/cheeks/back rather than marching in a rigid circle, while staying
// cleanly below the speech bubble and above the pig's shadow.
const VIRUS_SLOTS: [HoverSlot; 5] = [
    HoverSlot {
        left: 0.16,
        top: 0.08,
        period_scale: 1.00,
        delay: 0.00,
        reverse: false,
        amp_x: 1.00,
        amp_y: 1.00,
    },
    HoverSlot {
        left: 0.62,
        top: 0.16,
        period_scale: 0.97,
        delay: 0.90,
        reverse: true,
        amp_x: 1.00,
        amp_y: 1.00,
    },
    HoverSlot {
        left: 0.38,
        top: 0.10,
        period_scale: 1.14,
        delay: 1.65,
        reverse: false,
        amp_x: 0.85,
        amp_y: 0.90,
    },
    HoverSlot {
        left: -0.02,
        top: 0.34,
        period_scale: 0.89,
        delay: 2.15,
        reverse: true,
        amp_x: 0.80,
        amp_y: 0.95,
    },
    HoverSlot {
        left: 0.76,
        top: 0.36,
        period_scale: 1.21,
        delay: 0.45,
        reverse: false,
        amp_x: 0.85,
        amp_y: 0.85,
    },
];

const FLY_SLOTS: [HoverSlot; 5] = [
    HoverSlot {
        left: 0.16,
        top: 0.08,
        period_scale: 1.00,
        delay: 0.00,
        reverse: false,
        amp_x: 1.00,
        amp_y: 1.00,
    },
    HoverSlot {
        left: 0.62,
        top: 0.16,
        period_scale: 1.29,
        delay: 0.90,
        reverse: true,
        amp_x: 1.00,
        amp_y: 1.00,
    },
    HoverSlot {
        left: 0.40,
        top: 0.10,
        period_scale: 1.11,
        delay: 1.40,
        reverse: false,
        amp_x: 0.85,
        amp_y: 0.90,
    },
    HoverSlot {
        left: 0.00,
        top: 0.36,
        period_scale: 0.86,
        delay: 1.95,
        reverse: true,
        amp_x: 0.85,
        amp_y: 0.90,
    },
    HoverSlot {
        left: 0.74,
        top: 0.34,
        period_scale: 1.18,
        delay: 0.55,
        reverse: false,
        amp_x: 0.85,
        amp_y: 0.90,
    },
];

// Legacy `@keyframes dp-fly`:
// 0%/100%: (0, 0) -10deg | 25%: (14, -6) 15deg | 50%: (22, 4) -5deg | 75%: (6, 8) 20deg
const DP_FLY_KEYS: [(f32, f32, f32); 4] = [
    (0.0, 0.0, -10.0),
    (14.0, -6.0, 15.0),
    (22.0, 4.0, -5.0),
    (6.0, 8.0, 20.0),
];

fn sample_dp_fly(phase: f32) -> (f32, f32, f32) {
    let u = phase.rem_euclid(1.0) * 4.0;
    let idx = (u.floor() as usize) % 4;
    let next = (idx + 1) % 4;
    let frac = u - u.floor();
    // Smooth ease-in-out between keyframes to match CSS `ease-in-out`.
    let ease = 0.5 - 0.5 * (frac * PI).cos();
    let (x0, y0, r0) = DP_FLY_KEYS[idx];
    let (x1, y1, r1) = DP_FLY_KEYS[next];
    (
        x0 + (x1 - x0) * ease,
        y0 + (y1 - y0) * ease,
        r0 + (r1 - r0) * ease,
    )
}

#[derive(Clone, Copy)]
struct HoverCtx {
    base_period: f32,
    t: f32,
    intensity: f32,
    pig_left: f32,
    top: f32,
    pig: f32,
    offset_xy: (f32, f32),
    buzzy: bool,
    pose: PestPose,
}

fn hover_ornament(glyph: &'static str, slot: HoverSlot, ctx: HoverCtx) -> Ornament {
    let period = ctx.base_period * slot.period_scale;
    let raw = (ctx.t + slot.delay) / period;
    let phase = if slot.reverse { 1.0 - raw } else { raw };
    let (dx, dy, deg) = sample_dp_fly(phase);
    let scale = (ctx.pig / 100.0).clamp(0.75, 1.35);
    let flutter = if ctx.buzzy {
        (ctx.t * 17.0 + slot.delay * 5.0).sin() * 1.4 * ctx.intensity
    } else {
        0.0
    };
    let edge = (ctx.pig * 0.16).clamp(13.0, 18.0);
    let x = ctx.pig_left
        + ctx.pig * (slot.left + ctx.offset_xy.0)
        + dx * slot.amp_x * scale * ctx.intensity;
    let y = ctx.top
        + ctx.pig * (slot.top + ctx.offset_xy.1)
        + dy * slot.amp_y * scale * ctx.intensity
        + flutter;
    let side = if slot.left < 0.5 { -1. } else { 1. };
    let distance = ctx.pose.outward * ctx.pig;
    let x = x + side * distance * (0.36 + slot.amp_x * 0.16);
    let y = y - distance * (0.75 - slot.top * 0.55);
    (
        glyph,
        (x - edge / 2., y - edge / 2., edge, edge),
        Transform {
            opacity: ctx.pose.opacity,
            degrees: deg * ctx.intensity + side * ctx.pose.outward * 48.,
            ..Default::default()
        },
    )
}

fn virus_count_for(stage: Option<u8>, health: u8) -> usize {
    match stage {
        _ if health <= 1 => 5,
        None => 0,
        Some(1) => 2,
        Some(2) => 4,
        Some(_) => 5,
    }
}

fn fly_count_for(cleanliness: u8) -> usize {
    match cleanliness {
        50.. => 0,
        35.. => 2,
        20.. => 4,
        _ => 5,
    }
}

pub(in crate::desktop_pet) fn has_pests(view: &PanelView) -> bool {
    view.hatched
        && !view.dead
        && !view.quiet
        && view.anim_intensity > 0
        && (virus_count_for(view.illness.map(|ill| ill.stage), view.health) > 0
            || fly_count_for(view.cleanliness) > 0)
}

pub(super) fn heart(
    heart: piggy_core::motion::petting::Heart,
    center: f32,
    top: f32,
    pig: f32,
) -> Ornament {
    let edge = heart.size;
    let x = center + heart.x * pig - edge / 2.;
    let y = top + heart.y * pig - edge / 2.;
    (
        "❤️",
        (x, y, edge, edge),
        Transform {
            degrees: heart.degrees,
            opacity: heart.opacity,
            ..Default::default()
        },
    )
}

// Use the desktop clock even while the pig is standing still. Dirt must not
// trigger the sick movement clip or suppress walks and naps.
pub(super) fn orbit(
    view: &PanelView,
    now: Duration,
    center: f32,
    top: f32,
    pig: f32,
    pose: PestPose,
) -> impl Iterator<Item = Ornament> + use<> {
    let viruses = virus_count_for(view.illness.map(|ill| ill.stage), view.health);
    let flies = fly_count_for(view.cleanliness);
    let intensity = f32::from(view.anim_intensity) / 100.;
    let t = now.as_secs_f32();
    let pig_left = center - pig * 0.5;
    let virus_ctx = HoverCtx {
        base_period: 3.2,
        pose,
        t,
        intensity,
        pig_left,
        top,
        pig,
        offset_xy: (0.0, 0.0),
        buzzy: false,
    };
    let fly_ctx = HoverCtx {
        base_period: 2.4,
        offset_xy: if viruses > 0 {
            (0.05, 0.04)
        } else {
            (0.0, 0.0)
        },
        buzzy: true,
        ..virus_ctx
    };
    let germs = (0..viruses).map(move |i| hover_ornament("🦠", VIRUS_SLOTS[i], virus_ctx));
    let buzz = (0..flies).map(move |i| hover_ornament("🪰", FLY_SLOTS[i], fly_ctx));
    germs.chain(buzz)
}

pub(super) fn idle_icon(clip: Clip, age: Duration, center: f32, top: f32) -> Option<Ornament> {
    if age >= Duration::from_millis(1100) {
        return None;
    }
    let glyph = match clip {
        Clip::Nap => return None,
        Clip::Roll => "💫",
        Clip::Scratch => "〰️",
        Clip::Butterfly => "🦋",
        Clip::Look => "❓",
        Clip::Bubbles => "🫧",
        _ => "✨",
    };
    let phase = age.as_secs_f32() / 1.1;
    Some((
        glyph,
        (center + 18., top - 30. * phase, 16., 16.),
        Transform {
            opacity: (phase / 0.18).min(1.) * (1. - phase),
            ..Default::default()
        },
    ))
}

pub(super) fn promote(
    ornaments: &mut Vec<Ornament>,
    (age, glyph): (Duration, &'static str),
    stable_center: f32,
    stable_y: f32,
    height: f32,
    intensity: f32,
) {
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
            let y = -18. + phase * phase * height * 1.15;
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

pub(super) fn render(
    (glyph, rect, motion): Ornament,
    image: Option<Arc<gpui::RenderImage>>,
) -> Div {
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
}

pub(super) fn promotion(
    started: Option<Instant>,
    view: &PanelView,
) -> Option<(Duration, &'static str)> {
    let intensity = view.anim_intensity;
    let quiet = view.quiet;
    started
        .filter(|start| intensity > 0 && !quiet && start.elapsed() < Duration::from_millis(1800))
        .map(|start| {
            (
                start.elapsed(),
                match view.form.trim_start_matches("pig-") {
                    "king" => "👑",
                    "devil" => "😈",
                    _ => "✨",
                },
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viruses_follow_illness_stage_and_critical_health() {
        assert_eq!(virus_count_for(None, 5), 0);
        assert_eq!(virus_count_for(Some(1), 5), 2);
        assert_eq!(virus_count_for(Some(2), 4), 4);
        assert_eq!(virus_count_for(Some(3), 3), 5);
        assert_eq!(virus_count_for(None, 1), 5);
        assert_eq!(virus_count_for(Some(1), 1), 5);
    }

    #[test]
    fn flies_increase_as_cleanliness_drops() {
        for n in 1..=100 {
            assert!(fly_count_for(n - 1) >= fly_count_for(n));
        }
        assert_eq!(
            [50, 49, 35, 34, 20, 19, 0].map(fly_count_for),
            [0, 2, 2, 4, 4, 5, 5]
        );
    }

    #[test]
    fn dp_fly_hover_stays_above_shadow_and_matches_legacy_keyframes() {
        let (x0, y0, r0) = sample_dp_fly(0.0);
        assert!((x0 - 0.0).abs() < 1e-4 && (y0 - 0.0).abs() < 1e-4 && (r0 + 10.0).abs() < 1e-4);
        let (x2, y2, _) = sample_dp_fly(0.5);
        assert!((x2 - 22.0).abs() < 1e-4 && (y2 - 4.0).abs() < 1e-4);
        // Across the entire cycle, all 5 hover slots stay around the pig's head/upper body,
        // never dropping down onto the feet/shadow like a circular orbit.
        let pig = 100.0;
        let top = 40.0;
        for step in 0..24 {
            let t = step as f32 * 0.2;
            let ctx = HoverCtx {
                base_period: 2.4,
                pose: Petting::default().pest_pose(Duration::ZERO).unwrap(),
                t,
                intensity: 1.0,
                pig_left: 50.0,
                top,
                pig,
                offset_xy: (0.0, 0.0),
                buzzy: true,
            };
            for slot in VIRUS_SLOTS.iter().chain(FLY_SLOTS.iter()) {
                let (_, (_, y, _, h), _) = hover_ornament("🪰", *slot, ctx);
                assert!(
                    y + h < top + pig * 0.62,
                    "hover ornament dropped too low: y+h={} vs upper limit {}",
                    y + h,
                    top + pig * 0.62
                );
            }
        }
    }
}
