//! The popup and the inline bubble share one timeline, even across a drag.
use super::{PetFeedback, Typewriter, pose_blend};
use piggy_core::animalese::Syllable;
use std::time::{Duration, Instant};

// The longest Animalese reveal takes 2.4 seconds. Keep the finished line
// readable independently of the shorter motion and particle timeline.
pub(super) const SPEECH_TIME: Duration = Duration::from_secs(5);

pub(super) struct Bubble {
    started: Instant,
    event: Option<Instant>,
    writer: Typewriter,
}

impl Bubble {
    pub(super) fn new(now: Instant) -> Self {
        Self {
            started: now,
            event: None,
            writer: Typewriter::default(),
        }
    }

    /// Reserve layout for the complete line while drawing only its visible
    /// prefix. An empty or expired line never produces an empty popup.
    pub(super) fn advance<'a>(
        &mut self,
        now: Instant,
        chat: Option<&'a str>,
        feedback: Option<&'a PetFeedback>,
        ghost: bool,
        speak: impl FnMut(Syllable),
    ) -> Option<(&'a str, &str)> {
        let chat = chat.filter(|line| !line.trim().is_empty());
        let spoken = feedback.filter(|f| {
            // A chat can delay a care response. Count from its first visible
            // character, but don't revive an old event after the chat ends.
            let start = if self.event == Some(f.started) {
                self.started
            } else {
                f.started
            };
            chat.is_none()
                && now.saturating_duration_since(start) < SPEECH_TIME
                && !f.line.trim().is_empty()
        });
        let event = spoken.map(|f| f.started);
        if event != self.event {
            self.event = event;
            // Consecutive interactions may have identical wording.
            self.writer = Typewriter::default();
        }
        let line = chat
            .or_else(|| spoken.map(|f| f.line.as_str()))
            .or_else(|| ghost.then_some("小猪化作了小小的灵魂"));
        if self.writer.update(line, now, speak) {
            self.started = now;
        }
        line.zip(self.writer.visible_tail(40))
    }

    pub(super) fn typing(&self) -> bool {
        self.writer.typing()
    }

    pub(super) fn opacity(&self, now: Instant, animated: bool) -> f32 {
        if !animated {
            return 1.;
        }
        let elapsed = now.saturating_duration_since(self.started);
        let gain = 0.85 + 0.15 * pose_blend(elapsed);
        if self.event.is_some() {
            gain.min(pose_blend(SPEECH_TIME.saturating_sub(elapsed)))
        } else {
            gain
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use piggy_core::motion::PetMotionState;
    fn reaction(started: Instant) -> PetFeedback {
        PetFeedback {
            state: PetMotionState::Speak,
            line: "桃桃，起床啦！".into(),
            started,
            effect: None,
            contact: None,
            food: None,
            prop: None,
            proactive: false,
        }
    }

    #[test]
    fn desktop_text_is_visible_from_character_one_until_full_line_expires() {
        let start = Instant::now();
        let f = reaction(start);
        let mut bubble = Bubble::new(start);
        let mut previous = 0;
        let mut sounds = 0;
        for frame in 0..=300 {
            let now = start + Duration::from_millis(frame * 16);
            let (line, visible) = bubble
                .advance(now, None, Some(&f), false, |_| sounds += 1)
                .unwrap();
            if frame == 0 {
                assert_eq!(visible, "桃");
            }
            assert_eq!(line, f.line);
            assert!(!visible.is_empty() && line.starts_with(visible) && visible.len() >= previous);
            previous = visible.len();
            assert!(bubble.opacity(now, true) > 0.);
            assert_eq!(bubble.opacity(now, false), 1.);
            if frame >= 150 {
                assert_eq!(previous, f.line.len());
                assert!(!bubble.typing());
            }
        }
        assert_eq!(sounds, 5);
        assert!(
            bubble
                .advance(start + SPEECH_TIME, None, Some(&f), false, |_| {})
                .is_none()
        );
    }

    #[test]
    fn delayed_response_gets_its_full_reading_time_and_a_repeat_restarts() {
        let start = Instant::now();
        let f = reaction(start);
        let mut b = Bubble::new(start);
        assert!(b.advance(start, Some("  "), None, false, |_| {}).is_none());
        b.advance(start, Some("你好"), Some(&f), false, |_| {});
        let show = start + Duration::from_secs(4);
        assert_eq!(
            b.advance(show, None, Some(&f), false, |_| {}).unwrap().1,
            "桃"
        );
        let full = show + Duration::from_secs(3);
        assert_eq!(
            b.advance(full, None, Some(&f), false, |_| {}).unwrap().1,
            f.line
        );
        assert_eq!(
            b.advance(full, None, Some(&reaction(full)), false, |_| {})
                .unwrap()
                .1,
            "桃"
        );
    }
}
