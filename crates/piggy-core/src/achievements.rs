//! Pig badges (achievements), frozen from the old `data/achievements.js`.
//!
//! Unlocks are stored under `owner.achievements.unlocked`; progress is read
//! from the same counters the old client used. Querying the view never unlocks
//! anything — `settle` is the only writer.

use serde_json::{Value, json};

use crate::save::NativeSave;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementDef {
    pub key: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub emoji: &'static str,
    pub metric: &'static str,
    pub target: i64,
    pub unit: &'static str,
    pub description: &'static str,
}

pub const ACHIEVEMENTS: &[AchievementDef] = &[
    def(
        "first-meal",
        "开饭啦",
        "照顾",
        "🍎",
        "feeds",
        1,
        "次",
        "第一次成功喂食，把肚子填得暖暖的。",
    ),
    def(
        "clean-ten",
        "香喷喷小猪",
        "照顾",
        "🛁",
        "baths",
        10,
        "次",
        "成功洗澡十次，耳朵也洗得干干净净。",
    ),
    def(
        "play-twenty",
        "玩心不改",
        "照顾",
        "🎾",
        "plays",
        20,
        "次",
        "成功玩耍二十次，快乐也值得认真积累。",
    ),
    def(
        "pet-hundred",
        "摸摸老朋友",
        "照顾",
        "❤️",
        "pets",
        100,
        "次",
        "成功摸摸一百次，熟悉你的手心了。",
    ),
    def(
        "first-class",
        "今天学到了",
        "学习",
        "📚",
        "courses",
        1,
        "节",
        "完整上完第一节文化课。",
    ),
    def(
        "first-job",
        "第一桶金",
        "工作",
        "🪙",
        "jobs",
        1,
        "班",
        "完整做完第一班工作。",
    ),
    def(
        "jobs-ten",
        "认真打工猪",
        "工作",
        "💼",
        "jobs",
        10,
        "班",
        "完成十班工作，班班都算数。",
    ),
    def(
        "jobs-hundred",
        "百班老手",
        "工作",
        "🧱",
        "jobs",
        100,
        "班",
        "完成一百班工作，积累自己的故事。",
    ),
    def(
        "first-trip",
        "出门看看",
        "旅行",
        "🧳",
        "trips",
        1,
        "趟",
        "完整完成第一次旅行。",
    ),
    def(
        "trips-ten",
        "远方常客",
        "旅行",
        "🌍",
        "trips",
        10,
        "趟",
        "完成十趟旅行，把见闻带回家。",
    ),
    def(
        "first-fish",
        "初次上钩",
        "收藏",
        "🐟",
        "fishCaught",
        1,
        "条",
        "第一条鱼真正放进鱼篓，才算收获。",
    ),
    def(
        "fish-five",
        "小小鱼类学家",
        "收藏",
        "🎣",
        "fishKinds",
        5,
        "种",
        "图鉴记录五种不同的鱼，卖掉或喂掉也不丢记录。",
    ),
    def(
        "souvenirs-three",
        "口袋里的远方",
        "收藏",
        "🐚",
        "souvenirKinds",
        3,
        "种",
        "图鉴记录三种不同的旅行纪念品。",
    ),
    def(
        "king",
        "加冕时刻",
        "晋升",
        "👑",
        "king",
        1,
        "次",
        "亲自完成猪猪王加冕，买到王冠还不算。",
    ),
    def(
        "devil",
        "小小恶魔",
        "晋升",
        "😈",
        "devil",
        1,
        "次",
        "亲自完成恶魔契约，调皮也有自己的徽章。",
    ),
    def(
        "grown-up",
        "长大啦",
        "成长",
        "🐷",
        "level",
        40,
        "级",
        "成长到四十级，迎来成年。",
    ),
    def(
        "fish-twenty",
        "水边博物学家",
        "收藏",
        "🎣",
        "fishKinds",
        20,
        "种",
        "图鉴记录二十种不同的鱼，卖掉或喂掉也保留记录。",
    ),
    def(
        "fish-hundred",
        "鱼篓满满",
        "收藏",
        "🐟",
        "fishCaught",
        100,
        "条",
        "累计捕获入袋一百条鱼，包含自动钓鱼；脱钩不算。",
    ),
    def(
        "souvenirs-ten",
        "行囊里的故事",
        "收藏",
        "🐚",
        "souvenirKinds",
        10,
        "种",
        "图鉴记录十种不同的旅行纪念品，同一种只算一次。",
    ),
];

