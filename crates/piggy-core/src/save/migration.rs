use super::*;

pub fn v8_level_floor(level: i64) -> i64 {
    if level <= 1 {
        0
    } else {
        20 * level * (level - 1)
    }
}

pub fn v9_level_floor(level: i64) -> i64 {
    if level <= 1 { 0 } else { 122 * level * level }
}

fn level_on_curve(xp: i64, floor: fn(i64) -> i64, cap: i64) -> i64 {
    let mut level = 1;
    while level < cap && xp >= floor(level + 1) {
        level += 1;
    }
    level
}

/// Carry an old v8 xp total onto the v9 growth curve: same level, same
/// fraction of the way to the next level.
fn growth_from_v8_xp(xp: f64) -> i64 {
    let value = if xp.is_finite() && xp > 0.0 { xp } else { 0.0 };
    let level = level_on_curve(value as i64, v8_level_floor, 999);
    if level >= 60 {
        return v9_level_floor(60);
    }
    let floor = v8_level_floor(level);
    let fraction =
        ((value - floor as f64) / (v8_level_floor(level + 1) - floor).max(1) as f64).min(1.0);
    let next_floor = v9_level_floor(level + 1);
    (v9_level_floor(level) as f64 + fraction * (next_floor - v9_level_floor(level)) as f64).round()
        as i64
}

fn subject_of(old: &str) -> Option<&'static str> {
    V11_SUBJECT_OF
        .iter()
        .find(|(key, _)| *key == old)
        .map(|(_, subject)| *subject)
}

fn old_job_pay(key: &str) -> Option<i64> {
    V11_OLD_JOB_PAY
        .iter()
        .find(|(job, _)| *job == key)
        .map(|(_, pay)| *pay)
}

/// Import a legacy flat save or owner document into the native envelope. Unknown data is
/// preserved under `legacy_opaque`; `pending` is intentionally not persisted.
pub fn import_legacy(bytes: &[u8]) -> Result<NativeSave, SaveError> {
    migrate_legacy(bytes, 0)
}

/// Apply the legacy v1..v15 structural migration steps, then split the
/// normalized v15 shape into the native envelope.
pub fn migrate_legacy(bytes: &[u8], _now_ms: i64) -> Result<NativeSave, SaveError> {
    legacy::decode(bytes, false)
}

