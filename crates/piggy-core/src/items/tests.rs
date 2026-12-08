use super::*;

#[test]
fn common_items_have_labels_and_effects() {
    let apple = item_by_key("apple").unwrap();
    assert_eq!(apple.label, "苹果");
    assert_eq!(apple.price, 6);
    assert_eq!(apple.satiety, 22);
    assert_eq!(item_by_key("soap").unwrap().kind, ItemKind::Bath);
    assert_eq!(item_by_key("banlangen").unwrap().kind, ItemKind::Medicine);
    assert_eq!(item_by_key("crown").unwrap().price, 3000);
    assert!(item_by_key("ball").unwrap().default);
    assert!(item_by_key("missing").is_none());
}

#[test]
fn catalog_has_all_six_shelves() {
    for kind in [
        ItemKind::Food,
        ItemKind::Bath,
        ItemKind::Toy,
        ItemKind::Bait,
        ItemKind::Medicine,
        ItemKind::Promotion,
        ItemKind::Revive,
        ItemKind::Dress,
        ItemKind::Body,
    ] {
        assert!(ITEMS.iter().any(|item| item.kind == kind));
    }
    assert_eq!(ITEMS.len(), 109);
}

#[test]
fn household_items_keep_old_levels_and_shelves() {
    assert_eq!(dress_level("scarf"), 1);
    assert_eq!(dress_level("wings"), 50);
    assert_eq!(dress_level("missing"), 1);
    assert_eq!(shelf_of(ItemKind::Dress), ItemKind::Dress);
    assert_eq!(shelf_of(ItemKind::Body), ItemKind::Medicine);
    assert_eq!(shelf_of(ItemKind::Revive), ItemKind::Medicine);
    assert_eq!(body_class("body-round"), Some("round"));
    assert_eq!(use_label(item_by_key("body-fat").unwrap()), "变巨胖");
    assert_eq!(use_label(item_by_key("scarf").unwrap()), "家当");
}
