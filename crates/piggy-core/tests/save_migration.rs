use std::fs;
use std::path::Path;

use piggy_core::save::import_legacy;
use serde_json::Value;

fn fixture(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

#[test]
fn imports_every_legacy_version_fixture() {
    for version in 4u16..=15 {
        let bytes = fixture(&format!("legacy/v{version:02}.json"));
        let save = import_legacy(&bytes).unwrap_or_else(|error| {
            panic!("v{version} should import: {error}");
        });
        assert_eq!(save.provenance.legacy_version, Some(version));
        assert_eq!(save.schema_version, 1);
        assert_eq!(save.format, "piggy-save");
    }
}

#[test]
fn v4_rich_matches_old_js_selected_fields() {
    let bytes = fixture("legacy/v04-rich.json");
    let save = import_legacy(&bytes).unwrap();
    let expected: Value = serde_json::from_slice(&fixture("oracle/v04-selected.json")).unwrap();

    assert_eq!(save.owner["coins"], expected["coins"]);
    assert_eq!(save.pig["xp"], expected["xp"]);
    assert_eq!(save.pig["stage"], expected["stage"]);
    assert_eq!(save.owner["inventory"], expected["inventory"]);
    assert_eq!(save.pig["lessons"], expected["lessons"]);
    assert_eq!(
        save.pig["isOfflineFeedEnabled"],
        expected["isOfflineFeedEnabled"]
    );
    assert_eq!(
        save.pig["criticalDoctorVisits"],
        expected["criticalDoctorVisits"]
    );
    assert_eq!(save.owner["coins"], 500);
    assert_eq!(save.pig["xp"], 946);
    assert_eq!(save.pig["stage"], "piglet");
    assert!(save.owner["inventory"].get("med1").is_none());
    assert_eq!(save.pig["lessons"]["chinese"], 3);
    assert_eq!(save.pig["lessons"]["mathematics"], 3);
}
