//! Inventory-backed care during offline settlement.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::items::{ITEMS, Item, ItemKind};
use crate::save::NativeSave;

const HUNGRY: i64 = 25;
const DIRTY: i64 = 35;
const LONELY: i64 = 35;
const SATIETY_DECAY_PER_MINUTE: f64 = 0.08;
const DAY_MS: i64 = 86_400_000;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Meals {
    empty: bool,
    used: BTreeMap<&'static str, u32>,
}

#[derive(Clone, Copy)]
enum Need {
    Food,
    Bath,
    Toy,
}

impl Need {
    fn kind(self) -> ItemKind {
        match self {
            Self::Food => ItemKind::Food,
            Self::Bath => ItemKind::Bath,
            Self::Toy => ItemKind::Toy,
        }
    }

    fn field(self) -> &'static str {
        match self {
            Self::Food => "satiety",
            Self::Bath => "cleanliness",
            Self::Toy => "happiness",
        }
    }

    fn threshold(self) -> i64 {
        match self {
            Self::Food => HUNGRY,
            Self::Bath => DIRTY,
            Self::Toy => LONELY,
        }
    }
}

/// Each selected item has positive gain. Stop as soon as the need clears.
pub(super) fn care(save: &mut NativeSave, meals: &mut Meals, now_ms: i64) {
    for need in [Need::Food, Need::Bath, Need::Toy] {
        while let Some(value) = save.pig[need.field()]
            .as_i64()
            .filter(|v| *v <= need.threshold())
        {
            let Some(item) = choose_item(save, need, value) else {
                meals.empty |= matches!(need, Need::Food);
                break;
            };
            consume(save, item);
            apply(save, item);
            let (action, stat) = match need {
                Need::Food => {
                    save.pig["lastFedAt"] = Value::from(now_ms);
                    ("feed", "feeds")
                }
                Need::Bath => ("bathe", "baths"),
                Need::Toy => ("play", "plays"),
            };
            crate::life::bump_stat(save, stat, 1);
            if save.pig["cooldowns"].is_null() || save.pig["cooldowns"].is_object() {
                save.pig["cooldowns"][action] = Value::from(now_ms);
            }
            *meals.used.entry(item.key).or_default() += 1;
        }
    }
}

pub(super) fn summary(meals: &Meals) -> String {
    let mut entries: Vec<String> = meals
        .used
        .iter()
        .filter_map(|(key, count)| {
            let item = crate::items::item_by_key(key)?;
            Some(format!("{}{} ×{}", item.emoji, item.label, count))
        })
        .collect();
    if meals.empty {
        entries.push("背包里没吃的了".into());
    }
    if entries.is_empty() {
        String::new()
    } else {
        format!("离线照顾：{}", entries.join("、"))
    }
}

/// Estimate how long current food stock plus the satiety buffer can sustain care.
pub(super) fn sustain_ms(save: &NativeSave) -> i64 {
    if save.pig["isOfflineFeedEnabled"] == false {
        return 0;
    }
    let satiety = save.pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
    let buffer = (satiety.clamp(HUNGRY, 100) - HUNGRY) as f64;
    let inventory = save.owner.get("inventory").and_then(Value::as_object);
    let stock: f64 = ITEMS
        .iter()
        .filter(|item| item.kind == ItemKind::Food && !item.default && item.satiety > 0)
        .map(|item| {
            let count = inventory
                .and_then(|bag| bag.get(item.key))
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .max(0);
            f64::from(item.satiety.min(75)) * count as f64
        })
        .sum();
    if stock == 0. {
        return 0;
    }
    (((buffer + stock) / (SATIETY_DECAY_PER_MINUTE * 1440.0)) * DAY_MS as f64)
        .clamp(0.0, i64::MAX as f64) as i64
}

fn choose_item(save: &NativeSave, need: Need, value: i64) -> Option<&'static Item> {
    let bag = save.owner.get("inventory")?.as_object()?;
    ITEMS
        .iter()
        .filter(|item| {
            !item.default
                && item.kind == need.kind()
                && bag.get(item.key).and_then(Value::as_i64).unwrap_or(0) > 0
        })
        .filter_map(|item| {
            let gain = match need {
                Need::Food => item.satiety,
                Need::Bath => item.cleanliness,
                Need::Toy => item.happiness,
            };
            (gain > 0).then_some((item, gain))
        })
        .min_by_key(|(item, gain)| {
            let enough = value + i64::from(*gain) > need.threshold();
            (!enough, if enough { 0 } else { -*gain }, item.price)
        })
        .map(|(item, _)| item)
}

fn consume(save: &mut NativeSave, item: &Item) {
    let Some(bag) = save
        .owner
        .get_mut("inventory")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    let count = bag.get(item.key).and_then(Value::as_i64).unwrap_or(0);
    if count <= 1 {
        bag.remove(item.key);
    } else {
        bag.insert(item.key.to_string(), Value::from(count - 1));
    }
}

fn apply(save: &mut NativeSave, item: &Item) {
    for (key, delta) in [
        ("satiety", item.satiety),
        ("happiness", item.happiness),
        ("cleanliness", item.cleanliness),
    ] {
        if delta == 0 {
            continue;
        }
        let current = save.pig.get(key).and_then(Value::as_i64).unwrap_or(0);
        if let Some(pig) = save.pig.as_object_mut() {
            pig.insert(
                key.to_string(),
                Value::from((current + i64::from(delta)).clamp(0, 100)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample() -> NativeSave {
        let mut save = NativeSave::empty();
        save.pig = json!({"satiety": 20, "cleanliness": 20, "happiness": 20});
        save.owner = json!({"inventory": {"apple": 2, "soap": 1, "ball": 1, "balloon": 1}});
        save
    }

    #[test]
    fn care_prioritizes_food_bath_then_toy_and_consumes_inventory() {
        let mut save = sample();
        let mut meals = Meals::default();
        care(&mut save, &mut meals, 123);
        assert!(save.pig["satiety"].as_i64().unwrap() > 20);
        assert!(save.pig["cleanliness"].as_i64().unwrap() > 20);
        assert!(save.pig["happiness"].as_i64().unwrap() > 20);
        assert_eq!(save.owner["inventory"]["apple"], 1);
        assert!(save.owner["inventory"].get("soap").is_none());
        assert_eq!(save.owner["inventory"]["ball"], 1);
        assert!(save.owner["inventory"]["balloon"].is_null());
        assert!(summary(&meals).starts_with("离线照顾："));
    }

    #[test]
    fn care_does_not_consume_when_all_needs_are_above_threshold() {
        let mut save = sample();
        save.pig = json!({"satiety": 26, "cleanliness": 36, "happiness": 36});
        let before = save.owner.clone();
        let mut meals = Meals::default();
        care(&mut save, &mut meals, 123);
        assert_eq!(save.owner, before);
        assert_eq!(summary(&meals), "");
    }

    #[test]
    fn sustain_counts_positive_food_and_satiety_buffer_only() {
        let mut save = sample();
        let actual = sustain_ms(&save);
        assert!(actual > 0);
        save.owner["inventory"]["soap"] = json!(999);
        assert_eq!(sustain_ms(&save), actual);
    }

    #[test]
    fn summary_is_empty_without_consumption() {
        assert_eq!(summary(&Meals::default()), "");
    }
}
