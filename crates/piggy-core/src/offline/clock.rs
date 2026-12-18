//! One monotonic resident clock. Window lifetimes and save timestamps are not clocks.
use super::{NativeSave, OfflineReport, care, parse_activity, pig_i64, settle_due_activity};
use crate::life;
use serde_json::json;

const DAY: i64 = 86_400_000;
const STEP: i64 = 300_000;
const BARS: [&str; 3] = ["satiety", "happiness", "cleanliness"];
// Integer fixed point represents both the per-minute rates and 1.4x outings exactly.
const POINT: i64 = 30_000_000;
const DRAIN: [i64; 3] = [40, 20, 30];
const XP_UNIT: i64 = 360_000_000; // 100 XP per pig hour, factor in basis points.

struct Clock {
    bars: [i64; 3],
    drained: [i64; 3],
    age: i64,
    scale: i64,
    xp_fraction: i64,
    meals: Option<care::Meals>,
    illness_roll: f64,
}

impl Clock {
    fn new(save: &NativeSave, from: i64, now: i64, auto: bool) -> Self {
        let mut bars = [0; 3];
        for (i, key) in BARS.iter().enumerate() {
            let remainder = save.pig["decayRemainder"][i].as_i64().unwrap_or(0);
            let value = save.pig[key].as_f64().unwrap_or(100.).clamp(0., 100.);
            bars[i] = ((value * POINT as f64).round() as i64
                + remainder.clamp(-POINT / 2, POINT / 2))
            .clamp(0, 100 * POINT);
        }
        let born = pig_i64(save, "bornAt").unwrap_or(from);
        let age = pig_i64(save, "ageMs")
            .unwrap_or_else(|| from.saturating_sub(born))
            .max(0);
        let xp = save.pig["xp"].as_f64().unwrap_or_default().max(0.);
        Self {
            bars,
            drained: [0; 3],
            age,
            scale: pig_i64(save, "timeScale").unwrap_or(1).clamp(1, 365),
            xp_fraction: pig_i64(save, "xpRemainder")
                .unwrap_or_else(|| (xp.fract() * XP_UNIT as f64).round() as i64)
                .clamp(0, XP_UNIT - 1),
            illness_roll: roll(now),
            meals: auto.then(care::Meals::default),
        }
    }

    // Existing item and activity code accepts integer attributes. For care, ceiling
    // preserves the exact <= threshold test. Carry residuals across integer effects.
    fn apply(&mut self, save: &mut NativeSave, effect: impl FnOnce(&mut NativeSave)) {
        let before = self.bars.map(|bar| (bar + POINT - 1) / POINT);
        for (key, value) in BARS.iter().zip(before) {
            save.pig[*key] = json!(value);
        }
        effect(save);
        for (i, key) in BARS.iter().enumerate() {
            let after = pig_i64(save, key).unwrap_or(before[i]).clamp(0, 100);
            if after != before[i] {
                self.bars[i] = (self.bars[i] + (after - before[i]) * POINT).clamp(0, 100 * POINT);
            }
        }
    }

    fn tend(&mut self, save: &mut NativeSave, at: i64) {
        if self.bars[0] > 25 * POINT && self.bars[1] > 35 * POINT && self.bars[2] > 35 * POINT {
            return;
        }
        if let Some(mut meals) = self.meals.take() {
            self.apply(save, |s| care::care(s, &mut meals, at));
            self.meals = Some(meals);
        }
    }