#[allow(clippy::too_many_arguments)]
const fn def(
    key: &'static str,
    label: &'static str,
    group: &'static str,
    emoji: &'static str,
    metric: &'static str,
    target: i64,
    unit: &'static str,
    description: &'static str,
) -> AchievementDef {
    AchievementDef {
        key,
        label,
        group,
        emoji,
        metric,
        target,
        unit,
        description,
    }
}

pub fn achievement_by_key(key: &str) -> Option<&'static AchievementDef> {
    ACHIEVEMENTS.iter().find(|entry| entry.key == key)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementView {
    pub def: &'static AchievementDef,
    pub acquired: bool,
    pub progress: i64,
    pub first_at: Option<i64>,
    pub recovered: bool,
}

fn object(value: Option<&Value>) -> serde_json::Map<String, Value> {
    value
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

fn count(value: Option<&Value>) -> i64 {
    value
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .clamp(0, i64::MAX)
}

fn counter(save: &NativeSave, key: &str) -> i64 {
    let pig = save.pig.get("stats").and_then(Value::as_object);
    let owner = save.owner.get("stats").and_then(Value::as_object);
    let a = pig.and_then(|stats| stats.get(key)).map(|v| count(Some(v)));
    let b = owner
        .and_then(|stats| stats.get(key))
        .map(|v| count(Some(v)));
    a.unwrap_or(0).max(b.unwrap_or(0))
}

fn dex_has(save: &NativeSave, section: &str, key: &str) -> bool {
    save.owner
        .get("dex")
        .and_then(|dex| dex.get(section))
        .and_then(|section| section.get(key))
        .and_then(|record| record.get("count"))
        .map(|count| count.as_i64().unwrap_or(0) > 0)
        .unwrap_or(false)
}

fn dex_kinds(save: &NativeSave, section: &str) -> i64 {
    save.owner
        .get("dex")
        .and_then(|dex| dex.get(section))
        .and_then(Value::as_object)
        .map(|entries| {
            entries
                .values()
                .filter(|record| record.get("count").and_then(Value::as_i64).unwrap_or(0) > 0)
                .count() as i64
        })
        .unwrap_or(0)
}

pub fn progress_for(save: &NativeSave, def: &AchievementDef) -> i64 {
    match def.metric {
        "level" => i64::from(crate::growth::level_for(
            save.pig.get("xp").and_then(Value::as_i64).unwrap_or(0),
        )),
        "fishKinds" => dex_kinds(save, "fish"),
        "souvenirKinds" => {
            let dex = dex_kinds(save, "souvenirs");
            if dex > 0 {
                dex
            } else {
                save.owner
                    .get("souvenirs")
                    .and_then(Value::as_array)
                    .map(|entries| {
                        let mut keys: Vec<&str> = entries
                            .iter()
                            .filter_map(|entry| entry.get("key").and_then(Value::as_str))
                            .collect();
                        keys.sort_unstable();
                        keys.dedup();
                        keys.len() as i64
                    })
                    .unwrap_or(0)
            }
        }
        "king" | "devil" => {
            let form = save.pig.get("form").and_then(Value::as_str);
            if form == Some(def.metric) || dex_has(save, "forms", def.metric) {
                1
            } else {
                0
            }
        }
        other => counter(save, other),
    }
}

/// Sanitize the badge record without touching a valid unlock.
pub fn ensure(save: &mut NativeSave) {
    let owner = save.owner.as_object_mut().expect("owner object");
    let raw = object(owner.get("achievements"));
    let raw_unlocked = object(raw.get("unlocked"));
    let mut unlocked = serde_json::Map::new();
    for def in ACHIEVEMENTS {
        if let Some(record) = raw_unlocked.get(def.key).and_then(Value::as_object) {
            let first_at = record
                .get("firstAt")
                .and_then(Value::as_i64)
                .filter(|at| *at >= 0);
            let recovered = record
                .get("recovered")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                || first_at.is_none();
            unlocked.insert(
                def.key.to_string(),
                json!({"firstAt": first_at, "recovered": recovered}),
            );
        }
    }
    owner.insert(
        "achievements".to_string(),
        json!({
            "unlocked": unlocked,
            "totals": object(raw.get("totals")),
            "seen": object(raw.get("seen")),
            "events": raw.get("events").cloned().unwrap_or(Value::Null),
        }),
    );
}

/// Unlock every badge whose target is reached. Returns the new badges.
pub fn settle(save: &mut NativeSave, now_ms: i64) -> Vec<&'static AchievementDef> {
    settle_inner(save, now_ms, false)
}

