use crate::*;

pub(crate) fn update_offline_feed_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("isOfflineFeedEnabled".to_string(), Value::Bool(on));
    }
}

pub(crate) fn update_card_field(save: &mut NativeSave, field: CardField, text: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert(field.key().to_string(), Value::String(text.to_string()));
    }
}

pub(crate) fn extension_card(
    emoji: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
    description: impl Into<gpui::SharedString>,
    installed: bool,
    builtin: bool,
    control: impl IntoElement,
) -> Div {
    let emoji: gpui::SharedString = emoji.into();
    let label: gpui::SharedString = label.into();
    let description: gpui::SharedString = description.into();
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(8.))
        .py(px(7.))
        .border_b(px(1.5))
        .border_color(rgb(theme::BORDER_LIGHT))
        .border_dashed()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(34.))
                .rounded(px(10.))
                .bg(if installed {
                    rgb(TileColor::Purple.hex())
                } else {
                    rgb(theme::BG_DISABLED)
                })
                .opacity(if installed { 1. } else { 0.5 })
                .child(div().text_size(px(18.)).child(emoji)),
        )
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(
                            div()
                                .text_size(px(11.))
                                .font_weight(FontWeight::BOLD)
                                .text_color(rgb(theme::TEXT))
                                .child(label),
                        )
                        .when(builtin, |row| {
                            row.child(
                                div()
                                    .text_size(px(9.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(theme::TEXT_2))
                                    .child("内置"),
                            )
                        }),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .line_height(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::TEXT_2))
                        .child(description),
                ),
        )
        .child(control)
}

pub(crate) fn sell_souvenir_change(
    coins: i64,
    souvenirs: &Value,
    index: usize,
) -> Result<(i64, Value, &'static str, &'static str, i64), String> {
    let list = souvenirs
        .as_array()
        .ok_or_else(|| "没有可卖的纪念品".to_string())?;
    let entry = list
        .get(index)
        .ok_or_else(|| "没有这件纪念品".to_string())?;
    let key = entry
        .as_str()
        .or_else(|| entry.get("key").and_then(Value::as_str))
        .ok_or_else(|| "纪念品没有 key".to_string())?;
    let (_, catalog) = souvenir_by_key(key).ok_or_else(|| "纪念品不在目录中".to_string())?;
    let mut next = list.clone();
    next.remove(index);
    Ok((
        coins + catalog.price,
        Value::Array(next),
        catalog.label,
        catalog.emoji,
        catalog.price,
    ))
}

pub(crate) fn travel_block_reason(
    trip: &piggy_core::travel::Trip,
    coins: i64,
    satiety: u8,
    health: u8,
    astronaut_unlocked: bool,
    active: bool,
) -> Option<String> {
    if active {
        return Some("旅途中".to_string());
    }
    if !trip.requires.is_empty() && trip.requires == "当过宇航员" && !astronaut_unlocked {
        return Some("需 当过宇航员".to_string());
    }
    if health <= 1 {
        return Some("健康太弱".to_string());
    }
    if satiety < 15 {
        return Some("太饿了".to_string());
    }
    if coins < trip.cost {
        return Some(format!("差{}🪙", trip.cost - coins));
    }
    None
}

pub(crate) fn work_block_reason(
    job: &Job,
    level: u32,
    lessons: &Value,
    interests: &Value,
    satiety: u8,
    health: u8,
) -> Option<String> {
    if health <= 1 {
        return Some("健康太弱".to_string());
    }
    if satiety < 15 {
        return Some("太饿了".to_string());
    }
    work_requirements(job, level, lessons, interests)
        .into_iter()
        .find(|row| !row.met)
        .map(|row| row.label)
}

pub(crate) struct WorkRequirement {
    pub label: String,
    pub progress: String,
    pub met: bool,
}

