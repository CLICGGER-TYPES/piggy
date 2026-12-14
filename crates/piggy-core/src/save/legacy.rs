//! Decode DSH flat backups and project the first pig in an owner document.
//! Keep other residents and sidecar metadata inert so a single-pig client
//! never merges independent inventories, timers or work events.
use super::{NativeSave, SaveError, migrate_flat};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashSet;

type Object = Map<String, Value>;

pub(super) fn decode(bytes: &[u8], require_progress: bool) -> Result<NativeSave, SaveError> {
    if bytes.len() > super::transfer::MAX_FILE_BYTES {
        return Err(SaveError::InvalidDocument);
    }
    let raw = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let Value::Object(mut object) = serde_json::from_slice(raw)? else {
        return Err(SaveError::NotObject);
    };
    if object.get("state").is_some_and(Value::is_object)
        && !object.contains_key("xp")
        && let Some(Value::Object(state)) = object.remove("state")
    {
        object = state;
    }
    if object.contains_key("format")
        || object.contains_key("files")
        || object.contains_key("schema_version")
    {
        return Err(SaveError::InvalidDocument);
    }
    let mut save = if object.contains_key("documentVersion") || object.contains_key("pigs") {
        owner_document(object)?
    } else {
        if require_progress && !recognizable(&object) {
            return Err(SaveError::InvalidDocument);
        }
        migrate_flat(object)?
    };
    save.provenance.source_sha256 = Some(format!("{:x}", Sha256::digest(bytes)));
    Ok(save)
}

pub(super) fn recognizable(object: &Object) -> bool {
    object.iter().any(|(k, v)| match k.as_str() {
        "name" => {
            v.as_str().is_some_and(|s| !s.trim().is_empty())
                && object.get("coins").is_some_and(Value::is_number)
        }
        "bornAt" | "ageMs" | "weightG" | "xp" | "satiety" | "cleanliness" | "happiness"
        | "health" | "lastSeenAt" | "level" => v.is_number(),
        "hatched" | "dead" => v.is_boolean(),
        "inventory" | "items" | "traits" | "lessons" | "dex" | "stats" | "courses" | "activity"
        | "dialogue" | "achievements" | "pomodoro" | "fishing" | "interests" | "diary"
        | "wallets" | "bodyWeight" | "cooldowns" | "extData" | "realWorkGrowth" | "economy" => {
            v.is_object()
        }
        "memories" | "worn" | "customSkins" | "souvenirs" => v.is_array(),
        _ => false,
    })
}

fn owner_document(mut doc: Object) -> Result<NativeSave, SaveError> {
    let bad = || SaveError::InvalidDocument;
    let Some(Value::Object(mut flat)) = doc.remove("resources") else {
        return Err(bad());
    };
    let Some(Value::Array(mut pigs)) = doc.remove("pigs") else {
        return Err(bad());
    };
    let mut ids = HashSet::new();
    if doc.get("documentVersion") != Some(&json!(1))
        || doc
            .get("ownerId")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        || doc.get("legacyFormat").and_then(|v| v.get("version")) != Some(&json!(15))
        || pigs.is_empty()
        || pigs.iter().any(|p| {
            p["pigId"]
                .as_str()
                .is_none_or(|id| id.is_empty() || !ids.insert(id))
                || !p["body"].is_object()
        })
    {
        return Err(bad());
    }
    let mut first = pigs.remove(0);
    let Value::Object(body) = first["body"].take() else {
        return Err(bad());
    };
    for (key, value) in body {
        if matches!(key.as_str(), "fishing" | "economy")
            && let Some(shared) = flat.get_mut(&key)
        {
            let Value::Object(part) = value else {
                return Err(bad());
            };
            shared.as_object_mut().ok_or_else(bad)?.extend(part);
        } else if flat.insert(key, value).is_some() {
            return Err(bad());
        }
    }
    flat.insert("version".into(), json!(15));
    let mut save = migrate_flat(flat)?;
    doc.insert("activePigId".into(), first["pigId"].take());
    doc.insert("otherPigs".into(), Value::Array(pigs));
    save.legacy_opaque["ownerDocument"] = Value::Object(doc);
    Ok(save)
}

fn integer(value: &Value) -> Option<i64> {
    value
        .as_i64()
        .or_else(|| value.as_f64().map(|x| x.floor() as i64))
}

