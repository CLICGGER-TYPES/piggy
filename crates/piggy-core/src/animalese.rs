//! Deterministic, local pig speech. A shared timeline keeps desktop and scene
//! text in sync with the chirps, even on missed frames and UTF-8 boundaries.
use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

const BEAT: u64 = 61;
const MAX_REVEAL: u64 = 2400;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Syllable {
    pub profile: u8,
    pub pitch_hz: f32,
    pub duration_ms: u32,
    pub gain: f32,
}

impl Syllable {
    /// A small voiced source with two moving formants. Each of the five
    /// vowel targets can open from five different soft/nasal consonants.
    pub fn samples(self, rate: u32) -> impl Iterator<Item = f32> {
        const VOWELS: [(f32, f32); 5] = [
            (940., 1710.),
            (650., 1160.),
            (490., 980.),
            (730., 2210.),
            (520., 2710.),
        ];
        const ONSETS: [(f32, f32); 5] = [
            (380., 930.),
            (520., 1420.),
            (340., 2100.),
            (670., 2480.),
            (530., 1750.),
        ];
        let index = usize::from(self.profile % 25);
        let vowel = VOWELS[index % 5];
        let onset = ONSETS[index / 5];
        let frames = (rate * self.duration_ms / 1000).max(2);
        let mut phase = 0.;
        (0..frames).map(move |i| {
            let t = i as f32 / (frames - 1) as f32;
            let open = (t / 0.32).min(1.);
            let f1 = onset.0 + (vowel.0 - onset.0) * open;
            let f2 = onset.1 + (vowel.1 - onset.1) * open;
            let hz = self.pitch_hz * (1. + 0.045 * (PI * t).sin() - 0.035 * t);
            phase += TAU * hz / rate as f32;
            let mut sample = phase.sin() * 0.44;
            for harmonic in 2..=6 {
                let h = harmonic as f32;
                let peak = |f: f32, width: f32| 1. / (1. + ((hz * h - f) / width).powi(2));
                let amplitude = 0.28 * peak(f1, 300.) + 0.16 * peak(f2, 370.);
                sample += amplitude * (phase * h).sin();
            }
            let edge = (t / 0.17).min((1. - t) / 0.34).min(1.);
            let envelope = 0.5 - 0.5 * (PI * edge).cos();
            sample * envelope * self.gain * 0.45
        })
    }
}

#[derive(Debug)]
struct Cue {
    end: usize,
    ms: u64,
    sound: Option<Syllable>,
}

fn phoneme(ch: char, index: usize) -> Option<Syllable> {
    if !ch.is_alphanumeric() {
        return None;
    }
    let code = (ch as u32).wrapping_mul(0x9e3779b9);
    let seed = (code ^ index as u32)
        .wrapping_mul(0x85ebca6b)
        .rotate_left(13);
    let jitter = 0.95 + (seed % 1001) as f32 / 10_000.;
    Some(Syllable {
        profile: (code % 25) as u8,
        pitch_hz: (476. + ((code >> 16) % 88) as f32) * jitter,
        duration_ms: 49 + (seed >> 12) % 14,
        gain: 1.,
    })
}

fn inflect(cues: &mut [Cue], end: char) {
    for (i, sound) in cues
        .iter_mut()
        .rev()
        .filter_map(|cue| cue.sound.as_mut())
        .enumerate()
    {
        match end {
            '?' | '？' if i < 3 => sound.pitch_hz *= [1.15, 1.09, 1.04][i],
            '!' | '！' => {
                sound.pitch_hz *= 1.08;
                sound.duration_ms -= 4;
            }
            '…' => {
                sound.pitch_hz *= 0.93;
                sound.gain *= 0.68;
            }
            _ => break,
        }
        sound.pitch_hz = sound.pitch_hz.clamp(420., 680.);
    }
}

fn plan(line: &str) -> Vec<Cue> {
    let mut cues = vec![];
    let mut ms = 0;
    let mut start = 0;
    for (byte, ch) in line.char_indices() {
        let end = byte + ch.len_utf8();
        let sound = phoneme(ch, cues.len());
        cues.push(Cue { end, ms, sound });
        ms += BEAT
            + if "，。！？…、,.!?;:；：".contains(ch) {
                140
            } else {
                0
            };
        if "。！？…!?.\n".contains(ch) {
            let end = if line[byte..].starts_with("...") {
                '…'
            } else {
                ch
            };
            inflect(&mut cues[start..], end);
            start = cues.len();
        }
    }
    let duration = cues.last().map_or(0, |cue| cue.ms);
    if duration > MAX_REVEAL {
        for cue in &mut cues {
            cue.ms = cue.ms * MAX_REVEAL / duration;
        }
    }
    cues
}

#[derive(Default, Debug)]
pub struct Typewriter {
    line: String,
    cues: Vec<Cue>,
    start: Option<Instant>,
    shown: usize,
}

