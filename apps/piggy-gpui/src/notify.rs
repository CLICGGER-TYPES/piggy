//! Desktop notifications: notify-send with in-app fallback and quiet hours.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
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
    Custom { start_min: u32, end_min: u32 },
}

impl QuietMode {
    pub fn parse(value: &str) -> Self {
        Self::parse_strict(value).unwrap_or(Self::Off)
    }

    pub fn parse_strict(value: &str) -> Result<Self, String> {
        match value {
            "off" | "" => Ok(Self::Off),
            "22-8" => Ok(Self::Night22To8),
            "23-7" => Ok(Self::Night23To7),
            _ => {
                let (start, end) = value
                    .split_once('-')
                    .ok_or_else(|| format!("免打扰时段格式无效：{value}"))?;
                let start_min = parse_clock(start)?;
                let end_min = parse_clock(end)?;
                if start_min == end_min {
                    return Err("免打扰起止时间不能相同".to_string());
                }
                Ok(Self::Custom { start_min, end_min })
            }
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Night22To8 => "22-8",
            Self::Night23To7 => "23-7",
            Self::Custom { .. } => "custom",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "关",
            Self::Night22To8 => "22–8",
            Self::Night23To7 => "23–7",
            Self::Custom { .. } => "自定义",
        }
    }

    #[cfg(test)]
    pub fn contains(self, hour: u32) -> bool {
        self.contains_minute(hour * 60)
    }

