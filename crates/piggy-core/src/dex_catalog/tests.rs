use super::*;

use super::*;

#[test]
fn catalogs_match_the_old_data() {
    assert_eq!(FORMS.len(), 2);
    assert_eq!(SKINS.len(), 13);
    assert_eq!(FISH.len(), 100);
    assert_eq!(FISH[0].key, "fish_crucian");
    assert_eq!(SKINS[0].key, "mint");
    assert!(!FISH[0].source.is_empty());
}
