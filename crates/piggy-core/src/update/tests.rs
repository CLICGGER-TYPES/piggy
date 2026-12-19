use super::*;

#[test]
fn newer_versions_are_detected() {
    assert!(is_newer("0.1.1", "0.1.0-alpha.0"));
    assert!(is_newer("v0.2.0", "0.1.9"));
    assert!(is_newer("0.1.0", "0.1.0-alpha.0"));
    assert!(is_newer("0.1.0-alpha.10", "0.1.0-alpha.2"));
    assert!(!is_newer("0.1.0", "0.1.0"));
    assert!(!is_newer("0.0.9", "0.1.0"));
    assert!(!is_newer("nope", "0.1.0"));
}

#[test]
fn manifest_only_returns_for_newer_versions() {
    let newer = br#"{"version":"0.1.1","notes":"fix","url":"https://example.test","sha256":"abc","size":123,"signature":"dead"}"#;
    let manifest = check_manifest(newer, "0.1.0-alpha.0").unwrap().unwrap();
    assert_eq!(manifest.version, "0.1.1");
    assert_eq!(manifest.notes.as_deref(), Some("fix"));
    assert_eq!(manifest.sha256.as_deref(), Some("abc"));
    assert_eq!(manifest.size, Some(123));
    assert_eq!(manifest.signature.as_deref(), Some("dead"));

    let same = br#"{"version":"0.1.0-alpha.0"}"#;
    assert!(check_manifest(same, "0.1.0-alpha.0").unwrap().is_none());
    assert!(check_manifest(b"not json", "0.1.0").is_err());
}

