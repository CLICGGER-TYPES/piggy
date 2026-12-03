//! Interest courses, frozen from the old `data/interests.js`.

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
}
