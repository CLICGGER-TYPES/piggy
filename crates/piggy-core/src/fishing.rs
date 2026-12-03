//! Fishing spots and rods, frozen from the old `data/fish.js`.

use serde_json::{Value, json};

use crate::dex_catalog::{DexEntry, FISH};
use crate::save::NativeSave;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub price: i64,
}

pub const SPOTS: &[Spot] = &[
    Spot {
        key: "river",
        label: "小河",
        emoji: "🏞",
        price: 0,
    },
    Spot {
        key: "lake",
        label: "湖",
        emoji: "🏕",
        price: 1500,
    },
    Spot {
        key: "sea",
        label: "海边",
        emoji: "🏖",
        price: 4000,
    },
    Spot {
        key: "night",
        label: "夜潭",
        emoji: "🌌",
        price: 9000,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rod {
    pub level: u8,
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub price: i64,
}

pub const RODS: &[Rod] = &[
    Rod {
        level: 1,
        key: "bamboo",
        label: "竹竿",
        emoji: "🎋",
        price: 0,
    },
    Rod {
        level: 2,
        key: "carbon",
        label: "碳素竿",
        emoji: "🎣",
        price: 800,
    },
    Rod {
        level: 3,
        key: "pro",
        label: "专业竿",
        emoji: "🪝",
        price: 2500,
    },
    Rod {
        level: 4,
        key: "legend",
        label: "传说竿",
        emoji: "🔱",
        price: 7000,
    },
];

const AUTO_FISH_EVERY_MS: i64 = 30 * 60 * 1_000;

fn spot_source(spot_key: &str) -> &'static str {
    match spot_key {
        "lake" => "湖泊",
        "sea" => "海边",
        "night" => "夜钓",
        _ => "河流",
    }
}

fn fish_weight(rarity: &str) -> u64 {
    match rarity {
        "uncommon" => 140,
        "rare" => 25,
        "legend" => 2,
        _ => 600,
    }
}

/// Pick one fish available at this spot. Weights follow the old rarity ladder.
pub fn pick_fish(spot_key: &str, seed: u64) -> Option<&'static DexEntry> {
    let source = spot_source(spot_key);
    let candidates: Vec<&'static DexEntry> =
        FISH.iter().filter(|fish| fish.source == source).collect();
    if candidates.is_empty() {
        return None;
    }
    let total: u64 = candidates.iter().map(|fish| fish_weight(fish.rarity)).sum();
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    let mut roll = x % total;
    for fish in candidates {
        let weight = fish_weight(fish.rarity);
        if roll < weight {
            return Some(fish);
        }
        roll -= weight;
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoFishCatch {
    pub label: String,
    pub emoji: &'static str,
    pub rarity: &'static str,
    pub count: u32,
    pub next_at: i64,
}

/// Record one manually caught fish. Uses the same save fields as automatic
/// catches, but does not touch the auto-fishing clock or trip counters.
pub fn award_manual_fish(
    save: &mut NativeSave,
    fish_key: &str,
    now_ms: i64,
) -> Option<AutoFishCatch> {
    let fish = FISH.iter().find(|fish| fish.key == fish_key)?;
    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let mut bag = fishing
            .get("bag")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        bag.push(json!({
            "key": fish.key,
            "emoji": fish.emoji,
            "label": fish.label,
            "rarity": fish.rarity,
            "caughtAt": now_ms,
        }));
        let seq = fishing.get("seq").and_then(Value::as_i64).unwrap_or(0) + 1;
        fishing.insert("bag".to_string(), Value::Array(bag));
        fishing.insert("seq".to_string(), Value::from(seq));
        pig.insert("fishing".to_string(), Value::Object(fishing));
    }
    if let Some(owner) = save.owner.as_object_mut() {
        let mut dex = owner
            .get("dex")
            .cloned()
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let Some(root) = dex.as_object_mut() {
            let mut fish_section = root
                .get("fish")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let mut record = fish_section
                .get(fish.key)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
            record.insert("count".to_string(), Value::from(count));
            record.insert("label".to_string(), Value::from(fish.label));
            record.insert("emoji".to_string(), Value::from(fish.emoji));
            record.insert("rarity".to_string(), Value::from(fish.rarity));
            record
                .entry("firstAt".to_string())
                .or_insert(Value::from(now_ms));
            fish_section.insert(fish.key.to_string(), Value::Object(record));
            root.insert("fish".to_string(), Value::Object(fish_section));
        }
        owner.insert("dex".to_string(), dex);
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let caught = stats.get("fishCaught").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("fishCaught".to_string(), Value::from(caught));
        owner.insert("stats".to_string(), Value::Object(stats));
    }
    Some(AutoFishCatch {
        label: fish.label.to_string(),
        emoji: fish.emoji,
        rarity: fish.rarity,
        count: 1,
        next_at: 0,
    })
}

/// Settle automatic fishing that became due at or before `now_ms`.
/// `limit` caps catch-up after a long offline gap.
pub fn catch_auto_fish(save: &mut NativeSave, now_ms: i64, limit: u32) -> Option<AutoFishCatch> {
    let enabled = save
        .pig
        .get("autoFish")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !enabled {
        return None;
    }
    let next_at = save
        .pig
        .get("autoFishAt")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let every = save
        .pig
        .get("autoFishEvery")
        .and_then(Value::as_i64)
        .filter(|every| *every > 0)
        .unwrap_or(AUTO_FISH_EVERY_MS);
    if next_at <= 0 || now_ms < next_at {
        return None;
    }
    let count = (((now_ms - next_at) / every) + 1).clamp(1, i64::from(limit.max(1))) as u32;
    let spot = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("spot"))
        .and_then(Value::as_str)
        .unwrap_or("river");
    let mut caught = Vec::new();
    for index in 0..count {
        if let Some(fish) = pick_fish(
            spot,
            (now_ms as u64).wrapping_add(u64::from(index) * 0x9e37_79b9),
        ) {
            caught.push(fish);
        }
    }
    let first = *caught.first()?;
    let next_at = now_ms + every;

    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let mut bag = fishing
            .get("bag")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let seq = fishing.get("seq").and_then(Value::as_i64).unwrap_or(0);
        for (index, fish) in caught.iter().enumerate() {
            bag.push(json!({
                "key": fish.key,
                "emoji": fish.emoji,
                "label": fish.label,
                "rarity": fish.rarity,
                "caughtAt": now_ms + i64::from(index as u32),
            }));
        }
        fishing.insert("bag".to_string(), Value::Array(bag));
        fishing.insert("seq".to_string(), Value::from(seq + i64::from(count)));
        pig.insert("fishing".to_string(), Value::Object(fishing));
        pig.insert("autoFishAt".to_string(), Value::from(next_at));
    }

    if let Some(owner) = save.owner.as_object_mut() {
        let mut dex = owner
            .get("dex")
            .cloned()
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        if let Some(root) = dex.as_object_mut() {
            let mut fish_section = root
                .get("fish")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default();
            for fish in &caught {
                let mut record = fish_section
                    .get(fish.key)
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                let count = record.get("count").and_then(Value::as_i64).unwrap_or(0) + 1;
                record.insert("count".to_string(), Value::from(count));
                record.insert("label".to_string(), Value::from(fish.label));
                record.insert("emoji".to_string(), Value::from(fish.emoji));
                record.insert("rarity".to_string(), Value::from(fish.rarity));
                record
                    .entry("firstAt".to_string())
                    .or_insert(Value::from(now_ms));
                fish_section.insert(fish.key.to_string(), Value::Object(record));
            }
            root.insert("fish".to_string(), Value::Object(fish_section));
        }
        owner.insert("dex".to_string(), dex);
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let caught_total =
            stats.get("fishCaught").and_then(Value::as_i64).unwrap_or(0) + i64::from(count);
        let trips = stats
            .get("fishingAuto")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            + 1;
        stats.insert("fishCaught".to_string(), Value::from(caught_total));
        stats.insert("fishingAuto".to_string(), Value::from(trips));
        owner.insert("stats".to_string(), Value::Object(stats));
    }

    Some(AutoFishCatch {
        label: first.label.to_string(),
        emoji: first.emoji,
        rarity: first.rarity,
        count,
        next_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_and_rods_match_the_old_tables() {
        assert_eq!(SPOTS.len(), 4);
        assert_eq!(RODS.len(), 4);
        assert_eq!(SPOTS[0].key, "river");
        assert_eq!(SPOTS[0].price, 0);
        assert_eq!(RODS[0].level, 1);
        assert_eq!(RODS.last().unwrap().price, 7000);
    }
    #[test]
    fn picks_fish_from_the_requested_spot() {
        for spot in ["river", "lake", "sea", "night"] {
            let fish = pick_fish(spot, 7).unwrap();
            let source = match spot {
                "lake" => "湖泊",
                "sea" => "海边",
                "night" => "夜钓",
                _ => "河流",
            };
            assert_eq!(fish.source, source);
        }
    }

    #[test]
    fn manual_fish_records_the_same_bag_and_dex_fields() {
        let mut save = NativeSave::empty();
        save.pig = json!({"fishing": {"spot": "river", "seq": 0, "bag": []}});
        save.owner = json!({"dex": {}, "stats": {}});
        let catch = award_manual_fish(&mut save, "fish_crucian", 1_000).unwrap();
        assert_eq!(catch.label, "鲫鱼");
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
        assert_eq!(save.pig["fishing"]["seq"], 1);
        assert_eq!(save.owner["dex"]["fish"]["fish_crucian"]["count"], 1);
        assert_eq!(save.owner["stats"]["fishCaught"], 1);
        assert!(save.pig.get("autoFishAt").is_none());
        assert!(award_manual_fish(&mut save, "missing", 1_000).is_none());
    }

    #[test]
    fn auto_fish_settles_due_cycles_and_records_dex() {
        let mut save = NativeSave::empty();
        save.pig = json!({
            "autoFish": true,
            "autoFishAt": 1_000,
            "autoFishEvery": 6_000,
            "fishing": {"spot": "river", "seq": 0, "bag": []}
        });
        save.owner = json!({"dex": {}, "stats": {}});
        let catch = catch_auto_fish(&mut save, 13_500, 8).unwrap();
        assert_eq!(catch.count, 3);
        assert_eq!(save.pig["autoFishAt"], 19_500);
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 3);
        assert_eq!(save.owner["stats"]["fishCaught"], 3);
        let key = save.pig["fishing"]["bag"][0]["key"].as_str().unwrap();
        assert!(save.owner["dex"]["fish"][key]["count"].as_i64().unwrap() >= 1);
    }

    #[test]
    fn auto_fish_does_nothing_when_off_or_not_due() {
        let mut save = NativeSave::empty();
        save.pig = json!({
            "autoFish": false,
            "autoFishAt": 1_000,
            "autoFishEvery": 6_000
        });
        assert!(catch_auto_fish(&mut save, 20_000, 1).is_none());
        save.pig["autoFish"] = json!(true);
        assert!(catch_auto_fish(&mut save, 500, 1).is_none());
    }
}
