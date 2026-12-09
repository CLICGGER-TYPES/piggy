//! Text boundary for optional text-to-speech and speech recognition integrations.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceEvent {
    PetLine(String),
    RecognizedSpeech(String),
}

pub trait VoiceSink {
    fn on_voice_event(&mut self, event: &VoiceEvent);
}

impl<F: FnMut(&VoiceEvent)> VoiceSink for F {
    fn on_voice_event(&mut self, event: &VoiceEvent) {
        self(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_receives_owned_event_payload() {
        let mut received = Vec::new();
        let mut sink = |event: &VoiceEvent| received.push(event.clone());
        sink.on_voice_event(&VoiceEvent::RecognizedSpeech("去钓鱼".into()));
        sink.on_voice_event(&VoiceEvent::PetLine("走吧".into()));
        assert_eq!(
            received,
            [
                VoiceEvent::RecognizedSpeech("去钓鱼".into()),
                VoiceEvent::PetLine("走吧".into()),
            ]
        );
    }
}