pub(super) fn prepare(o: &mut Object, version: u64) {
    for key in [
        "dead",
        "hatched",
        "activity",
        "memories",
        "lastSeenAt",
        "bornAt",
        "ageMs",
    ] {
        if o.get(key).is_some_and(Value::is_null) {
            o.remove(key);
        }
    }
    if let Some(Value::String(line)) = o.get("memories") {
        o.insert("memories".into(), json!([line]));
    }
    if let Some(Value::Array(rows)) = o.get_mut("memories") {
        rows.retain(Value::is_string);
    }
    if !o.contains_key("activity")
        && let Some(work) = o.get("work").filter(|v| v.is_object())
    {
        let mut work = work.clone();
        work["kind"] = json!("work");
        o.insert("activity".into(), work);
    }
    if let Some(activity) = o.get_mut("activity").and_then(Value::as_object_mut)
        && let Some(job) = activity.get("job").filter(|v| v.is_string()).cloned()
    {
        activity.entry("key").or_insert(job);
        activity.entry("kind").or_insert(json!("work"));
    }
    if o.get("inventory").is_none_or(Value::is_null)
        && let Some(items) = o.get("items").filter(|v| v.is_object())
    {
        o.insert("inventory".into(), items.clone());
    }
    if o.get("xp").is_none_or(Value::is_null)
        && let Some(level) = o.get("level").and_then(integer)
    {
        let level = level.clamp(1, 60);
        o.insert(
            "xp".into(),
            json!(if version < 9 {
                super::v8_level_floor(level)
            } else {
                super::v9_level_floor(level)
            }),
        );
    }
    for (key, default) in [
        ("satiety", 70),
        ("happiness", 70),
        ("cleanliness", 90),
        ("health", 5),
        ("weightG", 1360),
        ("xp", 0),
        ("coins", 500),
    ] {
        if let Some(v) = o.get_mut(key) {
            if v.is_null() {
                *v = json!(default)
            } else if key == "coins"
                && let Some(n) = integer(v)
            {
                *v = json!(n)
            }
        } else if key != "coins" || version >= 5 {
            o.insert(key.into(), json!(default));
        }
    }
}

/// Reject shapes that the old UI would have written with a different type.
/// Missing optional fields keep their historical defaults, but a present field
/// must have the expected JSON type; v15 must also carry a usable pig name.
pub(super) fn validate_legacy_fields(
    object: &serde_json::Map<String, Value>,
    version: u64,
) -> Result<(), SaveError> {
    fn expect(
        object: &serde_json::Map<String, Value>,
        field: &'static str,
        ok: impl Fn(&Value) -> bool,
        expected: &'static str,
    ) -> Result<(), SaveError> {
        if let Some(value) = object.get(field)
            && !ok(value)
        {
            return Err(SaveError::InvalidField { field, expected });
        }
        Ok(())
    }

    if let Some(value) = object.get("version")
        && value.as_u64().is_none()
    {
        return Err(SaveError::InvalidField {
            field: "version",
            expected: "non-negative integer",
        });
    }
    expect(object, "name", Value::is_string, "string")?;
    expect(object, "coins", Value::is_i64, "integer")?;
    for field in [
        "xp",
        "satiety",
        "happiness",
        "cleanliness",
        "health",
        "weightG",
        "lastSeenAt",
    ] {
        expect(object, field, Value::is_number, "number")?;
    }
    expect(object, "hatched", Value::is_boolean, "boolean")?;
    expect(object, "dead", Value::is_boolean, "boolean")?;
    for field in ["inventory", "lessons", "courses", "dialogue", "economy"] {
        expect(
            object,
            field,
            |value| value.is_object() || value.is_null(),
            "object",
        )?;
    }
    expect(
        object,
        "activity",
        |value| value.is_object() || value.is_null(),
        "object or null",
    )?;
    expect(
        object,
        "memories",
        |value| {
            value
                .as_array()
                .is_some_and(|rows| rows.iter().all(Value::is_string))
        },
        "array of strings",
    )?;
    expect(
        object,
        "stage",
        |value| value.is_string() || value.is_null(),
        "string",
    )?;

    if version >= 15 {
        let name = object.get("name").and_then(Value::as_str).unwrap_or("");
        if name.trim().is_empty() {
            return Err(SaveError::InvalidField {
                field: "name",
                expected: "non-empty string",
            });
        }
    }
    Ok(())
}

