//! Fishing spots and rods, frozen from the old `data/fish.js`.

use serde_json::{Value, json};

use crate::dex_catalog::{DexEntry, FISH};
use crate::items::{ItemKind, item_by_key};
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

/// Rod/fish difficulty for the manual fight: progress per pull, decay per
/// half-second, and the total time window.
pub fn fish_fight_params(rarity: &str, rod: &Rod) -> (u8, u8, u64) {
    let rarity_factor = match rarity {
        "uncommon" => 1.1,
        "rare" => 1.25,
        "legend" => 1.4,
        _ => 1.0,
    };
    let gain = (55. / f64::from(rod.difficulty) / rarity_factor)
        .round()
        .clamp(10., 100.) as u8;
    let decay = (4. * f64::from(rod.difficulty)).round().clamp(2., 20.) as u8;
    let seconds = 7 + u64::from(rod.level);
    (gain, decay, seconds)
}

/// Pick one fish available at this spot. Weights follow the old rarity ladder.
pub fn pick_fish(spot_key: &str, seed: u64) -> Option<&'static DexEntry> {
    pick_fish_with_boost(spot_key, seed, 0.)
}

pub fn pick_fish_with_boost(spot_key: &str, seed: u64, boost: f64) -> Option<&'static DexEntry> {
    let source = spot_source(spot_key);
    let candidates: Vec<&'static DexEntry> =
        FISH.iter().filter(|fish| fish.source == source).collect();
    if candidates.is_empty() {
        return None;
    }
    let weighted = |fish: &DexEntry| {
        let base = fish_weight(fish.rarity) as f64;
        let factor = match fish.rarity {
            "legend" => 1.0 + boost * 3.0,
            "rare" => 1.0 + boost * 2.0,
            "uncommon" => 1.0 + boost,
            _ => 1.0,
        };
        (base * factor).round().max(1.) as u64
    };
    let total: u64 = candidates.iter().map(|fish| weighted(fish)).sum();
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    let mut roll = x % total;
    for fish in candidates {
        let weight = weighted(fish);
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

pub fn fish_price(rarity: &str) -> i64 {
    match rarity {
        "uncommon" => 45,
        "rare" => 120,
        "legend" => 400,
        _ => 20,
    }
}

pub fn fish_feed_gain(rarity: &str) -> (i64, i64) {
    let price = fish_price(rarity);
    ((price / 2).min(60), (price / 10).min(30))
}

/// Deterministic size and price for a catch. Bigger fish are worth more.
pub fn fish_measure(rarity: &str, seed: u64) -> (i64, i64) {
    let (min_cm, max_cm): (i64, i64) = match rarity {
        "uncommon" => (15, 40),
        "rare" => (30, 80),
        "legend" => (60, 150),
        _ => (8, 25),
    };
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    let span = (max_cm - min_cm) as u64;
    let size = min_cm + ((x % (span + 1)) as i64);
    let ratio = (size - min_cm) as f64 / span.max(1) as f64;
    let price = ((fish_price(rarity) as f64) * (0.7 + 0.6 * ratio))
        .round()
        .max(1.) as i64;
    (size, price)
}

/// Read `sizeCm`/`price` from a bag entry, tolerating old saves that predate both.
pub fn fish_entry_measure(entry: &Value, index: u64) -> (i64, i64) {
    let rarity = entry
        .get("rarity")
        .and_then(Value::as_str)
        .unwrap_or("common");
    let seed = entry
        .get("caughtAt")
        .and_then(Value::as_u64)
        .unwrap_or(index)
        .wrapping_add(index);
    let (default_size, default_price) = fish_measure(rarity, seed);
    (
        entry
            .get("sizeCm")
            .and_then(Value::as_i64)
            .unwrap_or(default_size),
        entry
            .get("price")
            .and_then(Value::as_i64)
            .unwrap_or(default_price),
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FishSale {
    pub label: String,
    pub price: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FishFeed {
    pub label: String,
    pub satiety: i64,
    pub happiness: i64,
}

fn take_fish(save: &mut NativeSave, index: usize) -> Result<(String, String, String, i64), String> {
    let pig = save.pig.as_object_mut().ok_or("pig 不是对象")?;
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
    let entry = bag.get(index).ok_or("鱼篓里没有这条鱼")?.clone();
    if !entry.is_object() {
        return Err("鱼获数据无效".to_string());
    }
    bag.remove(index);
    fishing.insert("bag".to_string(), Value::Array(bag));
    pig.insert("fishing".to_string(), Value::Object(fishing));
    let (_, price) = fish_entry_measure(&entry, index as u64);
    Ok((
        entry
            .get("key")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        entry
            .get("label")
            .and_then(Value::as_str)
            .unwrap_or("鱼")
            .to_string(),
        entry
            .get("rarity")
            .and_then(Value::as_str)
            .unwrap_or("common")
            .to_string(),
        price,
    ))
}

pub fn sell_fish(save: &mut NativeSave, index: usize, _now_ms: i64) -> Result<FishSale, String> {
    let (_key, label, _rarity, price) = take_fish(save, index)?;
    if let Some(owner) = save.owner.as_object_mut() {
        let coins = owner.get("coins").and_then(Value::as_i64).unwrap_or(0) + price;
        owner.insert("coins".to_string(), Value::from(coins));
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let sales = stats.get("sales").and_then(Value::as_i64).unwrap_or(0) + 1;
        let earned = stats
            .get("coinsEarned")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            + price;
        stats.insert("sales".to_string(), Value::from(sales));
        stats.insert("coinsEarned".to_string(), Value::from(earned));
        owner.insert("stats".to_string(), Value::Object(stats));
    }
    Ok(FishSale { label, price })
}

pub fn feed_fish(save: &mut NativeSave, index: usize, _now_ms: i64) -> Result<FishFeed, String> {
    let (_key, label, rarity, _price) = take_fish(save, index)?;
    let (satiety_gain, happiness_gain) = fish_feed_gain(&rarity);
    if let Some(pig) = save.pig.as_object_mut() {
        let satiety = pig.get("satiety").and_then(Value::as_i64).unwrap_or(0);
        let happiness = pig.get("happiness").and_then(Value::as_i64).unwrap_or(0);
        pig.insert(
            "satiety".to_string(),
            Value::from((satiety + satiety_gain).clamp(0, 100)),
        );
        pig.insert(
            "happiness".to_string(),
            Value::from((happiness + happiness_gain).clamp(0, 100)),
        );
    }
    if let Some(owner) = save.owner.as_object_mut() {
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let fed = stats.get("fishFed").and_then(Value::as_i64).unwrap_or(0) + 1;
        stats.insert("fishFed".to_string(), Value::from(fed));
        owner.insert("stats".to_string(), Value::Object(stats));
    }
    Ok(FishFeed {
        label,
        satiety: satiety_gain,
        happiness: happiness_gain,
    })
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
        let (size_cm, price) = fish_measure(fish.rarity, now_ms as u64);
        bag.push(json!({
            "key": fish.key,
            "emoji": fish.emoji,
            "label": fish.label,
            "rarity": fish.rarity,
            "sizeCm": size_cm,
            "price": price,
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
            let at = now_ms + i64::from(index as u32);
            let (size_cm, price) = fish_measure(fish.rarity, at as u64);
            bag.push(json!({
                "key": fish.key,
                "emoji": fish.emoji,
                "label": fish.label,
                "rarity": fish.rarity,
                "sizeCm": size_cm,
                "price": price,
                "caughtAt": at,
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
    fn sell_and_feed_one_fish_use_the_same_bag() {
        let mut save = NativeSave::empty();
        save.pig = json!({
            "satiety": 20,
            "happiness": 50,
            "fishing": {"bag": [
                {"key": "fish_crucian", "label": "鲫鱼", "rarity": "common", "sizeCm": 12, "price": 20},
                {"key": "fish_sturgeon", "label": "鲟鱼", "rarity": "legend", "sizeCm": 80, "price": 400}
            ]}
        });
        save.owner =
            json!({"coins": 100, "stats": {}, "dex": {"fish": {"fish_crucian": {"count": 3}}}});

        let sale = sell_fish(&mut save, 0, 1_000).unwrap();
        assert_eq!(sale.price, 20);
        assert_eq!(save.owner["coins"], 120);
        assert_eq!(save.owner["stats"]["sales"], 1);
        assert_eq!(save.owner["stats"]["coinsEarned"], 20);
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 1);
        assert_eq!(save.owner["dex"]["fish"]["fish_crucian"]["count"], 3);

        let feed = feed_fish(&mut save, 0, 1_000).unwrap();
        assert_eq!(feed.satiety, 60);
        assert_eq!(feed.happiness, 30);
        assert_eq!(save.pig["satiety"], 80);
        assert_eq!(save.pig["happiness"], 80);
        assert_eq!(save.pig["fishing"]["bag"].as_array().unwrap().len(), 0);
        assert_eq!(save.owner["stats"]["fishFed"], 1);
        assert!(sell_fish(&mut save, 0, 1_000).is_err());
    }

    #[test]
    fn buys_bait_in_bulk() {
        let mut save = NativeSave::empty();
        save.owner = json!({"coins": 100, "inventory": {"bait_worm": 1}});
        let (label, total) = buy_bait(&mut save, "bait_worm", 5, 1_000).unwrap();
        assert_eq!(label, "蚯蚓鱼饵");
        assert_eq!(total, 25);
        assert_eq!(save.owner["coins"], 75);
        assert_eq!(save.owner["inventory"]["bait_worm"], 6);
        assert!(buy_bait(&mut save, "bait_worm", 100, 1_000).is_err());
        assert!(buy_bait(&mut save, "apple", 1, 1_000).is_err());
    }

    #[test]
    fn buys_switches_spots() {
        let mut save = NativeSave::empty();
        save.pig = json!({"fishing": {"spot": "river", "spots": ["river"]}});
        save.owner = json!({"coins": 2_000});
        let spot = buy_spot(&mut save, "lake", 1_000).unwrap();
        assert_eq!(spot.key, "lake");
        assert_eq!(save.owner["coins"], 500);
        assert_eq!(owned_spots(&save), vec!["lake", "river"]);
        assert_eq!(save.pig["fishing"]["spot"], "lake");
        switch_spot(&mut save, "river").unwrap();
        assert_eq!(save.pig["fishing"]["spot"], "river");
        assert!(buy_spot(&mut save, "lake", 1_000).is_err());
        assert!(switch_spot(&mut save, "sea").is_err());
    }

    #[test]
    fn buys_switches_rods_and_selects_bait() {
        let mut save = NativeSave::empty();
        save.pig = json!({"fishing": {"rod": 1, "rods": [1], "bag": []}});
        save.owner = json!({"coins": 1000});
        let rod = buy_rod(&mut save, 2, 1_000).unwrap();
        assert_eq!(rod.level, 2);
        assert_eq!(save.owner["coins"], 200);
        assert_eq!(owned_rods(&save), vec![1, 2]);
        assert_eq!(save.pig["fishing"]["rod"], 2);
        switch_rod(&mut save, 1).unwrap();
        assert_eq!(save.pig["fishing"]["rod"], 1);
        select_bait(&mut save, "bait_glow").unwrap();
        assert_eq!(save.pig["fishing"]["bait"], "bait_glow");
        assert!(buy_rod(&mut save, 2, 1_000).is_err());
        assert!(switch_rod(&mut save, 4).is_err());
        assert!(select_bait(&mut save, "nope").is_err());
    }

    #[test]
    fn rod_and_bait_change_fight_and_rarity_weights() {
        let bamboo = &RODS[0];
        let legend = &RODS[3];
        let (gain, decay, seconds) = fish_fight_params("common", bamboo);
        assert_eq!(gain, 34);
        assert_eq!(decay, 6);
        assert_eq!(seconds, 8);
        let (legend_gain, legend_decay, legend_seconds) = fish_fight_params("legend", legend);
        assert!(legend_gain >= 30);
        assert!(legend_decay < decay);
        assert!(legend_seconds > seconds);
        assert!(bait_boost("bait_glow") > bait_boost("bait_shrimp"));
        assert!(pick_fish_with_boost("river", 9, 1.5).is_some());
    }

    #[test]
    fn fish_measure_is_deterministic_and_rarity_scaled() {
        let (small, cheap) = fish_measure("common", 7);
        let (large, expensive) = fish_measure("legend", 7);
        assert!((8..=25).contains(&small));
        assert!((60..=150).contains(&large));
        assert!(cheap >= 14);
        assert!(expensive > cheap);
        assert_eq!(fish_measure("rare", 99), fish_measure("rare", 99));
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
