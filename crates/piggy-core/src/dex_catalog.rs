//! Static form/skin/fish catalogs for the dex. Generated from the old
//! `evolution.js`, `skins.js`, and `fish.js`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DexEntry {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub rarity: &'static str,
}

pub const FORMS: &[DexEntry] = &[
    DexEntry {
        key: "king",
        label: "猪猪王",
        emoji: "👑",
        rarity: "",
    },
    DexEntry {
        key: "devil",
        label: "恶魔猪",
        emoji: "😈",
        rarity: "",
    },
];

pub const SKINS: &[DexEntry] = &[
    DexEntry {
        key: "mint",
        label: "薄荷小猪",
        emoji: "🌿",
        rarity: "",
    },
    DexEntry {
        key: "chef",
        label: "厨师猪",
        emoji: "👨‍🍳",
        rarity: "",
    },
    DexEntry {
        key: "astronaut",
        label: "宇航员猪",
        emoji: "🚀",
        rarity: "",
    },
    DexEntry {
        key: "detective",
        label: "侦探猪",
        emoji: "🔎",
        rarity: "",
    },
    DexEntry {
        key: "angel",
        label: "天使猪",
        emoji: "😇",
        rarity: "",
    },
    DexEntry {
        key: "pirate",
        label: "海盗猪",
        emoji: "🏴‍☠️",
        rarity: "",
    },
    DexEntry {
        key: "wizard",
        label: "巫师猪",
        emoji: "🪄",
        rarity: "",
    },
    DexEntry {
        key: "postman",
        label: "邮差猪",
        emoji: "📮",
        rarity: "",
    },
    DexEntry {
        key: "gardener",
        label: "园丁猪",
        emoji: "🌱",
        rarity: "",
    },
    DexEntry {
        key: "raincoat",
        label: "雨衣猪",
        emoji: "💧",
        rarity: "",
    },
    DexEntry {
        key: "painter",
        label: "画家猪",
        emoji: "🎨",
        rarity: "",
    },
    DexEntry {
        key: "firefighter",
        label: "消防员猪",
        emoji: "🔥",
        rarity: "",
    },
    DexEntry {
        key: "musician",
        label: "音乐家猪",
        emoji: "🎵",
        rarity: "",
    },
];

