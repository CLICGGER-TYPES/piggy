use crate::*;

pub(crate) fn bag_item_tile(
    emoji: impl Into<gpui::SharedString>,
    label: impl Into<gpui::SharedString>,
    count: i64,
    color: TileColor,
) -> Div {
    let emoji: gpui::SharedString = emoji.into();
    let label: gpui::SharedString = label.into();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .min_w_0()
        .child(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded(px(15.))
                .bg(rgb(color.hex()))
                .shadow(vec![theme::tile_shadow(3.)])
                .child(div().text_size(px(26.)).line_height(px(28.)).child(emoji))
                .child(
                    div()
                        .absolute()
                        .top(px(-5.))
                        .right(px(-6.))
                        .px(px(5.))
                        .py(px(2.))
                        .rounded(px(8.))
                        .bg(rgb(theme::PRIMARY))
                        .text_size(px(9.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui::white())
                        .child(format!("×{count}")),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(10.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(theme::TEXT))
                .child(label),
        )
}

pub(crate) fn activity_duration_seconds(minutes: u32) -> u64 {
    std::env::var("PIGGY_ACTIVITY_TEST_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

pub(crate) fn travel_duration_seconds(minutes: u32) -> u64 {
    std::env::var("PIGGY_TRAVEL_TEST_SECONDS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|seconds| *seconds > 0)
        .unwrap_or(u64::from(minutes) * 60)
}

pub(crate) fn format_clock(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub(crate) fn format_caught_at(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|utc| utc.with_timezone(&Local).format("%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

pub(crate) fn stamp_last_seen(save: &mut NativeSave) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("lastSeenAt".to_string(), Value::from(now_ms()));
    }
}

pub(crate) fn fish_over_cap(bag: i64, cap: usize) -> bool {
    bag > cap as i64
}

pub(crate) fn fish_undo_available(at: i64, now: i64) -> bool {
    now.saturating_sub(at) <= FISH_UNDO_MS
}

pub(crate) fn read_fish_undo_stack(path: &Path, now: i64) -> Vec<FishSaleUndo> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(mut stack) = serde_json::from_slice::<Vec<FishSaleUndo>>(&bytes) else {
        return Vec::new();
    };
    stack.retain(|undo| fish_undo_available(undo.at, now));
    if stack.len() > 5 {
        let excess = stack.len() - 5;
        stack.drain(0..excess);
    }
    stack
}

pub(crate) fn write_fish_undo_stack(path: &Path, stack: &[FishSaleUndo]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(stack).map_err(|error| error.to_string())?;
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, bytes).map_err(|error| error.to_string())?;
    std::fs::rename(&temp, path).map_err(|error| error.to_string())
}

pub(crate) fn status_sparkline(history: &[[u8; 3]], index: usize, color: TileColor) -> Div {
    let mut bars = div().flex().items_end().gap(px(1.)).h(px(26.));
    for values in history {
        let height = (f32::from(values[index]) * 24. / 100.).max(1.);
        bars = bars.child(
            div()
                .w(px(4.))
                .h(px(height))
                .rounded(px(1.))
                .bg(rgb(color.hex())),
        );
    }
    bars
}

pub(crate) fn offline_decay_text(report: &OfflineReport) -> Option<String> {
    let minutes = report.elapsed_minutes();
    if minutes <= 0 {
        return None;
    }
    let span = if minutes >= 60 {
        format!("{}h{}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes}m")
    };
    let mut text = format!("⏱ 离线 {span}");
    if report.satiety_lost > 0 || report.happiness_lost > 0 {
        text.push_str(&format!(
            " · 饱食 -{} · 心情 -{}",
            report.satiety_lost, report.happiness_lost
        ));
    } else {
        text.push_str(" · 未触发衰减");
    }
    Some(text)
}

pub(crate) fn offline_notice(report: &OfflineReport) -> String {
    let mut parts = Vec::new();
    if let Some(trip) = &report.trip {
        parts.push(format!(
            "{} {}回来，带回「{}」{}",
            trip.souvenir_emoji,
            trip.trip_label,
            trip.souvenir_label,
            rarity_label(trip.rarity)
        ));
    }
    if let Some(study) = &report.study {
        parts.push(format!(
            "{}上完第{}节（{}）",
            study.subject_label, study.lesson, study.gains
        ));
    }
    if let Some(interest) = &report.interest {
        let mut text = format!(
            "{} 学完{}：{} +{}",
            interest.emoji, interest.label, interest.trait_label, interest.gain
        );
        if interest.certified {
            text.push_str(&format!("，拿到{}", interest.certificate));
        }
        parts.push(text);
    }
    if let Some(work) = &report.work {
        parts.push(format!(
            "{}回来：+{}🪙 · 饱食{} · 清洁{}",
            work.job_label, work.coins, work.satiety, work.cleanliness
        ));
    }
    if let Some(fish) = &report.fish {
        parts.push(format!("自动钓鱼收 {} 条（{}）", fish.count, fish.label));
    }
    if report.satiety_lost > 0 {
        parts.push(format!("饱食 -{}", report.satiety_lost));
    }
    if report.happiness_lost > 0 {
        parts.push(format!("心情 -{}", report.happiness_lost));
    }
    let lead = if report.elapsed_ms >= 60_000 {
        format!("离开 {} 分钟", report.elapsed_ms / 60_000)
    } else if report.elapsed_ms >= 1_000 {
        format!("离开 {} 秒", report.elapsed_ms / 1_000)
    } else {
        "回来".to_string()
    };
    if parts.is_empty() {
        return format!("{lead}，猪猪状态没变");
    }
    format!("{lead}：{}", parts.join(" · "))
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

pub(crate) fn set_skin_in_save(save: &mut NativeSave, key: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("skin".to_string(), Value::String(key.to_string()));
    }
}

#[allow(dead_code)]
pub(crate) fn set_extension_enabled_in_save(save: &mut NativeSave, key: &str, on: bool) {
    if let Some(owner) = save.owner.as_object_mut() {
        let mut values = owner
            .get("extensions")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        values.insert(key.to_string(), Value::Bool(on));
        owner.insert("extensions".to_string(), Value::Object(values));
    }
}

#[allow(dead_code)]
pub(crate) fn set_extension_installed_in_save(save: &mut NativeSave, key: &str, installed: bool) {
    if let Some(owner) = save.owner.as_object_mut() {
        let mut removed: Vec<String> = owner
            .get("extensionsRemoved")
            .and_then(Value::as_array)
            .map(|entries| {
                entries
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let mut values = owner
            .get("extensions")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if installed {
            removed.retain(|entry| entry != key);
            values.insert(key.to_string(), Value::Bool(true));
        } else {
            if !removed.iter().any(|entry| entry == key) {
                removed.push(key.to_string());
            }
            values.remove(key);
        }
        owner.insert(
            "extensionsRemoved".to_string(),
            Value::Array(removed.into_iter().map(Value::String).collect()),
        );
        owner.insert("extensions".to_string(), Value::Object(values));
    }
}

pub(crate) fn update_time_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("timeScale".to_string(), Value::from(f64::from(scale)));
    }
}

pub(crate) fn update_panel_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("panelScale".to_string(), Value::from(scale));
    }
}

pub(crate) fn update_bubble_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("bubbleScale".to_string(), Value::from(scale));
    }
}

