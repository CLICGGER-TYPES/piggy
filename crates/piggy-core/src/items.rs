//! Static catalog for bag shelves. Generated from the old `shop.js`;
//! covers food, bath, toy, and bait. Unknown keys fall back at the call site.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Food,
    Bath,
    Toy,
    Bait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub kind: ItemKind,
}

pub const ITEMS: &[Item] = &[
    Item {
        key: "apple",
        label: "苹果",
        emoji: "🍎",
        kind: ItemKind::Food,
    },
    Item {
        key: "bread",
        label: "面包",
        emoji: "🍞",
        kind: ItemKind::Food,
    },
    Item {
        key: "bone",
        label: "肉骨头",
        emoji: "🍖",
        kind: ItemKind::Food,
    },
    Item {
        key: "rice",
        label: "蛋炒饭",
        emoji: "🍚",
        kind: ItemKind::Food,
    },
    Item {
        key: "cake",
        label: "奶油蛋糕",
        emoji: "🎂",
        kind: ItemKind::Food,
    },
    Item {
        key: "noodle",
        label: "大碗拉面",
        emoji: "🍜",
        kind: ItemKind::Food,
    },
    Item {
        key: "fish",
        label: "小鱼干",
        emoji: "🐟",
        kind: ItemKind::Food,
    },
    Item {
        key: "pumpkin",
        label: "南瓜粥",
        emoji: "🎃",
        kind: ItemKind::Food,
    },
    Item {
        key: "skewer",
        label: "烤肉串",
        emoji: "🍢",
        kind: ItemKind::Food,
    },
    Item {
        key: "feast",
        label: "豪华大餐",
        emoji: "🍱",
        kind: ItemKind::Food,
    },
    Item {
        key: "strawberry",
        label: "草莓",
        emoji: "🍓",
        kind: ItemKind::Food,
    },
    Item {
        key: "sweetpotato",
        label: "烤红薯",
        emoji: "🍠",
        kind: ItemKind::Food,
    },
    Item {
        key: "seafoodrice",
        label: "海鲜饭",
        emoji: "🥘",
        kind: ItemKind::Food,
    },
    Item {
        key: "onigiri",
        label: "饭团",
        emoji: "🍙",
        kind: ItemKind::Food,
    },
    Item {
        key: "baozi",
        label: "包子",
        emoji: "🧆",
        kind: ItemKind::Food,
    },
    Item {
        key: "corn",
        label: "玉米棒",
        emoji: "🌽",
        kind: ItemKind::Food,
    },
    Item {
        key: "jianbing",
        label: "煎饼果子",
        emoji: "🫓",
        kind: ItemKind::Food,
    },
    Item {
        key: "dumplings",
        label: "饺子",
        emoji: "🥟",
        kind: ItemKind::Food,
    },
    Item {
        key: "fruitplate",
        label: "水果拼盘",
        emoji: "🍉",
        kind: ItemKind::Food,
    },
    Item {
        key: "burger",
        label: "汉堡",
        emoji: "🍔",
        kind: ItemKind::Food,
    },
    Item {
        key: "pizza",
        label: "披萨",
        emoji: "🍕",
        kind: ItemKind::Food,
    },
    Item {
        key: "hotpot",
        label: "火锅",
        emoji: "🍲",
        kind: ItemKind::Food,
    },
    Item {
        key: "sushi",
        label: "寿司拼盘",
        emoji: "🍣",
        kind: ItemKind::Food,
    },
    Item {
        key: "banquet",
        label: "满汉全席",
        emoji: "🍗",
        kind: ItemKind::Food,
    },
    Item {
        key: "birthdaycake",
        label: "生日蛋糕",
        emoji: "🎂",
        kind: ItemKind::Food,
    },
    Item {
        key: "bait_worm",
        label: "蚯蚓鱼饵",
        emoji: "🪱",
        kind: ItemKind::Bait,
    },
    Item {
        key: "bait_shrimp",
        label: "鲜虾鱼饵",
        emoji: "🦐",
        kind: ItemKind::Bait,
    },
    Item {
        key: "bait_glow",
        label: "夜光鱼饵",
        emoji: "✨",
        kind: ItemKind::Bait,
    },
    Item {
        key: "ball",
        label: "小皮球",
        emoji: "🎾",
        kind: ItemKind::Toy,
    },
    Item {
        key: "soap",
        label: "香皂",
        emoji: "🧼",
        kind: ItemKind::Bath,
    },
    Item {
        key: "shower",
        label: "冲个澡",
        emoji: "🚿",
        kind: ItemKind::Bath,
    },
    Item {
        key: "shampoo",
        label: "沐浴露",
        emoji: "🧴",
        kind: ItemKind::Bath,
    },
    Item {
        key: "bubble",
        label: "泡泡浴",
        emoji: "🛁",
        kind: ItemKind::Bath,
    },
    Item {
        key: "sauna",
        label: "泡温泉",
        emoji: "🧖",
        kind: ItemKind::Bath,
    },
    Item {
        key: "candle",
        label: "香薰",
        emoji: "🕯",
        kind: ItemKind::Bath,
    },
    Item {
        key: "milkbath",
        label: "牛奶浴",
        emoji: "🥛",
        kind: ItemKind::Bath,
    },
    Item {
        key: "deadsea",
        label: "死海泥",
        emoji: "🫧",
        kind: ItemKind::Bath,
    },
    Item {
        key: "citrusbath",
        label: "柚子浴",
        emoji: "🍊",
        kind: ItemKind::Bath,
    },
    Item {
        key: "flowerbath",
        label: "花瓣浴",
        emoji: "🌸",
        kind: ItemKind::Bath,
    },
    Item {
        key: "scrubber",
        label: "搓澡巾",
        emoji: "🧽",
        kind: ItemKind::Bath,
    },
    Item {
        key: "hairwash",
        label: "洗发水",
        emoji: "🪮",
        kind: ItemKind::Bath,
    },
    Item {
        key: "mintbath",
        label: "薄荷澡",
        emoji: "🌿",
        kind: ItemKind::Bath,
    },
    Item {
        key: "duckbath",
        label: "小黄鸭浴",
        emoji: "🐤",
        kind: ItemKind::Bath,
    },
    Item {
        key: "steamroom",
        label: "桑拿",
        emoji: "♨️",
        kind: ItemKind::Bath,
    },
    Item {
        key: "forestbath",
        label: "森林浴",
        emoji: "🌲",
        kind: ItemKind::Bath,
    },
    Item {
        key: "yoyo",
        label: "悠悠球",
        emoji: "🪀",
        kind: ItemKind::Toy,
    },
    Item {
        key: "blocks",
        label: "积木",
        emoji: "🎲",
        kind: ItemKind::Toy,
    },
    Item {
        key: "plush",
        label: "布偶",
        emoji: "🧸",
        kind: ItemKind::Toy,
    },
    Item {
        key: "scooter",
        label: "滑板车",
        emoji: "🛴",
        kind: ItemKind::Toy,
    },
    Item {
        key: "carousel",
        label: "旋转木马",
        emoji: "🎠",
        kind: ItemKind::Toy,
    },
    Item {
        key: "balloon",
        label: "气球",
        emoji: "🎈",
        kind: ItemKind::Toy,
    },
    Item {
        key: "puzzle",
        label: "拼图",
        emoji: "🧩",
        kind: ItemKind::Toy,
    },
    Item {
        key: "kite",
        label: "风筝",
        emoji: "🪁",
        kind: ItemKind::Toy,
    },
    Item {
        key: "rccar",
        label: "遥控车",
        emoji: "🏎",
        kind: ItemKind::Toy,
    },
    Item {
        key: "bubbles",
        label: "泡泡机",
        emoji: "🫧",
        kind: ItemKind::Toy,
    },
    Item {
        key: "frisbee",
        label: "飞盘",
        emoji: "🥏",
        kind: ItemKind::Toy,
    },
    Item {
        key: "drum",
        label: "小鼓",
        emoji: "🥁",
        kind: ItemKind::Toy,
    },
    Item {
        key: "trampoline",
        label: "蹦床",
        emoji: "🤸",
        kind: ItemKind::Toy,
    },
    Item {
        key: "yarnball",
        label: "毛线球",
        emoji: "🧶",
        kind: ItemKind::Toy,
    },
    Item {
        key: "marbles",
        label: "弹珠",
        emoji: "🔮",
        kind: ItemKind::Toy,
    },
    Item {
        key: "jumprope",
        label: "跳绳",
        emoji: "🪢",
        kind: ItemKind::Toy,
    },
    Item {
        key: "watergun",
        label: "水枪",
        emoji: "🔫",
        kind: ItemKind::Toy,
    },
    Item {
        key: "rubikcube",
        label: "魔方",
        emoji: "🟥",
        kind: ItemKind::Toy,
    },
    Item {
        key: "swing",
        label: "秋千",
        emoji: "🛝",
        kind: ItemKind::Toy,
    },
    Item {
        key: "toytrain",
        label: "小火车",
        emoji: "🚂",
        kind: ItemKind::Toy,
    },
    Item {
        key: "castleblocks",
        label: "城堡积木",
        emoji: "🏰",
        kind: ItemKind::Toy,
    },
    Item {
        key: "gameconsole",
        label: "游戏机",
        emoji: "🎮",
        kind: ItemKind::Toy,
    },
];

pub fn item_by_key(key: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_items_have_labels() {
        assert_eq!(item_by_key("apple").unwrap().label, "苹果");
        assert_eq!(item_by_key("soap").unwrap().kind, ItemKind::Bath);
        assert_eq!(item_by_key("ball").unwrap().kind, ItemKind::Toy);
        assert!(item_by_key("missing").is_none());
    }

    #[test]
    fn catalog_has_all_four_shelves() {
        for kind in [
            ItemKind::Food,
            ItemKind::Bath,
            ItemKind::Toy,
            ItemKind::Bait,
        ] {
            assert!(ITEMS.iter().any(|item| item.kind == kind));
        }
    }
}
