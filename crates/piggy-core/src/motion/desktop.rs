use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub x: f32,
    pub y: f32,
    pub sx: f32,
    pub sy: f32,
    pub degrees: f32,
    pub opacity: f32,
}

impl Default for Transform {
    fn default() -> Self {
        IDENTITY
    }
}

const IDENTITY: Transform = t(0., 0., 1., 1., 0.);
const fn t(x: f32, y: f32, sx: f32, sy: f32, degrees: f32) -> Transform {
    Transform {
        x,
        y,
        sx,
        sy,
        degrees,
        opacity: 1.,
    }
}

impl Transform {
    pub fn mix(self, other: Self, factor: f32) -> Self {
        let lerp = |from, to| from + (to - from) * factor;
        Self {
            x: lerp(self.x, other.x),
            y: lerp(self.y, other.y),
            sx: lerp(self.sx, other.sx),
            sy: lerp(self.sy, other.sy),
            degrees: lerp(self.degrees, other.degrees),
            opacity: lerp(self.opacity, other.opacity),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesktopMotion {
    Box,
    Hint,
    Look,
    Nod,
    Stretch,
    Roll,
    Scratch,
    Butterfly,
    Bubbles,
    Nap,
    Walk,
    Trip,
    Read,
    Type,
    KingWork,
    KingStudy,
    KingWalk,
    Feed,
    Play,
    Pet,
    Poke,
    Bathe,
    Jump,
    Sick,
    Dizzy,
    Haunt,
    Prop,
    StudyProp,
    TripProp,
    Zzz,
    Promote,
}

use DesktopMotion::*;
type Keyframes = &'static [(f32, Transform)];
// Most clips start and finish at rest. Each row gives its normalized key time
// followed by translation, scale and clockwise rotation in logical pixels.
macro_rules! rest_track {
    ($(($at:expr, $x:expr, $y:expr, $sx:expr, $sy:expr, $deg:expr)),+ $(,)?) => {
        const { &[(0., IDENTITY), $(($at, t($x, $y, $sx, $sy, $deg)),)+ (1., IDENTITY)] }
    };
}

impl DesktopMotion {
    fn track(self) -> (u64, bool, Keyframes) {
        match self {
            Box => (2400, true, rest_track![(0.5, 0., -3., 1.06, 1.06, 0.)]),
            Hint => (1600, true, rest_track![(0.5, 0., -3., 1., 1., 0.)]),
            Look => (
                2600,
                false,
                rest_track![(0.3, -3., 0., 1., 1., -8.), (0.7, -3., 0., 1., 1., -8.)],
            ),
            Nod => (
                1400,
                false,
                rest_track![(0.4, 0., 3., 1., 1., 6.), (0.6, 0., 3., 1., 1., 6.)],
            ),
            Stretch => (1800, false, rest_track![(0.45, 0., 0., 1.16, 0.88, 0.)]),
            Roll => (
                1400,
                false,
                const {
                    &[
                        (0., IDENTITY),
                        (0.5, t(0., 0., 1.2, 1.2, 180.)),
                        (1., t(0., 0., 1., 1., 360.)),
                    ]
                },
            ),
            Scratch => (
                500,
                true,
                rest_track![(0.2, -4., 0., 1., 1., -5.), (0.6, 4., 0., 1., 1., 5.)],
            ),
            Butterfly | Jump => (
                900,
                self == Butterfly,
                rest_track![
                    (0.3, 0., -26., 1.12, 1.12, 0.),
                    (0.6, 0., 0., 0.92, 0.92, 0.)
                ],
            ),
            Bubbles | Nap => (
                if self == Nap { 2000 } else { 800 },
                true,
                rest_track![(0.5, 0., 1., 1.035, 1.09, 0.)],
            ),
            Walk | Trip => (
                if self == Walk { 600 } else { 1000 },
                true,
                rest_track![
                    (0.25, 0., -6., 1., 1., -4.),
                    (0.5, 0., 0., 1., 1., 0.),
                    (0.75, 0., -6., 1., 1., 4.)
                ],
            ),
            Read => (
                2400,
                true,
                rest_track![(0.35, 0., 1., 1., 1., -5.), (0.7, 0., 1., 1., 1., -2.)],
            ),
            Type => (
                700,
                true,
                rest_track![
                    (0.25, 0., -2., 1., 1., -1.5),
                    (0.5, 0., 0., 1., 1., 0.),
                    (0.75, 0., -2., 1., 1., 1.5)
                ],
            ),
            KingWork => (1400, true, rest_track![(0.5, 0., 1., 1., 1., 1.)]),
            KingStudy => (
                2400,
                true,
                const {
                    &[
                        (0., t(0., 0., 1., 1., -2.)),
                        (0.5, t(0., 0., 1., 1., 2.)),
                        (1., t(0., 0., 1., 1., -2.)),
                    ]
                },
            ),
            KingWalk => (
                800,
                true,
                const {
                    &[
                        (0., t(0., 0., 1., 1., -2.)),
                        (0.5, t(0., -3., 1., 1., 2.)),
                        (1., t(0., 0., 1., 1., -2.)),
                    ]
                },
            ),
            Feed => (
                900,
                false,
                rest_track![
                    (0.14, 0., 2., 1.07, 0.91, 0.),
                    (0.38, 0., -12., 0.96, 1.07, 0.),
                    (0.58, 0., 0., 1.10, 0.88, 0.),
                    (0.76, 0., -4., 0.98, 1.03, 0.)
                ],
            ),
            Play => (
                900,
                false,
                rest_track![
                    (0.18, -3., -5., 1.02, 1.02, -7.),
                    (0.38, 0., 0., 1.08, 0.92, 3.),
                    (0.6, 4., -9., 0.97, 1.06, 8.),
                    (0.8, 0., 0., 1.05, 0.96, -2.)
                ],
            ),
            Pet => (
                420,
                false,
                rest_track![
                    (0.16, 0., 1., 1.04, 0.95, 0.),
                    (0.38, 0., 3., 1.14, 0.82, 0.),
                    (0.67, 0., -4., 0.95, 1.09, 0.),
                    (0.84, 0., 0., 1.04, 0.97, 0.)
                ],
            ),
            Poke => (
                280,
                false,
                rest_track![
                    (0.25, 0., 0., 1., 1., -7.),
                    (0.5, 0., 0., 1., 1., 6.),
                    (0.75, 0., 0., 1., 1., -4.)
                ],
            ),
            Bathe => (
                1050,
                false,
                rest_track![(0.2, 0., 0., 1., 1., -14.), (0.55, 0., 0., 1., 1., 14.)],
            ),
            Sick => (
                2200,
                true,
                rest_track![(0.3, -4., 0., 1., 1., -7.), (0.7, 4., 0., 1., 1., 6.)],
            ),
            Dizzy => (
                2400,
                false,
                rest_track![
                    (0.12, 0., 0., 1., 1., -6.),
                    (0.28, 0., 0., 1., 1., 5.),
                    (0.44, 0., 0., 1., 1., -4.),
                    (0.6, 0., 0., 1., 1., 3.),
                    (0.76, 0., 0., 1., 1., -2.)
                ],
            ),
            Haunt => (
                3400,
                true,
                const { &[(0., GHOST), (0.5, t(0., -9., 1.08, 1.08, 0.)), (1., GHOST)] },
            ),
            Prop | StudyProp => (
                if self == Prop { 2400 } else { 3400 },
                true,
                const {
                    &[
                        (0., t(0., 0., 1., 1., -3.)),
                        (0.5, t(0., -3., 1., 1., 3.)),
                        (1., t(0., 0., 1., 1., -3.)),
                    ]
                },
            ),
            TripProp => (
                1600,
                true,
                const {
                    &[
                        (0., t(0., 0., 1., 1., -8.)),
                        (0.5, t(0., -4., 1., 1., 8.)),
                        (1., t(0., 0., 1., 1., -8.)),
                    ]
                },
            ),
            Zzz => (
                2000,
                true,
                const {
                    &[
                        (0., ZZZ_HIDDEN),
                        (0.08, ZZZ_HIDDEN),
                        (0.18, ZZZ_VISIBLE),
                        (0.5, ZZZ_VISIBLE),
                        (0.65, ZZZ_HIDDEN),
                        (1., ZZZ_HIDDEN),
                    ]
                },
            ),
            Promote => (
                1300,
                false,
                const {
                    &[
                        (
                            0.,
                            Transform {
                                opacity: 0.,
                                ..t(0., 0., 0.15, 0.15, 0.)
                            },
                        ),
                        (0.35, t(0., 0., 1.25, 1.25, 0.)),
                        (0.7, IDENTITY),
                        (
                            1.,
                            Transform {
                                opacity: 0.,
                                ..t(0., 0., 1.1, 1.1, 0.)
                            },
                        ),
                    ]
                },
            ),
        }
    }

    pub fn sample(self, elapsed: Duration, strength: f32) -> Transform {
        if strength == 0. {
            return IDENTITY;
        }
        let (millis, repeating, track) = self.track();
        let time = elapsed.as_secs_f64() * 1000. / millis as f64;
        let phase = if repeating {
            time.fract() as f32
        } else {
            time.min(1.) as f32
        };
        let value = sample_track(track, phase);
        let mut scaled = IDENTITY.mix(value, strength);
        scaled.opacity = value.opacity;
        if self == Roll {
            scaled.degrees = value.degrees;
        }
        scaled
    }

    pub fn idle_duration(self) -> Duration {
        Duration::from_millis(match self {
            Nap => 4000,
            Butterfly => 3000,
            Scratch => 2000,
            Bubbles => 2400,
            _ => self.track().0,
        })
    }
}

const GHOST: Transform = Transform {
    opacity: 0.75,
    ..IDENTITY
};
const ZZZ_HIDDEN: Transform = Transform {
    opacity: 0.,
    ..t(0., 3., 0.86, 0.86, 0.)
};
const ZZZ_VISIBLE: Transform = t(0., -2., 1., 1., 0.);

fn sample_track(track: Keyframes, phase: f32) -> Transform {
    for pair in track.windows(2) {
        let (start, from) = pair[0];
        let (end, to) = pair[1];
        if phase <= end {
            let p = (phase - start) / (end - start);
            return from.mix(to, p * p * (3. - 2. * p));
        }
    }
    IDENTITY
}

pub fn hold_transform(age: Duration, lifted: bool, velocity: f32, strength: f32) -> Transform {
    let arrive = (age.as_secs_f32() / 0.08).min(1.);
    let squash = if lifted { -0.10 } else { 0.04 } * arrive * strength;
    let turn = if lifted {
        (velocity * 0.012).clamp(-18., 18.)
    } else {
        0.
    };
    t(0., 0., 1. + 0.72 * squash, 1. - squash, turn * strength)
}

pub fn release_transform(age: Duration, velocity: f32, strength: f32) -> Transform {
    let seconds = age.as_secs_f32();
    let spring = ((seconds * 22.).cos() * (-7. * seconds).exp()) * strength;
    let air = if velocity.abs() >= 180. {
        (std::f32::consts::PI * (seconds / 0.38).min(1.)).sin() * strength
    } else {
        0.
    };
    t(
        velocity.signum() * air * (velocity.abs() * 0.035).min(22.),
        -14. * air,
        1. + 0.08 * spring,
        1. - 0.12 * spring,
        (velocity * 0.012).clamp(-20., 20.) * spring,
    )
}

#[derive(Clone, Copy)]
pub struct WalkSample {
    pub distance: f32,
    pub returning: bool,
    pub age: Duration,
}

pub struct DesktopLife {
    random: u64,
    next_idle: Duration,
    next_blink: Duration,
    next_walk: Duration,
    idle: Option<(DesktopMotion, Duration)>,
    blink: Option<Duration>,
    walk: Option<(Duration, f32)>,
}

impl DesktopLife {
    pub fn new(seed: u64) -> Self {
        let mut life = Self {
            random: seed.max(1),
            next_idle: Duration::ZERO,
            next_blink: Duration::ZERO,
            next_walk: Duration::ZERO,
            idle: None,
            blink: None,
            walk: None,
        };
        life.next_idle = life.jitter(180_000, 480_000);
        life.next_blink = life.jitter(8000, 16_000);
        life.next_walk = life.jitter(600_000, 1_200_000);
        life
    }

    fn choose(&mut self, count: u64) -> u64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 7;
        self.random ^= self.random << 17;
        self.random % count
    }

    fn jitter(&mut self, min: u64, max: u64) -> Duration {
        Duration::from_millis(min + self.choose(max - min))
    }

    /// Schedule a walk on the next eligible frame at or after this time.
    pub fn walk_at(&mut self, at: Duration) {
        self.next_walk = at;
    }

    pub fn walk(&mut self, now: Duration, eligible: bool, available: f32) -> Option<WalkSample> {
        if now >= self.next_walk {
            self.next_walk = now + self.jitter(600_000, 1_200_000);
            if eligible {
                self.walk = Some((now, (120. + self.choose(180) as f32).min(available)));
            }
        }
        if !eligible {
            self.walk = None;
        }
        let (start, extent) = self.walk?;
        let age = now.saturating_sub(start);
        let leg = (extent / 125.).max(0.5);
        let phase = age.as_secs_f32() / leg;
        if phase >= 2. {
            self.walk = None;
            return None;
        }
        let returning = phase >= 1.;
        let progress = if returning { 2. - phase } else { phase };
        Some(WalkSample {
            distance: extent * progress,
            returning,
            age,
        })
    }

    pub fn idle(&mut self, now: Duration, eligible: bool) -> Option<(DesktopMotion, Duration)> {
        if now >= self.next_idle {
            self.next_idle = now + self.jitter(180_000, 480_000);
            if eligible {
                let choices = [Look, Nod, Stretch, Roll, Scratch, Butterfly, Bubbles, Nap];
                self.idle = Some((choices[self.choose(choices.len() as u64) as usize], now));
            }
        }
        self.idle = self
            .idle
            .filter(|(clip, start)| eligible && now.saturating_sub(*start) < clip.idle_duration());
        self.idle
            .map(|(clip, start)| (clip, now.saturating_sub(start)))
    }

    pub fn blink(&mut self, now: Duration, eligible: bool) -> bool {
        if now >= self.next_blink {
            self.next_blink = now + self.jitter(8000, 16_000);
            self.blink = eligible.then_some(now);
        }
        self.blink = self
            .blink
            .filter(|&start| eligible && now.saturating_sub(start) < Duration::from_millis(160));
        self.blink.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reaction_interpolates_and_returns_to_rest() {
        let ms = Duration::from_millis;
        assert!((Feed.sample(ms(342), 1.).y + 12.).abs() < 1e-4);
        assert!(Feed.sample(ms(200), 0.5).y < 0.);
        assert_eq!(Feed.sample(ms(900), 1.), IDENTITY);
        assert_eq!(Sick.sample(ms(721), 0.), IDENTITY);
        assert_eq!(Zzz.sample(ms(1000), 1.).opacity, 1.);
    }

    #[test]
    fn idle_and_blink_reschedule_when_blocked() {
        let mut life = DesktopLife::new(542);
        assert!((180..480).contains(&life.next_idle.as_secs()));
        assert!((8..16).contains(&life.next_blink.as_secs()));
        let skipped = life.next_idle;
        assert!(life.idle(skipped, false).is_none());
        assert!(
            life.idle(skipped + Duration::from_millis(1), true)
                .is_none()
        );
        assert!(life.idle(life.next_idle, true).is_some());
        let blink = life.next_blink;
        assert!(life.blink(blink, true));
        assert!(!life.blink(blink + Duration::from_millis(160), true));
    }

    #[test]
    fn walking_turns_and_returns_then_waits_for_the_next_window() {
        let mut life = DesktopLife::new(7);
        life.walk_at(Duration::ZERO);
        let ms = Duration::from_millis;
        assert_eq!(life.walk(ms(0), true, 40.).unwrap().distance, 0.);
        let turn = life.walk(ms(500), true, 40.).unwrap();
        assert!(turn.returning);
        assert_eq!(turn.distance, 40.);
        assert_eq!(life.walk(ms(750), true, 40.).unwrap().distance, 20.);
        assert!(life.walk(ms(1000), true, 40.).is_none());
        assert!(life.next_walk.as_secs() >= 600);
    }
}