/// Backfill historic badges without adding a memory line at startup.
pub fn settle_quiet(save: &mut NativeSave, now_ms: i64) -> Vec<&'static AchievementDef> {
    settle_inner(save, now_ms, true)
}

fn settle_inner(save: &mut NativeSave, now_ms: i64, quiet: bool) -> Vec<&'static AchievementDef> {
    ensure(save);
    let mut earned = Vec::new();
    for def in ACHIEVEMENTS {
        let unlocked = save
            .owner
            .get("achievements")
            .and_then(|a| a.get("unlocked"))
            .and_then(|u| u.get(def.key))
            .is_some();
        if unlocked || progress_for(save, def) < def.target {
            continue;
        }
        if let Some(unlocked) = save
            .owner
            .get_mut("achievements")
            .and_then(|a| a.get_mut("unlocked"))
            .and_then(Value::as_object_mut)
        {
            unlocked.insert(
                def.key.to_string(),
                json!({"firstAt": now_ms, "recovered": false}),
            );
        }
        earned.push(def);
    }
    if !earned.is_empty() && !quiet {
        let text = if earned.len() == 1 {
            format!("获得小猪徽章：{} {}", earned[0].emoji, earned[0].label)
        } else {
            let labels: Vec<String> = earned
                .iter()
                .take(3)
                .map(|def| format!("{} {}", def.emoji, def.label))
                .collect();
            format!("获得 {} 枚小猪徽章：{}", earned.len(), labels.join("、"))
        };
        let _ = crate::life::remember(save, &text, now_ms);
    }
    earned
}

pub fn view(save: &NativeSave) -> Vec<AchievementView> {
    ACHIEVEMENTS
        .iter()
        .map(|def| {
            let record = save
                .owner
                .get("achievements")
                .and_then(|a| a.get("unlocked"))
                .and_then(|u| u.get(def.key));
            let acquired = record.is_some();
            AchievementView {
                def,
                acquired,
                progress: if acquired {
                    def.target
                } else {
                    progress_for(save, def).min(def.target)
                },
                first_at: record
                    .and_then(|r| r.get("firstAt"))
                    .and_then(Value::as_i64),
                recovered: record
                    .and_then(|r| r.get("recovered"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner =
            json!({"coins": 100, "stats": {}, "dex": {"fish": {}, "souvenirs": {}, "forms": {}}});
        save.pig = json!({"xp": 0, "stats": {}, "form": null});
        save
    }

    #[test]
    fn badge_table_matches_the_old_nineteen() {
        assert_eq!(ACHIEVEMENTS.len(), 19);
        assert_eq!(ACHIEVEMENTS[0].key, "first-meal");
        assert_eq!(ACHIEVEMENTS[18].key, "souvenirs-ten");
        assert!(achievement_by_key("missing").is_none());
    }

    #[test]
    fn settle_unlocks_once_and_keeps_first_time() {
        let mut save = save();
        save.pig["stats"] = json!({"feeds": 1});
        let earned = settle(&mut save, 100);
        assert!(earned.iter().any(|def| def.key == "first-meal"));
        assert!(!earned.iter().any(|def| def.key == "grown-up"));
        assert!(
            !settle(&mut save, 200)
                .iter()
                .any(|def| def.key == "first-meal")
        );
        let view = view(&save);
        let first = view.iter().find(|v| v.def.key == "first-meal").unwrap();
        assert!(first.acquired);
        assert_eq!(first.first_at, Some(100));
        assert_eq!(first.progress, 1);
    }

    #[test]
    fn dex_kinds_and_forms_drive_badges() {
        let mut save = save();
        save.owner["dex"]["fish"] = json!({
            "a": {"count": 2}, "b": {"count": 1}, "c": {"count": 1}, "d": {"count": 1}, "e": {"count": 1}
        });
        save.owner["dex"]["forms"]["king"] = json!({"count": 1});
        let earned = settle(&mut save, 10);
        assert!(earned.iter().any(|def| def.key == "fish-five"));
        assert!(earned.iter().any(|def| def.key == "king"));
        assert!(!earned.iter().any(|def| def.key == "fish-twenty"));
    }

    #[test]
    fn level_and_relative_counters_work() {
        let mut save = save();
        save.pig["xp"] = json!(122 * 40 * 40);
        save.owner["stats"] = json!({"jobs": 10, "trips": 1});
        let earned = settle(&mut save, 0);
        let keys: Vec<_> = earned.iter().map(|def| def.key).collect();
        assert!(keys.contains(&"grown-up"));
        assert!(keys.contains(&"jobs-ten"));
        assert!(keys.contains(&"first-trip"));
    }
}
