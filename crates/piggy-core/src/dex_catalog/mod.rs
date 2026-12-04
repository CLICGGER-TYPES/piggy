//! Static form/skin/fish catalogs for the dex. Generated from the old
//! `evolution.js`, `skins.js`, and `fish.js`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DexEntry {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub rarity: &'static str,
    pub description: &'static str,
    pub source: &'static str,
}

pub const FORMS: &[DexEntry] = &[
    DexEntry {
        key: "king",
        label: "猪猪王",
        emoji: "👑",
        rarity: "",
        description: "阅历与本事都攒够了，戴上自己的王冠。",
        source: "加冕 · 王冠",
    },
    DexEntry {
        key: "devil",
        label: "恶魔猪",
        emoji: "😈",
        rarity: "",
        description: "玩出了本事，也玩出了小脾气。",
        source: "契约 · 恶魔契约",
    },
];

pub const SKINS: &[DexEntry] = &[
    DexEntry {
        key: "mint",
        label: "薄荷小猪",
        emoji: "🌿",
        rarity: "",
        description: "像一口薄荷汽水，清清凉凉。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "chef",
        label: "厨师猪",
        emoji: "👨‍🍳",
        rarity: "",
        description: "掌勺归来，帽子上还沾着一点面粉。",
        source: "职业解锁",
    },
    DexEntry {
        key: "astronaut",
        label: "宇航员猪",
        emoji: "🚀",
        rarity: "",
        description: "把地球装进头盔的倒影里。",
        source: "职业解锁",
    },
    DexEntry {
        key: "detective",
        label: "侦探猪",
        emoji: "🔎",
        rarity: "",
        description: "小线索总躲不过它的眼睛。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "angel",
        label: "天使猪",
        emoji: "😇",
        rarity: "",
        description: "光环很亮，脾气还是软软的。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "pirate",
        label: "海盗猪",
        emoji: "🏴‍☠️",
        rarity: "",
        description: "出门找宝藏，回家找晚饭。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "wizard",
        label: "巫师猪",
        emoji: "🪄",
        rarity: "",
        description: "帽子里没有魔法，只有好奇心。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "postman",
        label: "邮差猪",
        emoji: "📮",
        rarity: "",
        description: "每一封信都要送到该去的地方。",
        source: "职业解锁",
    },
    DexEntry {
        key: "gardener",
        label: "园丁猪",
        emoji: "🌱",
        rarity: "",
        description: "草帽底下藏着一整个春天。",
        source: "职业解锁",
    },
    DexEntry {
        key: "raincoat",
        label: "雨衣猪",
        emoji: "💧",
        rarity: "",
        description: "下雨天也要出门踩水。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "painter",
        label: "画家猪",
        emoji: "🎨",
        rarity: "",
        description: "今天的心情是调色盘上的哪一种？",
        source: "内置皮肤",
    },
    DexEntry {
        key: "firefighter",
        label: "消防员猪",
        emoji: "🔥",
        rarity: "",
        description: "小火苗看到它就跑。",
        source: "内置皮肤",
    },
    DexEntry {
        key: "musician",
        label: "音乐家猪",
        emoji: "🎵",
        rarity: "",
        description: "走路都带着自己的背景音乐。",
        source: "内置皮肤",
    },
];

mod fish_a;
mod fish_b;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

pub static FISH: LazyLock<Vec<DexEntry>> = LazyLock::new(|| {
    let mut fish = Vec::with_capacity(100);
    fish.extend_from_slice(fish_a::FISH_A);
    fish.extend_from_slice(fish_b::FISH_B);
    fish
});
