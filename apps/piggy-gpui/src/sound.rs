//! Short sampled and synthesized effects played off the UI thread.
use piggy_core::animalese::Syllable;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Click,
    Toss,
    Bounce,
    Poke(u8),
    Hatch,
    Feed,
    Bathe,
    Pet,
    Play,
    Coin,
    Chime,
    LevelUp,
    Oink(u8),
}

const RATE: u32 = 22_050;

impl Effect {
    fn notes(self) -> &'static [(f32, u32, u32)] {
        // Frequency, start time and duration in milliseconds. Overlapping
        // notes ring together, while staggered short tones give feedback.
        match self {
            Self::Toss => &[(315., 0, 65), (480., 27, 70), (710., 58, 72)],
            Self::Bounce => &[(176., 0, 63), (116., 17, 90), (235., 42, 56)],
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
            Self::Chime => &[(784., 0, 190), (988., 115, 230), (1175., 250, 420)],
            Self::Coin => &[(988., 0, 77), (1319., 38, 140)],
            Self::LevelUp => &[
                (523., 0, 105),
                (659., 71, 120),
                (784., 144, 155),
                (1047., 200, 168),
            ],
            Self::Oink(_) => &[],
        }
    }
}

fn effect_samples(effect: Effect, volume: u8) -> Box<dyn Iterator<Item = f32>> {
    if let Effect::Oink(count) = effect {
        return Box::new(oink_samples(count, volume));
    }
    let notes = effect.notes();
    let duration = notes
        .iter()
        .map(|(_, start, length)| start + length)
        .max()
        .unwrap();
    let frames = RATE * duration / 1000;
    let gain = 0.18 * (f32::from(volume.min(100)) / 100.).powi(2) / (notes.len() as f32).sqrt();
    Box::new((0..frames).map(move |frame| {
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
        sample * gain
    }))
}

const OINKS: [&[u8]; 6] = [
    include_bytes!("../../../assets/audio/oink_1.wav"),
    include_bytes!("../../../assets/audio/oink_2.wav"),
    include_bytes!("../../../assets/audio/oink_3.wav"),
    include_bytes!("../../../assets/audio/oink_4.wav"),
    include_bytes!("../../../assets/audio/oink_5.wav"),
    include_bytes!("../../../assets/audio/oink_6.wav"),
];
const OINK_DOUBLE: &[u8] = include_bytes!("../../../assets/audio/oink_double.wav");
const OINK_TRIPLE: &[u8] = include_bytes!("../../../assets/audio/oink_triple.wav");

/// Decode an embedded mono PCM16 WAV. Assets are normalized offline and
/// remain independent of runtime filesystem paths.
fn decode_oink(wav: &[u8], volume: u8) -> Vec<f32> {
    let samples = wav.get(44..).unwrap_or_default().chunks_exact(2);
    let gain = 0.18 * (f32::from(volume.min(100)) / 100.).powi(2);
    samples
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768. * gain)
        .collect()
}

/// Real sampled pig grunts: 0/1 = varied single, 2 = double, 3+ = triple.
fn oink_samples(count: u8, volume: u8) -> impl Iterator<Item = f32> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static LAST: AtomicUsize = AtomicUsize::new(0);
    let wav = match count {
        2 => OINK_DOUBLE,
        3.. => OINK_TRIPLE,
        _ => {
            // Advance by a random, nonzero interval so adjacent grunts differ.
            let mut byte = [0];
            let _ = getrandom::getrandom(&mut byte);
            let step = 1 + usize::from(byte[0]) % (OINKS.len() - 1);
            let last = LAST.fetch_add(step, Ordering::Relaxed);
            OINKS[last.wrapping_add(step) % OINKS.len()]
        }
    };
    decode_oink(wav, volume).into_iter()
}