    pub fn contains_minute(self, minute: u32) -> bool {
        let minute = minute % (24 * 60);
        match self {
            Self::Off => false,
            Self::Night22To8 => !(8 * 60..22 * 60).contains(&minute),
            Self::Night23To7 => !(7 * 60..23 * 60).contains(&minute),
            Self::Custom { start_min, end_min } => {
                if start_min < end_min {
                    (start_min..end_min).contains(&minute)
                } else {
                    minute >= start_min || minute < end_min
                }
            }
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
        backend: &dyn crate::platform::NotifyOps,
        now_ms: i64,
    ) -> Outcome {
        if !config.enabled {
            self.log(now_ms, event, "disabled", "");
            return Outcome::Disabled;
        }
        let minute = local_minute();
        if config.quiet.contains_minute(minute) {
            self.log(now_ms, event, "quiet", &format!("minute={minute}"));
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
        let outcome = match backend.send(summary, body) {
            Ok(()) => {
                self.log(
                    now_ms,
                    event,
                    "sent",
                    if cfg!(windows) {
                        "Windows"
                    } else {
                        "notify-send"
                    },
                );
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
        let line = format!("{now_ms} event={event} outcome={outcome} {detail}");
        let _ = crate::log_rotate::append(&self.log_path, &line);
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn notify_command(summary: &str, body: &str) -> (String, Vec<String>) {
    let command = std::env::var("PIGGY_NOTIFY_CMD").unwrap_or_else(|_| "notify-send".to_string());
    (
        command,
        vec![
            "--app-name=Piggy".to_string(),
            "--icon=face-smile".to_string(),
            summary.to_string(),
            body.to_string(),
        ],
    )
}

#[cfg(windows)]
pub(crate) fn send_system(summary: &str, body: &str) -> Result<(), String> {
    crate::tray::notify(summary, body)
}

#[cfg(target_os = "linux")]
pub(crate) fn send_system(summary: &str, body: &str) -> Result<(), String> {
    let (command, args) = notify_command(summary, body);
    let output = Command::new(&command)
        .args(args)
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

pub fn quiet_bounds(value: &str) -> (u32, u32) {
    match value {
        "23-7" => (23 * 60, 7 * 60),
        "22-8" | "off" | "" => (22 * 60, 8 * 60),
        _ => match QuietMode::parse_strict(value) {
            Ok(QuietMode::Custom { start_min, end_min }) => (start_min, end_min),
            _ => (22 * 60, 8 * 60),
        },
    }
}

pub fn validate_settings(
    enabled: bool,
    quiet: &str,
    min_interval_secs: u64,
) -> Result<(bool, QuietMode, u64), String> {
    if min_interval_secs == 0 {
        return Err("通知最小间隔必须大于 0".to_string());
    }
    if min_interval_secs < 60 {
        return Err("通知最小间隔不能小于 1 分钟".to_string());
    }
    if min_interval_secs > 86_400 {
        return Err("通知最小间隔不能超过 24 小时".to_string());
    }
    let mode = QuietMode::parse_strict(quiet)?;
    Ok((enabled, mode, min_interval_secs))
}

pub(crate) fn parse_clock(value: &str) -> Result<u32, String> {
    let (hour, minute) = value
        .split_once(':')
        .ok_or_else(|| format!("时间格式无效：{value}"))?;
    let hour: u32 = hour.parse().map_err(|_| format!("小时无效：{value}"))?;
    let minute: u32 = minute.parse().map_err(|_| format!("分钟无效：{value}"))?;
    if hour > 23 || minute > 59 {
        return Err(format!("时间超出范围：{value}"));
    }
    Ok(hour * 60 + minute)
}

pub(crate) fn format_clock(minute: u32) -> String {
    format!("{:02}:{:02}", (minute / 60) % 24, minute % 60)
}

fn local_minute() -> u32 {
    if let Ok(value) = std::env::var("PIGGY_NOTIFY_TEST_HOUR")
        && let Ok(hour) = value.parse::<u32>()
    {
        return hour.min(23) * 60;
    }
    if let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) {
        let millis = now.as_millis() as i64;
        if let Some(time) = chrono::DateTime::from_timestamp_millis(millis) {
            let local = time.with_timezone(&Local);
            return local.hour() * 60 + local.minute();
        }
    }
    12 * 60
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_clock_parses_arbitrary_minutes_and_rejects_bad_values() {
        assert_eq!(parse_clock("00:00"), Ok(0));
        assert_eq!(parse_clock("23:59"), Ok(1439));
        assert_eq!(parse_clock("7:5"), Ok(425));
        assert_eq!(format_clock(0), "00:00");
        assert_eq!(format_clock(425), "07:05");
        assert_eq!(format_clock(1439), "23:59");
        assert!(parse_clock("24:00").unwrap_err().contains("超出范围"));
        assert!(parse_clock("12:60").unwrap_err().contains("超出范围"));
        assert!(parse_clock("1230").is_err());
        assert!(parse_clock("aa:bb").is_err());
        assert!(parse_clock("-1:00").is_err());
        assert_eq!(quiet_bounds("07:05-09:30"), (425, 570));
    }

    #[test]
    fn quiet_custom_first_last_minute_and_cross_midnight() {
        let end_of_day = QuietMode::parse_strict("23:59-00:00").unwrap();
        assert!(end_of_day.contains_minute(23 * 60 + 59));
        assert!(!end_of_day.contains_minute(0));

        let cross = QuietMode::parse_strict("23:59-00:01").unwrap();
        assert!(cross.contains_minute(23 * 60 + 59));
        assert!(cross.contains_minute(0));
        assert!(!cross.contains_minute(1));

        let first = QuietMode::parse_strict("00:00-00:01").unwrap();
        assert!(first.contains_minute(0));
        assert!(!first.contains_minute(1));

        assert!(QuietMode::parse_strict("00:00-23:59").is_ok());
        assert!(QuietMode::parse_strict("00:00-00:00").is_err());
        assert!(QuietMode::parse_strict("24:00-08:00").is_err());
        assert!(QuietMode::parse_strict("08:60-10:00").is_err());
        assert!(QuietMode::parse_strict("08:00/09:00").is_err());
    }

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
        assert!(matches!(
            QuietMode::parse_strict("08:00-08:00"),
            Err(error) if error.contains("不能相同")
        ));
        assert!(QuietMode::parse_strict("25:00-08:00").is_err());
        assert!(QuietMode::parse_strict("bad").is_err());
        assert!(validate_settings(true, "22-8", 0).is_err());
        assert!(validate_settings(true, "22-8", 30).is_err());
        assert!(validate_settings(true, "22-8", 300).is_ok());
        let custom = QuietMode::parse_strict("23:30-07:30").unwrap();
        assert!(custom.contains_minute(23 * 60 + 45));
        assert!(custom.contains_minute(7 * 60));
        assert!(!custom.contains_minute(12 * 60));
    }
}