#[test]
fn install_round_trips_and_sets_executable_marker() {
    let root = std::env::temp_dir().join(format!("piggy-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"new-panel").unwrap();
    let installed = install_panel_binary(&root, &payload, "v0.1.1", 42).unwrap();
    assert_eq!(installed.version, "0.1.1");
    assert!(
        installed
            .binary
            .ends_with(format!("piggy-panel-0.1.1{}", std::env::consts::EXE_SUFFIX))
    );
    assert!(installed.binary.exists());
    assert_eq!(fs::read(&installed.binary).unwrap(), b"new-panel");
    assert_eq!(read_installed_update(&root).unwrap(), installed);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(
            fs::metadata(&installed.binary)
                .unwrap()
                .permissions()
                .mode()
                & 0o111,
            0
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn restart_gate_requires_newer_version_and_different_binary() {
    let root = std::env::temp_dir().join(format!("piggy-update-gate-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"new-panel").unwrap();
    let installed = install_panel_binary(&root, &payload, "0.1.1", 42).unwrap();
    let old = root.join("old-panel");
    assert!(should_restart_into(&installed, "0.1.0-alpha.0", &old));
    assert!(!should_restart_into(&installed, "0.1.1", &old));
    assert!(!should_restart_into(&installed, "0.2.0", &old));
    assert!(!should_restart_into(
        &installed,
        "0.1.0-alpha.0",
        &installed.binary
    ));
    fs::remove_file(&installed.binary).unwrap();
    assert!(!should_restart_into(&installed, "0.1.0-alpha.0", &old));
    let _ = fs::remove_dir_all(&root);
}

fn signed_manifest() -> (UpdateManifest, String) {
    use ed25519_dalek::Signer;
    let key = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
    let size = 5u64;
    let sha = sha256_hex(b"hello");
    let signature = key.sign(&manifest_payload("0.1.1", size, &sha)).to_bytes();
    let manifest = UpdateManifest {
        mirrors: Vec::new(),
        pan_url: None,
        pan_label: None,
        package: None,
        version: "0.1.1".to_string(),
        notes: None,
        url: Some("https://example.test/piggy".to_string()),
        sha256: Some(sha),
        size: Some(size),
        signature: Some(hex(&signature)),
        channel: None,
        tag: None,
    };
    (manifest, hex(&key.verifying_key().to_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::new();
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[test]
fn manifest_signature_binds_version_size_and_sha() {
    let (manifest, public) = signed_manifest();
    assert!(verify_manifest_signature(&manifest, &public).is_ok());
    assert!(verify_manifest_signature(&manifest, &public.to_uppercase()).is_ok());

    let mut tampered = manifest.clone();
    tampered.version = "0.1.2".to_string();
    assert!(verify_manifest_signature(&tampered, &public).is_err());

    let mut tampered = manifest.clone();
    tampered.size = Some(6);
    assert!(verify_manifest_signature(&tampered, &public).is_err());

    let mut tampered = manifest;
    tampered.sha256 = Some("00".repeat(32));
    assert!(verify_manifest_signature(&tampered, &public).is_err());
}

#[test]
fn stable_manifest_signature_binds_channel_and_tag() {
    use ed25519_dalek::Signer;
    let key = ed25519_dalek::SigningKey::from_bytes(&[9u8; 32]);
    let size = 5u64;
    let sha = sha256_hex(b"hello");
    let signature = key
        .sign(&stable_manifest_payload(
            "0.1.1", size, &sha, "stable", "v0.1.1",
        ))
        .to_bytes();
    let manifest = UpdateManifest {
        mirrors: Vec::new(),
        pan_url: None,
        pan_label: None,
        version: "0.1.1".to_string(),
        notes: None,
        url: Some("https://example.test/piggy".to_string()),
        sha256: Some(sha),
        size: Some(size),
        signature: Some(hex(&signature)),
        channel: Some("stable".to_string()),
        tag: Some("v0.1.1".to_string()),
        package: None,
    };
    let public = hex(&key.verifying_key().to_bytes());
    assert!(verify_manifest_signature(&manifest, &public).is_ok());
    let mut tampered = manifest.clone();
    tampered.channel = Some("beta".to_string());
    assert!(verify_manifest_signature(&tampered, &public).is_err());
    let mut tampered = manifest;
    tampered.tag = Some("v0.1.2".to_string());
    assert!(verify_manifest_signature(&tampered, &public).is_err());
}

#[test]
fn manifest_signature_requires_size_sha_and_signature() {
    let (manifest, public) = signed_manifest();
    let mut missing = manifest.clone();
    missing.size = None;
    assert!(verify_manifest_signature(&missing, &public).is_err());
    let mut missing = manifest.clone();
    missing.sha256 = None;
    assert!(verify_manifest_signature(&missing, &public).is_err());
    let mut missing = manifest;
    missing.signature = None;
    assert!(verify_manifest_signature(&missing, &public).is_err());
}

#[test]
fn artifact_size_and_sha_are_enforced() {
    let digest = sha256_hex(b"hello");
    assert!(verify_artifact(b"hello", 5, &digest).is_ok());
    assert!(verify_artifact(b"hello", 5, &digest.to_uppercase()).is_ok());
    assert!(verify_artifact(b"hello!", 5, &digest).is_err());
    assert!(verify_artifact(b"hello", 6, &digest).is_err());
    assert_eq!(
        digest,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
}

#[test]
fn prerelease_is_opt_in_and_channel_and_tag_must_match_version() {
    let rc = br#"{"version":"0.1.5-rc.2","channel":"prerelease","tag":"v0.1.5-rc.2"}"#;
    assert!(check_manifest(rc, "0.1.4").unwrap().is_none());
    assert_eq!(
        check_manifest_with_prerelease(rc, "0.1.4", true)
            .unwrap()
            .unwrap()
            .version,
        "0.1.5-rc.2"
    );
    let mismatch = br#"{"version":"0.1.5-rc.2","channel":"stable","tag":"v0.1.5-rc.2"}"#;
    assert!(check_manifest_with_prerelease(mismatch, "0.1.4", true).is_err());
    let bad_tag = br#"{"version":"0.1.5-rc.2","channel":"prerelease","tag":"v0.1.5-rc.1"}"#;
    assert!(check_manifest_with_prerelease(bad_tag, "0.1.4", true).is_err());
}

#[test]
fn package_signature_binds_release_metadata_and_bytes() {
    use ed25519_dalek::Signer;
    let key = ed25519_dalek::SigningKey::from_bytes(&[11u8; 32]);
    let mut manifest = signed_manifest().0;
    manifest.channel = Some("prerelease".into());
    manifest.tag = Some("v0.1.1-rc.2".into());
    manifest.version = "0.1.1-rc.2".into();
    let package = PackageManifest {
        kind: "archive".into(),
        url: "https://example.test/a.zip".into(),
        size: 5,
        sha256: sha256_hex(b"hello"),
        signature: String::new(),
    };
    let mut package = package;
    package.signature = hex(&key.sign(&package_payload(&manifest, &package)).to_bytes());
    manifest.package = Some(package);
    let public = hex(key.verifying_key().as_bytes());
    assert!(verify_package(&manifest, b"hello", &public, false).is_err());
    assert!(verify_package(&manifest, b"hello", &public, true).is_ok());
    assert!(verify_package(&manifest, b"wrong", &public, true).is_err());
    let mut altered = manifest.clone();
    altered.package.as_mut().unwrap().url.push_str(".exe");
    assert!(verify_package_signature(&altered, &public, true).is_err());
    assert!(verify_package(&manifest, b"tampered", &public, true).is_err());
    manifest.tag = Some("v0.1.1-rc.1".into());
    assert!(verify_package(&manifest, b"hello", &public, true).is_err());
}

#[test]
fn attempt_health_and_rollback_state_round_trip() {
    let root = std::env::temp_dir().join(format!("piggy-update-state-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"new-panel").unwrap();
    let installed = install_panel_binary(&root, &payload, "0.1.1", 10).unwrap();
    write_attempt(&root, &installed, 20).unwrap();
    mark_healthy(&root, &installed, 30).unwrap();
    assert_eq!(read_attempt(&root).unwrap().version, "0.1.1");
    assert_eq!(read_health(&root).unwrap().version, "0.1.1");
    assert!(health_matches(&installed, &read_health(&root).unwrap()));

    let rollback = rollback_installed(&root, &installed, 40, "启动超时").unwrap();
    assert_eq!(rollback.version, "0.1.1");
    assert!(!installed.binary.exists());
    assert!(read_installed_update(&root).is_none());
    assert!(read_attempt(&root).is_none());
    assert!(read_health(&root).is_none());
    assert_eq!(take_rollback(&root).unwrap().reason, "启动超时");
    assert!(read_rollback(&root).is_none());
    let failed = fs::read_dir(root.join("updates").join("failed"))
        .unwrap()
        .count();
    assert_eq!(failed, 1);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rollback_waits_for_grace_and_health() {
    let root = std::env::temp_dir().join(format!("piggy-update-grace-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"new-panel").unwrap();
    let installed = install_panel_binary(&root, &payload, "0.1.1", 10).unwrap();
    let attempt = UpdateAttempt {
        version: "0.1.1".to_string(),
        binary: installed.binary.clone(),
        at: 1000,
    };
    assert!(!rollback_due(&installed, None, None, 20_000, 10_000));
    assert!(!rollback_due(
        &installed,
        Some(&attempt),
        None,
        10_999,
        10_000
    ));
    assert!(rollback_due(
        &installed,
        Some(&attempt),
        None,
        11_000,
        10_000
    ));
    let health = UpdateHealth {
        version: "0.1.1".to_string(),
        binary: installed.binary.clone(),
        healthy_at: 10_500,
    };
    assert!(!rollback_due(
        &installed,
        Some(&attempt),
        Some(&health),
        20_000,
        10_000
    ));
    let other = UpdateHealth {
        version: "0.1.2".to_string(),
        binary: installed.binary.clone(),
        healthy_at: 10_500,
    };
    assert!(rollback_due(
        &installed,
        Some(&attempt),
        Some(&other),
        20_000,
        10_000
    ));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn heartbeat_and_clean_exit_round_trip() {
    let root = std::env::temp_dir().join(format!("piggy-update-hb-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"new-panel").unwrap();
    let installed = install_panel_binary(&root, &payload, "0.1.3", 10).unwrap();
    write_heartbeat(&root, &installed, 20).unwrap();
    assert_eq!(read_heartbeat(&root).unwrap().at, 20);
    mark_clean_exit(&root, &installed, 30).unwrap();
    let clean = read_clean_exit(&root).unwrap();
    assert!(clean_exit_matches(&installed, &clean, 10));
    assert!(!clean_exit_matches(&installed, &clean, 31));

    rollback_installed(&root, &installed, 40, "崩溃").unwrap();
    assert!(read_heartbeat(&root).is_none());
    assert!(read_clean_exit(&root).is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn install_clears_previous_heartbeat_and_clean_marker() {
    let root = std::env::temp_dir().join(format!("piggy-update-clear-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let payload = root.join("payload.bin");
    fs::write(&payload, b"v1").unwrap();
    let old = install_panel_binary(&root, &payload, "0.1.3", 10).unwrap();
    write_heartbeat(&root, &old, 20).unwrap();
    mark_clean_exit(&root, &old, 21).unwrap();
    fs::write(&payload, b"v2").unwrap();
    let _ = install_panel_binary(&root, &payload, "0.1.3", 30).unwrap();
    assert!(read_heartbeat(&root).is_none());
    assert!(read_clean_exit(&root).is_none());
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn release_index_prefers_latest_and_old_manifests_still_parse() {
    let index: GithubRelease = serde_json::from_str(
        r#"{"tag_name":"v1.2.3","assets":[
        {"name":"piggy.update.json","browser_download_url":"https://example.org/old"},
        {"name":"latest.json","browser_download_url":"https://example.org/new"}]}"#,
    )
    .unwrap();
    assert_eq!(index.manifest_url(), Some("https://example.org/new"));
    let m = check_manifest(br#"{"version":"1.2.3"}"#, "1.0")
        .unwrap()
        .unwrap();
    assert!(m.mirrors.is_empty() && m.pan_url.is_none() && m.pan_label.is_none());
    let m=check_manifest(br#"{"version":"1.2.3","mirrors":["https://example.org/b"],"pan_url":"https://pan.example.org/d","pan_label":"Quark"}"#,"1.0").unwrap().unwrap();
    assert_eq!(m.mirrors, ["https://example.org/b"]);
    assert_eq!(m.pan_label.as_deref(), Some("Quark"));
    assert_eq!(m.pan_url.as_deref(), Some("https://pan.example.org/d"));
}

#[test]
fn multi_platform_release_selects_only_the_matching_payload() {
    let index = br#"{
        "version":"0.1.0", "url":"legacy-linux",
        "platforms":{
            "linux-x86_64":{"version":"0.1.0","url":"piggy-linux"},
            "windows-x86_64":{"version":"0.1.0","url":"piggy-windows.exe"}
        }
    }"#;
    for (target, name) in [
        ("windows-x86_64", "piggy-windows.exe"),
        ("linux-x86_64", "piggy-linux"),
    ] {
        let manifest = check_manifest_for(index, "0.0.9", target).unwrap().unwrap();
        assert_eq!(manifest.url.as_deref(), Some(name));
        assert!(
            check_manifest_for(index, "0.1.0", target)
                .unwrap()
                .is_none()
        );
    }
    assert!(check_manifest_for(index, "0.0.9", "windows-aarch64").is_err());
}