impl Typewriter {
    /// Returns true on a new line. Each cue fires exactly once, independently
    /// of how frequently either renderer redraws.
    pub fn update(
        &mut self,
        line: Option<&str>,
        now: Instant,
        mut speak: impl FnMut(Syllable),
    ) -> bool {
        let line = line.unwrap_or_default();
        let changed = self.line != line;
        if changed {
            line.clone_into(&mut self.line);
            self.start = Some(now);
            self.shown = 0;
            self.cues = plan(line);
        }
        let elapsed = now.saturating_duration_since(self.start.unwrap_or(now));
        while let Some(cue) = self.cues.get(self.shown)
            && elapsed >= Duration::from_millis(cue.ms)
        {
            self.shown += 1;
            if let Some(sound) = cue.sound {
                speak(sound);
            }
        }
        changed
    }

    pub fn visible(&self) -> Option<&str> {
        self.visible_tail(usize::MAX)
    }

    /// Follow the newest characters when a balloon has less room than the
    /// full chat history. Cue boundaries always land on UTF-8 boundaries.
    pub fn visible_tail(&self, capacity: usize) -> Option<&str> {
        let last = self.cues.get(self.shown.checked_sub(1)?)?;
        let start = match self.shown.saturating_sub(capacity) {
            0 => 0,
            n => self.cues[n - 1].end,
        };
        Some(&self.line[start..last.end])
    }

    pub fn typing(&self) -> bool {
        self.shown < self.cues.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministic_voicing_and_silent_punctuation() {
        assert!(
            plan("，。！？…、,.!?;:~ \n")
                .iter()
                .all(|c| c.sound.is_none())
        );
        let sounds = plan("好Aa9猪猪");
        assert!(sounds.iter().all(|c| c.sound.is_some()));
        assert_ne!(sounds[4].sound, sounds[5].sound);
        assert_eq!(sounds[5].sound, plan("好Aa9猪猪")[5].sound);
        let mut profiles = [false; 25];
        for ch in '一'..='龟' {
            let s = phoneme(ch, 0).unwrap();
            profiles[s.profile as usize] = true;
            assert!((420.0..=680.0).contains(&s.pitch_hz));
            assert!((45..=62).contains(&s.duration_ms));
        }
        assert!(profiles.into_iter().all(|p| p));
    }

    #[test]
    fn intonation_is_sentence_local() {
        let tones = |s: &str| {
            plan(s)
                .into_iter()
                .filter_map(|c| c.sound)
                .collect::<Vec<_>>()
        };
        let base = tones("今天好吗。嗯。");
        let q = tones("今天好吗？嗯！");
        assert_eq!(base[0], q[0]);
        let ratio = |i: usize| q[i].pitch_hz / base[i].pitch_hz;
        assert!(1. < ratio(1) && ratio(1) < ratio(2) && ratio(2) < ratio(3));
        assert!((ratio(4) - 1.08).abs() < 0.001 && q[4].duration_ms < base[4].duration_ms);
        for tail in ["今天好吗…", "今天好吗..."] {
            let soft = tones(tail);
            assert!(soft[0].gain < base[0].gain && soft[0].pitch_hz < base[0].pitch_hz);
        }
    }

    #[test]
    fn smooth_bounded_pcm() {
        for profile in 0..25 {
            let mut s = phoneme('好', 0).unwrap();
            s.profile = profile;
            let wave = s.samples(22050).collect::<Vec<_>>();
            assert_eq!(wave[0], 0.);
            assert_eq!(wave.last(), Some(&0.));
            assert!(wave.iter().all(|v| v.abs() < 1.));
            assert!(wave.iter().any(|v| v.abs() > 0.12));
        }
    }

    #[test]
    fn progressive_utf8_pauses_catchup_and_replacement() {
        let mut writer = Typewriter::default();
        let now = Instant::now();
        let mut spoken = Vec::new();
        for (ms, prefix) in [
            (0, "你"),
            (60, "你"),
            (61, "你，"),
            (261, "你，"),
            (262, "你，好"),
            (500, "你，好呀！"),
        ] {
            writer.update(
                Some("你，好呀！"),
                now + Duration::from_millis(ms),
                |s| spoken.push(s),
            );
            assert_eq!(writer.visible(), Some(prefix));
        }
        assert_eq!(spoken.len(), 3);
        assert!(!writer.typing());
        let long = "团子，🐷！".repeat(100);
        assert!(writer.update(Some(&long), now, |_| {}));
        assert_eq!(writer.visible(), Some("团"));
        writer.update(Some(&long), now + Duration::from_millis(2400), |_| {});
        assert_eq!(writer.visible(), Some(long.as_str()));
        assert_eq!(writer.visible_tail(3), Some("，🐷！"));
        writer.update(None, now, |_| {});
        assert_eq!(writer.visible(), None);
    }
}
