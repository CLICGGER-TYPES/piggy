//! Automatic-fishing upgrades and the waiting basket.
//!
//! The toggle keeps catching on its existing cadence; this module adds the
//! 30/60-minute choice, three upgrade tracks, a capped waiting basket and the
//! explicit collect step, matching the old automatic-fishing loop.

use serde_json::{Value, json};

use crate::save::NativeSave;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AutoUpgrade {
    pub key: &'static str,
    pub label: &'static str,
    pub price: i64,
    pub value: i64,
}

pub const BASKET: &[AutoUpgrade] = &[
    AutoUpgrade {
        key: "basket",
        label: "普通抄网",
        price: 0,
        value: 10,
    },
    AutoUpgrade {
        key: "basket",
        label: "顺手抄网",
        price: 1500,
        value: 20,
    },
    AutoUpgrade {
        key: "basket",
        label: "轻巧抄网",
        price: 4000,
        value: 35,
    },
];

pub const DURATION: &[AutoUpgrade] = &[
    AutoUpgrade {
        key: "duration",
        label: "30 分钟档",
        price: 0,
        value: 30,
    },
    AutoUpgrade {
        key: "duration",
        label: "60 分钟档",
        price: 2000,
        value: 60,
    },
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AutoView {
    pub basket_level: usize,
    pub duration_level: usize,
    pub capacity: usize,
    pub stock: usize,
    pub minutes: i64,
    pub choices: Vec<i64>,
    pub upgrades: Vec<AutoUpgrade>,
}

fn automation(save: &NativeSave) -> serde_json::Map<String, Value> {
    save.pig
        .get("fishing")
        .and_then(|fishing| fishing.get("automation"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

fn level(save: &NativeSave, key: &str) -> usize {
    automation(save)
        .get(key)
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize
}

pub fn capacity(save: &NativeSave) -> usize {
    BASKET
        .get(level(save, "basket").min(BASKET.len() - 1))
        .map(|entry| entry.value as usize)
        .unwrap_or(10)
}

pub fn stock(save: &NativeSave) -> Vec<Value> {
    automation(save)
        .get("stock")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

pub fn view(save: &NativeSave) -> AutoView {
    let duration_level = level(save, "duration").min(DURATION.len() - 1);
    let minutes = save
        .pig
        .get("autoFishEvery")
        .and_then(Value::as_i64)
        .map(|every| every / 60_000)
        .filter(|minutes| *minutes > 0)
        .unwrap_or(30);
    let choices = DURATION
        .iter()
        .take(duration_level + 1)
        .map(|entry| entry.value)
        .collect();
    let mut upgrades = Vec::new();
    if let Some(next) = BASKET.get(level(save, "basket") + 1) {
        upgrades.push(*next);
    }
    if let Some(next) = DURATION.get(duration_level + 1) {
        upgrades.push(*next);
    }
    AutoView {
        basket_level: level(save, "basket"),
        duration_level,
        capacity: capacity(save),
        stock: stock(save).len(),
        minutes,
        choices,
        upgrades,
    }
}

pub fn buy_upgrade(save: &mut NativeSave, key: &str) -> Result<i64, String> {
    let (index, entry) = if key == "basket" {
        let current = level(save, "basket");
        let next = BASKET
            .get(current + 1)
            .ok_or_else(|| "抄网已满级".to_string())?;
        (current + 1, *next)
    } else if key == "duration" {
        let current = level(save, "duration");
        let next = DURATION
            .get(current + 1)
            .ok_or_else(|| "时长已满级".to_string())?;
        (current + 1, *next)
    } else {
        return Err("未知升级".to_string());
    };
    let coins = save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
    if coins < entry.price {
        return Err(format!("金币不足，需要 {}", entry.price));
    }
    if let Some(owner) = save.owner.as_object_mut() {
        owner.insert("coins".to_string(), json!(coins - entry.price));
    }
    if let Some(pig) = save.pig.as_object_mut() {
        let fishing = pig.entry("fishing").or_insert_with(|| json!({}));
        if let Some(fishing) = fishing.as_object_mut() {
            let automation = fishing
                .entry("automation")
                .or_insert_with(|| json!({"basket":0,"duration":0,"stock":[]}));
            if let Some(automation) = automation.as_object_mut() {
                automation.insert(key.to_string(), json!(index));
            }
        }
    }
    Ok(coins - entry.price)
}

/// Move waiting fish into the bag, respecting the existing bag cap.
pub fn collect(save: &mut NativeSave) -> (usize, usize) {
    let mut waiting = stock(save);
    if waiting.is_empty() {
        return (0, 0);
    }
    let cap = crate::fishing::fish_bag_cap(save);
    let bag_len = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("bag"))
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    let room = cap.saturating_sub(bag_len);
    let take = waiting.len().min(room);
    let moved: Vec<Value> = waiting.drain(..take).collect();
    if let Some(pig) = save.pig.as_object_mut() {
        let fishing = pig.entry("fishing").or_insert_with(|| json!({}));
        if let Some(fishing) = fishing.as_object_mut() {
            let mut bag = fishing
                .get("bag")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            bag.extend(moved);
            fishing.insert("bag".to_string(), Value::Array(bag));
            let automation = fishing
                .entry("automation")
                .or_insert_with(|| json!({"basket":0,"duration":0,"stock":[]}));
            if let Some(automation) = automation.as_object_mut() {
                automation.insert("stock".to_string(), Value::Array(waiting.clone()));
            }
        }
    }
    (take, waiting.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save() -> NativeSave {
        let mut save = NativeSave::empty();
        save.owner = json!({"coins": 5000});
        save.pig = json!({
            "xp": 0,
            "fishing": {
                "bag": [],
                "automation": {"basket":0,"duration":0,"stock":[]}
            },
            "autoFishEvery": 1_800_000
        });
        save
    }

    #[test]
    fn choices_and_upgrades_follow_levels() {
        let mut save = save();
        let initial = view(&save);
        assert_eq!(initial.choices, vec![30]);
        assert_eq!(initial.capacity, 10);
        buy_upgrade(&mut save, "duration").unwrap();
        assert_eq!(view(&save).choices, vec![30, 60]);
        buy_upgrade(&mut save, "basket").unwrap();
        assert_eq!(capacity(&save), 20);
        assert!(buy_upgrade(&mut save, "duration").is_err());
    }

    #[test]
    fn collect_respects_bag_cap_and_leaves_the_rest() {
        let mut save = save();
        save.pig["fishBagCap"] = json!(20);
        let mut entries = Vec::new();
        for i in 0..25 {
            entries.push(json!({"key": format!("a{i}")}));
        }
        save.pig["fishing"]["automation"]["stock"] = json!(entries);
        let (moved, left) = collect(&mut save);
        assert_eq!((moved, left), (20, 5));
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 20);
        assert_eq!(stock(&save).len(), 5);
    }
}
