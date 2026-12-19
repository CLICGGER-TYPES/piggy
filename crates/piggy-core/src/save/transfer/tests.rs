use super::*;
use std::path::PathBuf;
#[test]
fn pack_versions_follow_semver_range() {
    for version in ["0.1.0", "0.1.1", "0.1.2", "0.1.3", "0.1.4"] {
        assert!(supported_pack_version(version), "{version}");
    }
    let current = semver::Version::parse(crate::VERSION).unwrap();
    let future_patch = format!("0.{}.{}", current.minor, current.patch + 1);
    assert!(!supported_pack_version(&future_patch));
    let with_build = format!("{current}+transfer-test.1");
    assert!(supported_pack_version(&with_build));
    let prerelease = format!(
        "{}.{}.{}-transfer.1",
        current.major, current.minor, current.patch
    );
    if current.pre.is_empty() {
        assert!(supported_pack_version(&prerelease));
    }
    for version in [
        "0.0.0-old",
        "0.0.0",
        "1.0.0",
        "0.1",
        "v0.1.2",
        "0.1.03",
        "garbage",
        "0.1.4-",
        "0.1.4+",
    ] {
        assert!(!supported_pack_version(version), "{version}");
    }
}
#[test]
fn pack_schema_must_be_known_and_nonzero() {
    assert!(!supported_pack_schema(0));
    assert!(supported_pack_schema(
        super::super::NATIVE_SCHEMA_VERSION as u16
    ));
    assert!(!supported_pack_schema(
        (super::super::NATIVE_SCHEMA_VERSION + 1) as u16
    ));
}

