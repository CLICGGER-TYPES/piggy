//! All choreography is in units of one pig, around the resting hoof line.
//! Only the renderer turns the sampled poses into pixels and native regions.
use super::*;
use std::f32::consts::{PI, TAU};

mod bite;
mod layers;
#[cfg(test)]
mod tests;

pub(super) use bite::Meal;
use layers::{Art, Prop};

pub(super) const DURATION: Duration = Duration::from_millis(6250);

pub(super) fn sync_meal(
    slot: &mut Option<Meal>,
    sample: Option<(u64, f32)>,
    fresh: Option<&PetFeedback>,
    window: &mut Window,
) {
    if slot.as_ref().map(|m| m.seed) == sample.map(|s| s.0) {
        return;
    }
    // The window owns atlas entries independently of the CPU's Arc handles.
    if let Some(old) = slot.take() {
        for image in old.images {
            let _ = window.drop_image(image);
        }
    }
    if let (Some((seed, _)), Some(event)) = (sample, fresh) {
        *slot = Meal::new(window, event.food.as_deref().unwrap_or("🍎"), seed);
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
enum Act {
    Set,
    Up,
    Biu,
    Bite,
    Wipe,
    Down,
    Exit,
}

fn cue(age: f32) -> Option<(Act, f32)> {
    let mut start = 0.;
    for (end, act) in [
        (0.55, Act::Set),
        (1.05, Act::Up),
        (1.45, Act::Biu),
        (4.25, Act::Bite),
        (5.20, Act::Wipe),
        (5.65, Act::Down),
        (DURATION.as_secs_f32(), Act::Exit),
    ] {
        if age >= start && age < end {
            return Some((act, (age - start) / (end - start)));
        }
        start = end;
    }
    None
}

fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn pop(t: f32) -> f32 {
    1.26 * ease(t / 0.42) - 0.32 * ease((t - 0.42) / 0.33) + 0.06 * ease((t - 0.75) / 0.25)
}

#[derive(Default)]
struct Motion {
    travel: f32,
    lift: f32,
    squash: f32,
    lean: f32,
    tilt: f32,
    bounce: f32,
}

impl Motion {
    fn jump(&mut self, t: f32, up: bool) {
        let air = ((t - 0.16) / 0.64).clamp(0., 1.);
        let landing = ((t - 0.8) / 0.2).clamp(0., 1.);
        let spring = (PI * landing).sin();
        self.travel = if up { ease(air) } else { 1. - ease(air) };
        self.lift = 0.225 * 4. * air * (1. - air);
        self.squash =
            0.14 * (PI * (t / 0.22).min(1.)).sin() - 0.085 * (PI * air).sin() + 0.12 * spring;
        self.tilt = if up { -9. } else { 9. } * (TAU * air).sin();
        self.bounce = if up { spring } else { 0. };
    }

    fn chomp(&mut self, meal: &Meal, age: f32) {
        for (i, at) in meal.times.iter().enumerate() {
            let dt = age - at;
            let bite = ease((dt + 0.17) / 0.17) * ease(1. - dt / 0.155);
            let chew = ((dt - 0.1) / 0.38).clamp(0., 1.);
            let wobble = (PI * chew).sin();
            let pulse = (TAU * chew * (2. + ((meal.seed >> i) & 1) as f32)).sin() * wobble;
            // Reach progressively across the plate as the cut retreats.
            self.lean += (0.128 + i as f32 * 0.014) * bite - 0.017 * pulse;
            self.tilt += -10. * bite + 4.5 * wobble + 2.2 * pulse;
            self.squash += 0.065 * bite + 0.058 * pulse;
            self.lift += 0.024 * bite + if i == 3 { 0.085 } else { 0.022 } * wobble;
        }
    }
}

pub(super) struct Frame {
    body: Prop,
    props: Vec<Prop>,
    shadow: render::shadow::Contact,
}

// Nose centres measured in the unmirrored 256 px source paintings.
fn muzzle(form: &str) -> (f32, f32) {
    match form.trim_start_matches("pig-") {
        "fat" => (0.16, 0.49),
        "round" => (0.19, 0.60),
        "king" => (0.21, 0.485),
        "devil" => (0.21, 0.54),
        _ => (0.234, 0.575),
    }
}

impl Frame {
    pub fn sample(
        age: f32,
        meal: &Meal,
        layout: PetLayout,
        pig: f32,
        bottom: f32,
        form: &str,
    ) -> Option<Self> {
        let (act, t) = cue(age)?;
        let mut m = Motion::default();
        let mut reveal = 1.;
        let mut alpha = 1.;
        let wipe = (TAU * 2.5 * t).sin() * (PI * t).sin();
        match act {
            Act::Set | Act::Exit => {
                let u = if act == Act::Set { t } else { 1. - t };
                reveal = 1.046 * ease(u / 0.67) - 0.046 * ease((u - 0.67) / 0.33);
                alpha = ease(u / 0.72);
            }
            Act::Up | Act::Down => m.jump(t, act == Act::Up),
            _ => {
                m.travel = 1.;
                match act {
                    Act::Bite => m.chomp(meal, age),
                    Act::Wipe => {
                        m.tilt = 5. * (PI * t).sin() + 3. * wipe;
                        m.lean = -0.018 * wipe;
                    }
                    Act::Biu => m.squash = -0.045 * (PI * t).sin(),
                    _ => unreachable!(),
                }
            }
        }

        let mid = layout.host_width * 0.5;
        let rest = (layout.baseline - pig * (1. - bottom))
            .clamp(0.83 * pig + 1., layout.height - 0.135 * pig - 1.);
        // Ease away from a screen-edge baseline before taking off.
        let floor = rest + (1.415 * pig + 1. - rest).max(0.) * alpha;
        let seat = mid + 0.26 * pig;
        let seat_h = 0.335 * pig * (1. - 0.095 * m.bounce);
        let feet = floor - m.travel * 0.76 * seat_h;
        let size = pig * (1. - 0.12 * m.travel);
        let h = size * (1. - m.squash);
        let mut body = Prop::actor(
            mid + (0.26 * m.travel - m.lean) * pig,
            feet - m.lift * pig - (bottom - 0.5) * h,
            size * (1. + m.squash * 0.55),
            h,
            m.tilt,
        );
        body.fit(layout);
        let shadow =
            render::shadow::Contact::new(body.cx, feet, size, false, m.lift * pig * 4., m.squash);
        let mut props = Vec::with_capacity(9);
        let table = mid - 0.39 * pig;
        let plate = (table + 0.033 * pig, floor - 0.396 * pig);
        if reveal > 0.001 {
            props.push(Prop::new(
                Art::Stool,
                seat,
                floor - 0.45 * seat_h * reveal,
                seat_h * 1.65 * reveal,
                alpha,
            ));
            props.push(Prop::new(
                Art::Table,
                table,
                floor - 0.45 * 0.528 * pig * reveal,
                0.66 * pig * reveal,
                alpha,
            ));
        }
        if matches!(act, Act::Biu | Act::Bite) {
            // Evaluate the impact pose even between beats. Crumbs remain in
            // world space while the actor springs back to chew.
            let mut impact = Motion::default();
            let i = meal
                .times
                .iter()
                .position(|at| age < at + 0.41)
                .unwrap_or(3);
            impact.chomp(meal, meal.times[i]);
            let h = size * (1. - impact.squash);
            let peak = Prop::actor(
                seat - impact.lean * pig,
                feet - impact.lift * pig - (bottom - 0.5) * h,
                size * (1. + impact.squash * 0.55),
                h,
                impact.tilt,
            );
            let (x, y) = peak.anchor(muzzle(form));
            layers::serve(&mut props, meal, age, plate, pig, (x - 0.055 * pig, y));
        }
        if act == Act::Wipe {
            layers::wipe(&mut props, body.anchor(muzzle(form)), t, wipe, pig);
        }
        for prop in &mut props {
            prop.fit(layout);
        }
        Some(Self {
            body,
            props,
            shadow,
        })
    }
}

impl DesktopPet {
    pub(super) fn dining_frame(&self, layout: PetLayout, pig: f32) -> Option<Frame> {
        let (_, age) = self.show.meal()?;
        let mask = &self.art_cache.get(&self.art_keys[Pose::Idle as usize])?[0];
        Frame::sample(
            age,
            self.meal.as_ref()?,
            layout,
            pig,
            mask.bottom / mask.extent as f32,
            match &self.art_source {
                Some(ArtSource::Pig { form, .. }) => form,
                _ => "piglet",
            },
        )
    }
}