pub(crate) fn play_oink(count: u8) {
    output::enqueue(Sound::Effect(Effect::Oink(count)));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VoiceStyle {
    Animalese,
    Oink,
    Mixed,
}

pub(crate) fn play_voice_style(style: VoiceStyle, syllable: Syllable) {
    match style {
        VoiceStyle::Animalese => output::enqueue(Sound::Voice(syllable)),
        VoiceStyle::Oink => {
            if oink_throttle().allow_at(std::time::Instant::now()) {
                play_oink(0);
            }
        }
        VoiceStyle::Mixed => {
            output::enqueue(Sound::Voice(syllable));
            if oink_throttle().allow_at(std::time::Instant::now()) {
                play_oink(0);
            }
        }
    }
}

struct OinkThrottle(std::sync::Mutex<Option<std::time::Instant>>);
impl OinkThrottle {
    fn allow_at(&self, now: std::time::Instant) -> bool {
        let mut last = self.0.lock().unwrap_or_else(|poison| poison.into_inner());
        if last.is_some_and(|at| {
            now.saturating_duration_since(at) < std::time::Duration::from_millis(175)
        }) {
            return false;
        }
        *last = Some(now);
        true
    }
}
fn oink_throttle() -> &'static OinkThrottle {
    static THROTTLE: std::sync::OnceLock<OinkThrottle> = std::sync::OnceLock::new();
    THROTTLE.get_or_init(|| OinkThrottle(std::sync::Mutex::new(None)))
}

impl crate::PanelView {
    fn playback_volume(&self, channel_on: bool) -> Option<u8> {
        (self.sound_on && channel_on && self.volume > 0).then_some(self.volume.min(100))
    }

    pub(crate) fn voice_volume(&self) -> Option<u8> {
        self.playback_volume(self.voice_on)
    }

    pub(crate) fn sync_sound_levels(&self) {
        output::set_levels(
            self.sfx_volume().unwrap_or(0),
            self.voice_volume().unwrap_or(0),
        );
    }

    fn sfx_volume(&self) -> Option<u8> {
        self.playback_volume(self.sfx_on)
    }
}

#[derive(Clone, Copy)]
enum Sound {
    Effect(Effect),
    Voice(Syllable),
}

mod output {
    use super::*;
    use std::collections::VecDeque;
    #[cfg(target_os = "linux")]
    use std::io::Write;
    #[cfg(target_os = "linux")]
    use std::os::fd::AsRawFd;
    #[cfg(target_os = "linux")]
    use std::process::{Command, Stdio};
    use std::sync::{
        OnceLock,
        mpsc::{self, Receiver, SyncSender},
    };
    use std::time::{Duration, Instant};

    type Cue = (Sound, Instant);
    // Apply per-channel gain at output time, so muting or dragging volume
    // also affects queued syllables and the rest of a multi-bite effect.
    use std::sync::atomic::{AtomicU16, Ordering};
    static LEVELS: AtomicU16 = AtomicU16::new(0);

    pub(super) fn set_levels(sfx: u8, voice: u8) {
        LEVELS.store(u16::from_le_bytes([sfx, voice]), Ordering::Relaxed);
    }

    const BLOCK: usize = RATE as usize / 100;
    #[cfg(target_os = "linux")]
    const STEP: Duration = Duration::from_nanos(BLOCK as u64 * 1_000_000_000 / RATE as u64);

    // One bounded queue and one PCM stream for the entire burst, never a
    // player process per character. Drop stale audio after a slow device.
    pub(super) fn enqueue(sound: Sound) {
        static QUEUE: OnceLock<SyncSender<Cue>> = OnceLock::new();
        let queue = QUEUE.get_or_init(|| {
            let (tx, rx) = mpsc::sync_channel::<Cue>(12);
            std::thread::spawn(move || {
                while let Ok(first) = rx.recv() {
                    if first.1.elapsed() < Duration::from_millis(100) && !play(first, &rx) {
                        // Back off after a missing audio device or player.
                        std::thread::sleep(Duration::from_secs(2));
                    }
                }
            });
            tx
        });
        let _ = queue.try_send((sound, Instant::now()));
    }

    #[derive(Default)]
    pub(super) struct Mixer {
        pub samples: VecDeque<[f32; 2]>,
        last_voice: Option<Instant>,
    }