pub const FISH: &[DexEntry] = &[
    DexEntry {
        key: "fish_crucian",
        label: "鲫鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_carp",
        label: "鲤鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_sardine",
        label: "沙丁鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_anchovy",
        label: "鳀鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_perch",
        label: "河鲈",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_bream",
        label: "鳊鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_catfish",
        label: "鲶鱼",
        emoji: "🐡",
        rarity: "common",
    },
    DexEntry {
        key: "fish_mackerel",
        label: "青花鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_salmon",
        label: "鲑鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_puffer",
        label: "河豚",
        emoji: "🐡",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_eel",
        label: "鳗鱼",
        emoji: "🐍",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_tuna",
        label: "金枪鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_sturgeon",
        label: "鲟鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_koi",
        label: "黄金锦鲤",
        emoji: "🎏",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_moon",
        label: "月影鱼",
        emoji: "🌙",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_loach",
        label: "泥鳅",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_crayfish",
        label: "小龙虾",
        emoji: "🦞",
        rarity: "common",
    },
    DexEntry {
        key: "fish_ricefield_eel",
        label: "黄鳝",
        emoji: "🐍",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_goldfish",
        label: "金鱼",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_grass_carp",
        label: "草鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_silver_carp",
        label: "鲢鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_icefish",
        label: "银鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_trout",
        label: "虹鳟",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_crab",
        label: "大闸蟹",
        emoji: "🦀",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_mandarin",
        label: "鳜鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_pike",
        label: "狗鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_paddlefish",
        label: "白鲟",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_lake_shadow",
        label: "湖中巨影",
        emoji: "🌑",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_ribbonfish",
        label: "带鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_croaker",
        label: "黄花鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_flounder",
        label: "比目鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_octopus",
        label: "章鱼",
        emoji: "🐙",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_swordfish",
        label: "旗鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_whale_shark",
        label: "小鲸鲨",
        emoji: "🦈",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_firefly",
        label: "萤光鱼",
        emoji: "✨",
        rarity: "common",
    },
    DexEntry {
        key: "fish_lantern",
        label: "灯笼鱼",
        emoji: "🏮",
        rarity: "common",
    },
    DexEntry {
        key: "fish_ghost",
        label: "幽灵鱼",
        emoji: "👻",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_star_ray",
        label: "星斑鳐",
        emoji: "⭐",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_arowana",
        label: "龙鱼",
        emoji: "🐉",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_night_whale",
        label: "夜之鲸",
        emoji: "🐋",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_white_stripe",
        label: "白条",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_moroko",
        label: "麦穗鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_bitterling",
        label: "鳑鲏",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_opsariichthys",
        label: "马口鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_yellow_catfish",
        label: "黄颡鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_snakehead",
        label: "黑鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_yellowcheek",
        label: "鳡鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_topmouth_culter",
        label: "翘嘴鲌",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_tilapia",
        label: "罗非鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_mud_carp",
        label: "鲮鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_chinese_sucker",
        label: "胭脂鱼",
        emoji: "🐠",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_ochetobius",
        label: "鳤鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_river_spirit",
        label: "河神鱼",
        emoji: "🌊",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_black_carp",
        label: "青鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_bighead_carp",
        label: "鳙鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_wuchang_bream",
        label: "武昌鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_silver_crucian",
        label: "银鲫",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_walking_catfish",
        label: "塘鲺",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_sunfish",
        label: "太阳鱼",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_sharpbelly",
        label: "餐条",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_lake_bass",
        label: "鲈鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_longsnout_catfish",
        label: "鮰鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_zander",
        label: "梭鲈",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_tench",
        label: "丁鱥",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_kaluga",
        label: "鳇鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_arapaima",
        label: "巨骨舌鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_golden_barbel",
        label: "金线鲃",
        emoji: "🐠",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_lake_moon",
        label: "湖心月",
        emoji: "🌕",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_pomfret",
        label: "鲳鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_seabream",
        label: "鲷鱼",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_sea_bass",
        label: "海鲈",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_cod",
        label: "鳕鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_herring",
        label: "鲱鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_mullet",
        label: "鲻鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_sea_crucian",
        label: "海鲫",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_grouper",
        label: "石斑鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_lionfish",
        label: "狮子鱼",
        emoji: "🐠",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_conger",
        label: "海鳗",
        emoji: "🐍",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_blue_marlin",
        label: "蓝枪鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_tiger_shark",
        label: "虎鲨",
        emoji: "🦈",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_manta",
        label: "魔鬼鱼",
        emoji: "🐟",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_ocean_whale",
        label: "海神鲸",
        emoji: "🐋",
        rarity: "legend",
    },
    DexEntry {
        key: "fish_sleepwalker",
        label: "梦游鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_stardust",
        label: "星尘鱼",
        emoji: "✨",
        rarity: "common",
    },
    DexEntry {
        key: "fish_crescent",
        label: "月牙鱼",
        emoji: "🌙",
        rarity: "common",
    },
    DexEntry {
        key: "fish_night_curl",
        label: "夜光小卷",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_black_current",
        label: "黑潮鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_silver_moon",
        label: "银月鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_dark_reef",
        label: "暗礁鱼",
        emoji: "🐟",
        rarity: "common",
    },
    DexEntry {
        key: "fish_starfin",
        label: "星鳍鱼",
        emoji: "🐠",
        rarity: "common",
    },
    DexEntry {
        key: "fish_ghost_shark",
        label: "幽灵鲨",
        emoji: "🦈",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_night_butterfly",
        label: "夜光蝶鱼",
        emoji: "🐠",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_abyss",
        label: "深渊鱼",
        emoji: "🐟",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_aurora",
        label: "极光鱼",
        emoji: "🌌",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_phantom",
        label: "幻影鱼",
        emoji: "👻",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_galaxy",
        label: "星河鱼",
        emoji: "✨",
        rarity: "uncommon",
    },
    DexEntry {
        key: "fish_nightmare",
        label: "梦魇鱼",
        emoji: "🌑",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_night_sky",
        label: "夜空鱼",
        emoji: "🌌",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_moon_arowana",
        label: "月光龙鱼",
        emoji: "🐉",
        rarity: "rare",
    },
    DexEntry {
        key: "fish_abyss_king",
        label: "深渊王鱼",
        emoji: "🐋",
        rarity: "legend",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogs_match_the_old_data() {
        assert_eq!(FORMS.len(), 2);
        assert_eq!(SKINS.len(), 13);
        assert_eq!(FISH.len(), 100);
        assert_eq!(FISH[0].key, "fish_crucian");
        assert_eq!(SKINS[0].key, "mint");
    }
}
