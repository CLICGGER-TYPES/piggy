//! Five 60 ms hand poses with compression about the visible feet.

use super::desktop::Transform;
use std::time::Duration;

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
}

#[derive(Clone, Copy)]
pub struct SnapPose {
    pub body: Transform,
    pub frame: usize,
    pub wrist: f32,
    pub hand_y: f32,
    pub degrees: f32,
}

impl PetSnap {
    pub fn press(&mut self, now: Duration) {
        self.start = Some(now);
        self.end = None;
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
        let elapsed = now.saturating_sub(start);
        let phase = elapsed.as_millis() % CYCLE_MS;
        let frame = (phase / FRAME_MS) as usize;
        let t = (phase % FRAME_MS) as f32 / FRAME_MS as f32;
        let next = (frame + 1) % PRESSURE.len();
        let lerp = |a, b| a + (b - a) * t;
        // Mouse-down starts at 10% compression. Every press restarts this
        // impulse, including presses between the peaks of a previous cycle.
        let immediate = if elapsed.as_millis() < FRAME_MS {
            0.68
        } else {
            PRESSURE[frame]
        };
        let pressure = lerp(immediate, PRESSURE[next]) * 0.15 * strength;
        let (wrist, y, degrees, sink) = HAND[frame];
        let (next_wrist, next_y, next_degrees, next_sink) = HAND[next];
        Some(SnapPose {
            body: Transform {
                sx: 1. + pressure * 0.55,
                sy: 1. - pressure,
                ..Transform::default()
            },
            frame,
            wrist: lerp(wrist, next_wrist),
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