pub(crate) fn update_fish_bag_cap_field(save: &mut NativeSave, cap: usize) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("fishBagCap".to_string(), Value::from(cap));
    }
}

pub(crate) fn update_scene_scale_field(save: &mut NativeSave, scale: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("sceneScale".to_string(), Value::from(scale));
    }
}

pub(crate) fn update_window_position_field(save: &mut NativeSave, x: i32, y: i32) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("windowX".to_string(), Value::from(x));
        pig.insert("windowY".to_string(), Value::from(y));
    }
}

pub(crate) fn read_window_position(path: &Path) -> Option<(f32, f32)> {
    let value: serde_json::Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let pig = value.get("pig")?;
    let x = pig.get("windowX")?.as_i64()? as f32;
    let y = pig.get("windowY")?.as_i64()? as f32;
    Some((x, y))
}

pub(crate) fn update_quiet_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("quiet".to_string(), Value::Bool(on));
    }
}

pub(crate) fn update_notify_enabled_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyEnabled".to_string(), Value::Bool(on));
    }
}

pub(crate) fn update_notify_quiet_field(save: &mut NativeSave, value: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyQuiet".to_string(), Value::String(value.to_string()));
    }
}

pub(crate) fn update_notify_interval_field(save: &mut NativeSave, seconds: u64) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("notifyIntervalSecs".to_string(), Value::from(seconds));
    }
}

pub(crate) fn update_sound_field(save: &mut NativeSave, on: bool) {
    if let Some(pig) = save.pig.as_object_mut() {
        pig.insert("soundOn".to_string(), Value::Bool(on));
    }
}
