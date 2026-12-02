//! Fishing spots and rods, frozen from the old `data/fish.js`.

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rod {
    pub level: u8,
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub price: i64,
}

pub const RODS: &[Rod] = &[
    Rod {
        level: 1,
        key: "bamboo",
        label: "竹竿",
        emoji: "🎋",
        price: 0,
    },
    Rod {
        level: 2,
        key: "carbon",
        label: "碳素竿",
        emoji: "🎣",
        price: 800,
    },
    Rod {
        level: 3,
        key: "pro",
        label: "专业竿",
        emoji: "🪝",
        price: 2500,
    },
    Rod {
        level: 4,
        key: "legend",
        label: "传说竿",
        emoji: "🔱",
        price: 7000,
    },
];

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
}
