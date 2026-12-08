//! Minimal native click sound.
//!
//! The old Electron client used WebAudio. The Rust client embeds one short
//! WAV and hands it to the first available PipeWire/PulseAudio/ALSA player.
//! Missing players or audio devices degrade to silence; the UI never blocks.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

#[cfg(target_os = "linux")]
pub fn play_click(volume: u8) {
    if volume == 0 {
        return;
    }
    let Some(path) = sound_path() else {
        return;
    };
    for player in ["pw-play", "paplay", "aplay"] {
        if let Ok(mut child) = Command::new(player)
            .arg(&path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return;
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn play_click(_volume: u8) {}

#[cfg(target_os = "linux")]
fn sound_path() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| {
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| std::env::temp_dir().join("piggy-cache"));
        let dir = base.join("piggy");
        std::fs::create_dir_all(&dir).ok()?;
        let path = dir.join("click.wav");
        if !path.exists() {
            std::fs::write(&path, include_bytes!("../assets/click.wav")).ok()?;
        }
        Some(path)
    })
    .clone()
}
