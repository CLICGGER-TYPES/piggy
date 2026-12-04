//! Desktop notifications: notify-send with in-app fallback and quiet hours.

use std::collections::HashMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Local, Timelike};
use serde::{Deserialize, Serialize};

pub const EVENT_POMODORO_DONE: &str = "pomodoro_done";
pub const EVENT_POMODORO_REST_DONE: &str = "pomodoro_rest_done";
pub const EVENT_HUNGRY: &str = "hungry";
pub const EVENT_UNHAPPY: &str = "unhappy";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuietMode {
    Off,
    Night22To8,
    Night23To7,
}

impl QuietMode {
    pub fn parse(value: &str) -> Self {
        match value {
            "22-8" => Self::Night22To8,
            "23-7" => Self::Night23To7,
            _ => Self::Off,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Night22To8 => "22-8",
            Self::Night23To7 => "23-7",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "关",
            Self::Night22To8 => "22–8",
            Self::Night23To7 => "23–7",
        }
    }

    pub fn contains(self, hour: u32) -> bool {
        match self {
            Self::Off => false,
            Self::Night22To8 => !(8..22).contains(&hour),
            Self::Night23To7 => !(7..23).contains(&hour),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub enabled: bool,
    pub quiet: QuietMode,
    pub min_interval_secs: u64,
}

pub enum Outcome {
    Sent,
    Fallback(String),
    Disabled,
    Quiet,
    Throttled,
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    #[serde(default)]
    last_sent: HashMap<String, i64>,
}

pub struct Notifier {
    state: State,
    state_path: PathBuf,
    log_path: PathBuf,
}

impl Notifier {
    pub fn load(root: &Path) -> Self {
        let state_path = root.join("piggy.notify-state.json");
        let state = fs::read(&state_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            state,
            state_path,
            log_path: root.join("piggy.notify.log"),
        }
    }

    pub fn notify(
        &mut self,
        event: &str,
        summary: &str,
        body: &str,
        config: &Config,
        now_ms: i64,
    ) -> Outcome {
        if !config.enabled {
            self.log(now_ms, event, "disabled", "");
            return Outcome::Disabled;
        }
        let hour = local_hour();
        if config.quiet.contains(hour) {
            self.log(now_ms, event, "quiet", &format!("hour={hour}"));
            return Outcome::Quiet;
        }
        if let Some(last) = self.state.last_sent.get(event)
            && now_ms.saturating_sub(*last) < (config.min_interval_secs as i64) * 1000
        {
            self.log(
                now_ms,
                event,
                "throttled",
                &format!("last={last} interval={}s", config.min_interval_secs),
            );
            return Outcome::Throttled;
        }
        let outcome = match send_system(summary, body) {
            Ok(()) => {
                self.log(now_ms, event, "sent", "notify-send");
                Outcome::Sent
            }
            Err(error) => {
                self.log(now_ms, event, "fallback", &error);
                Outcome::Fallback(error)
            }
        };
        self.state.last_sent.insert(event.to_string(), now_ms);
        self.write_state();
        outcome
    }

    fn write_state(&self) {
        if let Some(parent) = self.state_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.state) {
            let _ = fs::write(&self.state_path, bytes);
        }
    }

    fn log(&self, now_ms: i64, event: &str, outcome: &str, detail: &str) {
        if let Some(parent) = self.log_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
        {
            let _ = writeln!(file, "{now_ms} event={event} outcome={outcome} {detail}");
        }
    }
}

fn send_system(summary: &str, body: &str) -> Result<(), String> {
    let command = std::env::var("PIGGY_NOTIFY_CMD").unwrap_or_else(|_| "notify-send".to_string());
    let output = Command::new(&command)
        .arg("--app-name=Piggy")
        .arg("--icon=face-smile")
        .arg(summary)
        .arg(body)
        .output()
        .map_err(|error| format!("{command}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr);
        Err(format!(
            "{command}: exit {} {}",
            output.status.code().unwrap_or(-1),
            stderr.trim()
        ))
    }
}

fn local_hour() -> u32 {
    if let Ok(value) = std::env::var("PIGGY_NOTIFY_TEST_HOUR")
        && let Ok(hour) = value.parse::<u32>()
    {
        return hour.min(23);
    }
    if let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) {
        let millis = now.as_millis() as i64;
        if let Some(time) = chrono::DateTime::from_timestamp_millis(millis) {
            return time.with_timezone(&Local).hour();
        }
    }
    12
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_modes_cover_the_expected_hours() {
        assert!(!QuietMode::Off.contains(23));
        assert!(QuietMode::Night22To8.contains(22));
        assert!(QuietMode::Night22To8.contains(2));
        assert!(!QuietMode::Night22To8.contains(8));
        assert!(!QuietMode::Night22To8.contains(15));
        assert!(QuietMode::Night23To7.contains(23));
        assert!(QuietMode::Night23To7.contains(6));
        assert!(!QuietMode::Night23To7.contains(7));
        assert_eq!(QuietMode::parse("22-8"), QuietMode::Night22To8);
        assert_eq!(QuietMode::parse("23-7"), QuietMode::Night23To7);
        assert_eq!(QuietMode::parse("bad"), QuietMode::Off);
    }
}
