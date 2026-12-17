//! Deterministic, local pig speech. A shared timeline keeps desktop and scene
//! text in sync with the chirps, even on missed frames and UTF-8 boundaries.
use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

const BEAT: u64 = 61;
const MAX_REVEAL: u64 = 2400;

/// Render one to three cute nasal pig grunts at a fixed PCM rate. Count is
/// zero-based to match the UI's single/double/triple selector.
pub fn oink_samples(count: u8, rate: u32, volume: u8) -> impl Iterator<Item = f32> {
    let repetitions = usize::from(count.min(2)) + 1;
    let starts = [0., 175., 355.];
    let lengths = [95., 88., 102.];
    let base_f0 = [132., 146., 138.];
    let rise = [0.18, 0.28, 0.24];
    let trill_hz = [36., 41., 38.];
    let gains = [1., 0.92, 0.96];
    let frames =
        ((starts[repetitions - 1] + lengths[repetitions - 1] + 30.) * rate as f32 / 1000.) as usize;
    let gain = 0.34 * (f32::from(volume.min(100)) / 100.).powi(2);
    let mut phases = [0.; 3];
    let mut lp1 = 0.;
    let mut lp2 = 0.;
    (0..frames).map(move |frame| {
        let t = frame as f32 * 1000. / rate as f32;
        let raw_noise = ((frame as u32).wrapping_mul(747_796_405).rotate_left(13) as i32 as f32)
            / i32::MAX as f32;
        lp1 += 0.32 * (raw_noise - lp1);
        lp2 += 0.08 * (lp1 - lp2);
        let snort_noise = lp1 - lp2;
        let mut out = 0.;
        for pulse in 0..repetitions {
            let age = t - starts[pulse];
            let length = lengths[pulse];
            if !(0. ..length).contains(&age) {
                continue;
            }
            let x = age / length;
            let env = (PI * x).sin().max(0.).powf(0.72) * (1. - 0.25 * x);
            let flutter = 0.62 + 0.38 * (TAU * trill_hz[pulse] * age / 1000.).sin();
            let contour = 1. - 0.06 * (PI * (x * 1.4).min(1.)).sin() + rise[pulse] * x.powf(1.35);
            let f0 = base_f0[pulse] * contour;
            phases[pulse] += TAU * f0 / rate as f32;
            let phase = phases[pulse];
            let f1 = 290. + 165. * x.powf(1.1);
            let f2 = 580. + 290. * x.powf(1.2);
            let f3 = 1150. + 350. * x;
            let mut nasal = 0.;
            for harmonic in 1..=14 {
                let h = harmonic as f32;
                let hz = f0 * h;
                let peak = |center: f32, width: f32| 1. / (1. + ((hz - center) / width).powi(2));
                let formant = 0.95 * peak(f1, 95.) + 1.05 * peak(f2, 115.) + 0.42 * peak(f3, 180.);
                let source = match harmonic {
                    2 => 0.85,
                    3 => 0.72,
                    _ => 1. / h.powf(0.85),
                };
                nasal += (phase * h).sin() * formant * source;
            }
            let voiced = (nasal * 0.55).tanh() * flutter;
            let breath = snort_noise * (0.28 * (-age / 18.).exp() + 0.14 * flutter);
            out += env * gains[pulse] * (voiced + breath);
        }
        (out * gain).tanh()
    })
}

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
    fn oink_count_selects_one_two_or_three_pulses_without_overflow() {
        let rate = 22_050;
        let singles = oink_samples(0, rate, 100).collect::<Vec<_>>();
        let doubles = oink_samples(1, rate, 100).collect::<Vec<_>>();
        let triples = oink_samples(2, rate, 100).collect::<Vec<_>>();
        assert!(singles.len() < doubles.len() && doubles.len() < triples.len());
        assert_eq!(singles.len(), (125. * rate as f32 / 1000.) as usize);
        assert!(triples.iter().all(|s| s.is_finite() && s.abs() < 1.));
        assert!(triples[doubles.len()..].iter().any(|s| *s != 0.));
    }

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
