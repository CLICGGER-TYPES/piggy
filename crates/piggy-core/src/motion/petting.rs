//! Desktop interaction clock. All timestamps are relative to the same pet window.
use super::pet_snap::{PetSnap, SnapPose, WAVE};
use std::time::Duration;

mod hearts;
pub use hearts::Heart;
use hearts::HeartFlurry;

const SCATTER: Duration = Duration::from_millis(340);
const CLEAR: Duration = Duration::from_millis(4500);
const RETURN: Duration = Duration::from_millis(600);
const PULSE: Duration = Duration::from_millis(450);

#[derive(Clone, Copy, Debug)]
pub struct PestPose {
    pub outward: f32,
    pub opacity: f32,
}

impl PestPose {
    const HOME: Self = Self {
        outward: 0.,
        opacity: 1.,
    };
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

#[derive(Default)]
pub struct Petting {
    snap: PetSnap,
    scatter: Option<(Duration, PestPose)>,
    released: Option<Duration>,
    contact: Option<Duration>,
    next_pulse: Option<Duration>,
    flurry: HeartFlurry,
}

impl Petting {
    pub fn press(&mut self, now: Duration, pests: bool, hand: bool) {
        let visible = self.pest_pose(now).filter(|p| {
            pests && p.opacity > 0. && self.released.is_none_or(|end| now >= end + CLEAR)
        });
        if let Some(from) = visible {
            self.scatter = Some((now, from));
        } else if self.released.is_some_and(|end| now >= end + CLEAR + RETURN) {
            self.scatter = None;
        }
        self.released = None;
        let contact = if visible.is_some() && hand {
            self.snap.wave(now);
            now + WAVE
        } else {
            self.snap.press(now);
            now
        };
        self.contact = Some(contact);
        self.next_pulse = None;
    }

    pub fn pose(&self, now: Duration, strength: f32) -> Option<SnapPose> {
        self.snap.sample(now, strength)
    }

    pub fn cancel(&mut self) {
        self.snap.cancel();
        self.contact = None;
        self.next_pulse = None;
    }

    pub fn stroke(&mut self, now: Duration) {
        if let Some(contact) = self.contact
            && now >= contact
        {
            self.flurry.feed(now);
            self.next_pulse = Some(now + PULSE);
        }
    }

    pub fn release(&mut self, now: Duration) {
        self.snap.release(now);
        self.released = Some(now);
        if self.contact.take().is_some() {
            // A quick click counts once, including a tap released mid-wave.
            if self.next_pulse.take().is_none() {
                self.flurry.feed(now);
            }
            self.flurry.release(now);
        }
    }

    pub fn advance(&mut self, now: Duration, dragging: bool) {
        if dragging {
            self.released = Some(now);
        }
        if let Some(contact) = self.contact {
            let pulse = self
                .next_pulse
                .unwrap_or(contact + Duration::from_millis(100));
            if now >= pulse {
                self.stroke(now);
            }
        }
        self.flurry.advance(now);
    }

    pub fn heart_headroom(&self, now: Duration) -> f32 {
        self.flurry.headroom(now)
    }

    pub fn hearts(&self, now: Duration) -> impl Iterator<Item = Heart> + '_ {
        self.flurry.sample(now)
    }

    pub fn pest_pose(&self, now: Duration) -> Option<PestPose> {
        let Some((start, from)) = self.scatter else {
            return Some(PestPose::HOME);
        };
        let age = now.saturating_sub(start);
        if age < SCATTER {
            let t = age.div_duration_f32(SCATTER);
            return Some(PestPose {
                outward: from.outward + (1. - from.outward) * t * t,
                opacity: from.opacity * (1. - smooth(t)),
            });
        }
        let age = now.checked_sub(self.released? + CLEAR)?;
        if age >= RETURN {
            return Some(PestPose::HOME);
        }
        let opacity = smooth(age.div_duration_f32(RETURN));
        Some(PestPose {
            outward: (1. - opacity) * 0.65,
            opacity,
        })
    }
}

#[cfg(test)]
mod tests;
