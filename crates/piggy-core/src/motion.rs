//! Deterministic desk-pet animation state. Times are relative to the renderer's clock.

use std::time::Duration;
pub mod desktop;
pub mod pet_snap;
pub mod petting;

/// Fractional translation and stretch for the breathing cycle. The vertical
/// stretch is anchored at the feet by the renderer.
pub fn breathing(elapsed: Duration, period: Duration, intensity: f32) -> (f32, f32, f32) {
    let phase = elapsed.as_secs_f64().rem_euclid(period.as_secs_f64()) / period.as_secs_f64();
    let swell = (1. - (phase * std::f64::consts::TAU).cos()) as f32 * 0.5 * intensity;
    (swell, 1. + 0.035 * swell, 1. + 0.09 * swell)
}

/// Smooth the short handoff between cached poses without sampling by frame number.
pub fn pose_blend(elapsed: Duration) -> f32 {
    let t = (elapsed.as_secs_f32() / 0.09).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PetMotionState {
    #[default]
    Idle,
    Walk,
    Eat,
    Bathe,
    Play,
    Speak,
    Sleep,
    Sick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionFrame {
    pub state: PetMotionState,
    pub index: usize,
    pub elapsed: Duration,
}

#[derive(Debug, Default)]
pub struct PetMotion {
    state: PetMotionState,
    started: Duration,
    action: Option<(PetMotionState, Duration)>,
}

impl PetMotion {
    pub fn react(&mut self, state: PetMotionState, now: Duration, duration: Duration) {
        self.action = Some((state, now.saturating_add(duration)));
        self.started = now;
    }

    pub fn advance(
        &mut self,
        now: Duration,
        walking: bool,
        sleeping: bool,
        sick: bool,
    ) -> MotionFrame {
        self.action = self.action.filter(|(_, until)| now < *until);
        let next = if let Some((action, _)) = self.action {
            action
        } else if sick {
            PetMotionState::Sick
        } else if sleeping {
            PetMotionState::Sleep
        } else if walking {
            PetMotionState::Walk
        } else {
            PetMotionState::Idle
        };
        if next != self.state {
            self.state = next;
            self.started = now;
        }
        let elapsed = now.saturating_sub(self.started);
        MotionFrame {
            state: next,
            index: (elapsed.as_millis() / 125) as usize,
            elapsed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breathing_interpolates_fractionally_and_respects_intensity() {
        let ms = Duration::from_millis;
        assert_eq!(breathing(ms(900), ms(1800), 0.), (0., 1., 1.));
        assert_eq!(breathing(ms(900), ms(1800), 1.), (1., 1.035, 1.09));
        let (y, _, height) = breathing(ms(450), ms(1800), 0.5);
        assert!((y - 0.25).abs() < 1e-6);
        assert!(height > 1. && height < 1.09);
        assert_eq!(breathing(ms(1800), ms(1800), 1.), (0., 1., 1.));
    }

    #[test]
    fn pose_handoff_finishes_in_ninety_milliseconds() {
        assert_eq!(pose_blend(Duration::ZERO), 0.);
        assert_eq!(pose_blend(Duration::from_millis(45)), 0.5);
        assert_eq!(pose_blend(Duration::from_millis(90)), 1.);
    }

    #[test]
    fn action_starts_a_sequence_and_returns_to_persistent_pose() {
        let mut motion = PetMotion::default();
        let ms = Duration::from_millis;
        assert_eq!(
            motion.advance(ms(0), true, true, false).state,
            PetMotionState::Sleep
        );
        motion.react(PetMotionState::Eat, ms(10), ms(500));
        assert_eq!(
            motion.advance(ms(10), true, false, true).state,
            PetMotionState::Eat
        );
        assert_eq!(motion.advance(ms(260), true, false, true).index, 2);
        motion.react(PetMotionState::Eat, ms(300), ms(500));
        assert_eq!(motion.advance(ms(300), true, false, true).index, 0);
        assert_eq!(
            motion.advance(ms(800), true, false, true).state,
            PetMotionState::Sick
        );
        assert_eq!(
            motion.advance(ms(900), true, false, false).state,
            PetMotionState::Walk
        );
        assert_eq!(
            motion.advance(ms(950), false, false, false).state,
            PetMotionState::Idle
        );
    }
}