pub fn migrate_flat(mut object: serde_json::Map<String, Value>) -> Result<NativeSave, SaveError> {
    let original = object.get("version").and_then(Value::as_u64).unwrap_or(7);
    if original > u64::from(LEGACY_MAX_VERSION) {
        return Err(SaveError::LegacyTooNew(original));
    }
    if original < 4 && !legacy::recognizable(&object) {
        return Err(SaveError::UnsupportedLegacyVersion(Some(original as u16)));
    }
    if !legacy::recognizable(&object) && original < 15 && !object.contains_key("name") {
        return Err(SaveError::InvalidDocument);
    }
    legacy::prepare(&mut object, original);
    legacy::validate_legacy_fields(&object, original)?;
    let mut version = original;
    let mut steps = Vec::new();
    if version < 4 {
        steps.push(format!("v{version}->v4"));
        version = 4;
    }

    // v5: starting coins moved from 60 to 500; the top-up is applied after
    // the v10 medicine refund, matching the old on-disk-version check.
    if version < 5 {
        steps.push("v4->v5".to_string());
        version = 5;
    }

    // v8: hatched became explicit; old saves inferred it from xp.
    if version < 8 {
        if !object.contains_key("hatched") {
            let xp = object.get("xp").and_then(Value::as_f64).unwrap_or(0.0);
            object.insert("hatched".to_string(), Value::Bool(xp > 0.0));
        }
        steps.push("v7->v8".to_string());
        version = 8;
    }

    // v9: xp moves onto the v9 growth curve (same level and progress), stage
    // is derived from growth, and the retired elder stage becomes middle.
    if version < 9 {
        let xp = object.get("xp").and_then(Value::as_f64).unwrap_or(0.0);
        let growth = growth_from_v8_xp(xp);
        object.insert("xp".to_string(), Value::from(growth));
        let hatched = object
            .get("hatched")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let dead = object.get("dead").and_then(Value::as_bool).unwrap_or(false);
        if hatched && !dead {
            let explicit_adult = matches!(
                object.get("stage").and_then(Value::as_str),
                Some("middle" | "adult" | "elder")
            );
            let stage = if explicit_adult {
                "middle"
            } else {
                let level = level_on_curve(growth, v9_level_floor, 60);
                if level >= 40 {
                    "middle"
                } else if level >= 10 {
                    "young"
                } else {
                    "piglet"
                }
            };
            object.insert("stage".to_string(), Value::from(stage));
        } else if object.get("stage").and_then(Value::as_str) == Some("elder") {
            object.insert("stage".to_string(), Value::from("middle"));
        }
        steps.push("v8->v9".to_string());
        version = 9;
    }

    // v10: refund the four retired generic medicines, drop riskMinutes, and
    // seed the new outing/rest counters.
    if version < 10 {
        let mut refund = 0i64;
        if let Some(inventory) = object.get_mut("inventory").and_then(Value::as_object_mut) {
            for &(key, price) in V10_REFUND {
                if let Some(value) = inventory.get(key).and_then(Value::as_f64) {
                    let count = value.max(0.0).floor() as i64;
                    refund = refund.saturating_add(count.saturating_mul(price));
                    inventory.remove(key);
                }
            }
        }
        if refund > 0 {
            let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
            object.insert(
                "coins".to_string(),
                Value::from(coins.saturating_add(refund)),
            );
        }
        object.remove("riskMinutes");
        object
            .entry("outingStreak".to_string())
            .or_insert(Value::from(0));
        object
            .entry("restMinutes".to_string())
            .or_insert(Value::from(0));
        steps.push("v9->v10".to_string());
        version = 10;
    }

    // v11: fold the old 23 courses into the nine QQ Pet subjects; remap a
    // study activity and freeze old job pay for a shift still in progress.
    if version < 11 {
        let mut lessons = object
            .remove("lessons")
            .and_then(|value| value.as_object().cloned())
            .unwrap_or_default();
        if let Some(courses) = object
            .remove("courses")
            .and_then(|value| value.as_object().cloned())
        {
            for (old, count) in courses {
                let Some(into) = subject_of(&old) else {
                    continue;
                };
                let count = count.as_f64().unwrap_or(0.0).max(0.0).floor() as i64;
                if count <= 0 {
                    continue;
                }
                let current = lessons.get(into).and_then(Value::as_i64).unwrap_or(0);
                lessons.insert(into.to_string(), Value::from(current.saturating_add(count)));
            }
        }
        object.insert("lessons".to_string(), Value::Object(lessons));
        object.remove("coursesByStage");
        object.remove("lessonsByStage");
        if let Some(activity) = object.get_mut("activity").and_then(Value::as_object_mut) {
            match activity.get("kind").and_then(Value::as_str) {
                Some("study") => {
                    if let Some(key) = activity.get("key").and_then(Value::as_str)
                        && let Some(into) = subject_of(key)
                    {
                        activity.insert("key".to_string(), Value::from(into));
                    }
                    activity.remove("stage");
                }
                Some("work") => {
                    if let Some(key) = activity.get("key").and_then(Value::as_str)
                        && let Some(pay) = old_job_pay(key)
                    {
                        let started = activity
                            .get("startedAt")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0);
                        let ends = activity
                            .get("endsAt")
                            .and_then(Value::as_f64)
                            .unwrap_or(0.0);
                        let minutes = ((ends - started) / 60_000.0).round().max(0.0) as i64;
                        activity.insert("legacyCoins".to_string(), Value::from(pay));
                        activity.insert("minutes".to_string(), Value::from(minutes));
                    }
                }
                _ => {}
            }
        }
        steps.push("v10->v11".to_string());
        version = 11;
    }

    // v12: finalForm was renamed to form.
    if version < 12 {
        if let Some(form) = object.remove("finalForm") {
            let form = if form.as_str() == Some("crown") {
                Value::from("king")
            } else {
                form
            };
            object.entry("form".to_string()).or_insert(form);
        }
        steps.push("v11->v12".to_string());
        version = 12;
    }

    // v13: offline feeding became explicit and defaulted on.
    if version < 13 {
        object
            .entry("isOfflineFeedEnabled".to_string())
            .or_insert(Value::Bool(true));
        steps.push("v12->v13".to_string());
        version = 13;
    }

    // v14: critical doctor visits moved onto the pig.
    if version < 14 {
        object
            .entry("criticalDoctorVisits".to_string())
            .or_insert(Value::from(0));
        steps.push("v13->v14".to_string());
        version = 14;
    }

    // v15: dialogue.open gained optional scene/index; old saves get null.
    if version < 15 {
        if let Some(dialogue) = object.get_mut("dialogue").and_then(Value::as_object_mut)
            && let Some(open) = dialogue.get_mut("open").and_then(Value::as_object_mut)
        {
            let scene = open
                .get("scene")
                .and_then(Value::as_str)
                .map(|value| Value::from(value.to_string()))
                .unwrap_or(Value::Null);
            let index = open
                .get("index")
                .and_then(Value::as_i64)
                .filter(|value| *value >= 0)
                .map(Value::from)
                .unwrap_or(Value::Null);
            open.insert("scene".to_string(), scene);
            open.insert("index".to_string(), index);
        }
        steps.push("v14->v15".to_string());
        version = 15;
    }

    let _ = version;
    if original < 5 {
        let coins = object.get("coins").and_then(Value::as_i64).unwrap_or(0);
        if (0..500).contains(&coins) {
            object.insert("coins".to_string(), Value::from(500));
        }
    }
    object.insert("version".to_string(), Value::from(15));
    let mut save = import_v15_object(&object, original as u16, steps);
    legacy::finish(&mut save);
    Ok(save)
}