pub(crate) fn work_requirements(
    job: &Job,
    level: u32,
    lessons: &Value,
    interests: &Value,
) -> Vec<WorkRequirement> {
    let lessons_taken = |subject: &str| lessons[subject].as_u64().unwrap_or(0);
    let courses_met = |need| {
        SUBJECTS
            .iter()
            .filter(|subject| lessons_taken(subject.key) >= u64::from(need))
            .count()
    };
    let mut rows = vec![WorkRequirement {
        label: format!("需 Lv.{}", job.level),
        progress: format!("现在 Lv.{level}"),
        met: level >= job.level,
    }];
    for (subject_key, need) in job.lessons {
        let have = lessons_taken(subject_key);
        let label = SUBJECTS
            .iter()
            .find(|subject| subject.key == *subject_key)
            .map_or(*subject_key, |subject| subject.label);
        rows.push(WorkRequirement {
            label: format!("{label} {need} 节"),
            progress: format!("现在 {have} 节"),
            met: have >= u64::from(*need),
        });
    }
    if let Some(every) = job.every {
        let have = courses_met(every);
        let total = SUBJECTS.len();
        rows.push(WorkRequirement {
            label: format!("九门各 {every} 节"),
            progress: format!("{have}/{total} 门"),
            met: have >= total,
        });
    }
    if let Some((count, need)) = job.any_of {
        let have = courses_met(need);
        rows.push(WorkRequirement {
            label: format!("任意 {count} 门各 {need} 节"),
            progress: format!("{have}/{count} 门"),
            met: have >= count as usize,
        });
    }
    if let Some(certificate) = job.certificate {
        let have = interests[certificate].as_u64().unwrap_or(0);
        let need = u64::from(CERTIFICATE_AFTER);
        let label = INTERESTS
            .iter()
            .find(|interest| interest.key == certificate)
            .map_or(certificate, |interest| interest.label);
        rows.push(WorkRequirement {
            label: format!("{label}证书"),
            progress: format!("{have}/{need} 次"),
            met: have >= need,
        });
    }
    rows
}

pub(crate) fn interest_block_reason(
    coins: i64,
    cost: i64,
    satiety: u8,
    health: u8,
    active: bool,
) -> Option<&'static str> {
    if active {
        Some("学习中")
    } else if health <= 1 {
        Some("健康太弱")
    } else if satiety < 15 {
        Some("太饿了")
    } else if coins < cost {
        Some("金币不足")
    } else {
        None
    }
}

pub(crate) fn study_block_reason(
    coins: i64,
    tuition: i64,
    satiety: u8,
    health: u8,
    dead: bool,
    studying: bool,
) -> Option<&'static str> {
    if studying {
        Some("上课中")
    } else if dead {
        Some("猪不在了")
    } else if health <= 1 {
        Some("健康太弱")
    } else if satiety < 15 {
        Some("太饿了")
    } else if coins < tuition {
        Some("金币不足")
    } else {
        None
    }
}

pub(crate) fn pomodoro_reward(coins: i64, happiness: u8) -> (i64, u8) {
    (coins + 8, (happiness + 6).min(100))
}

pub(crate) fn current_day_key(now_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(now_ms)
        .map(|time| time.with_timezone(&Local).format("%Y-%m-%d").to_string())
        .unwrap_or_else(|| "1970-01-01".to_string())
}

pub(crate) fn set_pomodoro_work(
    save: &mut NativeSave,
    ends_at_ms: Option<i64>,
    minutes: u32,
    remaining_secs: u64,
) {
    let Some(pig) = save.pig.as_object_mut() else {
        return;
    };
    match ends_at_ms {
        Some(end_ms) => {
            pig.insert("pomodoroWorkEndsAtMs".to_string(), Value::from(end_ms));
            pig.insert("pomodoroWorkMinutes".to_string(), Value::from(minutes));
            pig.insert(
                "pomodoroWorkRemainingSecs".to_string(),
                Value::from(remaining_secs),
            );
            pig.remove("pomodoroRestEndsAtMs");
            pig.remove("pomodoroRestRemainingSecs");
        }
        None => {
            pig.remove("pomodoroWorkEndsAtMs");
            pig.remove("pomodoroWorkMinutes");
            pig.remove("pomodoroWorkRemainingSecs");
        }
    }
}

pub(crate) fn clear_pomodoro_rest(save: &mut NativeSave) {
    let Some(pig) = save.pig.as_object_mut() else {
        return;
    };
    pig.remove("pomodoroRestEndsAtMs");
    pig.remove("pomodoroRestRemainingSecs");
}

