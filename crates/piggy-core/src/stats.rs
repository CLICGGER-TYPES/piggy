//! Read-only summaries of save data for the panel stats page.

use serde_json::Value;

use crate::fishing::fish_entry_measure;
use crate::save::NativeSave;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CoinStats {
    pub coins: i64,
    pub income: i64,
    pub expense: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FishingStats {
    pub caught: i64,
    pub max_cm: i64,
    pub common: i64,
    pub uncommon: i64,
    pub rare: i64,
    pub legend: i64,
    pub unknown: i64,
    /// <20, 20-39, 40-59, 60-79, 80-99, 100+ cm
    pub size_buckets: [i64; 6],
}

pub fn coin_stats(save: &NativeSave) -> CoinStats {
    let stats = save.owner.get("stats");
    CoinStats {
        coins: save.owner.get("coins").and_then(Value::as_i64).unwrap_or(0),
        income: stats
            .and_then(|stats| stats.get("coinIncome"))
            .or_else(|| stats.and_then(|stats| stats.get("coinsEarned")))
            .and_then(Value::as_i64)
            .unwrap_or(0),
        expense: stats
            .and_then(|stats| stats.get("coinExpense"))
            .and_then(Value::as_i64)
            .unwrap_or(0),
    }
}

pub fn has_fish_history(save: &NativeSave) -> bool {
    save.owner
        .get("stats")
        .and_then(|stats| stats.get("fishHistory"))
        .and_then(Value::as_array)
        .is_some_and(|history| !history.is_empty())
}

/// Fishing stats for catches at or after `since_ms`; falls back to all-time
/// stats for saves that predate `fishHistory`.
pub fn fishing_stats_since(save: &NativeSave, since_ms: i64) -> FishingStats {
    let Some(history) = save
        .owner
        .get("stats")
        .and_then(|stats| stats.get("fishHistory"))
        .and_then(Value::as_array)
        .filter(|history| !history.is_empty())
    else {
        return fishing_stats(save);
    };
    let mut out = FishingStats::default();
    for entry in history {
        let Some(at) = entry.get("at").and_then(Value::as_i64) else {
            continue;
        };
        if at < since_ms {
            continue;
        }
        let rarity = entry
            .get("rarity")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let size = entry.get("sizeCm").and_then(Value::as_i64).unwrap_or(0);
        out.caught += 1;
        out.max_cm = out.max_cm.max(size);
        out.add_rarity(rarity, 1);
        out.size_buckets[size_bucket(size)] += 1;
    }
    out
}

pub fn fishing_stats(save: &NativeSave) -> FishingStats {
    let mut out = FishingStats::default();
    let stats = save.owner.get("stats");
    let dex = save
        .owner
        .get("dex")
        .and_then(|dex| dex.get("fish"))
        .and_then(Value::as_object);

    if let Some(dex) = dex {
        for record in dex.values() {
            let count = record.get("count").and_then(Value::as_i64).unwrap_or(0);
            let rarity = record
                .get("rarity")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            out.add_rarity(rarity, count);
        }
    }

    let bag = save
        .pig
        .get("fishing")
        .and_then(|fishing| fishing.get("bag"))
        .and_then(Value::as_array);
    if dex.is_none()
        && let Some(bag) = bag
    {
        for (index, entry) in bag.iter().enumerate() {
            let rarity = entry
                .get("rarity")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            out.add_rarity(rarity, 1);
            let (size, _) = fish_entry_measure(entry, index as u64);
            out.max_cm = out.max_cm.max(size);
        }
    }
    let stored_buckets = stats
        .and_then(|stats| stats.get("fishSizeBuckets"))
        .and_then(Value::as_array);
    if let Some(buckets) = stored_buckets
        && buckets.len() == 6
    {
        for (index, bucket) in buckets.iter().enumerate() {
            out.size_buckets[index] = bucket.as_i64().unwrap_or(0);
        }
    } else if let Some(bag) = bag {
        for (index, entry) in bag.iter().enumerate() {
            let (size, _) = fish_entry_measure(entry, index as u64);
            out.size_buckets[size_bucket(size)] += 1;
        }
    }

    out.caught = stats
        .and_then(|stats| stats.get("fishCaught"))
        .and_then(Value::as_i64)
        .unwrap_or_else(|| out.common + out.uncommon + out.rare + out.legend + out.unknown);
    out.max_cm = stats
        .and_then(|stats| stats.get("maxFishCm"))
        .and_then(Value::as_i64)
        .unwrap_or(out.max_cm);
    if let Some(bag) = bag {
        for (index, entry) in bag.iter().enumerate() {
            let (size, _) = fish_entry_measure(entry, index as u64);
            out.max_cm = out.max_cm.max(size);
        }
    }
    out
}

pub fn size_bucket(size_cm: i64) -> usize {
    match size_cm {
        i64::MIN..=19 => 0,
        20..=39 => 1,
        40..=59 => 2,
        60..=79 => 3,
        80..=99 => 4,
        _ => 5,
    }
}

impl FishingStats {
    fn add_rarity(&mut self, rarity: &str, count: i64) {
        match rarity {
            "common" => self.common += count,
            "uncommon" => self.uncommon += count,
            "rare" => self.rare += count,
            "legend" => self.legend += count,
            _ => self.unknown += count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coin_totals_prefer_new_ledger_fields() {
        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({
            "coins": 123,
            "stats": {"coinsEarned": 500, "coinIncome": 900, "coinExpense": 777}
        });
        assert_eq!(
            coin_stats(&save),
            CoinStats {
                coins: 123,
                income: 900,
                expense: 777
            }
        );
    }

    #[test]
    fn fishing_stats_combine_dex_bag_and_max_size() {
        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({
            "coins": 0,
            "stats": {"fishCaught": 12, "maxFishCm": 77, "fishSizeBuckets": [1,2,3,4,5,6]},
            "dex": {"fish": {
                "a": {"count": 5, "rarity": "common"},
                "b": {"count": 3, "rarity": "uncommon"},
                "c": {"count": 2, "rarity": "rare"},
                "d": {"count": 2, "rarity": "legend"}
            }}
        });
        save.pig = serde_json::json!({
            "fishing": {"bag": [{"key": "fish_carp", "rarity": "rare", "sizeCm": 88, "price": 50}]}
        });
        let stats = fishing_stats(&save);
        assert_eq!(stats.caught, 12);
        assert_eq!(stats.max_cm, 88);
        assert_eq!(stats.common, 5);
        assert_eq!(stats.uncommon, 3);
        assert_eq!(stats.rare, 2);
        assert_eq!(stats.legend, 2);
        assert_eq!(stats.size_buckets, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn fishing_stats_since_filters_history() {
        let mut save = NativeSave::empty();
        save.owner = serde_json::json!({
            "stats": {"fishHistory": [
                {"at": 100, "rarity": "common", "sizeCm": 12},
                {"at": 200, "rarity": "rare", "sizeCm": 55},
                {"at": 300, "rarity": "legend", "sizeCm": 120}
            ]}
        });
        assert!(has_fish_history(&save));
        let recent = fishing_stats_since(&save, 150);
        assert_eq!(recent.caught, 2);
        assert_eq!(recent.max_cm, 120);
        assert_eq!(recent.rare, 1);
        assert_eq!(recent.legend, 1);
        assert_eq!(recent.size_buckets, [0, 0, 1, 0, 0, 1]);
    }
}
