use super::*;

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

/// Use the actual value of the catch, including the size bonus. Native stats
/// are whole points, so the preview and settlement round down together.
pub fn fish_feed_gain(price: i64) -> (i64, i64) {
    let price = price.max(0);
    ((price / 2).min(60), (price / 10).min(30))
}

/// Deterministic size and price for a catch. Bigger fish are worth more.
pub fn fish_measure(key: &str, rarity: &str, seed: u64) -> (i64, i64) {
    let (min_cm, max_cm, base_price) = if let Some(spec) = fish_spec(key) {
        (i64::from(spec.min_cm), i64::from(spec.max_cm), spec.price)
    } else {
        let (min_cm, max_cm) = match rarity {
            "uncommon" => (15, 40),
            "rare" => (30, 80),
            "legend" => (60, 150),
            _ => (8, 25),
        };
        (min_cm, max_cm, fish_price(rarity))
    };
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    let span = (max_cm - min_cm).max(1) as u64;
    let size = min_cm + ((x % (span + 1)) as i64);
    let ratio = (size - min_cm) as f64 / span as f64;
    let price = ((base_price as f64) * (0.7 + 0.6 * ratio)).round().max(1.) as i64;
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
    let key = entry.get("key").and_then(Value::as_str).unwrap_or("");
    let (default_size, default_price) = fish_measure(key, rarity, seed);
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
pub struct FishSaleBatch {
    pub count: usize,
    pub coins: i64,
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

/// Sell every fish in the bag in one write.
pub fn sell_all_fish(save: &mut NativeSave, now_ms: i64) -> Result<FishSaleBatch, String> {
    let len = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("bag"))
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    if len == 0 {
        return Err("鱼篓是空的".to_string());
    }
    let indices: Vec<usize> = (0..len).collect();
    sell_fish_selected(save, &indices, now_ms)
}

/// Sell the selected bag indices in one write.
pub fn sell_fish_selected(
    save: &mut NativeSave,
    indices: &[usize],
    _now_ms: i64,
) -> Result<FishSaleBatch, String> {
    let mut selected = indices.to_vec();
    selected.sort_unstable();
    selected.dedup();
    if selected.is_empty() {
        return Err("没有选中鱼".to_string());
    }
    let bag = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("bag"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if selected.iter().any(|index| *index >= bag.len()) {
        return Err("选中的鱼已不存在".to_string());
    }
    let mut coins = 0i64;
    for index in &selected {
        coins += fish_entry_measure(&bag[*index], *index as u64).1;
    }
    let selected_set: std::collections::HashSet<usize> = selected.iter().copied().collect();
    let remaining: Vec<Value> = bag
        .into_iter()
        .enumerate()
        .filter(|(index, _)| !selected_set.contains(index))
        .map(|(_, entry)| entry)
        .collect();
    if let Some(pig) = save.pig.as_object_mut() {
        let mut fishing = pig
            .get("fishing")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        fishing.insert("bag".to_string(), Value::Array(remaining));
        pig.insert("fishing".to_string(), Value::Object(fishing));
    }
    if let Some(owner) = save.owner.as_object_mut() {
        let current = owner.get("coins").and_then(Value::as_i64).unwrap_or(0);
        owner.insert("coins".to_string(), Value::from(current + coins));
        let mut stats = owner
            .get("stats")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let sales = stats.get("sales").and_then(Value::as_i64).unwrap_or(0) + selected.len() as i64;
        let earned = stats
            .get("coinsEarned")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            + coins;
        stats.insert("sales".to_string(), Value::from(sales));
        stats.insert("coinsEarned".to_string(), Value::from(earned));
        owner.insert("stats".to_string(), Value::Object(stats));
    }
    Ok(FishSaleBatch {
        count: selected.len(),
        coins,
    })
}

pub fn feed_fish(save: &mut NativeSave, index: usize, _now_ms: i64) -> Result<FishFeed, String> {
    let (_key, label, _, price) = take_fish(save, index)?;
    let (satiety_gain, happiness_gain) = fish_feed_gain(price);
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
    let (size_cm, price) = fish_measure(fish.key, fish.rarity, now_ms as u64);
    let bag_cap = fish_bag_cap(save);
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
        if bag.len() >= bag_cap {
            return None;
        }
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
        let max_cm = stats
            .get("maxFishCm")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(size_cm);
        stats.insert("maxFishCm".to_string(), Value::from(max_cm));
        let mut buckets = stats
            .get("fishSizeBuckets")
            .and_then(Value::as_array)
            .map(|values| {
                let mut buckets = [0i64; 6];
                for (index, value) in values.iter().take(6).enumerate() {
                    buckets[index] = value.as_i64().unwrap_or(0);
                }
                buckets
            })
            .unwrap_or([0; 6]);
        buckets[crate::stats::size_bucket(size_cm)] += 1;
        stats.insert("fishSizeBuckets".to_string(), serde_json::json!(buckets));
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
    let stock_len = crate::fishing::automation::stock(save).len();
    let count =
        count.min(crate::fishing::automation::capacity(save).saturating_sub(stock_len) as u32);
    if count == 0 {
        return None;
    }
    let spot = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("spot"))
        .and_then(Value::as_str)
        .unwrap_or("river");
    let mut caught = Vec::new();
    let mut max_size = 0i64;
    let mut size_buckets = [0i64; 6];
    let mut caught_history = Vec::new();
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
        let seq = fishing.get("seq").and_then(Value::as_i64).unwrap_or(0);
        let mut stock = fishing
            .get("automation")
            .and_then(|automation| automation.get("stock"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for (index, fish) in caught.iter().enumerate() {
            let at = now_ms + i64::from(index as u32);
            let (size_cm, price) = fish_measure(fish.key, fish.rarity, at as u64);
            max_size = max_size.max(size_cm);
            size_buckets[crate::stats::size_bucket(size_cm)] += 1;
            caught_history.push(json!({
                "at": at,
                "key": fish.key,
                "rarity": fish.rarity,
                "sizeCm": size_cm,
            }));
            stock.push(json!({
                "key": fish.key,
                "emoji": fish.emoji,
                "label": fish.label,
                "rarity": fish.rarity,
                "sizeCm": size_cm,
                "price": price,
                "caughtAt": at,
            }));
        }
        let mut automation = fishing
            .get("automation")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        automation.insert("version".to_string(), json!(1));
        automation
            .entry("basket".to_string())
            .or_insert_with(|| json!(0));
        automation
            .entry("duration".to_string())
            .or_insert_with(|| json!(0));
        automation.insert("stock".to_string(), Value::Array(stock));
        fishing.insert("automation".to_string(), Value::Object(automation));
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
        let max_cm = stats
            .get("maxFishCm")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(max_size);
        stats.insert("maxFishCm".to_string(), Value::from(max_cm));
        let mut buckets = stats
            .get("fishSizeBuckets")
            .and_then(Value::as_array)
            .map(|values| {
                let mut buckets = [0i64; 6];
                for (index, value) in values.iter().take(6).enumerate() {
                    buckets[index] = value.as_i64().unwrap_or(0);
                }
                buckets
            })
            .unwrap_or([0; 6]);
        for (index, count) in size_buckets.iter().enumerate() {
            buckets[index] += count;
        }
        stats.insert("fishSizeBuckets".to_string(), serde_json::json!(buckets));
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
