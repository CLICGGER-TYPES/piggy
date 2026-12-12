//! Short synthesized effects played off the UI thread.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Click,
    Poke(u8),
    Hatch,
    Feed,
    Bathe,
    Pet,
    Play,
    Coin,
    LevelUp,
}

const RATE: u32 = 22_050;

impl Effect {
    fn notes(self) -> &'static [(f32, u32, u32)] {
        // Frequency, start time and duration in milliseconds. Overlapping
        // notes ring together, while staggered short tones give feedback.
        match self {
            Self::Click => &[(620., 0, 45)],
            Self::Poke(1) => &[(210., 0, 85), (370., 12, 44)],
            Self::Poke(_) => &[(270., 0, 85), (465., 12, 44)],
            Self::Hatch => &[
                (392., 0, 130),
                (523., 65, 160),
                (659., 125, 185),
                (784., 165, 140),
            ],
            // Keep the three crunches and final falling gulp in one PCM
            // stream so process startup jitter cannot separate the cues.
            Self::Feed => &[
                (230., 350, 46),
                (430., 385, 36),
                (185., 420, 67),
                (230., 950, 46),
                (430., 985, 36),
                (185., 1020, 67),
                (230., 1550, 46),
                (430., 1585, 36),
                (185., 1620, 67),
                (310., 1700, 90),
                (155., 1740, 112),
            ],
            Self::Bathe => &[(460., 0, 87), (690., 42, 105), (940., 91, 100)],
            Self::Pet => &[(523., 0, 92), (660., 60, 132)],
            Self::Play => &[(660., 0, 70), (880., 72, 132)],
            Self::Coin => &[(988., 0, 77), (1319., 38, 140)],
            Self::LevelUp => &[
                (523., 0, 105),
                (659., 71, 120),
                (784., 144, 155),
                (1047., 200, 168),
            ],
        }
    }
}

fn wav(effect: Effect, volume: u8) -> Vec<u8> {
    let notes = effect.notes();
    let duration = notes
        .iter()
        .map(|(_, start, length)| start + length)
        .max()
        .unwrap();
    let frames = RATE * duration / 1000;
    let pcm_bytes = frames * 2;
    let mut wave = Vec::with_capacity(44 + pcm_bytes as usize);
    wave.extend(b"RIFF");
    wave.extend((36 + pcm_bytes).to_le_bytes());
    wave.extend(b"WAVEfmt ");
    wave.extend(16u32.to_le_bytes());
    wave.extend(1u16.to_le_bytes()); // PCM
    wave.extend(1u16.to_le_bytes()); // Mono
    wave.extend(RATE.to_le_bytes());
    wave.extend((RATE * 2).to_le_bytes());
    wave.extend(2u16.to_le_bytes());
    wave.extend(16u16.to_le_bytes());
    wave.extend(b"data");
    wave.extend(pcm_bytes.to_le_bytes());
    let gain = 0.18 * (f32::from(volume.min(100)) / 100.).powi(2) / (notes.len() as f32).sqrt();
    for frame in 0..frames {
        let ms = frame as f32 * 1000. / RATE as f32;
        let sample = notes
            .iter()
            .filter_map(|&(frequency, start, length)| {
                let age = ms - start as f32;
                (age >= 0. && age < length as f32).then(|| {
                    let attack = (age / 4.).min(1.);
                    let decay = (1. - age / length as f32).powi(2);
                    let phase = std::f32::consts::TAU * frequency * age / 1000.;
                    attack * decay * (phase.sin() + (phase * 2.).sin() * 0.18)
                })
            })
            .sum::<f32>();
        wave.extend(((sample * gain * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    wave
}

fn playback_volume(on: bool, quiet: bool, volume: u8) -> Option<u8> {
    (on && !quiet && volume > 0).then_some(volume.min(100))
}

#[cfg(target_os = "linux")]
fn play_async(effect: Effect, volume: u8) {
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    std::thread::spawn(move || {
        let wave = wav(effect, volume);
        for (player, args) in [
            ("pw-play", &["-"][..]),
            ("paplay", &["/dev/stdin"][..]),
            ("aplay", &["-q"][..]),
        ] {
            let Ok(mut child) = Command::new(player)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            else {
                continue;
            };
            let pcm = wave.clone();
            let writer = child.stdin.take().map(|mut input| {
                std::thread::spawn(move || {
                    let _ = input.write_all(&pcm);
                })
            });
            let deadline = Instant::now()
                + Duration::from_secs(2)
                + Duration::from_secs_f32(wave.len() as f32 / (2 * RATE) as f32);
            let played = loop {
                match child.try_wait() {
                    Ok(Some(status)) => break status.success(),
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(30));
                    }
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break false;
                    }
                }
            };
            if let Some(writer) = writer {
                let _ = writer.join();
            }
            if played {
                break;
            }
        }
    });
}

#[cfg(not(target_os = "linux"))]
fn play_async(_effect: Effect, _volume: u8) {}

impl crate::PiggyPanel {
    pub(crate) fn play_sound(&self, effect: Effect) {
        if let Some(volume) = playback_volume(self.view.sound_on, self.view.quiet, self.view.volume)
        {
            play_async(effect, volume);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_are_distinct_short_pcm_waves_and_volume_changes_samples() {
        let effects = [
            Effect::Click,
            Effect::Poke(1),
            Effect::Poke(2),
            Effect::Hatch,
            Effect::Feed,
            Effect::Bathe,
            Effect::Pet,
            Effect::Play,
            Effect::Coin,
            Effect::LevelUp,
        ];
        let waves = effects.map(|effect| wav(effect, 70));
        for (index, wave) in waves.iter().enumerate() {
            assert_eq!(&wave[..4], b"RIFF");
            assert_eq!(&wave[8..12], b"WAVE");
            assert_eq!(&wave[36..40], b"data");
            assert_eq!(
                u32::from_le_bytes(wave[40..44].try_into().unwrap()) as usize,
                wave.len() - 44
            );
            let bound = if effects[index] == Effect::Feed { 4 } else { 1 };
            assert!(wave.len() < bound * RATE as usize + 44);
            assert!(wave[44..].iter().any(|&byte| byte != 0));
            assert!(waves[..index].iter().all(|other| other != wave));
        }
        assert!(wav(Effect::Hatch, 0)[44..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn eating_has_three_crunches_and_a_gulp() {
        let wave = wav(Effect::Feed, 80);
        let audible = |start: usize, end: usize| {
            let sample = |ms: usize| 44 + 2 * (ms * RATE as usize / 1000);
            wave[sample(start)..sample(end)].iter().any(|&n| n != 0)
        };
        for ms in [350, 950, 1550, 1700] {
            assert!(audible(ms, ms + 90));
        }
        assert!(!audible(0, 340));
        assert!(!audible(800, 930));
    }

    #[test]
    fn playback_honors_settings() {
        assert_eq!(playback_volume(false, false, 70), None);
        assert_eq!(playback_volume(true, true, 70), None);
        assert_eq!(playback_volume(true, false, 0), None);
        assert_eq!(playback_volume(true, false, 42), Some(42));
    }
}
