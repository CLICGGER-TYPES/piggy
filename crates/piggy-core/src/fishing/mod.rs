//! Fishing spots and rods, frozen from the old `data/fish.js`.

use serde_json::{Value, json};

use crate::dex_catalog::{DexEntry, FISH};
use crate::items::{ItemKind, item_by_key};
use crate::save::NativeSave;

pub mod automation;
pub mod fight;

/// Default maximum number of fish kept in the bag.
pub const FISH_BAG_CAP: usize = 100;

/// Per-save bag cap; old saves use the default. Clamped to a sane range.
pub fn fish_bag_cap(save: &NativeSave) -> usize {
    save.pig
        .get("fishBagCap")
        .and_then(Value::as_u64)
        .map(|cap| (cap as usize).clamp(20, 500))
        .unwrap_or(FISH_BAG_CAP)
}

/// Per-fish fight/size data from the old `data/fish.js`.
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rod {
    pub level: u8,
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub price: i64,
    pub difficulty: f32,
    pub rare: f32,
}

pub const RODS: &[Rod] = &[
    Rod {
        level: 1,
        key: "bamboo",
        label: "竹竿",
        emoji: "🎋",
        price: 0,
        difficulty: 1.6,
        rare: 0.8,
    },
    Rod {
        level: 2,
        key: "carbon",
        label: "碳素竿",
        emoji: "🎣",
        price: 800,
        difficulty: 1.4,
        rare: 1.0,
    },
    Rod {
        level: 3,
        key: "pro",
        label: "专业竿",
        emoji: "🪝",
        price: 2500,
        difficulty: 1.25,
        rare: 1.3,
    },
    Rod {
        level: 4,
        key: "legend",
        label: "传说竿",
        emoji: "🔱",
        price: 7000,
        difficulty: 1.1,
        rare: 1.5,
    },
];

pub fn spot_by_key(key: &str) -> Option<&'static Spot> {
    SPOTS.iter().find(|spot| spot.key == key)
}

pub fn owned_spots(save: &NativeSave) -> Vec<String> {
    let current = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("spot"))
        .and_then(Value::as_str)
        .unwrap_or("river")
        .to_string();
    let mut spots = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("spots"))
        .and_then(Value::as_array)
        .map(|spots| {
            spots
                .iter()
                .filter_map(Value::as_str)
                .filter(|key| SPOTS.iter().any(|spot| spot.key == *key))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    spots.push("river".to_string());
    spots.push(current);
    spots.sort();
    spots.dedup();
    spots
}

fn write_spots(save: &mut NativeSave, spots: &[String], current: &str) {
    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        fishing.insert(
            "spots".to_string(),
            Value::Array(spots.iter().map(|key| Value::from(key.as_str())).collect()),
        );
        fishing.insert("spot".to_string(), Value::from(current));
        pig.insert("fishing".to_string(), Value::Object(fishing));
    }
}

pub fn buy_spot(save: &mut NativeSave, key: &str, _now_ms: i64) -> Result<&'static Spot, String> {
    let spot = spot_by_key(key).ok_or("没有这个钓点")?;
    let mut spots = owned_spots(save);
    if spots.iter().any(|owned| owned == key) {
        return Err("已经拥有这个钓点".to_string());
    }
    let coins = save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
    if coins < spot.price {
        return Err("金币不足".to_string());
    }
    if let Some(owner) = save.owner.as_object_mut() {
        owner.insert("coins".to_string(), Value::from(coins - spot.price));
    }
    spots.push(key.to_string());
    spots.sort();
    write_spots(save, &spots, key);
    Ok(spot)
}

pub fn switch_spot(save: &mut NativeSave, key: &str) -> Result<&'static Spot, String> {
    let spot = spot_by_key(key).ok_or("没有这个钓点")?;
    let spots = owned_spots(save);
    if !spots.iter().any(|owned| owned == key) {
        return Err("还没有这个钓点".to_string());
    }
    write_spots(save, &spots, key);
    Ok(spot)
}

pub fn rod_by_level(level: u8) -> &'static Rod {
    RODS.iter()
        .find(|rod| rod.level == level)
        .unwrap_or(&RODS[0])
}

/// Rod levels the player owns. Old saves that only stored `fishing.rod` are
/// treated as owning that rod plus the starting bamboo rod.
pub fn owned_rods(save: &NativeSave) -> Vec<u8> {
    let current = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("rod"))
        .and_then(Value::as_u64)
        .and_then(|level| u8::try_from(level).ok())
        .unwrap_or(1);
    let mut rods = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("rods"))
        .and_then(Value::as_array)
        .map(|rods| {
            rods.iter()
                .filter_map(Value::as_u64)
                .filter_map(|level| u8::try_from(level).ok())
                .filter(|level| RODS.iter().any(|rod| rod.level == *level))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    rods.push(1);
    rods.push(current);
    rods.sort_unstable();
    rods.dedup();
    rods
}

fn write_rods(save: &mut NativeSave, rods: &[u8], current: u8) {
    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        fishing.insert(
            "rods".to_string(),
            Value::Array(rods.iter().map(|level| Value::from(*level)).collect()),
        );
        fishing.insert("rod".to_string(), Value::from(current));
        pig.insert("fishing".to_string(), Value::Object(fishing));
    }
}