    impl Mixer {
        pub fn add(&mut self, (sound, at): Cue) {
            match sound {
                Sound::Voice(syllable) => {
                    if self.last_voice.is_some_and(|t| {
                        at.saturating_duration_since(t) < Duration::from_millis(18)
                    }) {
                        return;
                    }
                    self.last_voice = Some(at);
                    self.mix(1, syllable.samples(RATE).map(|v| v * 0.23));
                }
                Sound::Effect(effect) => {
                    if let Effect::Oink(count) = effect {
                        self.mix(1, oink_samples(count, 100));
                    } else {
                        self.mix(0, effect_samples(effect, 100));
                    }
                }
            }
        }

        fn mix(&mut self, channel: usize, source: impl Iterator<Item = f32>) {
            for (i, sample) in source.enumerate() {
                if let Some(current) = self.samples.get_mut(i) {
                    current[channel] += sample;
                } else {
                    let mut frame = [0.; 2];
                    frame[channel] = sample;
                    self.samples.push_back(frame);
                }
            }
        }

        pub fn block(&mut self, levels: [u8; 2]) -> [u8; BLOCK * 2] {
            let [sfx, voice] = levels.map(|v| (f32::from(v) / 100.).powi(2));
            let mut bytes = [0; BLOCK * 2];
            for pair in bytes.chunks_exact_mut(2) {
                let frame = self.samples.pop_front().unwrap_or_default();
                let sample = frame[0] * sfx + frame[1] * voice;
                pair.copy_from_slice(&((sample.tanh() * 32767.) as i16).to_le_bytes());
            }
            bytes
        }
    }

    #[cfg(target_os = "linux")]
    fn play(first: Cue, rx: &Receiver<Cue>) -> bool {
        let rate = RATE.to_string();
        for (player, args) in [
            (
                "pw-play",
                &[
                    "--raw",
                    "--rate",
                    &rate,
                    "--channels",
                    "1",
                    "--format",
                    "s16",
                    "--latency",
                    "20ms",
                    "-",
                ][..],
            ),
            (
                "paplay",
                &[
                    "--raw",
                    "--rate",
                    &rate,
                    "--channels",
                    "1",
                    "--format",
                    "s16le",
                ][..],
            ),
            (
                "aplay",
                &["-q", "-t", "raw", "-f", "S16_LE", "-r", &rate, "-c", "1"][..],
            ),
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
            let mut input = child.stdin.take().expect("piped stdin");
            // SAFETY: input owns this live fd. Never wait on a headless sink.
            unsafe {
                libc::fcntl(input.as_raw_fd(), libc::F_SETFL, libc::O_NONBLOCK);
            }
            let mut mix = Mixer::default();
            mix.add(first);
            let mut next = Instant::now();
            let mut idle = 0;
            while idle < 28 {
                for cue in rx.try_iter().take(12) {
                    if cue.1.elapsed() < Duration::from_millis(100) {
                        mix.add(cue);
                    }
                }
                idle = if mix.samples.is_empty() { idle + 1 } else { 0 };
                if input
                    .write_all(&mix.block(LEVELS.load(Ordering::Relaxed).to_le_bytes()))
                    .is_err()
                {
                    break;
                }
                next += STEP;
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
            drop(input);
            let deadline = Instant::now() + Duration::from_millis(400);
            loop {
                match child.try_wait() {
                    Ok(Some(status)) if status.success() => return true,
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < deadline => std::thread::sleep(STEP),
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        return false;
                    }
                }
            }
            if first.1.elapsed() > Duration::from_millis(100) {
                break;
            }
        }
        false
    }
    #[cfg(windows)]
    fn play(first: Cue, rx: &Receiver<Cue>) -> bool {
        use windows_sys::Win32::Media::Audio::*;
        // Keep a few 10 ms blocks in flight, so long effects don't delay
        // Animalese. The device supplies backpressure on this worker only.
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: RATE,
            nAvgBytesPerSec: RATE * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut device = std::ptr::null_mut();
        const SIZE: u32 = size_of::<WAVEHDR>() as u32;
        let mut buffers = [[0; BLOCK * 2]; 4];
        let mut headers = [WAVEHDR::default(); 4];
        let mut mixer = Mixer::default();
        mixer.add(first);
        // SAFETY: Headers and buffers stay in these arrays until unprepared.
        // No callback borrows Rust data. Reset returns every outstanding buffer.
        unsafe {
            if waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) != 0 {
                return false;
            }
            let mut idle = 0;
            let mut slot = 0;
            let mut ok = true;
            while idle < 28 {
                let header = &raw mut headers[slot];
                if !(*header).lpData.is_null() {
                    let status = waveOutUnprepareHeader(device, header, SIZE);
                    if status == WAVERR_STILLPLAYING {
                        std::thread::sleep(Duration::from_millis(2));
                        continue;
                    }
                    if status != 0 {
                        ok = false;
                        break;
                    }
                }
                for cue in rx.try_iter().take(12) {
                    if cue.1.elapsed() < Duration::from_millis(100) {
                        mixer.add(cue);
                    }
                }
                idle = if mixer.samples.is_empty() {
                    idle + 1
                } else {
                    0
                };
                buffers[slot] = mixer.block(LEVELS.load(Ordering::Relaxed).to_le_bytes());
                *header = WAVEHDR {
                    lpData: buffers[slot].as_mut_ptr(),
                    dwBufferLength: (BLOCK * 2) as u32,
                    ..Default::default()
                };
                if waveOutPrepareHeader(device, header, SIZE) != 0
                    || waveOutWrite(device, header, SIZE) != 0
                {
                    ok = false;
                    break;
                }
                slot = (slot + 1) % buffers.len();
            }
            waveOutReset(device);
            for header in &mut headers {
                if !header.lpData.is_null() {
                    waveOutUnprepareHeader(device, header, SIZE);
                }
            }
            waveOutClose(device);
            ok
        }
    }
}