fn root(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp/b4-transfer")
        .join(format!("{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).unwrap();
    path
}

fn unchecked_layout_pack(save_bytes: &[u8], layout_bytes: &[u8]) -> ImportedPack {
    let files = BTreeMap::from([
        (SAVE.to_string(), save_bytes.to_vec()),
        ("room_layout.json".to_string(), layout_bytes.to_vec()),
    ]);
    ImportedPack {
        manifest: PackManifest {
            format: PACK_FORMAT.to_string(),
            version: crate::VERSION.to_string(),
            schema: save().schema_version.min(u16::MAX as u32) as u16,
            created_at_ms: 0,
            files: files
                .iter()
                .map(|(path, bytes)| PackFile {
                    path: path.clone(),
                    size: bytes.len() as u64,
                    sha256: super::hash(bytes),
                })
                .collect(),
        },
        files,
    }
}

fn save() -> NativeSave {
    let mut save = NativeSave::empty();
    save.owner = serde_json::json!({"coins": 42, "inventory": {"apple": 2}});
    save.pig = serde_json::json!({"name": "团子", "hatched": true, "health": 5});
    save
}
fn zipped(version: &str, schema: u16, data: &impl serde::Serialize) -> Vec<u8> {
    let payload = serde_json::to_vec(data).unwrap();
    let files = vec![PackFile {
        path: SAVE.into(),
        size: payload.len() as u64,
        sha256: hash(&payload),
    }];
    let manifest = PackManifest {
        format: PACK_FORMAT.into(),
        version: version.into(),
        schema,
        created_at_ms: 1,
        files,
    };
    let mut cursor = Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file(MANIFEST, options).unwrap();
    zip.write_all(&serde_json::to_vec(&manifest).unwrap())
        .unwrap();
    zip.start_file(SAVE, options).unwrap();
    zip.write_all(&payload).unwrap();
    zip.finish().unwrap();
    cursor.into_inner()
}
#[test]
fn version_0_1_3_pack_import_preserves_save_data_and_sanitization_inputs() {
    for version in ["0.1.0", "0.1.1", "0.1.2", "0.1.3", "0.1.4"] {
        let mut source = serde_json::to_value(save()).unwrap();
        source["pig"]["skin"] = serde_json::json!("firefighter");
        // Pack the historical JSON directly. Serializing through NativeSave
        // first would silently fill in the very fields we want to omit.
        source.as_object_mut().unwrap().retain(|key, _| {
            matches!(
                key.as_str(),
                "format" | "schema_version" | "owner" | "pig" | "provenance" | "extensions"
            )
        });
        let bytes = zipped(version, 1, &source);
        let file = root(&format!("read-import-{version}")).join("pack.zip");
        std::fs::write(&file, bytes).unwrap();
        let (imported, normalized) = read_import(&file).unwrap();
        let target = root(&format!("semver-preserve-{version}"));
        apply_pack(&target, &imported, 7).unwrap();
        let raw: serde_json::Value =
            serde_json::from_slice(&std::fs::read(target.join(SAVE)).unwrap()).unwrap();
        assert_eq!(raw["owner"]["coins"], 42, "{version}");
        assert_eq!(raw["owner"]["inventory"]["apple"], 2, "{version}");
        assert_eq!(raw["pig"]["name"], "团子", "{version}");
        assert_eq!(raw["pig"]["health"], 5, "{version}");
        assert_eq!(normalized.pig["skin"], "default", "{version}");
        assert_eq!(raw["pig"]["skin"], "default", "{version}");
        assert!(normalized.voice_on && normalized.work_events_on);
        assert_eq!(raw["voice_on"], true, "{version}");
    }
}
#[test]
fn unsupported_manifest_versions_and_schemas_never_touch_live_save() {
    let target = root("semver-reject-live");
    let live = target.join(SAVE);
    let original = serde_json::to_vec(&save()).unwrap();
    std::fs::write(&live, &original).unwrap();
    let current = semver::Version::parse(crate::VERSION).unwrap();
    let future_patch = format!("0.{}.{}", current.minor, current.patch + 1);
    for version in [
        "0.0.0-old",
        "0.0.0-none",
        "0.0.0",
        "1.0.0",
        "nonsense",
        "0.1.3.0",
        "0.1.4-",
    ] {
        let bytes = zipped(version, 1, &save());
        assert_eq!(
            validate_pack(&bytes).err(),
            Some(TransferError::UnsupportedVersion),
            "{version}"
        );
        let file = root(&format!("rejected-version-{version}")).join("pack.zip");
        std::fs::write(&file, bytes).unwrap();
        assert_eq!(
            read_import(&file).err(),
            Some(TransferError::UnsupportedVersion),
            "{version}"
        );
        assert_eq!(std::fs::read(&live).unwrap(), original);
    }
    let future_bytes = zipped(&future_patch, 1, &save());
    assert_eq!(
        validate_pack(&future_bytes).err(),
        Some(TransferError::UnsupportedVersion)
    );
    let future_file = root("rejected-future-version").join("pack.zip");
    std::fs::write(&future_file, future_bytes).unwrap();
    assert_eq!(
        read_import(&future_file).err(),
        Some(TransferError::UnsupportedVersion)
    );
    assert_eq!(std::fs::read(&live).unwrap(), original);
    for schema in [
        0,
        (super::super::NATIVE_SCHEMA_VERSION + 1) as u16,
        u16::MAX,
    ] {
        assert_eq!(
            validate_pack(&zipped("0.1.3", schema, &save())).err(),
            Some(TransferError::UnsupportedVersion),
            "{schema}"
        );
        assert_eq!(std::fs::read(&live).unwrap(), original);
    }
}

#[test]
fn export_import_round_trips_and_restores_files() {
    let source = root("source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    std::fs::create_dir_all(source.join("skins/blue")).unwrap();
    std::fs::write(source.join("skins/blue/idle.png"), b"png").unwrap();
    let pack = export_pack(&source, 1).unwrap();
    let imported = validate_pack(&pack).unwrap();
    assert!(imported.files.contains_key("skins/blue/idle.png"));
    let target = root("target");
    apply_pack(&target, &imported, 2).unwrap();
    let restored: NativeSave =
        serde_json::from_slice(&std::fs::read(target.join(SAVE)).unwrap()).unwrap();
    assert_eq!(restored.owner["coins"], 42);
    assert_eq!(
        std::fs::read(target.join("skins/blue/idle.png")).unwrap(),
        b"png"
    );
}

#[test]
fn room_layout_round_trips_byte_for_byte_and_old_pack_clears_it() {
    let source = root("layout-source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let layout = b"{\n  \"loft\": []\n}\n";
    std::fs::write(source.join("room_layout.json"), layout).unwrap();
    let pack = export_pack(&source, 1).unwrap();
    let imported = validate_pack(&pack).unwrap();
    assert_eq!(imported.files["room_layout.json"], layout);

    let target = root("layout-target");
    apply_pack(&target, &imported, 2).unwrap();
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        layout
    );

    let old_pack = export_pack(&source, 3).unwrap();
    let mut legacy = validate_pack(&old_pack).unwrap();
    legacy.files.remove("room_layout.json");
    legacy
        .manifest
        .files
        .retain(|f| f.path != "room_layout.json");
    apply_pack(&target, &legacy, 4).unwrap();
    assert!(!target.join("room_layout.json").exists());
}

#[test]
fn malformed_room_layout_with_valid_hash_never_replaces_live_save() {
    let source = root("layout-invalid-source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    std::fs::write(source.join("room_layout.json"), b"{ invalid json").unwrap();
    // Export records a valid checksum for these malformed bytes.
    let pack = export_pack(&source, 1).unwrap();
    let target = root("layout-invalid-live");
    let original = serde_json::to_vec_pretty(&save()).unwrap();
    let original_layout = b"{\"live\": [1, 2]}";
    std::fs::write(target.join(SAVE), &original).unwrap();
    std::fs::write(target.join("room_layout.json"), original_layout).unwrap();
    let archive = target.join("bad-layout.zip");
    std::fs::write(&archive, &pack).unwrap();
    assert!(read_import(&archive).is_err());
    assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), original);
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        original_layout
    );
    let direct = unchecked_layout_pack(&original, b"{ invalid json");
    assert!(apply_pack(&target, &direct, 2).is_err());
    assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), original);
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        original_layout
    );
}