    fn walk(&mut self, save: &mut NativeSave, mut at: i64, until: i64, away: bool) {
        let speed = if away { 7 } else { 5 };
        if at < until {
            self.tend(save, at);
        }
        while at < until && !life::dead(save) {
            let mut step = (until - at).min(STEP);
            if self.meals.is_some() && self.bars[0] > 25 * POINT {
                let rate = DRAIN[0] * speed / 5;
                let to_hunger = (self.bars[0] - 25 * POINT + rate - 1) / rate;
                step = step.min(to_hunger.max(1000));
            }
            at += step;
            for (i, bar) in self.bars.iter_mut().enumerate() {
                let floor = if away { (*bar).min(15 * POINT) } else { 0 };
                let loss = (DRAIN[i] * speed / 5 * step).min(*bar - floor);
                *bar -= loss;
                self.drained[i] += loss;
            }
            self.tend(save, at);
            if !away {
                self.sickness_risk(save, step, at);
            }
            life::advance_illness(save, step, away, self.illness_roll, at);
            if !life::dead(save) {
                let pig_ms = step * self.scale;
                self.age = self.age.saturating_add(pig_ms);
                self.xp_fraction += pig_ms * self.factor(save);
                let earned = self.xp_fraction / XP_UNIT;
                self.xp_fraction %= XP_UNIT;
                if earned > 0 {
                    save.pig["xp"] = json!(xp(save).saturating_add(earned));
                }
            }
        }
    }

    fn factor(&self, save: &NativeSave) -> i64 {
        let mut factor = match self.bars[1] / POINT {
            70.. => 10000,
            50.. => 9000,
            30.. => 7000,
            _ => 5000,
        };
        if self.bars[0] < 25 * POINT || self.bars[2] < 35 * POINT {
            factor = factor * 7 / 10;
        }
        if !save.pig["illness"].is_null() {
            let lost = 5 - pig_i64(save, "health").unwrap_or(5).clamp(0, 5);
            factor = factor * (100 - 15 * lost) / 100;
        }
        factor.max(1000)
    }

    fn sickness_risk(&self, save: &mut NativeSave, step: i64, at: i64) {
        let mut streak = pig_i64(save, "outingStreak").unwrap_or(0);
        if streak > 0 {
            let minutes = save.pig["restMinutes"].as_f64().unwrap_or(0.) + step as f64 / 60_000.;
            save.pig["restMinutes"] = json!(minutes);
            if minutes >= 60. {
                streak = 0;
                save.pig["outingStreak"] = json!(0);
            }
        }
        if !save.pig["illness"].is_null() {
            return;
        }
        let risks = [
            (0, if self.bars[0] < 25 * POINT { 30 } else { 0 }),
            (
                if self.bars[2] < 15 * POINT { 4 } else { 1 },
                if self.bars[2] < 35 * POINT { 30 } else { 0 },
            ),
            (3, if self.bars[1] < 30 * POINT { 50 } else { 0 }),
            (3, if streak >= 3 { 50 } else { 0 }),
        ];
        let total = 2 + risks.iter().map(|(_, risk)| risk).sum::<i32>();
        let chance = 1.0 - (1.0 - f64::from(total) / 1000.).powf(step as f64 / 3_600_000.);
        if roll(at ^ 0x573a82) >= chance {
            return;
        }
        let mut pick = (roll(at ^ 0x9a132f) * f64::from(total)) as i32;
        let mut chain = (roll(at ^ 0x75a4a2) * 5.) as usize;
        for (cause, weight) in risks {
            pick -= weight;
            if pick < 0 {
                chain = cause;
                break;
            }
        }
        let _ = life::catch_illness(save, chain, at);
    }

    fn finish(self, save: &mut NativeSave, report: &mut OfflineReport, now: i64) {
        let mut remainder = [0; 3];
        for (i, key) in BARS.iter().enumerate() {
            let rounded = (self.bars[i] + POINT / 2) / POINT;
            save.pig[*key] = json!(rounded);
            remainder[i] = self.bars[i] - rounded * POINT;
        }
        save.pig["decayRemainder"] = json!(remainder);
        save.pig["ageMs"] = json!(self.age);
        save.pig["xpRemainder"] = json!(self.xp_fraction);
        report.time_scale = self.scale;
        [
            report.satiety_lost,
            report.happiness_lost,
            report.cleanliness_lost,
        ] = self.drained.map(|loss| (loss + POINT / 2) / POINT);
        if let Some(meals) = self.meals {
            report.care_summary = care::summary(&meals);
            if !report.care_summary.is_empty() {
                let _ = life::remember(save, &report.care_summary, now);
            }
        }
    }
}

