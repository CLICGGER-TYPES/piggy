//! Travel destinations and souvenir catalogs, frozen from the old `data/travel.js`.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Souvenir {
    pub key: &'static str,
    pub emoji: &'static str,
    pub label: &'static str,
    pub rarity: &'static str,
    pub story: &'static str,
    pub price: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trip {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub minutes: u32,
    pub cost: i64,
    pub happiness: i64,
    pub satiety: i64,
    pub souvenirs: &'static [Souvenir],
    pub requires: &'static str,
}

pub fn souvenir_by_key(key: &str) -> Option<(&'static Trip, &'static Souvenir)> {
    for trip in TRIPS {
        if let Some(entry) = trip.souvenirs.iter().find(|entry| entry.key == key) {
            return Some((trip, entry));
        }
    }
    None
}

pub fn best_rarity(trip: &Trip) -> &'static str {
    if trip.souvenirs.iter().any(|entry| entry.rarity == "legend") {
        "legend"
    } else if trip.souvenirs.iter().any(|entry| entry.rarity == "rare") {
        "rare"
    } else {
        "common"
    }
}

/// Pick one souvenir from this trip, weighted common 70 / rare 25 / legend 5.
pub fn pick_souvenir(trip: &Trip, seed: u64) -> &'static Souvenir {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51afd7ed558ccd);
    x ^= x >> 33;
    let roll = (x % 100) as u8;
    let target = if roll < 70 {
        "common"
    } else if roll < 95 {
        "rare"
    } else {
        "legend"
    };
    let mut candidates: Vec<&'static Souvenir> = trip
        .souvenirs
        .iter()
        .filter(|entry| entry.rarity == target)
        .collect();
    if candidates.is_empty() {
        candidates = trip.souvenirs.iter().collect();
    }
    candidates[((x >> 8) as usize) % candidates.len()]
}

pub fn trip_by_key(key: &str) -> Option<&'static Trip> {
    TRIPS.iter().find(|trip| trip.key == key)
}

/// Amounts returned when a trip is recalled early. `happiness` is removed
/// from the pig (the trip had added it), `satiety` is restored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TripRefund {
    pub coins: i64,
    pub happiness: i64,
    pub satiety: i64,
}

fn proportional(amount: i64, remaining: i64, total: i64) -> i64 {
    if amount == 0 || remaining <= 0 {
        return 0;
    }
    let sign = amount.signum();
    let abs = amount.saturating_abs();
    sign * (abs.saturating_mul(remaining).saturating_add(total / 2) / total)
}

/// The trip currently in progress, as stored in `pig.activity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripActivity {
    pub key: String,
    pub label: String,
    pub emoji: String,
    pub minutes: u32,
    pub cost: i64,
    pub happiness: i64,
    pub satiety: i64,
    pub started_at: i64,
    pub ends_at: i64,
}

impl TripActivity {
    pub fn start(trip: &'static Trip, started_at: i64, duration_seconds: u64) -> Self {
        let duration_seconds = duration_seconds.max(1);
        let ends_at = started_at + (duration_seconds as i64) * 1000;
        Self {
            key: trip.key.to_string(),
            label: trip.label.to_string(),
            emoji: trip.emoji.to_string(),
            minutes: trip.minutes,
            cost: trip.cost,
            happiness: trip.happiness,
            satiety: trip.satiety,
            started_at,
            ends_at,
        }
    }

    /// Read an old or new `pig.activity`. Returns `None` for idle or non-trip
    /// activities, and tolerates saves that predate `endsAt`.
    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("kind").and_then(Value::as_str) != Some("trip") {
            return None;
        }
        let key = value.get("key").and_then(Value::as_str)?;
        let trip = trip_by_key(key)?;
        let started_at = value.get("startedAt").and_then(Value::as_i64).unwrap_or(0);
        let ends_at = value
            .get("endsAt")
            .and_then(Value::as_i64)
            .unwrap_or_else(|| started_at.saturating_add(i64::from(trip.minutes) * 60_000));
        if ends_at <= 0 {
            return None;
        }
        Some(Self {
            key: trip.key.to_string(),
            label: value
                .get("label")
                .and_then(Value::as_str)
                .unwrap_or(trip.label)
                .to_string(),
            emoji: value
                .get("emoji")
                .and_then(Value::as_str)
                .unwrap_or(trip.emoji)
                .to_string(),
            minutes: value
                .get("minutes")
                .and_then(Value::as_u64)
                .and_then(|minutes| u32::try_from(minutes).ok())
                .unwrap_or(trip.minutes),
            cost: value
                .get("cost")
                .and_then(Value::as_i64)
                .unwrap_or(trip.cost),
            happiness: value
                .get("happiness")
                .and_then(Value::as_i64)
                .unwrap_or(trip.happiness),
            satiety: value
                .get("satiety")
                .and_then(Value::as_i64)
                .unwrap_or(trip.satiety),
            started_at,
            ends_at,
        })
    }

    pub fn to_value(&self) -> Value {
        json!({
            "kind": "trip",
            "key": self.key,
            "label": self.label,
            "emoji": self.emoji,
            "minutes": self.minutes,
            "cost": self.cost,
            "happiness": self.happiness,
            "satiety": self.satiety,
            "startedAt": self.started_at,
            "endsAt": self.ends_at,
        })
    }

    /// Refund the unused share of the trip (full at departure, zero at
    /// arrival). The return values are deltas to apply to the current stats.
    pub fn recall_refund(&self, now_ms: i64) -> TripRefund {
        let total = (self.ends_at - self.started_at).max(1);
        let remaining = (self.ends_at - now_ms).clamp(0, total);
        TripRefund {
            coins: proportional(self.cost, remaining, total),
            happiness: proportional(self.happiness, remaining, total),
            satiety: proportional(self.satiety.saturating_neg(), remaining, total),
        }
    }

    pub fn seconds_left(&self, now_ms: i64) -> u64 {
        let remaining = (self.ends_at - now_ms).max(0) as u64;
        remaining.div_ceil(1000)
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        now_ms >= self.ends_at
    }
}

mod data;
pub use data::TRIPS;
#[cfg(test)]
mod tests;
