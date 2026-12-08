//! Static catalog for bag/shop shelves. Generated from the old `shop.js`
//! and `illness.js`; covers food, bath, toy, bait, medicine, promotion.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    Food,
    Bath,
    Toy,
    Bait,
    Medicine,
    Promotion,
    Revive,
    Dress,
    Body,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub key: &'static str,
    pub label: &'static str,
    pub emoji: &'static str,
    pub kind: ItemKind,
    pub price: i64,
    pub satiety: i16,
    pub happiness: i16,
    pub cleanliness: i16,
    /// The free default toy is never consumed.
    pub default: bool,
}

mod data_a;
mod data_b;
mod data_c;
#[cfg(test)]
mod tests;

use std::sync::LazyLock;

pub static ITEMS: LazyLock<Vec<Item>> = LazyLock::new(|| {
    let mut items = Vec::with_capacity(90);
    items.extend_from_slice(data_a::ITEMS_A);
    items.extend_from_slice(data_b::ITEMS_B);
    items.extend_from_slice(data_c::ITEMS_C);
    items
});

pub fn item_by_key(key: &str) -> Option<&'static Item> {
    ITEMS.iter().find(|item| item.key == key)
}

/// Which shop/bag shelf an item belongs to. Old `shelfOf`: revive and body
/// potions live on the medicine shelf; dress keeps its own shelf.
pub fn shelf_of(kind: ItemKind) -> ItemKind {
    match kind {
        ItemKind::Revive | ItemKind::Body => ItemKind::Medicine,
        other => other,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DressInfo {
    pub key: &'static str,
    pub level: i64,
    pub slot: &'static str,
    pub blurb: &'static str,
}

pub const DRESS: &[DressInfo] = &[
    DressInfo {
        key: "scarf",
        level: 1,
        slot: "neck",
        blurb: "脖子上暖乎乎的",
    },
    DressInfo {
        key: "strawhat",
        level: 3,
        slot: "head",
        blurb: "遮阳，也遮心虚",
    },
    DressInfo {
        key: "sunglasses",
        level: 5,
        slot: "face",
        blurb: "谁也不知道它在想什么",
    },
    DressInfo {
        key: "overalls",
        level: 8,
        slot: "body",
        blurb: "干体力活穿的",
    },
    DressInfo {
        key: "bowtie",
        level: 10,
        slot: "neck",
        blurb: "上班用",
    },
    DressInfo {
        key: "rainboots",
        level: 13,
        slot: "feet",
        blurb: "踩水坑专用",
    },
    DressInfo {
        key: "cape",
        level: 16,
        slot: "back",
        blurb: "风一吹就飘起来",
    },
    DressInfo {
        key: "flowercrown",
        level: 20,
        slot: "head",
        blurb: "春天做的",
    },
    DressInfo {
        key: "tophat",
        level: 25,
        slot: "head",
        blurb: "正式场合",
    },
    DressInfo {
        key: "necklace",
        level: 30,
        slot: "neck",
        blurb: "据说是祖传的",
    },
    DressInfo {
        key: "wings",
        level: 50,
        slot: "back",
        blurb: "能不能飞，谁也没见它飞过",
    },
    DressInfo {
        key: "hairclip",
        level: 5,
        slot: "head",
        blurb: "小小的樱桃，刚好别在耳边",
    },
    DressInfo {
        key: "vest",
        level: 12,
        slot: "body",
        blurb: "一针一线织出来的暖和",
    },
];

pub fn dress_info(key: &str) -> Option<&'static DressInfo> {
    DRESS.iter().find(|entry| entry.key == key)
}

pub fn dress_level(key: &str) -> i64 {
    dress_info(key).map(|entry| entry.level).unwrap_or(1)
}

pub fn body_class(key: &str) -> Option<&'static str> {
    match key {
        "body-normal" => Some("normal"),
        "body-round" => Some("round"),
        "body-fat" => Some("fat"),
        _ => None,
    }
}

pub fn use_label(item: &Item) -> &'static str {
    match item.kind {
        ItemKind::Dress => "家当",
        ItemKind::Body => match item.key {
            "body-normal" => "恢复正常体型",
            "body-round" => "变胖",
            "body-fat" => "变巨胖",
            "body-lock" => "锁定当前胖瘦",
            "body-reset" => "解除胖瘦锁定",
            _ => "使用",
        },
        ItemKind::Promotion => "晋升",
        ItemKind::Revive => "复活",
        _ => "使用",
    }
}
