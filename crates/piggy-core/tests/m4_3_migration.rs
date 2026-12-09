//! M4.3 synthetic migration drill: rejection, rollback and cloud restore.
//!
//! All fixtures here are desensitised inline samples; no real user save is
//! touched.

use std::fs;
use std::path::PathBuf;

use piggy_core::save::{SaveStore, import_legacy};

const NOW_MS: i64 = 1_760_000_000_000;
const VALID: &str = r#"{
  "version": 15,
  "name": "测试猪",
  "coins": 1500,
  "xp": 20000,
  "satiety": 80,
  "happiness": 70,
  "cleanliness": 60,
  "health": 5,
  "weightG": 4200,
  "hatched": true,
  "dead": false,
  "stage": "middle",
  "form": null,
  "skin": "mint",
  "isOfflineFeedEnabled": true,
  "criticalDoctorVisits": 1,
  "lessons": {"chinese": 5},
  "memories": ["合成样本记忆一", "合成样本记忆二"],
  "dialogue": {"open": {"scene": "home", "index": 2}},
  "inventory": {"apple": 4},
  "lastSeenAt": 1700000000000
}"#;

fn root(tag: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp/m4.3")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn rejects_bad_shapes_without_touching_the_source() {
    let cases: &[(&str, &str)] = &[
        ("truncated", r#"{"version":15,"name":"测试猪","coins":"#),
        ("version99", r#"{"version":99,"name":"测试猪","coins":500}"#),
        ("missing-name", r#"{"version":15,"coins":500}"#),
        (
            "coins-type",
            r#"{"version":15,"name":"测试猪","coins":"500"}"#,
        ),
        ("empty", ""),
    ];
    for (tag, bytes) in cases {
        let root = root(tag);
        let source = root.join("state.json");
        fs::write(&source, bytes).unwrap();
        let store = SaveStore::new(&root);
        assert!(
            store.import_legacy_file(NOW_MS).is_err(),
            "{tag} should be rejected"
        );
        assert_eq!(
            fs::read(&source).unwrap(),
            bytes.as_bytes(),
            "{tag} source must not change"
        );
        assert!(!store.native_path().exists(), "{tag} must not write native");
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn rollback_restores_the_exact_source_bytes_twice() {
    let root = root("rollback");
    let source = root.join("state.json");
    fs::write(&source, VALID).unwrap();
    let original = fs::read(&source).unwrap();
    let store = SaveStore::new(&root);
    store.import_legacy_file(NOW_MS).unwrap();
    let backup = fs::read_dir(store.backup_dir())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(fs::read(&backup).unwrap(), original);
    for attempt in 0..2 {
        let _ = fs::remove_file(store.native_path());
        fs::copy(&backup, &source).unwrap();
        assert_eq!(
            fs::read(&source).unwrap(),
            original,
            "rollback attempt {attempt} must be byte-identical"
        );
        assert!(store.read_native().unwrap().is_none());
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn cloud_copy_restores_the_same_fields() {
    let root = root("cloud");
    let source = root.join("state.json");
    fs::write(&source, VALID).unwrap();
    let store = SaveStore::new(&root);
    let migrated = store.import_legacy_file(NOW_MS).unwrap();
    let cloud = root.join("cloud");
    piggy_core::save::transfer::sync_cloud(&root, &cloud, NOW_MS + 1).unwrap();
    let cloud_bytes = fs::read(cloud.join("piggy.save.json")).unwrap();
    fs::remove_file(store.native_path()).unwrap();
    fs::write(store.native_path(), &cloud_bytes).unwrap();
    let restored = store.read_native().unwrap().unwrap();
    assert_eq!(restored, migrated);
    assert_eq!(restored.owner["coins"], 1500);
    assert_eq!(restored.pig["name"], "测试猪");
    assert_eq!(restored.pig["skin"], "mint");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn synthetic_samples_keep_expected_mappings() {
    let v4 = import_legacy(
        br#"{"version":4,"name":"pig","coins":60,"xp":10,"stage":"elder","finalForm":"crown","inventory":{"med1":2,"apple":1},"riskMinutes":3}"#,
    )
    .unwrap();
    assert_eq!(v4.owner["coins"], 500);
    assert_eq!(v4.pig["hatched"], true);
    assert_eq!(v4.pig["stage"], "piglet");
    assert_eq!(v4.pig["form"], "crown");
    assert_eq!(v4.owner["inventory"]["apple"], 1);
    assert!(v4.owner["inventory"].get("med1").is_none());

    let v7 = import_legacy(
        br#"{"version":7,"name":"pig","coins":900,"xp":100,"courses":{"literacy":2},"lessons":{"chinese":2}}"#,
    )
    .unwrap();
    assert_eq!(v7.pig["xp"], 946);
    assert_eq!(v7.pig["lessons"]["chinese"], 4);

    let v13 =
        import_legacy(br#"{"version":13,"name":"pig","coins":700,"isOfflineFeedEnabled":false}"#)
            .unwrap();
    assert_eq!(v13.pig["isOfflineFeedEnabled"], false);
    assert_eq!(v13.pig["criticalDoctorVisits"], 0);
}