fn import_v15_object(
    object: &serde_json::Map<String, Value>,
    legacy_version: u16,
    mut steps: Vec<String>,
) -> NativeSave {
    let mut owner = serde_json::Map::new();
    let mut pig = serde_json::Map::new();
    let mut opaque = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "version" | "pending" => {}
            "economy" => split_economy(value, &mut owner, &mut pig, &mut opaque),
            "fishing" => split_fishing(value, &mut owner, &mut pig, &mut opaque),
            other if OWNER_KEYS.contains(&other) => {
                owner.insert(other.to_string(), value.clone());
            }
            other if PIG_KEYS.contains(&other) => {
                pig.insert(other.to_string(), value.clone());
            }
            other => {
                opaque.insert(other.to_string(), value.clone());
            }
        }
    }

    let mut save = NativeSave::empty();
    save.provenance.legacy_version = Some(legacy_version);
    steps.push("v15->native-v1".to_string());
    save.provenance.migration_chain = steps;
    save.owner = Value::Object(owner);
    save.pig = Value::Object(pig);
    save.legacy_opaque = Value::Object(opaque);
    save
}

fn split_economy(
    value: &Value,
    owner: &mut serde_json::Map<String, Value>,
    pig: &mut serde_json::Map<String, Value>,
    opaque: &mut serde_json::Map<String, Value>,
) {
    let Some(object) = value.as_object() else {
        opaque.insert("economy".to_string(), value.clone());
        return;
    };
    let mut owner_part = serde_json::Map::new();
    let mut pig_part = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "totals" | "days" => {
                owner_part.insert(key.clone(), value.clone());
            }
            "fatigue" => {
                pig_part.insert(key.clone(), value.clone());
            }
            other => {
                opaque.insert(format!("economy.{other}"), value.clone());
            }
        }
    }
    if !owner_part.is_empty() {
        owner.insert("economy".to_string(), Value::Object(owner_part));
    }
    if !pig_part.is_empty() {
        pig.insert("economy".to_string(), Value::Object(pig_part));
    }
}

fn split_fishing(
    value: &Value,
    owner: &mut serde_json::Map<String, Value>,
    pig: &mut serde_json::Map<String, Value>,
    opaque: &mut serde_json::Map<String, Value>,
) {
    let Some(object) = value.as_object() else {
        opaque.insert("fishing".to_string(), value.clone());
        return;
    };
    let mut owner_part = serde_json::Map::new();
    let mut pig_part = serde_json::Map::new();
    for (key, value) in object {
        match key.as_str() {
            "bag" | "seq" | "autoDay" | "autoTrips" | "rod" | "spots" | "automation" => {
                owner_part.insert(key.clone(), value.clone());
            }
            "pending" | "spot" => {
                pig_part.insert(key.clone(), value.clone());
            }
            other => {
                opaque.insert(format!("fishing.{other}"), value.clone());
            }
        }
    }
    if !owner_part.is_empty() {
        owner.insert("fishing".to_string(), Value::Object(owner_part));
    }
    if !pig_part.is_empty() {
        pig.insert("fishing".to_string(), Value::Object(pig_part));
    }
}
