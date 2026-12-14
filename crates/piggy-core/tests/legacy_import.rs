use piggy_core::save::{NativeSave, SaveStore, import_legacy, transfer::*};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Cursor, Write},
    path::PathBuf,
};

fn root(label: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp/legacy-import")
        .join(format!("{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/legacy")
        .join(name)
}

#[test]
fn dsh_exporters_round_trip_through_the_settings_path() {
    // Produced by createSaveArchive and exportOwnerDocumentArchive, with
    // synthetic residents. The second ZIP has two pigs and owner receipts.
    for file in ["dsh.zip", "owner.zip", "v07-real.json"] {
        let dir = root(file);
        let store = SaveStore::new(&dir);
        let previous = store.create_first_run(0).unwrap();
        let (pack, save) = read_import(&fixture(file)).unwrap();
        let backup = apply_pack(&dir, &pack, 1).unwrap();
        assert_eq!(
            serde_json::from_slice::<NativeSave>(&fs::read(backup).unwrap()).unwrap(),
            previous
        );
        assert_eq!(store.read_native().unwrap().unwrap(), save);
        assert_eq!(pack.files.len(), 1);
        assert_eq!(save.provenance.source_sha256.as_ref().unwrap().len(), 64);
        if file == "v07-real.json" {
            assert_eq!(save.pig["name"], "猪猪");
            assert_eq!(save.pig["satiety"], 88);
            assert_eq!(save.owner["coins"], 9891);
            assert_eq!(save.pig["stats"]["tools"], 993);
            assert_eq!(save.owner["inventory"]["apple"], 1);
            assert_eq!(save.pig["memories"].as_array().unwrap().len(), 8);
        } else {
            assert_eq!(save.pig["name"], "小栗子");
            assert_eq!(save.pig["skin"], "mint");
            assert_eq!(save.owner["coins"], 8654);
            assert_eq!(save.pig["xp"], 1800);
            if file == "owner.zip" {
                let doc = &save.legacy_opaque["ownerDocument"];
                assert_eq!(doc["activePigId"], "pig-a");
                assert_eq!(doc["otherPigs"][0]["body"]["name"], "桃子");
                assert_eq!(
                    save.legacy_opaque["workReceipts"]["receipts"][0]["id"],
                    "turn:one"
                );
            }
        }
    }
}

#[test]
fn every_flat_version_including_old_backups() {
    for version in 1..=15 {
        let bytes = if version < 4 {
            format!(r#"{{"version":{version},"name":"果冻","coins":60,"xp":100}}"#).into_bytes()
        } else {
            fs::read(fixture(&format!("v{version:02}.json"))).unwrap()
        };
        let pack = validate_pack(&bytes).unwrap();
        let save: NativeSave = serde_json::from_slice(&pack.files[SAVE]).unwrap();
        assert_eq!(save.provenance.legacy_version, Some(version));
        if version < 4 {
            assert_eq!(save.pig["xp"], 946);
            assert_eq!(save.owner["coins"], 500);
        }
    }
    let wrapped =
        import_legacy(b"\xef\xbb\xbf{\"state\":{\"version\":14,\"level\":20,\"name\":\"old\"}}")
            .unwrap();
    assert_eq!(
        piggy_core::growth::level_for(wrapped.pig["xp"].as_i64().unwrap()),
        20
    );
}

#[test]
fn historical_refunds_and_course_merges_do_not_overflow() {
    let save=import_legacy(br#"{"version":9,"coins":9223372036854775807,"inventory":{"med1":1e200,"med2":1e100},"courses":{"literacy":1e200,"english":1e200},"lessons":{"chinese":9223372036854775807}}"#).unwrap();
    assert!(save.owner["coins"].as_i64().unwrap() > 0);
    assert!(save.pig["lessons"]["chinese"].as_i64().unwrap() > 0);
}

#[test]
fn progress_and_optional_features_survive_fractional_or_missing_fields() {
    let input = json!({"version":15,"name":"🍵小圆","xp":311.6,"coins":20.8,"satiety":87.4,"health":null,"happiness":null,
        "birthday":{"month":10,"day":1},"personality":"peppy","motto":"🛶","catchphrase":"你好","traits":{"strong":17.0},
        "dex":{"forms":{"king":{"count":1}}},"unlockedForms":["king"],"achievements":{"unlocked":{"first-meal":{"firstAt":50}}},
        "fishing":{"bag":[{"key":"fish_koi"}],"rod":2,"spot":"river"},"dress":["scarf"],"worn":["scarf"],
        "garden":{"plots":[1]},"mine":{"level":2},"customSkins":[{"key":"custom-lost"}],"skin":"custom-lost",
        "extensions":{"retired":true},"extData":{"retired":{"stars":42}},"stats":{"feeds":2},
        "activity":{"kind":"fishing","startedAt":150.5,"endsAt":250.0},"settings":{"panel_scale":1.25,"pet_scale":999,"bubble_scale":-10,"soundOn":false,"voice_on":false},
        "pomodoro":{"day":"2026-01-01","minutes":25,"startedAt":5000.0,"todayDone":2}});
    let save = import_legacy(&serde_json::to_vec(&input).unwrap()).unwrap();
    for key in [
        "name",
        "birthday",
        "personality",
        "motto",
        "catchphrase",
        "unlockedForms",
        "worn",
        "skin",
        "customSkins",
        "stats",
    ] {
        assert_eq!(save.pig[key], input[key], "{key}");
    }
    for key in ["dex", "achievements", "dress", "extensions", "extData"] {
        assert_eq!(save.owner[key], input[key]);
    }
    assert_eq!(save.legacy_opaque["garden"], input["garden"]);
    assert_eq!(save.legacy_opaque["mine"], input["mine"]);
    assert_eq!(save.pig["fishing"]["bag"], input["fishing"]["bag"]);
    assert_eq!(save.pig["traits"]["strong"], 17);
    assert_eq!(save.pig["activity"]["startedAt"], 150);
    assert_eq!(save.pig["pomodoroWorkEndsAtMs"], 1_505_000);
    assert_eq!(save.pig["xp"], 312);
    assert_eq!(save.pig["health"], 5);
    assert_eq!(save.owner["coins"], 20);
    assert_eq!(save.pig["panelScale"], 125);
    assert_eq!(save.pig["sceneScale"], 250);
    assert_eq!(save.pig["bubbleScale"], 70);
    assert!(!save.sound_on() && !save.voice_on);
}

fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        writer
            .start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

#[test]
fn malformed_or_oversized_inputs_fail_before_installation() {
    for data in [
        b"\xff\x80".as_slice(),
        b"PK\x03\x04",
        b"{",
        b"[]",
        b"{}",
        br#"{"version":16,"name":"later"}"#,
        br#"{"version":1,"files":{},"stateVersion":15}"#,
        br#"{"documentVersion":1,"pigs":[]}"#,
        br#"{"format":"dsh-piggy-extension","name":"fake","coins":9}"#,
    ] {
        assert!(validate_pack(data).is_err(), "{data:?}");
    }
    let bad = zip(&[
        (
            "backup.json",
            br#"{"version":1,"files":{"state.json":{"size":2,"sha256":"invalid"}}}"#,
        ),
        ("state.json", b"{}"),
    ]);
    assert_eq!(
        validate_pack(&bad).unwrap_err(),
        TransferError::HashMismatch
    );
    for name in [
        "../state.json",
        "C:/state.json",
        "skins/../../state.json",
        "skins\\abc",
    ] {
        assert_eq!(
            validate_pack(&zip(&[(name, b"x")])).unwrap_err(),
            TransferError::UnsafePath
        );
    }
    let dir = root("large");
    let path = dir.join("huge");
    fs::File::create(&path)
        .unwrap()
        .set_len(MAX_PACK_BYTES as u64 + 1)
        .unwrap();
    assert!(read_import(&path).is_err());
    assert_eq!(
        validate_pack(&vec![b' '; MAX_FILE_BYTES + 1]).unwrap_err(),
        TransferError::TooLarge
    );
    let mut invalid = NativeSave::empty();
    for body in [Value::Null, json!([]), json!(42)] {
        invalid.pig = body;
        assert!(invalid.validate().is_err());
    }
}

#[test]
fn failed_sidecar_restores_previous_files_and_never_replaces_lock() {
    let dir = root("rollback");
    let store = SaveStore::new(&dir);
    let before = store.create_first_run(1).unwrap();
    fs::write(dir.join("avatar-first.png"), b"old").unwrap();
    fs::write(dir.join("skins"), b"not a directory").unwrap();
    let (mut pack, _) = read_import(&fixture("owner.zip")).unwrap();
    pack.files
        .insert("avatar-first.png".into(), b"new".to_vec());
    pack.files.insert("skins/a.png".into(), vec![0]);
    assert!(apply_pack(&dir, &pack, 3).is_err());
    assert_eq!(fs::read(dir.join("avatar-first.png")).unwrap(), b"old");
    assert_eq!(store.read_native().unwrap().unwrap(), before);
    pack.files.insert("piggy.panel.lock".into(), vec![]);
    assert_eq!(
        apply_pack(&dir, &pack, 4).unwrap_err(),
        TransferError::UnsafePath
    );
}

#[test]
fn flat_archive_keeps_png_and_receipts_without_installing_scripts() {
    use sha2::{Digest, Sha256};
    let state = json!({"version":15,"name":"糖果","coins":25,"skin":"berry","customSkins":[{"key":"berry","scenes":["idle"],"art":"../unexpected"}]});
    let state = state.to_string();
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend_from_slice(&32u32.to_be_bytes());
    png.extend_from_slice(&32u32.to_be_bytes());
    let mut entries = vec![
        ("state.json", state.as_bytes()),
        ("skins/custom-berry.png", png.as_slice()),
        (
            "state.json.work-events/receipts.json",
            br#"{"version":1,"receipts":[]}"#,
        ),
        ("extensions/old/client.js", b"legacy code"),
    ];
    let mut records = json!({});
    for (name, data) in &entries {
        records[*name] = json!({"size":data.len(),"sha256":format!("{:x}",Sha256::digest(data))});
    }
    let manifest =
        json!({"version":1,"gameVersion":"old","createdAt":1,"stateVersion":15,"files":records})
            .to_string();
    entries.push(("backup.json", manifest.as_bytes()));
    let pack = validate_pack(&zip(&entries)).unwrap();
    assert_eq!(pack.files.len(), 2);
    assert_eq!(pack.files["skins/berry/idle.png"], png);
    let save: NativeSave = serde_json::from_slice(&pack.files[SAVE]).unwrap();
    assert_eq!(save.legacy_opaque["workReceipts"]["version"], 1);
}

#[test]
fn v3_job_alias_and_nested_bad_data() {
    let old=import_legacy(br#"{"version":3,"name":"old","coins":700,"work":{"job":"dish","startedAt":1.5,"endsAt":60001.5}}"#).unwrap();
    assert_eq!(old.pig["activity"]["key"], "dish");
    assert_eq!(old.pig["activity"]["legacyCoins"], 70);
    assert!(validate_pack(br#"{"name":"settings file","version":7}"#).is_err());
    let deep = format!(
        r#"{{"version":15,"name":"x","xp":10,"other":{}0{}}}"#,
        "[".repeat(200),
        "]".repeat(200)
    );
    assert!(validate_pack(deep.as_bytes()).is_err());
    let large = vec![0; MAX_FILE_BYTES / 2 + 1];
    let compressed = zip(&[("a", &large), ("b", &large), ("c", &large), ("d", &large)]);
    assert_eq!(
        validate_pack(&compressed).unwrap_err(),
        TransferError::TooLarge
    );
}

#[test]
fn checksum_valid_null_owner_never_reaches_the_online_clock() {
    use sha2::{Digest, Sha256};
    let mut save = NativeSave::empty();
    save.pig = json!({"name":"bad","hatched":true});
    save.owner = Value::Null;
    let body = serde_json::to_vec(&save).unwrap();
    let manifest =
        json!({"format":PACK_FORMAT,"version":piggy_core::VERSION,"schema":1,"created_at_ms":0,
        "files":[{"path":SAVE,"size":body.len(),"sha256":format!("{:x}",Sha256::digest(&body))}]})
        .to_string();
    let dir = root("null-owner");
    let store = SaveStore::new(&dir);
    let before = store.create_first_run(0).unwrap();
    let archive = dir.join("null-owner.zip");
    fs::write(
        &archive,
        zip(&[(MANIFEST, manifest.as_bytes()), (SAVE, &body)]),
    )
    .unwrap();
    assert_eq!(read_import(&archive).unwrap_err(), TransferError::BadSave);
    let mut live = store.read_native().unwrap().unwrap();
    assert_eq!(live, before);
    piggy_core::life::record_online(&mut live, 10, 30010, "2026-12-14");
}
