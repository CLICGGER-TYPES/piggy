use super::smooth;
use std::time::Duration;

const LIFE: Duration = Duration::from_millis(1400);
const TRAIL: Duration = Duration::from_millis(3050);
const STREAK_GAP: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub(super) struct HeartFlurry {
    streak: u8,
    last: Option<Duration>,
    warm_since: Option<Duration>,
    next: Option<Duration>,
    serial: usize,
    live: Vec<(Duration, usize, f32)>,
}

pub struct Heart {
    /// Offsets from the crown in sprite widths.
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub degrees: f32,
    pub opacity: f32,
}

impl HeartFlurry {
    pub(super) fn feed(&mut self, now: Duration) {
        self.advance(now);
        if self.last.is_none_or(|last| now > last + STREAK_GAP) {
            // A new tap during the glow rekindles it at the warm level.
            self.streak = u8::from(!self.live.is_empty());
            if self.streak == 0 {
                self.warm_since = None;
            }
        }
        self.streak = (self.streak + 1).min(6);
        self.last = Some(now);
        if self.streak >= 2 {
            if self.warm_since.is_none() {
                self.warm_since = Some(now);
            }
            let next = self.next.unwrap_or(now);
            self.next = Some(next.min(now + self.interval(0.)));
        }
    }

    pub(super) fn release(&mut self, now: Duration) {
        if self.last.is_some() {
            self.last = Some(now);
        }
    }

    // Reserve space for the whole stream, independent of individual births.
    pub(super) fn headroom(&self, now: Duration) -> f32 {
        let (Some(start), Some(last)) = (self.warm_since, self.last) else {
            return 0.;
        };
        let rise = now.saturating_sub(start).as_secs_f32() / 0.28;
        let fall = (last + TRAIL + LIFE).saturating_sub(now).as_secs_f32() / 0.45;
        smooth(rise.min(fall).min(1.))
    }

    fn interval(&self, fade: f32) -> Duration {
        let ms = 500. - 75. * f32::from(self.streak.saturating_sub(2));
        Duration::from_millis((ms + (760. - ms) * fade) as u64)
    }

    pub(super) fn advance(&mut self, now: Duration) {
        self.live.retain(|(birth, ..)| now < *birth + LIFE);
        let (Some(mut next), Some(last)) = (self.next, self.last) else {
            return;
        };
        // Stop spawning before the end of the glow. Each existing heart
        // finishes its own path instead of fading the entire group at once.
        while next <= now && next <= last + TRAIL {
            let age = next.saturating_sub(last + super::PULSE);
            let fade = smooth(age.div_duration_f32(TRAIL - super::PULSE).min(1.));
            if now < next + LIFE {
                self.live.push((next, self.serial, 1. - 0.42 * fade));
            }
            self.serial = self.serial.wrapping_add(1);
            next += self.interval(fade);
        }
        self.next = (next <= last + TRAIL).then_some(next);
    }

    pub(super) fn sample(&self, now: Duration) -> impl Iterator<Item = Heart> + '_ {
        self.live.iter().map(move |&(birth, i, brightness)| {
            let t = now.saturating_sub(birth).div_duration_f32(LIFE).min(1.);
            let side = if i.is_multiple_of(2) { -1. } else { 1. };
            let lane = [0.34, 0.24, 0.12, 0.35, 0.27, 0.14][i % 6];
            let sway = (t * 6. + (i % 7) as f32 * 1.9).sin();
            Heart {
                x: side * lane * (1. - 0.84 * smooth(t)) + 0.038 * sway,
                y: lane * 0.68 - (0.65 + lane * 0.55) * t,
                size: [16., 13., 18., 15., 11., 17.][i % 6],
                degrees: side * 9. + 11. * sway,
                opacity: brightness * smooth((t / 0.15).min(1.)) * smooth(((1. - t) / 0.3).min(1.)),
            }
        })
    }
}
