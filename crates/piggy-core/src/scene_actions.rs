//! Actions the standalone desktop scene may apply when the panel is not running.
//!
//! The panel remains the preferred writer; the scene only falls back to these
//! helpers after the panel heartbeat goes stale.

use serde_json::Value;

use crate::items::{ItemKind, item_by_key};
use crate::save::NativeSave;

/// Feed result used by the scene to describe what happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedOutcome {
    pub key: String,
    pub label: &'static str,
    pub emoji: &'static str,
    pub satiety: u8,
    pub happiness: u8,
    pub cleanliness: u8,
}

fn adjust(pig: &mut Value, key: &str, delta: i16) -> u8 {
    let Some(object) = pig.as_object_mut() else {
        return 0;
    };
    let current = object.get(key).and_then(Value::as_u64).unwrap_or(0) as i64;
    let next = (current + i64::from(delta)).clamp(0, 100) as u8;
    object.insert(key.to_string(), Value::from(next));
    next
}

/// Pet the pig and return the resulting happiness.
pub fn pet(save: &mut NativeSave, amount: u8) -> u8 {
    adjust(&mut save.pig, "happiness", i16::from(amount))
}

/// Consume the first available food item and return the effect.
pub fn feed_first_food(save: &mut NativeSave) -> Option<FeedOutcome> {
    let inventory = save
        .owner
        .get("inventory")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let (item, count) = inventory.iter().find_map(|(key, count)| {
        let count = count.as_i64().unwrap_or(0);
        if count <= 0 {
            return None;
        }
        let item = item_by_key(key)?;
        (item.kind == ItemKind::Food).then_some((item, count))
    })?;

    {
        let owner = save.owner.as_object_mut()?;
        let inventory = owner.get_mut("inventory")?.as_object_mut()?;
        if count <= 1 {
            inventory.remove(item.key);
        } else {
            inventory.insert(item.key.to_string(), Value::from(count - 1));
        }
    }

    Some(FeedOutcome {
        key: item.key.to_string(),
        label: item.label,
        emoji: item.emoji,
        satiety: adjust(&mut save.pig, "satiety", item.satiety),
        happiness: adjust(&mut save.pig, "happiness", item.happiness),
        cleanliness: adjust(&mut save.pig, "cleanliness", item.cleanliness),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save_with(happiness: u64, satiety: u64) -> NativeSave {
        let mut save = NativeSave::empty();
        save.pig =
            serde_json::json!({"happiness": happiness, "satiety": satiety, "cleanliness": 50});
        save.owner = serde_json::json!({"inventory": {"apple": 2, "soap": 1}});
        save
    }

    #[test]
    fn pet_clamps_happiness_at_100() {
        let mut save = save_with(95, 60);
        assert_eq!(pet(&mut save, 10), 100);
        assert_eq!(save.pig["happiness"], 100);
    }

    #[test]
    fn feed_consumes_first_food_and_applies_effects() {
        let mut save = save_with(60, 60);
        let outcome = feed_first_food(&mut save).unwrap();
        assert_eq!(outcome.key, "apple");
        assert_eq!(outcome.satiety, 82);
        assert_eq!(outcome.happiness, 63);
        assert_eq!(save.owner["inventory"]["apple"], 1);
        assert_eq!(save.owner["inventory"]["soap"], 1);
        assert!(feed_first_food(&mut save).is_some());
        assert_eq!(save.owner["inventory"].get("apple"), None);
        assert!(feed_first_food(&mut save).is_none());
    }
}
