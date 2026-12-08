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
