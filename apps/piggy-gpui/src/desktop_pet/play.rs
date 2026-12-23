//! The two performers share one clock and stage. All distances in the score
//! are fractions of a sprite, independent of desktop or monitor scale.
use super::*;
use std::f32::consts::{PI, TAU};

mod art;
mod effects;
mod layers;
#[cfg(test)]
mod tests;
use self::art::Art;
use effects::Particle;

pub(super) const DURATION: Duration = Duration::from_millis(6400);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Enter,
    Chase,
    Bump,
    Nudge,
    Leave,
}

fn cue(age: f32) -> Option<(Act, f32)> {
    let mut start = 0.;
    for (end, act) in [
        (0.65, Act::Enter),
        (2.25, Act::Chase),
        (3.45, Act::Bump),
        (4.95, Act::Nudge),
        (DURATION.as_secs_f32(), Act::Leave),
    ] {
        if age < end {
            return Some((act, (age - start) / (end - start)));
        }
        start = end;
    }
    None
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn hop(t: f32) -> f32 {
    let p = t.fract();
    4. * p * (1. - p)
}

// Fast compression followed by a smaller overshoot, then a second settle.
fn spring(t: f32) -> f32 {
    if t < 0. {
        ease(1. + t / 0.105)
    } else {
        (-6. * t).exp() * (TAU * 2.45 * t).cos() * (1. - ease(t / 0.42))
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Actor {
    cx: f32,
    floor: f32,
    size: f32,
    depth: f32,
    lift: f32,
    squash: f32,
    tilt: f32,
    turn: f32,
    pub mirrored: bool, // The source PNG faces left.
    alpha: f32,
}

impl Actor {
    fn new(cx: f32, floor: f32, size: f32, mirrored: bool) -> Self {
        Self {
            cx,
            floor,
            size,
            depth: 0.,
            lift: 0.,
            squash: 0.,
            tilt: 0.,
            turn: 1.,
            mirrored,
            alpha: 1.,
        }
    }

    fn face(&mut self, right: bool, distance_to_turn: f32) {
        self.mirrored = right;
        self.turn = 0.73 + 0.27 * ease(distance_to_turn.abs());
    }

    fn dims(self) -> (f32, f32) {
        (
            self.size * (1. - self.squash) * self.turn,
            self.size * (1. + self.squash),
        )
    }

    fn center(self) -> (f32, f32) {
        (self.cx, self.floor - self.lift - self.dims().1 * 0.5)
    }

    pub fn hit(self) -> Rect {
        let (w, h) = self.dims();
        let (sn, cs) = self.tilt.to_radians().sin_cos();
        let (w, h) = (cs * w + sn.abs() * h, cs * h + sn.abs() * w);
        let (x, y) = self.center();
        (x - w * 0.5, y - h * 0.5, w, h)
    }

    fn fit(&mut self, layout: PetLayout) {
        // Reserve the penumbra even for custom art opaque to the bottom.
        self.floor = self.floor.min(layout.height - 1. - 0.08 * self.size);
        let (x, y, w, h) = self.hit();
        self.cx += x.clamp(1., layout.host_width - w - 1.) - x;
        self.floor += y.clamp(1., layout.height - h - 1.) - y;
    }

    pub fn pose(self, pig: f32) -> (f32, f32, Transform) {
        let (w, h) = self.dims();
        let (x, y) = self.center();
        (
            x - pig * 0.5,
            y - pig * 0.5,
            Transform {
                sx: w / pig,
                sy: h / pig,
                degrees: self.tilt,
                opacity: self.alpha,
                ..Default::default()
            },
        )
    }

    pub fn dress_bounds(self, mask: &SkinMask) -> Rect {
        let (w, h) = self.dims();
        let (x, y) = self.center();
        let n = mask.extent as f32;
        (
            x + (mask.left / n - 0.5) * w,
            y + (mask.top / n - 0.5) * h,
            (mask.right - mask.left) * w / n,
            (mask.bottom - mask.top) * h / n,
        )
    }
}

pub(super) struct Frame {
    pub host: Actor,
    pub friend: Actor,
    skin: usize,
    particles: Vec<Particle>,
}

impl Frame {
    pub fn sample((age, skin): (f32, usize), layout: PetLayout, pig: f32) -> Option<Self> {
        let (act, t) = cue(age)?;
        let home = layout.host_width * 0.5;
        let u = pig.min((layout.host_width - 6.) / 2.44);
        let weight = ease(age / 0.55).min(ease((6.4 - age) / 0.65));
        let floor = mix(
            layout.baseline,
            layout
                .baseline
                .clamp(1.65 * u + 3., layout.height - 0.42 * u - 3.),
            weight,
        );
        let mut host = Actor::new(home + 0.51 * u, floor, u, false);
        let mut friend = Actor::new(home - 0.51 * u, floor, u, true);
        let mut particles = Vec::with_capacity(8);
        match act {
            Act::Enter => {
                host.cx = mix(home, host.cx, ease(t));
                host.size = mix(pig, u, weight);
                host.lift = hop(t) * 0.15 * u;
                friend.alpha = ease(t * 4.);
                friend.size *= 0.18 + 0.82 * ease(t * 1.65);
                friend.cx = mix(2., friend.cx, ease(t));
                friend.lift = hop(t * 3.) * 0.19 * u;
                friend.tilt = -7. * (TAU * 3. * t).sin();
                effects::cheer(&mut particles, host, t);
            }
            Act::Chase => {
                // Two laps. Ease the angular velocity only near the end points.
                let a = 2. * TAU * (t - 0.48 * (TAU * t).sin() / TAU);
                let (sn, cs) = a.sin_cos();
                for (actor, sign) in [(&mut host, 1.), (&mut friend, -1.)] {
                    actor.depth = sn * sign;
                    actor.cx = home + sign * cs * 0.51 * u;
                    actor.floor += actor.depth * 0.26 * u;
                    actor.size *= 1. - 0.02 * sn.abs() + 0.06 * actor.depth;
                    actor.lift = hop(7. * t) * 0.10 * u;
                    actor.tilt = -sign * 6. * (TAU * 7. * t).sin();
                    // Anticipate the final turn just before coming to rest.
                    let (right, turn) = if a < 0.5 * PI {
                        (sign < 0., 1.)
                    } else if a > 3.5 * PI {
                        let distance = (a - 3.87 * PI) / (0.13 * PI);
                        (if distance < 0. { sign > 0. } else { sign < 0. }, distance)
                    } else {
                        (sign * sn < 0., sn * 2.8)
                    };
                    actor.face(right, turn);
                }
                effects::orbit(&mut particles, home, floor, u, t);
            }
            Act::Bump => {
                let phase = (t * 2.).fract();
                let impact = phase - 0.435;
                let compression = spring(impact);
                let approach = ease((phase - 0.20) / 0.235) * (1. - ease(impact / 0.29));
                let windup = hop((phase / 0.32).min(1.));
                let reach = 0.51 + windup * 0.095 - 0.19 * approach;
                for (actor, sign) in [(&mut host, 1.), (&mut friend, -1.)] {
                    actor.cx = home + sign * reach * u;
                    actor.squash = 0.22 * compression - 0.07 * windup;
                    actor.lift = 0.145 * u * hop((impact / 0.565).clamp(0., 1.));
                    actor.tilt = sign * (4. * windup - 6. * compression);
                }
                effects::burst(&mut particles, home, floor - 0.51 * u, u, impact, true);
            }
            Act::Nudge => {
                let reverse = t >= 0.5;
                let phase = (2. * t).fract();
                let (pusher, target, sign) = if reverse {
                    (&mut host, &mut friend, -1.)
                } else {
                    (&mut friend, &mut host, 1.)
                };
                // Two short pokes, then one bigger answering shove.
                // Move the pair away from the exit side before contact, leaving
                // room for the sprung pig's full stride on narrow surfaces.
                let room = sign * u * 0.16 * ease(phase / 0.16) * ease((1. - phase) / 0.16);
                pusher.cx -= room;
                target.cx -= room;
                let beat = if reverse { phase } else { (phase * 2.).fract() };
                let impact = beat - 0.425;
                let press = ease((beat - 0.10) / 0.325) * (1. - ease(impact / 0.38));
                let jump = hop((impact / 0.575).clamp(0., 1.));
                let kick = spring(impact);
                let turn = (phase - 0.09).min(0.91 - phase) / 0.09;
                target.face(if turn >= 0. { sign > 0. } else { sign < 0. }, turn);
                pusher.cx += sign * u * (0.39 * press + 0.17 * jump);
                // The snout sits below center. Spring off the hind feet so the
                // tilted nose lands on the round flank, above the rear hoof.
                pusher.lift = u * (0.19 * press + 0.04 * jump);
                pusher.tilt = sign * 15. * press;
                pusher.squash = -0.095 * press;
                target.cx += sign * u * (0.215 * jump + 0.055 * kick);
                target.lift = u * 0.19 * jump;
                target.squash = 0.195 * kick;
                target.tilt = sign * (11. * kick - 12. * jump);
                effects::burst(
                    &mut particles,
                    home - room + sign * 0.24 * u,
                    floor - 0.52 * u,
                    u,
                    impact,
                    false,
                );
            }
            Act::Leave => {
                let breath = (t * 1.45 / 0.6).min(1.);
                let run = ((t * 1.45 - 0.6) / 0.85).clamp(0., 1.);
                friend.squash = -0.145 * hop(breath * 2.);
                friend.tilt = 6. * hop(breath * 2.) - 5. * (TAU * run * 4.).sin();
                friend.face(run < 0.12, (run - 0.12) / 0.12);
                friend.cx = mix(friend.cx, 2., ease(run));
                friend.size *= 1. - 0.88 * ease((run - 0.25) / 0.75);
                friend.alpha = 1. - ease((run - 0.71) / 0.29);
                friend.lift = hop(run * 4.) * 0.12 * u;
                host.lift = (hop(breath * 2.) * 0.11 + hop(run) * 0.15) * u;
                host.cx = mix(host.cx, home, ease(run));
                host.size = mix(pig, u, weight);
                effects::sweat(&mut particles, friend, u, t);
            }
        }
        host.fit(layout);
        friend.fit(layout);
        particles.retain(|p| p.alpha > 0.01);
        for p in &mut particles {
            p.fit(layout);
        }
        Some(Self {
            host,
            friend,
            skin,
            particles,
        })
    }
}