fn roll(at: i64) -> f64 {
    ((at as u64).wrapping_mul(6364136223846793005) >> 33) as f64 / (1u64 << 31) as f64
}

fn xp(save: &NativeSave) -> i64 {
    save.pig["xp"].as_f64().unwrap_or(0.).max(0.) as i64
}

/// Explicit online mode: a delayed scheduler never turns on inventory auto-use.
pub fn settle_online(save: &mut NativeSave, now: i64) -> OfflineReport {
    advance(save, now, false)
}

pub(super) fn advance(save: &mut NativeSave, now: i64, offline: bool) -> OfflineReport {
    let mut report = OfflineReport::default();
    if !save.pig.is_object() || now <= 0 || !life::hatched(save) || life::dead(save) {
        return report;
    }
    let seen = pig_i64(save, "lastSeenAt")
        .or_else(|| pig_i64(save, "lastActiveAt"))
        .filter(|n| *n > 0);
    let settled = pig_i64(save, "settledUpTo").filter(|n| *n > 0);
    // Ordinary saves stamp lastSeenAt, even between ticks. Once our clock owns
    // the cursor, only actual settlement can consume that interval.
    let cursor = if save.pig["decayRemainder"].is_array() {
        settled.or(seen)
    } else {
        // v0.1.4 could stamp lastSeenAt without advancing a legacy watermark.
        settled.max(seen)
    };
    let born = pig_i64(save, "bornAt").filter(|n| *n <= now).unwrap_or(0);
    let from = cursor.unwrap_or(now).max(born);
    if now < from {
        return report;
    }
    let before = xp(save);
    if now == from {
        report = settle_due_activity(save, now);
        report.xp_gained = xp(save).saturating_sub(before);
        if cursor.is_none() {
            save.pig["lastSeenAt"] = json!(now);
            save.pig["settledUpTo"] = json!(now);
            report.changed |= !offline;
        }
        return report;
    }
    let elapsed = now - from;
    let sustain = if offline && elapsed > 10 * DAY {
        care::sustain_ms(save).max(0)
    } else {
        0
    };
    let horizon = sustain.saturating_add(10 * DAY).min(400 * DAY);
    let start = from.max(now - horizon);
    let auto = offline && now - start > 30_000 && save.pig["isOfflineFeedEnabled"] != false;
    let mut clock = Clock::new(save, from, now, auto);
    if let Some(activity) = save.pig.get("activity").and_then(parse_activity) {
        let end = activity.ends_at.clamp(start, now);
        clock.walk(save, start, end, true);
        if !life::dead(save) && activity.ends_at <= now {
            clock.apply(save, |s| report = settle_due_activity(s, end));
        }
        if !life::dead(save) {
            clock.walk(save, end, now, false);
        }
    } else {
        clock.walk(save, start, now, false);
    }
    if !life::dead(save) {
        let unsupported = elapsed.saturating_sub(sustain);
        if unsupported >= 30 * DAY {
            life::die(save, "太久没吃东西，撑不住了", now);
        } else if unsupported > 10 * DAY && pig_i64(save, "health").unwrap_or(5) > 1 {
            save.pig["health"] = json!(1);
            let _ = life::remember(save, "💔 生命垂危：太久没有东西吃", now);
        }
        let skipped = (start - from).min(400 * DAY - horizon);
        clock.age = clock.age.saturating_add(skipped * clock.scale);
    }
    clock.finish(save, &mut report, now);
    save.pig["lastSeenAt"] = json!(now);
    save.pig["settledUpTo"] = json!(now);
    report.elapsed_ms = elapsed;
    report.xp_gained = xp(save).saturating_sub(before);
    crate::growth::update_stage(save, before);
    report.changed = true;
    report
}