fn finish_settings(save: &mut NativeSave) {
    let old = &save.legacy_opaque;
    let get = |key: &str| old.get(key).or_else(|| old["settings"].get(key));
    for key in [
        "soundOn",
        "volume",
        "animIntensity",
        "emojiStyle",
        "clickOutsideCollapse",
        "desktopWalk",
        "petHandEnabled",
        "notifyEnabled",
        "notifyQuiet",
        "notifyIntervalSecs",
        "quiet",
        "avatarKind",
        "avatarValue",
        "onboardingDone",
    ] {
        if let Some(v) = get(key) {
            save.pig[key] = v.clone();
        }
    }
    for (dest, aliases) in [
        (
            "sceneScale",
            &["sceneScale", "petScale", "pet_scale", "scale"][..],
        ),
        ("panelScale", &["panelScale", "panel_scale"]),
        ("bubbleScale", &["bubbleScale", "bubble_scale"]),
    ] {
        if let Some(n) = aliases.iter().find_map(|k| get(k).and_then(Value::as_f64)) {
            save.pig[dest] = json!(if n > 0. && n <= 3. { n * 100. } else { n });
        }
    }
    for (key, snake, flag) in [
        ("alwaysOnTop", "always_on_top", &mut save.always_on_top),
        ("sfxOn", "sfx_on", &mut save.sfx_on),
        ("voiceOn", "voice_on", &mut save.voice_on),
        ("workEventsOn", "work_events_on", &mut save.work_events_on),
    ] {
        if let Some(b) = get(key).or_else(|| get(snake)).and_then(Value::as_bool) {
            *flag = b;
        }
    }
    if let Some(style) = get("progressBarStyle")
        .or_else(|| get("progress_bar_style"))
        .and_then(|s| serde_json::from_value(s.clone()).ok())
    {
        save.progress_bar_style = style;
    }
}

pub(super) fn finish(save: &mut NativeSave) {
    finish_settings(save);
    for form in ["king", "devil"] {
        if save.pig["unlockedForms"]
            .as_array()
            .is_some_and(|list| list.iter().any(|v| v == form))
            && save.owner["dex"]["forms"][form].is_null()
        {
            crate::life::record_dex(save, "forms", form, 0);
        }
    }
    // The original JSON split owner and pig resources differently from the
    // current gameplay code. Keep the shared metadata and seed its live view.
    if let Some(achievements) = save.owner.get("achievements") {
        // Native badge settlement rebuilds the unlocked map from its own catalogue.
        save.legacy_opaque["achievements"] = achievements.clone();
    }
    if save.pig["stats"].is_object() {
        save.owner["stats"] = save.pig["stats"].clone();
    }
    if save.owner["customSkins"].is_array() {
        save.pig["customSkins"] = save.owner["customSkins"].clone();
    }
    if let Some(fishing) = save.owner["fishing"].as_object() {
        for (key, value) in fishing {
            save.pig["fishing"][key] = value.clone();
        }
    }
    if save.pig["activity"]["kind"] == "travel" {
        save.pig["activity"]["kind"] = json!("trip");
    }
    if let Some(pomo) = save.pig.get("pomodoro").cloned().filter(Value::is_object) {
        for (field, dest) in [
            ("day", "pomodoroDay"),
            ("todayDone", "pomodoroDone"),
            ("restUntil", "pomodoroRestEndsAtMs"),
        ] {
            if !pomo[field].is_null() {
                save.pig[dest] = pomo[field].clone();
            }
        }
        if let (Some(start), Some(minutes)) =
            (integer(&pomo["startedAt"]), integer(&pomo["minutes"]))
            && start > 0
            && minutes > 0
        {
            let minutes = minutes.min(999);
            save.pig["pomodoroWorkMinutes"] = json!(minutes);
            save.pig["pomodoroWorkEndsAtMs"] = json!(start.saturating_add(minutes * 60_000));
        }
    }
    normalize(save);
}

