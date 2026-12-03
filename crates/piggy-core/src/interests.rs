//! Interest courses, frozen from the old `data/interests.js`.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interest {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub trait_key: &'static str,
    pub minutes: u32,
    pub cost: i64,
    pub gain: i64,
    pub certificate: &'static str,
}

/// The same course this many times earns its certificate.
pub const CERTIFICATE_AFTER: u32 = 5;

pub const INTERESTS: &[Interest] = &[
    Interest {
        key: "photography",
        label: "摄影",
        emoji: "📷",
        trait_key: "charm",
        minutes: 30,
        cost: 40,
        gain: 2,
        certificate: "摄影证",
    },
    Interest {
        key: "coding",
        label: "编程",
        emoji: "💻",
        trait_key: "intel",
        minutes: 60,
        cost: 80,
        gain: 2,
        certificate: "编程证",
    },
    Interest {
        key: "dancing",
        label: "跳舞",
        emoji: "💃",
        trait_key: "charm",
        minutes: 30,
        cost: 45,
        gain: 2,
        certificate: "跳舞证",
    },
    Interest {
        key: "fitness",
        label: "健身",
        emoji: "🏋",
        trait_key: "strong",
        minutes: 30,
        cost: 35,
        gain: 2,
        certificate: "健身证",
    },
    Interest {
        key: "weiqi",
        label: "围棋",
        emoji: "♟️",
        trait_key: "intel",
        minutes: 30,
        cost: 45,
        gain: 2,
        certificate: "围棋证",
    },
    Interest {
        key: "english",
        label: "英语",
        emoji: "🔤",
        trait_key: "intel",
        minutes: 30,
        cost: 40,
        gain: 2,
        certificate: "英语证",
    },
    Interest {
        key: "astronomy",
        label: "天文",
        emoji: "🔭",
        trait_key: "intel",
        minutes: 60,
        cost: 90,
        gain: 2,
        certificate: "天文证",
    },
    Interest {
        key: "cube",
        label: "魔方",
        emoji: "🧩",
        trait_key: "intel",
        minutes: 30,
        cost: 35,
        gain: 2,
        certificate: "魔方证",
    },
    Interest {
        key: "calligraphy",
        label: "书法",
        emoji: "🖌️",
        trait_key: "charm",
        minutes: 30,
        cost: 40,
        gain: 2,
        certificate: "书法证",
    },
    Interest {
        key: "guitar",
        label: "吉他",
        emoji: "🎸",
        trait_key: "charm",
        minutes: 30,
        cost: 50,
        gain: 2,
        certificate: "吉他证",
    },
    Interest {
        key: "magic",
        label: "魔术",
        emoji: "🎩",
        trait_key: "charm",
        minutes: 60,
        cost: 85,
        gain: 2,
        certificate: "魔术证",
    },
    Interest {
        key: "ikebana",
        label: "插花",
        emoji: "💐",
        trait_key: "charm",
        minutes: 30,
        cost: 35,
        gain: 2,
        certificate: "插花证",
    },
    Interest {
        key: "swimming",
        label: "游泳",
        emoji: "🏊",
        trait_key: "strong",
        minutes: 30,
        cost: 40,
        gain: 2,
        certificate: "游泳证",
    },
    Interest {
        key: "skating",
        label: "轮滑",
        emoji: "🛼",
        trait_key: "strong",
        minutes: 30,
        cost: 45,
        gain: 2,
        certificate: "轮滑证",
    },
    Interest {
        key: "climbing",
        label: "攀岩",
        emoji: "🧗",
        trait_key: "strong",
        minutes: 60,
        cost: 90,
        gain: 2,
        certificate: "攀岩证",
    },
    Interest {
        key: "football",
        label: "足球",
        emoji: "⚽",
        trait_key: "strong",
        minutes: 30,
        cost: 35,
        gain: 2,
        certificate: "足球证",
    },
];

pub fn interest_by_key(key: &str) -> Option<&'static Interest> {
    INTERESTS.iter().find(|interest| interest.key == key)
}

/// An interest lesson in progress, stored in `pig.activity`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterestActivity {
    pub interest_key: String,
    pub started_at: i64,
    pub ends_at: i64,
}

impl InterestActivity {
    pub fn start(interest: &'static Interest, started_at: i64, duration_seconds: u64) -> Self {
        Self {
            interest_key: interest.key.to_string(),
            started_at,
            ends_at: started_at + (duration_seconds.max(1) as i64) * 1_000,
        }
    }

    pub fn from_value(value: &Value) -> Option<Self> {
        if value.get("kind").and_then(Value::as_str) != Some("interest") {
            return None;
        }
        let interest_key = value.get("key").and_then(Value::as_str)?;
        interest_by_key(interest_key)?;
        Some(Self {
            interest_key: interest_key.to_string(),
            started_at: value.get("startedAt").and_then(Value::as_i64).unwrap_or(0),
            ends_at: value.get("endsAt").and_then(Value::as_i64)?,
        })
    }

    pub fn to_value(&self) -> Value {
        let interest = interest_by_key(&self.interest_key);
        json!({
            "kind": "interest",
            "key": self.interest_key,
            "label": interest.map(|interest| interest.label).unwrap_or(""),
            "emoji": interest.map(|interest| interest.emoji).unwrap_or(""),
            "minutes": interest.map(|interest| interest.minutes).unwrap_or(0),
            "startedAt": self.started_at,
            "endsAt": self.ends_at,
        })
    }

    pub fn seconds_left(&self, now_ms: i64) -> u64 {
        let remaining = (self.ends_at - now_ms).max(0) as u64;
        remaining.div_ceil(1_000)
    }

    pub fn is_due(&self, now_ms: i64) -> bool {
        now_ms >= self.ends_at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interest_table_matches_the_old_sixteen() {
        assert_eq!(INTERESTS.len(), 16);
        assert_eq!(CERTIFICATE_AFTER, 5);
        assert_eq!(INTERESTS[0].key, "photography");
        assert_eq!(INTERESTS[0].minutes, 30);
        assert_eq!(INTERESTS[0].cost, 40);
        assert_eq!(INTERESTS[0].certificate, "摄影证");
        assert_eq!(interest_by_key("coding").unwrap().trait_key, "intel");
        assert_eq!(interest_by_key("football").unwrap().trait_key, "strong");
        assert_eq!(
            INTERESTS
                .iter()
                .filter(|interest| interest.trait_key == "charm")
                .count(),
            6
        );
        assert!(interest_by_key("missing").is_none());
    }
    #[test]
    fn interest_activity_round_trips() {
        let interest = interest_by_key("photography").unwrap();
        let activity = InterestActivity::start(interest, 1_000, 4);
        assert_eq!(activity.ends_at, 5_000);
        assert_eq!(activity.seconds_left(3_000), 2);
        assert!(!activity.is_due(4_999));
        assert!(activity.is_due(5_000));
        assert_eq!(
            InterestActivity::from_value(&activity.to_value()),
            Some(activity)
        );
    }
}
