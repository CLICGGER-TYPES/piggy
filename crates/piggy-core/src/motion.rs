//! Deterministic desk-pet animation state. Times are relative to the renderer's clock.

use std::time::Duration;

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
