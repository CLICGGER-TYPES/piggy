//! Optional open-palm wave, then five 60 ms pats with compression about the feet.

use super::desktop::Transform;
use std::time::Duration;

const WAVE_FRAMES: [usize; 6] = [0, 1, 2, 1, 0, 1];
const WAVE_STEP_MS: u64 = 80;
pub(super) const WAVE: Duration = Duration::from_millis(WAVE_STEP_MS * WAVE_FRAMES.len() as u64);
const FRAME_MS: u128 = 60;
const PRESSURE: [f32; 5] = [0., 0.5, 1., -0.30, 0.10];
const HAND: [(f32, f32, f32, f32); 5] = [
    (300., 41., -6., 0.),
    (293.5, 49., 0., 1.2),
    (301.5, 51., 4., 2.2),
    (278., 47., 0., 1.2),
    (272., 44., -6., 0.2),
];
const CYCLE_MS: u128 = FRAME_MS * PRESSURE.len() as u128;

#[derive(Default)]
pub struct PetSnap {
    start: Option<Duration>,
    end: Option<Duration>,
    waved: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HandKind {
    #[default]
    Pet,
    Shoo,
}

#[derive(Clone, Copy)]
pub struct SnapPose {
    pub hand_kind: HandKind,
    pub body: Transform,
    pub frame: usize,
    pub wrist: f32,
    pub hand_x: f32,
    pub hand_y: f32,
    pub degrees: f32,
}

impl PetSnap {
    pub fn press(&mut self, now: Duration) {
        self.start = Some(now);
        self.end = None;
        self.waved = false;
    }

    pub(super) fn wave(&mut self, now: Duration) {
        self.press(now + WAVE);
        self.waved = true;
    }

    pub fn release(&mut self, now: Duration) {
        if let Some(start) = self.start {
            let cycles = (now.saturating_sub(start).as_millis() + 1).div_ceil(CYCLE_MS);
            self.end = Some(start + Duration::from_millis((cycles * CYCLE_MS) as u64));
        }
    }

    pub fn cancel(&mut self) {
        *self = Self::default();
    }

    pub fn sample(&self, now: Duration, strength: f32) -> Option<SnapPose> {
        let start = self.start?;
        if strength <= 0. || self.end.is_some_and(|end| now >= end) {
            return None;
        }
        if self.waved && now < start {
            let elapsed = WAVE.saturating_sub(start - now);
            let step = elapsed.as_secs_f32() * 1000. / WAVE_STEP_MS as f32;
            // Center the swing extrema on the tilted photos. Settle the wrist
            // through the final upright pose before the first uncompressed pat.
            let phase = (step - 0.5).clamp(0., 5.);
            let swing = -(phase * std::f32::consts::FRAC_PI_2).cos() * strength;
            let lift = (6. - step).clamp(0., 1.);
            return Some(SnapPose {
                hand_kind: HandKind::Shoo,
                body: Transform::default(),
                frame: WAVE_FRAMES[(elapsed.as_millis() as u64 / WAVE_STEP_MS) as usize],
                wrist: HAND[0].0,
                hand_x: 14. * swing,
                hand_y: HAND[0].1 - 15. * lift * strength,
                degrees: 10. * swing + HAND[0].2 * (1. - lift),
            });
        }
        let elapsed = now.saturating_sub(start);
        let phase = elapsed.as_millis() % CYCLE_MS;
        let frame = (phase / FRAME_MS) as usize;
        let t = (phase % FRAME_MS) as f32 / FRAME_MS as f32;
        let next = (frame + 1) % PRESSURE.len();
        let lerp = |a, b| a + (b - a) * t;
        // Mouse-down starts at 10% compression. Every press restarts this
        // impulse, including presses between the peaks of a previous cycle.
        let immediate = if !self.waved && elapsed.as_millis() < FRAME_MS {
            0.68
        } else {
            PRESSURE[frame]
        };
        let pressure = lerp(immediate, PRESSURE[next]) * 0.15 * strength;
        let (wrist, y, degrees, sink) = HAND[frame];
        let (next_wrist, next_y, next_degrees, next_sink) = HAND[next];
        Some(SnapPose {
            hand_kind: HandKind::Pet,
            body: Transform {
                sx: 1. + pressure * 0.55,
                sy: 1. - pressure,
                ..Transform::default()
            },
            frame,
            wrist: lerp(wrist, next_wrist),
            hand_x: 0.,
            hand_y: lerp(y, next_y) + 71.5 * pressure - lerp(sink, next_sink),
            degrees: lerp(degrees, next_degrees),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_repress_starts_with_compression_and_release_finishes_the_cycle() {
        let ms = Duration::from_millis;
        let mut snap = PetSnap::default();
        for at in [0, 33, 65, 97] {
            snap.press(ms(at));
            assert!(snap.sample(ms(at), 1.).unwrap().body.sy < 0.9);
            snap.release(ms(at + 9));
        }
        assert!(snap.sample(ms(277), 1.).unwrap().body.sy > 1.);
        assert!(snap.sample(ms(397), 1.).is_none());
        snap.press(ms(400));
        assert!(snap.sample(ms(400), 0.).is_none());
        assert_eq!(snap.sample(ms(760), 0.5).unwrap().frame, 1);
    }
}