pub(crate) fn pomodoro_from_save(save: Option<&NativeSave>, now_ms: i64) -> PomodoroState {
    let mut state = PomodoroState {
        day: current_day_key(now_ms),
        ..PomodoroState::default()
    };
    let Some(save) = save else {
        return state;
    };
    let Some(pig) = save.pig.as_object() else {
        return state;
    };
    if pig.get("pomodoroDay").and_then(Value::as_str) == Some(state.day.as_str()) {
        state.done_today = pig
            .get("pomodoroDone")
            .and_then(Value::as_u64)
            .unwrap_or(0)
            .min(999) as u32;
    }
    let work_end_ms = pig.get("pomodoroWorkEndsAtMs").and_then(Value::as_i64);
    let work_minutes = pig
        .get("pomodoroWorkMinutes")
        .and_then(Value::as_u64)
        .unwrap_or(25)
        .clamp(1, 999) as u32;
    let work_remaining = pig
        .get("pomodoroWorkRemainingSecs")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if let Some(end_ms) = work_end_ms {
        state.minutes = work_minutes;
        if end_ms > now_ms {
            state.active = true;
            state.ends_at_ms = Some(end_ms);
            state.ends_at = Some(Instant::now() + Duration::from_millis((end_ms - now_ms) as u64));
        } else {
            state.work_expired = true;
        }
    } else if work_remaining > 0 {
        state.minutes = work_minutes;
        state.active = true;
        state.ends_at_ms = Some(now_ms + (work_remaining as i64) * 1000);
        state.ends_at = Some(Instant::now() + Duration::from_secs(work_remaining));
    }
    if state.active || state.work_expired {
        return state;
    }
    let end_ms = pig.get("pomodoroRestEndsAtMs").and_then(Value::as_i64);
    let remaining = pig
        .get("pomodoroRestRemainingSecs")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    if let Some(end_ms) = end_ms {
        if end_ms > now_ms {
            state.break_ends_at_ms = Some(end_ms);
            state.break_ends_at =
                Some(Instant::now() + Duration::from_millis((end_ms - now_ms) as u64));
        }
    } else if remaining > 0 {
        state.break_ends_at_ms = Some(now_ms + (remaining as i64) * 1000);
        state.break_ends_at = Some(Instant::now() + Duration::from_secs(remaining));
    }
    state
}

pub(crate) fn pomodoro_work_seconds(minutes: u32) -> u64 {
    pomodoro_work_seconds_with(
        minutes,
        std::env::var("PIGGY_POMODORO_TEST_SECONDS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok()),
    )
}

pub(crate) fn pomodoro_work_seconds_with(minutes: u32, override_seconds: Option<u64>) -> u64 {
    override_seconds
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

pub(crate) fn pomodoro_break_seconds() -> u64 {
    pomodoro_break_seconds_with(
        std::env::var("PIGGY_POMODORO_TEST_BREAK_SECONDS")
            .ok()
            .and_then(|value| value.parse::<u64>().ok()),
    )
}

pub(crate) fn frame_percentiles(values: &[f64]) -> Option<(f64, f64, f64, f64, f64)> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f64| sorted[((sorted.len() - 1) as f64 * q) as usize];
    Some((
        p(0.50),
        p(0.95),
        p(0.99),
        sorted[0],
        sorted[sorted.len() - 1],
    ))
}

pub(crate) fn write_frame_csv(path: &std::path::Path, values: &[f64]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut out = String::from("index,frame_ms,elapsed_ms\n");
    let mut elapsed = 0.0;
    for (index, value) in values.iter().enumerate() {
        elapsed += value;
        out.push_str(&format!("{index},{value:.4},{elapsed:.4}\n"));
    }
    std::fs::write(path, out)
}

pub(crate) fn print_frame_summary(label: &str, values: &[f64]) {
    if let Some((p50, p95, p99, min, max)) = frame_percentiles(values) {
        println!(
            "{label}_FRAME_MS n={} p50={p50:.2} p95={p95:.2} p99={p99:.2} min={min:.2} max={max:.2}",
            values.len()
        );
    }
}
