//! Growth curve and level progress.
//!
//! Values are frozen from the old JS `data/growth.js` and `core/clock.js`:
//! reaching level L costs `122 × L²` growth, capped at level 60.

use crate::save::NativeSave;
use serde_json::{Value, json};

pub fn add_xp(save: &mut NativeSave, amount: i64) {
    if amount <= 0 || !crate::life::hatched(save) || crate::life::dead(save) {
        return;
    }
    if let Some(pig) = save.pig.as_object_mut() {
        let xp = pig.get("xp").and_then(Value::as_f64).unwrap_or(0.).max(0.) as i64;
        pig.insert("xp".to_string(), Value::from(xp.saturating_add(amount)));
        update_stage(save, xp);
    }
}

pub(crate) fn update_stage(save: &mut NativeSave, before: i64) {
    let level = level_for(save.pig["xp"].as_i64().unwrap_or(0));
    if level > level_for(before) {
        if level >= 40 {
            save.pig["stage"] = json!("middle");
        } else if level >= 10 && matches!(save.pig["stage"].as_str(), Some("piglet") | None) {
            save.pig["stage"] = json!("young");
        }
    }
}

pub const MAX_LEVEL: u32 = 60;
pub const GROWTH_CURVE_K: i64 = 122;

pub fn ideal_weight_g(xp: i64) -> i32 {
    let xp = xp.clamp(0, xp_for_level(MAX_LEVEL)) as f64;
    (1360. + xp * (90. * 4.8 / 22. / 100.)).round() as i32
}

/// Cumulative growth needed to reach `level`. Level 1 starts at zero.
pub fn xp_for_level(level: u32) -> i64 {
    if level <= 1 {
        0
    } else {
        GROWTH_CURVE_K * i64::from(level) * i64::from(level)
    }
}

/// The pig's level for a growth total, 1..=60.
pub fn level_for(xp: i64) -> u32 {
    let mut level = 1;
    while level < MAX_LEVEL && xp >= xp_for_level(level + 1) {
        level += 1;
    }
    level
}

/// Title earned at `level`; the last matching table entry wins.
pub fn title_for(level: u32) -> (&'static str, &'static str) {
    const TITLES: &[(u32, &str, &str)] = &[
        (1, "新来的", "🌱"),
        (5, "熟面孔", "🙂"),
        (10, "老伙计", "🤝"),
        (20, "镇宅之猪", "🏠"),
        (35, "十里八乡有名", "📣"),
        (50, "传说", "🌟"),
        (60, "神话", "👑"),
    ];
    let mut found = TITLES[0];
    for entry in TITLES {
        if level >= entry.0 {
            found = *entry;
        }
    }
    (found.1, found.2)
}

/// Progress within the current level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelProgress {
    pub level: u32,
    pub xp: i64,
    pub floor: i64,
    pub ceiling: i64,
    pub maxed: bool,
    /// Growth still needed for the next level; zero when maxed.
    pub to_next: i64,
    /// Whole percent into the current level, 0..=100.
    pub percent: u8,
}

pub fn level_progress(xp: i64) -> LevelProgress {
    let xp = xp.max(0);
    let level = level_for(xp);
    let floor = xp_for_level(level);
    let maxed = level >= MAX_LEVEL;
    let ceiling = if maxed {
        floor
    } else {
        xp_for_level(level + 1)
    };
    let span = (ceiling - floor).max(1);
    let percent = if maxed {
        100
    } else {
        ((((xp - floor) * 100 + span / 2) / span).clamp(0, 100)) as u8
    };
    let to_next = if maxed { 0 } else { (ceiling - xp).max(0) };
    LevelProgress {
        level,
        xp,
        floor,
        ceiling,
        maxed,
        to_next,
        percent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_starts_at_level_one() {
        assert_eq!(xp_for_level(1), 0);
        assert_eq!(xp_for_level(2), 488);
        assert_eq!(xp_for_level(60), 439_200);
    }

    #[test]
    fn level_boundaries_match_the_old_curve() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(487), 1);
        assert_eq!(level_for(488), 2);
        assert_eq!(level_for(439_200), 60);
        assert_eq!(level_for(999_999), 60);
    }

    #[test]
    fn progress_is_relative_to_the_current_level() {
        let progress = level_progress(180);
        assert_eq!(progress.level, 1);
        assert_eq!(progress.floor, 0);
        assert_eq!(progress.ceiling, 488);
        assert_eq!(progress.to_next, 308);
        assert_eq!(progress.percent, 37);
        assert!(!progress.maxed);
    }

    #[test]
    fn max_level_is_full_and_stays_there() {
        let progress = level_progress(500_000);
        assert_eq!(progress.level, 60);
        assert!(progress.maxed);
        assert_eq!(progress.percent, 100);
        assert_eq!(progress.to_next, 0);
    }

    #[test]
    fn titles_follow_the_old_table() {
        assert_eq!(title_for(1), ("新来的", "🌱"));
        assert_eq!(title_for(9), ("熟面孔", "🙂"));
        assert_eq!(title_for(60), ("神话", "👑"));
    }
}