// Only normalize fields consumed by the native simulation. In particular,
// leave extension payloads, unknown fields and unselected pigs untouched.
pub(super) fn normalize(save: &mut NativeSave) {
    fn bound(value: &mut Value, min: i64, max: i64) {
        if let Some(n) = integer(value) {
            *value = json!(n.clamp(min, max));
        }
    }
    const MAX_TIME: i64 = 253_402_300_799_999;
    const MAX_COUNT: i64 = 1_000_000_000;
    let pig = &mut save.pig;
    let owner = &mut save.owner;
    for (key, max) in [
        ("health", 5),
        ("satiety", 100),
        ("happiness", 100),
        ("cleanliness", 100),
        ("weightG", 1_000_000),
        ("xp", MAX_COUNT),
        ("criticalDoctorVisits", 1_000_000),
        ("profileEdits", MAX_COUNT),
    ] {
        if let Some(v) = pig.get_mut(key)
            && let Some(x) = v.as_f64()
        {
            *v = json!((x.round() as i64).clamp(0, max));
        }
    }
    for (key, range) in [
        ("sceneScale", super::PET_SCALE),
        ("panelScale", super::PANEL_SCALE),
        ("bubbleScale", super::BUBBLE_SCALE),
        ("timeScale", 1..=60),
    ] {
        if let Some(v) = pig.get_mut(key)
            && let Some(x) = v.as_f64()
        {
            *v = json!(
                x.round()
                    .clamp(f64::from(*range.start()), f64::from(*range.end()))
                    as u8
            );
        }
    }
    for key in [
        "bornAt",
        "ageMs",
        "lastActiveAt",
        "lastSeenAt",
        "lastFedAt",
        "settledUpTo",
        "diedAt",
        "pomodoroWorkEndsAtMs",
        "pomodoroRestEndsAtMs",
        "autoFishAt",
    ] {
        if let Some(v) = pig.get_mut(key) {
            bound(v, 0, MAX_TIME)
        }
    }
    if let Some(v) = owner.get_mut("coins") {
        bound(v, 0, 9_007_199_254_740_991)
    }
    for (body, keys) in [
        (&mut *pig, &["lessons", "traits", "stats", "interests"][..]),
        (&mut *owner, &["inventory", "stats", "interests"]),
    ] {
        for key in keys {
            if let Some(map) = body.get_mut(key).and_then(Value::as_object_mut) {
                for v in map.values_mut() {
                    bound(v, 0, MAX_COUNT)
                }
            }
        }
    }
    for (body, keys) in [
        (
            &mut *pig,
            &[
                "traits",
                "stats",
                "lessons",
                "interests",
                "fishing",
                "bodyWeight",
                "cooldowns",
            ][..],
        ),
        (
            &mut *owner,
            &["stats", "inventory", "dex", "daily", "extensions"],
        ),
    ] {
        for key in keys {
            if let Some(v) = body.get_mut(key)
                && !v.is_object()
            {
                *v = json!({});
            }
        }
    }
    for (key, fields) in [
        ("activity", &["startedAt", "endsAt"][..]),
        ("illness", &["since", "progressMs"]),
    ] {
        if let Some(map) = pig.get_mut(key).and_then(Value::as_object_mut) {
            for field in fields {
                if let Some(v) = map.get_mut(*field) {
                    bound(v, 0, MAX_TIME)
                }
            }
        }
    }
    if let Some(v) = pig
        .get_mut("activity")
        .and_then(|a| a.get_mut("legacyCoins"))
    {
        bound(v, 0, MAX_COUNT)
    }
    if let Some(map) = pig.get_mut("activity").and_then(Value::as_object_mut) {
        for key in ["satiety", "happiness", "cost"] {
            if let Some(v) = map.get_mut(key) {
                bound(v, -MAX_COUNT, MAX_COUNT)
            }
        }
    }
    if let Some(dex) = owner.get_mut("dex").and_then(Value::as_object_mut) {
        for section in dex.values_mut().filter_map(Value::as_object_mut) {
            for record in section.values_mut() {
                if let Some(v) = record.get_mut("count") {
                    bound(v, 0, MAX_COUNT)
                }
            }
        }
    }
    for key in ["online", "signIn"] {
        if let Some(map) = owner
            .get_mut("daily")
            .and_then(|d| d.get_mut(key))
            .and_then(Value::as_object_mut)
        {
            for v in map.values_mut() {
                bound(v, 0, MAX_TIME);
            }
            if let Some(v) = map.get_mut("onlineMs") {
                bound(v, 0, 86_400_000);
            }
        }
    }
    for key in [
        "name",
        "motto",
        "catchphrase",
        "skin",
        "form",
        "avatarValue",
    ] {
        if let Some(v) = pig.get_mut(key)
            && let Some(s) = v.as_str()
            && s.len() > 1024
        {
            *v = Value::String(s.chars().take(256).collect());
        }
    }
}
