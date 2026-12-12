//! Offline settlement: a trip that ended while the panel was closed, plus the
//! slow decay of satiety and happiness while the app was away.

use serde_json::{Value, json};

use crate::fishing::{AutoFishCatch, catch_auto_fish};
use crate::interests::{CERTIFICATE_AFTER, interest_by_key};
use crate::jobs::JOBS;
use crate::save::NativeSave;
use crate::school::{stage_by_key, stage_for_next_lesson, subject_by_key, trait_label};
use crate::travel::{pick_souvenir, trip_by_key};

const SATIETY_DECAY_PER_MINUTE: f64 = 0.08;
const HAPPINESS_DECAY_PER_MINUTE: f64 = 0.04;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineTrip {
    pub trip_label: String,
    pub souvenir_label: String,
    pub souvenir_emoji: String,
    pub rarity: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineStudy {
    pub subject_label: String,
    pub lesson: u32,
    pub gains: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineInterest {
    pub label: String,
    pub emoji: &'static str,
    pub trait_label: &'static str,
    pub gain: i64,
    pub count: u32,
    pub certified: bool,
    pub certificate: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineWork {
    pub job_label: String,
    pub coins: i64,
    pub satiety: i64,
    pub cleanliness: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfflineReport {
    pub elapsed_ms: i64,
    pub time_scale: i64,
    pub satiety_lost: i64,
    pub happiness_lost: i64,
    pub trip: Option<OfflineTrip>,
    pub study: Option<OfflineStudy>,
    pub interest: Option<OfflineInterest>,
    pub work: Option<OfflineWork>,
    pub fish: Option<AutoFishCatch>,
    pub changed: bool,
}

impl OfflineReport {
    pub fn elapsed_minutes(&self) -> i64 {
        self.elapsed_ms / 60_000
    }
}

fn pig_i64(save: &NativeSave, key: &str) -> Option<i64> {
    save.pig.get(key).and_then(Value::as_i64)
}

fn award_souvenir(
    save: &mut NativeSave,
    trip_label: &'static str,
    key: &str,
    now_ms: i64,
) -> OfflineTrip {
    let trip = trip_by_key(key).expect("trip was checked before awarding");
    let pick = pick_souvenir(trip, now_ms as u64);
    let entry = json!({
        "key": pick.key,
        "emoji": pick.emoji,
        "label": pick.label,
        "rarity": pick.rarity,
        "story": pick.story,
        "from": trip.key,
        "fromLabel": trip.label,
        "gotAt": now_ms,
    });

    if let Some(owner) = save.owner.as_object_mut() {
        let mut list = owner
            .get("souvenirs")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        list.push(entry);
        owner.insert("souvenirs".to_string(), Value::Array(list));

        let mut dex = owner
            .get("dex")
            .cloned()
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let Some(root) = dex.as_object_mut() {
            let mut sections = root
                .get("souvenirs")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let mut record = sections
                .get(pick.key)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
            record.insert("count".to_string(), Value::from(count));
            record
                .entry("firstAt".to_string())
                .or_insert(Value::from(now_ms));
            sections.insert(pick.key.to_string(), Value::Object(record));
            root.insert("souvenirs".to_string(), Value::Object(sections));
        }
        owner.insert("dex".to_string(), dex);
    }

    OfflineTrip {
        trip_label: trip_label.to_string(),
        souvenir_label: pick.label.to_string(),
        souvenir_emoji: pick.emoji.to_string(),
        rarity: pick.rarity,
    }
}

struct RawActivity {
    kind: String,
    key: String,
    stage: Option<String>,
    ends_at: i64,
    legacy_coins: Option<i64>,
    share: Option<f64>,
}

fn parse_activity(value: &Value) -> Option<RawActivity> {
    Some(RawActivity {
        kind: value.get("kind")?.as_str()?.to_string(),
        key: value.get("key")?.as_str()?.to_string(),
        stage: value
            .get("stage")
            .and_then(Value::as_str)
            .map(str::to_string),
        ends_at: value.get("endsAt")?.as_i64()?,
        legacy_coins: value.get("legacyCoins").and_then(Value::as_i64),
        share: value
            .get("share")
            .and_then(Value::as_f64)
            .filter(|share| *share > 0.0 && *share <= 1.0),
    })
}

fn settle_study(save: &mut NativeSave, raw: &RawActivity) -> Option<OfflineStudy> {
    let subject = subject_by_key(&raw.key)?;
    let pig = save.pig.as_object_mut()?;
    let mut lessons = pig
        .get("lessons")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let taken = lessons
        .get(subject.key)
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(u64::from(u32::MAX)) as u32;
    let stage = raw
        .stage
        .as_deref()
        .and_then(stage_by_key)
        .unwrap_or_else(|| stage_for_next_lesson(taken));
    lessons.insert(subject.key.to_string(), Value::from(taken + 1));
    pig.insert("lessons".to_string(), Value::Object(lessons));
    let stats = pig.entry("stats").or_insert_with(|| json!({}));
    if let Some(stats) = stats.as_object_mut() {
        let courses = stats.get("courses").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("courses".to_string(), Value::from(courses));
    }

    let mut traits = pig
        .get("traits")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let add = |traits: &mut serde_json::Map<String, Value>, key: &str, amount: i64| {
        let current = traits.get(key).and_then(Value::as_i64).unwrap_or(0);
        traits.insert(key.to_string(), Value::from(current + amount));
    };
    add(&mut traits, subject.primary_trait, stage.gain);
    if let Some(secondary) = subject.secondary_trait
        && stage.secondary_gain > 0
    {
        add(&mut traits, secondary, stage.secondary_gain);
    }
    pig.insert("traits".to_string(), Value::Object(traits));

    let satiety = pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
    let happiness = pig.get("happiness").and_then(Value::as_i64).unwrap_or(0);
    pig.insert(
        "satiety".to_string(),
        Value::from((satiety + stage.satiety).clamp(0, 100)),
    );
    pig.insert(
        "happiness".to_string(),
        Value::from((happiness + stage.happiness).clamp(0, 100)),
    );

    let mut gains = format!("{} +{}", trait_label(subject.primary_trait), stage.gain);
    if let Some(secondary) = subject.secondary_trait
        && stage.secondary_gain > 0
    {
        gains.push_str(&format!(
            "、{} +{}",
            trait_label(secondary),
            stage.secondary_gain
        ));
    }
    Some(OfflineStudy {
        subject_label: subject.label.to_string(),
        lesson: taken + 1,
        gains,
    })
}

fn settle_interest(save: &mut NativeSave, raw: &RawActivity) -> Option<OfflineInterest> {
    let interest = interest_by_key(&raw.key)?;
    let pig = save.pig.as_object_mut()?;
    let mut interests = pig
        .get("interests")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let count = interests
        .get(interest.key)
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(u64::from(u32::MAX)) as u32;
    let next = count + 1;
    interests.insert(interest.key.to_string(), Value::from(next));
    pig.insert("interests".to_string(), Value::Object(interests));

    let mut traits = pig
        .get("traits")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let current = traits
        .get(interest.trait_key)
        .and_then(Value::as_i64)
        .unwrap_or(0);
    traits.insert(
        interest.trait_key.to_string(),
        Value::from(current + interest.gain),
    );
    pig.insert("traits".to_string(), Value::Object(traits));

    let satiety = pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
    let happiness = pig.get("happiness").and_then(Value::as_i64).unwrap_or(0);
    pig.insert(
        "satiety".to_string(),
        Value::from((satiety - 4).clamp(0, 100)),
    );
    pig.insert(
        "happiness".to_string(),
        Value::from((happiness + 3).clamp(0, 100)),
    );

    if let Some(owner) = save.owner.as_object_mut() {
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let count = stats.get("interests").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("interests".to_string(), Value::from(count));
        owner.insert("stats".to_string(), Value::Object(stats));
    }

    Some(OfflineInterest {
        label: interest.label.to_string(),
        emoji: interest.emoji,
        trait_label: trait_label(interest.trait_key),
        gain: interest.gain,
        count: next,
        certified: next == CERTIFICATE_AFTER,
        certificate: interest.certificate,
    })
}

fn settle_work(save: &mut NativeSave, raw: &RawActivity) -> Option<OfflineWork> {
    let job = JOBS.iter().find(|job| job.key == raw.key);
    let base = raw.legacy_coins.or_else(|| job.map(|job| job.coins))?;
    let share = raw.share.unwrap_or(1.0);
    let coins = ((base as f64) * share).round().max(1.0) as i64;
    let satiety = job
        .map(|job| ((job.satiety as f64) * share).round() as i64)
        .unwrap_or(0);
    let cleanliness = job
        .map(|job| ((job.cleanliness as f64) * share).round() as i64)
        .unwrap_or(0);

    if let Some(pig) = save.pig.as_object_mut() {
        let current = pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
        pig.insert(
            "satiety".to_string(),
            Value::from((current + satiety).clamp(0, 100)),
        );
        let current = pig.get("cleanliness").and_then(Value::as_i64).unwrap_or(0);
        pig.insert(
            "cleanliness".to_string(),
            Value::from((current + cleanliness).clamp(0, 100)),
        );
    }
    if let Some(owner) = save.owner.as_object_mut() {
        let current = owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
        owner.insert("coins".to_string(), Value::from(current + coins));
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if share < 1.0 {
            let shifts = stats
                .get("shortShifts")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                + 1;
            stats.insert("shortShifts".to_string(), Value::from(shifts));
        } else {
            let jobs = stats.get("jobs").and_then(Value::as_i64).unwrap_or(0) + 1;
            stats.insert("jobs".to_string(), Value::from(jobs));
        }
        let earned = stats
            .get("coinsEarned")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            + coins;
        stats.insert("coinsEarned".to_string(), Value::from(earned));
        owner.insert("stats".to_string(), Value::Object(stats));
    }

    Some(OfflineWork {
        job_label: job.map(|job| job.label).unwrap_or(&raw.key).to_string(),
        coins,
        satiety,
        cleanliness,
    })
}

/// Settle everything that happened while the panel was closed.
///
/// Trips are settled only once their `endsAt` has passed. Stat decay follows
/// `pig.lastSeenAt` (falling back to `lastActiveAt` for old saves), is scaled
/// by `pig.timeScale`, and is skipped when `pig.isOfflineFeedEnabled` is off.
pub fn settle_due_activity(save: &mut NativeSave, now_ms: i64) -> OfflineReport {
    let mut report = OfflineReport::default();
    if let Some(raw) = save.pig.get("activity").and_then(parse_activity)
        && raw.ends_at <= now_ms
    {
        let mut handled = false;
        match raw.kind.as_str() {
            "trip" => {
                if let Some(trip) = trip_by_key(&raw.key) {
                    report.trip = Some(award_souvenir(save, trip.label, &raw.key, now_ms));
                    crate::life::bump_stat(save, "trips", 1);
                }
                handled = true;
            }
            "study" => {
                report.study = settle_study(save, &raw);
                handled = true;
            }
            "interest" => {
                if let Some(interest) = settle_interest(save, &raw) {
                    report.interest = Some(interest);
                    handled = true;
                }
            }
            "work" => {
                report.work = settle_work(save, &raw);
                handled = true;
            }
            _ => {}
        }
        if handled {
            if let Some(pig) = save.pig.as_object_mut() {
                pig.insert("activity".to_string(), Value::Null);
            }
            report.changed = true;
        }
    }
    report
}

pub fn settle_offline(save: &mut NativeSave, now_ms: i64) -> OfflineReport {
    settle_offline_with_fishing(save, now_ms, true)
}

/// Closed extensions leave their existing timers and inventory untouched.
pub fn settle_offline_with_fishing(
    save: &mut NativeSave,
    now_ms: i64,
    fishing: bool,
) -> OfflineReport {
    let mut report = settle_due_activity(save, now_ms);
    if fishing {
        report.fish = catch_auto_fish(save, now_ms, 8);
    }

    let last_seen = save
        .pig
        .get("lastSeenAt")
        .and_then(Value::as_i64)
        .or_else(|| save.pig.get("lastActiveAt").and_then(Value::as_i64));
    if let Some(last_seen) = last_seen.filter(|last_seen| *last_seen > 0)
        && now_ms > last_seen
    {
        report.elapsed_ms = now_ms - last_seen;
    }

    let scale = pig_i64(save, "timeScale")
        .filter(|scale| *scale > 0)
        .unwrap_or(1);
    report.time_scale = scale;
    let feed_enabled = save
        .pig
        .get("isOfflineFeedEnabled")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    if report.elapsed_ms > 0 && save.pig.get("illness").is_some() {
        let roll =
            ((now_ms as u64).wrapping_mul(6364136223846793005) >> 33) as f64 / (1u64 << 31) as f64;
        crate::life::advance_illness(
            save,
            report.elapsed_ms,
            save.pig
                .get("activity")
                .is_some_and(|value| !value.is_null()),
            roll,
            now_ms,
        );
        report.changed = true;
    }

    if feed_enabled && report.elapsed_ms > 0 {
        let minutes = report.elapsed_ms as f64 / 60_000.0 * scale as f64;
        let satiety_lost = (minutes * SATIETY_DECAY_PER_MINUTE).round() as i64;
        let happiness_lost = (minutes * HAPPINESS_DECAY_PER_MINUTE).round() as i64;
        if satiety_lost > 0 || happiness_lost > 0 {
            if let Some(pig) = save.pig.as_object_mut() {
                let satiety = pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
                let happiness = pig.get("happiness").and_then(Value::as_i64).unwrap_or(0);
                pig.insert(
                    "satiety".to_string(),
                    Value::from((satiety - satiety_lost).clamp(0, 100)),
                );
                pig.insert(
                    "happiness".to_string(),
                    Value::from((happiness - happiness_lost).clamp(0, 100)),
                );
            }
            report.satiety_lost = satiety_lost;
            report.happiness_lost = happiness_lost;
        }
    }

    report.changed = report.changed || report.satiety_lost > 0 || report.happiness_lost > 0;
    if report.changed
        && let Some(pig) = save.pig.as_object_mut()
    {
        pig.insert("lastSeenAt".to_string(), Value::from(now_ms));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::travel::TripActivity;

    fn save_with(
        activity: Value,
        last_seen: Option<i64>,
        feed_enabled: bool,
        scale: i64,
        satiety: i64,
        happiness: i64,
    ) -> NativeSave {
        let mut save = NativeSave::empty();
        save.pig = json!({
            "satiety": satiety,
            "happiness": happiness,
            "timeScale": scale,
            "isOfflineFeedEnabled": feed_enabled,
            "activity": activity,
        });
        if let Some(last_seen) = last_seen {
            save.pig["lastSeenAt"] = json!(last_seen);
        }
        save.owner = json!({"souvenirs": [], "dex": {}});
        save
    }

    #[test]
    fn offline_leaves_a_future_trip_alone() {
        let now = 1_000_000;
        let activity = TripActivity::start(&crate::travel::TRIPS[0], now, 60);
        let mut save = save_with(activity.to_value(), None, false, 1, 50, 50);
        let report = settle_offline(&mut save, now + 1_000);
        assert!(report.trip.is_none());
        assert!(!report.changed);
        assert!(
            save.pig
                .get("activity")
                .is_some_and(|value| !value.is_null())
        );
        assert_eq!(save.owner["souvenirs"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn offline_awards_the_due_trip_souvenir() {
        let now = 1_000_000;
        let activity = TripActivity::start(&crate::travel::TRIPS[0], now, 1);
        let mut save = save_with(activity.to_value(), None, false, 1, 50, 50);
        let report = settle_offline(&mut save, now + 2_000);
        assert!(report.changed);
        let trip = report.trip.unwrap();
        assert_eq!(trip.trip_label, "公园");
        assert_eq!(save.pig["activity"], Value::Null);
        assert_eq!(save.owner["souvenirs"].as_array().unwrap().len(), 1);
        let key = save.owner["souvenirs"][0]["key"].as_str().unwrap();
        assert_eq!(save.owner["dex"]["souvenirs"][key]["count"], 1);
    }

    #[test]
    fn offline_feed_switch_off_skips_decay() {
        let now = 10_000_000;
        let mut save = save_with(Value::Null, Some(now - 3_600_000), false, 1, 50, 50);
        let report = settle_offline(&mut save, now);
        assert_eq!(report.satiety_lost, 0);
        assert_eq!(report.happiness_lost, 0);
        assert!(!report.changed);
        assert_eq!(save.pig["satiety"], 50);
        assert_eq!(save.pig["happiness"], 50);
    }

    #[test]
    fn offline_advances_an_illness_stage() {
        let now = 500_000_000;
        let mut save = save_with(Value::Null, Some(now - 25 * 3_600_000), false, 1, 50, 50);
        save.pig["illness"] =
            json!({"chain": 0, "stage": 1, "since": now - 25 * 3_600_000, "progressMs": 0});
        save.pig["health"] = json!(4);
        let report = settle_offline(&mut save, now);
        assert!(report.changed);
        assert_eq!(save.pig["illness"]["stage"], 2);
        assert_eq!(save.pig["health"], 3);
    }

    #[test]
    fn short_shift_pays_a_share_and_skips_job_count() {
        let now = 10_000_000;
        let mut save = save_with(Value::Null, Some(now - 11 * 60_000), false, 1, 60, 60);
        save.owner = json!({"coins": 0, "stats": {}, "souvenirs": [], "dex": {}});
        save.pig["activity"] = json!({
            "kind": "work", "key": "bricks", "label": "搬砖", "emoji": "🧱",
            "startedAt": now - 11 * 60_000, "endsAt": now, "share": 0.25
        });
        let report = settle_offline(&mut save, now);
        let work = report.work.unwrap();
        assert_eq!(work.coins, 10);
        assert_eq!(save.owner["stats"]["jobs"], Value::Null);
        assert_eq!(save.owner["stats"]["shortShifts"], 1);
        assert_eq!(save.owner["coins"], 10);
    }

    #[test]
    fn offline_decay_uses_the_time_scale() {
        let now = 10_000_000;
        let mut save = save_with(Value::Null, Some(now - 600_000), true, 10, 100, 100);
        let report = settle_offline(&mut save, now);
        assert_eq!(report.satiety_lost, 8);
        assert_eq!(report.happiness_lost, 4);
        assert_eq!(save.pig["satiety"], 92);
        assert_eq!(save.pig["happiness"], 96);
        assert_eq!(save.pig["lastSeenAt"], now);
    }

    #[test]
    fn offline_settles_a_due_study_lesson() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "study", "key": "chinese", "stage": "primary", "endsAt": now + 1_000}),
            None,
            false,
            1,
            50,
            50,
        );
        save.pig["lessons"] = json!({"chinese": 20});
        save.pig["traits"] = json!({"intel": 3, "charm": 2, "strong": 1});
        let report = settle_offline(&mut save, now + 2_000);
        assert!(report.changed);
        let study = report.study.unwrap();
        assert_eq!(study.subject_label, "语文");
        assert_eq!(study.lesson, 21);
        assert!(study.gains.contains("智力 +1"));
        assert_eq!(save.pig["lessons"]["chinese"], 21);
        assert_eq!(save.pig["traits"]["intel"], 4);
        assert_eq!(save.pig["traits"]["charm"], 2);
        assert_eq!(save.pig["satiety"], 45);
        assert_eq!(save.pig["happiness"], 49);
        assert_eq!(save.pig["activity"], Value::Null);
    }

    #[test]
    fn offline_settles_a_due_work_shift() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "work", "key": "bricks", "endsAt": now + 1_000}),
            None,
            false,
            1,
            50,
            50,
        );
        save.pig["cleanliness"] = json!(50);
        save.owner["coins"] = json!(100);
        let report = settle_offline(&mut save, now + 2_000);
        assert!(report.changed);
        let work = report.work.unwrap();
        assert_eq!(work.job_label, "搬砖");
        assert_eq!(work.coins, 40);
        assert_eq!(save.owner["coins"], 140);
        assert_eq!(save.pig["satiety"], 44);
        assert_eq!(save.pig["cleanliness"], 46);
        assert_eq!(save.pig["activity"], Value::Null);
        assert_eq!(save.owner["stats"]["jobs"], 1);
        assert_eq!(save.owner["stats"]["coinsEarned"], 40);
    }

    #[test]
    fn offline_settles_a_due_interest_course_and_certificate() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "interest", "key": "photography", "endsAt": now + 1_000}),
            None,
            false,
            1,
            50,
            50,
        );
        save.pig["traits"] = json!({"intel": 1, "charm": 2, "strong": 1});
        save.pig["interests"] = json!({"photography": 4});
        save.owner["stats"] = json!({"sales": 1});
        let report = settle_offline(&mut save, now + 2_000);
        assert!(report.changed);
        let interest = report.interest.unwrap();
        assert_eq!(interest.label, "摄影");
        assert_eq!(interest.trait_label, "魅力");
        assert_eq!(interest.gain, 2);
        assert_eq!(interest.count, 5);
        assert!(interest.certified);
        assert_eq!(save.pig["traits"]["charm"], 4);
        assert_eq!(save.pig["interests"]["photography"], 5);
        assert_eq!(save.pig["satiety"], 46);
        assert_eq!(save.pig["happiness"], 53);
        assert_eq!(save.owner["stats"]["interests"], 1);
        assert_eq!(save.pig["activity"], Value::Null);
    }

    #[test]
    fn due_activity_settlement_does_not_run_offline_decay() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "study", "key": "chinese", "stage": "primary", "endsAt": now + 1_000}),
            Some(now - 600_000),
            true,
            1,
            50,
            50,
        );
        save.pig["lessons"] = json!({"chinese": 0});
        let report = settle_due_activity(&mut save, now + 2_000);
        assert!(report.study.is_some());
        assert_eq!(report.satiety_lost, 0);
        assert_eq!(save.pig["satiety"], 45);
        assert_eq!(save.pig["happiness"], 49);
        assert_eq!(
            save.pig.get("lastSeenAt").and_then(Value::as_i64),
            Some(now - 600_000)
        );
    }

    #[test]
    fn offline_leaves_a_future_interest_alone() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "interest", "key": "photography", "endsAt": now + 60_000}),
            None,
            true,
            1,
            50,
            50,
        );
        save.pig["interests"] = json!({"photography": 1});
        let report = settle_offline(&mut save, now + 1_000);
        assert!(report.interest.is_none());
        assert!(!report.changed);
        assert_eq!(save.pig["activity"]["kind"], "interest");
        assert_eq!(save.pig["interests"]["photography"], 1);
    }

    #[test]
    fn offline_leaves_an_unknown_interest_alone() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "interest", "key": "not-a-course", "endsAt": now + 1_000}),
            None,
            false,
            1,
            50,
            50,
        );
        let report = settle_offline(&mut save, now + 2_000);
        assert!(report.interest.is_none());
        assert!(!report.changed);
        assert_eq!(save.pig["activity"]["kind"], "interest");
        assert_eq!(save.pig["satiety"], 50);
        assert_eq!(save.pig["happiness"], 50);
    }

    #[test]
    fn offline_leaves_a_future_study_alone() {
        let now = 1_000_000;
        let mut save = save_with(
            json!({"kind": "study", "key": "chinese", "endsAt": now + 60_000}),
            None,
            true,
            1,
            50,
            50,
        );
        let report = settle_offline(&mut save, now + 1_000);
        assert!(report.study.is_none());
        assert!(!report.changed);
        assert_eq!(save.pig["activity"]["kind"], "study");
        assert_eq!(save.pig["satiety"], 50);
        assert_eq!(save.pig["happiness"], 50);
    }

    #[test]
    fn offline_settles_due_auto_fishing() {
        let now = 10_000_000;
        let mut save = save_with(Value::Null, Some(now - 60_000), false, 1, 50, 50);
        save.pig["autoFish"] = json!(true);
        save.pig["autoFishAt"] = json!(now - 1_000);
        save.pig["autoFishEvery"] = json!(6_000);
        save.pig["fishing"] = json!({"spot": "river", "seq": 0, "bag": []});
        save.owner["dex"] = json!({});
        save.owner["stats"] = json!({});
        let report = settle_offline(&mut save, now);
        let fish = report.fish.unwrap();
        assert_eq!(fish.count, 1);
        crate::fishing::automation::collect(&mut save);
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
        assert_eq!(save.owner["stats"]["fishCaught"], 1);
        assert_eq!(save.pig["autoFishAt"], now + 6_000);
    }

    #[test]
    fn offline_clock_rollback_is_safe() {
        let now = 10_000_000;
        let mut save = save_with(Value::Null, Some(now + 60_000), true, 1, 50, 50);
        let report = settle_offline(&mut save, now);
        assert_eq!(report.elapsed_ms, 0);
        assert_eq!(report.satiety_lost, 0);
        assert_eq!(report.happiness_lost, 0);
        assert_eq!(save.pig["satiety"], 50);
        assert_eq!(save.pig["happiness"], 50);
    }
}