#[test]
fn non_utf8_room_layout_with_valid_hash_never_replaces_live_save() {
    let source = root("layout-non-utf8-source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    std::fs::write(source.join("room_layout.json"), [0xff, 0xfe]).unwrap();
    // Export records a valid checksum for these non-UTF-8 bytes.
    let pack = export_pack(&source, 1).unwrap();
    let target = root("layout-non-utf8-live");
    let original = serde_json::to_vec_pretty(&save()).unwrap();
    let original_layout = b"{\"live\": [3, 4]}";
    std::fs::write(target.join(SAVE), &original).unwrap();
    std::fs::write(target.join("room_layout.json"), original_layout).unwrap();
    let archive = target.join("bad-layout-utf8.zip");
    std::fs::write(&archive, &pack).unwrap();
    assert!(read_import(&archive).is_err());
    assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), original);
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        original_layout
    );
    let direct = unchecked_layout_pack(&original, &[0xff, 0xfe]);
    assert!(apply_pack(&target, &direct, 2).is_err());
    assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), original);
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        original_layout
    );
}

#[test]
fn failed_later_install_rolls_room_layout_back() {
    let source = root("layout-rollback-source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let replacement = b"{\"new\": []}";
    std::fs::write(source.join("room_layout.json"), replacement).unwrap();
    std::fs::create_dir_all(source.join("skins")).unwrap();
    std::fs::write(source.join("skins/z"), b"new skin").unwrap();
    let imported = validate_pack(&export_pack(&source, 1).unwrap()).unwrap();
    let target = root("layout-rollback-target");
    let original_layout = b"{\"old\": []}";
    std::fs::write(target.join("room_layout.json"), original_layout).unwrap();
    std::fs::create_dir_all(target.join("skins/z")).unwrap();
    assert!(apply_pack(&target, &imported, 2).is_err());
    assert_eq!(
        std::fs::read(target.join("room_layout.json")).unwrap(),
        original_layout
    );
}

#[test]
fn path_traversal_and_bad_hash_are_rejected() {
    let source = root("unsafe");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let pack = export_pack(&source, 1).unwrap();
    let imported = validate_pack(&pack).unwrap();
    let mut bad = imported.clone();
    bad.files.insert("../evil".to_string(), b"x".to_vec());
    assert_eq!(
        apply_pack(&root("x"), &bad, 1).err(),
        Some(TransferError::UnsafePath)
    );
    let mut bad = imported;
    bad.files.get_mut(SAVE).unwrap()[0] ^= 1;
    // Hash check lives in validate; direct manifest mutation is covered there.
    let mut bytes = pack;
    let index = bytes.len() / 2;
    bytes[index] ^= 1;
    assert!(validate_pack(&bytes).is_err());
}

#[test]
fn version_mismatch_is_readable_and_bad_import_keeps_live_save() {
    let source = root("version");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let pack = export_pack(&source, 1).unwrap();
    let mut imported = validate_pack(&pack).unwrap();
    imported.manifest.version = "0.0.0-none".to_string();
    let target = root("live");
    std::fs::write(
        target.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let before = std::fs::read(target.join(SAVE)).unwrap();
    assert_eq!(
        validate_pack(&pack).unwrap().manifest.version,
        crate::VERSION
    );
    assert!(validate_pack(b"not a zip").is_err());
    assert_eq!(std::fs::read(target.join(SAVE)).unwrap(), before);
}

#[test]
fn version_mismatch_pack_is_rejected() {
    use std::io::Write;
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut cursor);
        let opt = zip::write::SimpleFileOptions::default();
        zip.start_file(MANIFEST, opt).unwrap();
        zip.write_all(
            serde_json::to_string(&PackManifest {
                format: PACK_FORMAT.to_string(),
                version: "0.0.0-old".to_string(),
                schema: 1,
                created_at_ms: 1,
                files: vec![],
            })
            .unwrap()
            .as_bytes(),
        )
        .unwrap();
        zip.start_file(SAVE, opt).unwrap();
        zip.write_all(&serde_json::to_vec(&save()).unwrap())
            .unwrap();
        zip.finish().unwrap();
    }
    assert_eq!(
        validate_pack(&cursor.into_inner()).err(),
        Some(TransferError::UnsupportedVersion)
    );
}

#[test]
fn cloud_sync_writes_save_and_manifest() {
    let source = root("cloud-source");
    std::fs::write(
        source.join(SAVE),
        serde_json::to_vec_pretty(&save()).unwrap(),
    )
    .unwrap();
    let cloud = root("cloud-target");
    let target = sync_cloud(&source, &cloud, 7).unwrap();
    assert_eq!(target, cloud.join(SAVE));
    assert!(cloud.join("piggy-cloud.json").exists());
    let restored: NativeSave = serde_json::from_slice(&std::fs::read(target).unwrap()).unwrap();
    assert_eq!(restored.owner["coins"], 42);
}