pub fn buy_rod(save: &mut NativeSave, level: u8, _now_ms: i64) -> Result<&'static Rod, String> {
    let rod = RODS
        .iter()
        .find(|rod| rod.level == level)
        .ok_or("没有这根鱼竿")?;
    let mut rods = owned_rods(save);
    if rods.contains(&level) {
        return Err("已经拥有这根鱼竿".to_string());
    }
    let coins = save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
    if coins < rod.price {
        return Err("金币不足".to_string());
    }
    if let Some(owner) = save.owner.as_object_mut() {
        owner.insert("coins".to_string(), Value::from(coins - rod.price));
    }
    rods.push(level);
    rods.sort_unstable();
    write_rods(save, &rods, level);
    Ok(rod)
}

pub fn switch_rod(save: &mut NativeSave, level: u8) -> Result<&'static Rod, String> {
    let rod = RODS
        .iter()
        .find(|rod| rod.level == level)
        .ok_or("没有这根鱼竿")?;
    let rods = owned_rods(save);
    if !rods.contains(&level) {
        return Err("还没有这根鱼竿".to_string());
    }
    write_rods(save, &rods, level);
    Ok(rod)
}

pub fn buy_bait(
    save: &mut NativeSave,
    key: &str,
    quantity: u32,
    _now_ms: i64,
) -> Result<(String, i64), String> {
    let item = item_by_key(key).ok_or("没有这种鱼饵")?;
    if item.kind != ItemKind::Bait {
        return Err("这不是鱼饵".to_string());
    }
    let quantity = quantity.max(1);
    let total = item.price * i64::from(quantity);
    let coins = save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
    if coins < total {
        return Err("金币不足".to_string());
    }
    if let Some(owner) = save.owner.as_object_mut() {
        owner.insert("coins".to_string(), Value::from(coins - total));
        let mut inventory = owner
            .get("inventory")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let count = inventory.get(key).and_then(Value::as_i64).unwrap_or(0) + i64::from(quantity);
        inventory.insert(key.to_string(), Value::from(count));
        owner.insert("inventory".to_string(), Value::Object(inventory));
    }
    Ok((item.label.to_string(), total))
}

pub fn select_bait(save: &mut NativeSave, key: &str) -> Result<(), String> {
    if !["bait_worm", "bait_shrimp", "bait_glow"].contains(&key) {
        return Err("没有这种鱼饵".to_string());
    }
    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        fishing.insert("bait".to_string(), Value::from(key));
        pig.insert("fishing".to_string(), Value::Object(fishing));
    }
    Ok(())
}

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

pub fn bait_boost(bait_key: &str) -> f64 {
    match bait_key {
        "bait_shrimp" => 0.6,
        "bait_glow" => 1.5,
        _ => 0.0,
    }
}

/// Per-pull escape risk. Based on the old catch formula
/// `0.95 - difficulty * rod.difficulty * 0.0075`, then bait improves it and
/// repeated pulls make the fish more likely to shake free.
pub fn fish_escape_chance(key: &str, rod: &Rod, bait_key: &str, pulls: u32) -> f64 {
    let difficulty = fish_spec(key)
        .map(|fish| f64::from(fish.difficulty))
        .unwrap_or(30.);
    let catch = (0.95 - difficulty * f64::from(rod.difficulty) * 0.0075).max(0.2);
    let bait_bonus = bait_boost(bait_key).min(1.5) * 0.04;
    let base = (1.0 - catch - bait_bonus).max(0.02);
    (base * (1.0 + f64::from(pulls) * 0.12)).clamp(0.02, 0.9)
}

/// Deterministic roll in [0,1) for the panel's fixed-seed probes.
pub fn fishing_roll(seed: u64) -> (u64, f64) {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    (x, (x % 10_000) as f64 / 10_000.)
}

/// Rod/fish difficulty for the manual fight: progress per pull, decay per
/// half-second, and the total time window.
pub fn fish_fight_params(key: &str, rarity: &str, rod: &Rod) -> (u8, u8, u64) {
    let difficulty = fish_spec(key)
        .map(|fish| f64::from(fish.difficulty))
        .unwrap_or_else(|| match rarity {
            "uncommon" => 45.,
            "rare" => 65.,
            "legend" => 90.,
            _ => 30.,
        });
    let fish_factor = 0.8 + difficulty / 100.;
    let gain = (55. / f64::from(rod.difficulty) / fish_factor)
        .round()
        .clamp(10., 100.) as u8;
    let decay = (4. * f64::from(rod.difficulty) * (0.9 + difficulty / 200.))
        .round()
        .clamp(2., 24.) as u8;
    let seconds = 7 + u64::from(rod.level);
    (gain, decay, seconds)
}

/// Pick one fish available at this spot. Weights follow the old rarity ladder.
mod catches;
mod specs;
#[cfg(test)]
mod tests;

pub use catches::*;
pub use specs::*;
