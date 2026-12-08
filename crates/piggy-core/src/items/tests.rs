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
    ] {
        assert!(ITEMS.iter().any(|item| item.kind == kind));
    }
}