impl crate::PiggyPanel {
    pub(crate) fn play_sound(&self, effect: Effect) {
        if self.view.sfx_volume().is_some() {
            self.view.sync_sound_levels();
            output::enqueue(Sound::Effect(effect));
        }
    }

    pub(crate) fn chirp(&self, syllable: Syllable) {
        if self.view.voice_volume().is_some() {
            self.view.sync_sound_levels();
            let style = match self.view.voice_style.as_str() {
                "animalese" => VoiceStyle::Animalese,
                "oink" => VoiceStyle::Oink,
                _ => VoiceStyle::Mixed,
            };
            play_voice_style(style, syllable);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oink_throttle_rejects_typing_rate_and_allows_natural_spacing() {
        let throttle = OinkThrottle(std::sync::Mutex::new(None));
        let t = std::time::Instant::now();
        assert!(throttle.allow_at(t));
        assert!(!throttle.allow_at(t + std::time::Duration::from_millis(61)));
        assert!(!throttle.allow_at(t + std::time::Duration::from_millis(174)));
        assert!(throttle.allow_at(t + std::time::Duration::from_millis(175)));
    }

    #[test]
    fn effects_are_distinct_short_pcm_waves_and_volume_changes_samples() {
        let effects = [
            Effect::Click,
            Effect::Toss,
            Effect::Bounce,
            Effect::Poke(1),
            Effect::Poke(2),
            Effect::Hatch,
            Effect::Feed,
            Effect::Bathe,
            Effect::Pet,
            Effect::Play,
            Effect::Coin,
            Effect::Chime,
            Effect::LevelUp,
        ];
        let waves = effects.map(|effect| effect_samples(effect, 70).collect::<Vec<_>>());
        for (index, wave) in waves.iter().enumerate() {
            let bound = if effects[index] == Effect::Feed { 2 } else { 1 };
            assert!(wave.len() < bound * RATE as usize);
            assert!(wave.iter().any(|&sample| sample != 0.));
            assert!(wave.iter().all(|sample| sample.abs() < 1.));
            assert!(waves[..index].iter().all(|other| other != wave));
        }
        assert!(effect_samples(Effect::Hatch, 0).all(|sample| sample == 0.));
        for count in 0..=3 {
            let wave = effect_samples(Effect::Oink(count), 100).collect::<Vec<_>>();
            assert!(!wave.is_empty());
            assert!(wave.iter().all(|s| s.is_finite() && s.abs() < 1.));
        }
    }

    #[test]
    fn sampled_grunts_have_clean_edges_and_the_requested_number_of_beats() {
        for (wav, expected) in OINKS
            .iter()
            .map(|&w| (w, 1))
            .chain([(OINK_DOUBLE, 2), (OINK_TRIPLE, 3)])
        {
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(&wav[8..16], b"WAVEfmt ");
            assert_eq!(&wav[20..24], &[1, 0, 1, 0]);
            assert_eq!(&wav[24..28], &RATE.to_le_bytes());
            assert_eq!(&wav[34..40], b"\x10\x00data");
            let samples = decode_oink(wav, 100);
            assert_eq!(samples.first(), Some(&0.));
            assert_eq!(samples.last(), Some(&0.));
            // Count loud attacks separated by at least 60 ms of quiet.
            let (mut beats, mut quiet) = (0, 6);
            for frame in samples.chunks(RATE as usize / 100) {
                if frame.iter().any(|s| s.abs() > 0.032) {
                    beats += usize::from(quiet >= 6);
                    quiet = 0;
                } else {
                    quiet += 1;
                }
            }
            assert_eq!(beats, expected);
        }
    }

    #[test]
    fn eating_has_three_crunches_and_a_gulp() {
        let wave = effect_samples(Effect::Feed, 80).collect::<Vec<_>>();
        let audible = |start: usize, end: usize| {
            let sample = |ms: usize| ms * RATE as usize / 1000;
            wave[sample(start)..sample(end)].iter().any(|&n| n != 0.)
        };
        for ms in [350, 950, 1550, 1700] {
            assert!(audible(ms, ms + 90));
        }
        assert!(!audible(0, 340));
        assert!(!audible(800, 930));
    }

    #[test]
    fn burst_is_bounded_and_mix_is_soft_limited() {
        let now = std::time::Instant::now();
        let mut mixer = output::Mixer::default();
        let chirp = Sound::Voice(Syllable {
            profile: 2,
            pitch_hz: 500.,
            duration_ms: 55,
            gain: 1.,
        });
        mixer.add((chirp, now));
        let single = mixer.samples.clone();
        for _ in 0..256 {
            mixer.add((chirp, now));
        }
        assert_eq!(single, mixer.samples);
        mixer.add((Sound::Effect(Effect::Pet), now));
        assert!(
            mixer
                .block([100, 100])
                .chunks_exact(2)
                .all(|b| i16::from_le_bytes([b[0], b[1]]).abs() < i16::MAX)
        );
    }

    #[test]
    fn muting_one_channel_also_silences_queued_samples() {
        let mut mixer = output::Mixer::default();
        mixer.add((Sound::Effect(Effect::Chime), std::time::Instant::now()));
        assert!(mixer.block([100, 0]).iter().any(|b| *b != 0));
        assert!(mixer.block([0, 100]).iter().all(|b| *b == 0));
        assert!(mixer.block([0, 0]).iter().all(|b| *b == 0));
    }

    #[test]
    fn master_volume_and_channels_gate_each_sound_independently() {
        let mut v = crate::PanelView::demo();
        for master in [true, false] {
            for sfx in [true, false] {
                for voice in [true, false] {
                    for volume in [0, 42] {
                        v.sound_on = master;
                        v.sfx_on = sfx;
                        v.voice_on = voice;
                        v.volume = volume;
                        assert_eq!(
                            v.sfx_volume(),
                            (master && sfx && volume > 0).then_some(volume)
                        );
                        assert_eq!(
                            v.voice_volume(),
                            (master && voice && volume > 0).then_some(volume)
                        );
                    }
                }
            }
        }
    }
}
