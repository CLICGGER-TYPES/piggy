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
fn release_index_prefers_latest() {
    let index: GithubRelease = serde_json::from_str(
        r#"{"tag_name":"v1.2.3","assets":[
        {"name":"piggy.update.json","browser_download_url":"https://example.org/old"},
        {"name":"latest.json","browser_download_url":"https://example.org/new"}]}"#,
    )
    .unwrap();
    assert_eq!(index.manifest_url(), Some("https://example.org/new"));
}

use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};

fn entry(version: &str) -> Value {
    json!({
        "version":version,"channel":if version.contains('-') {"prerelease"} else {"stable"},
        "tag":format!("v{version}"),"kind":"archive","url":"https://example.org/piggy.tar.gz",
        "size":4,"sha256":sha256_hex(b"test"),"signature":"ab".repeat(64)
    })
}

#[test]
fn obsolete_or_ambiguous_documents_are_rejected() {
    let mut old = entry("2.0.0");
    old.as_object_mut().unwrap().remove("kind");
    old["url"] = json!("https://example.org/piggy-update-2.0.0-windows-x86_64.exe");
    assert!(check_manifest(old.to_string().as_bytes(), "1.0").is_err());
    old["package"] = entry("2.0.0");
    assert!(check_manifest(old.to_string().as_bytes(), "1.0").is_err());
    for (key, value) in [
        ("kind", json!("binary")),
        ("url", json!("piggy.exe")),
        ("size", json!(0)),
        ("package", entry("3.0.0")),
        ("tag", json!("v3.0.0")),
        ("channel", json!("prerelease")),
    ] {
        let mut m = entry("2.0.0");
        m[key] = value;
        assert!(
            check_manifest(m.to_string().as_bytes(), "1.0").is_err(),
            "{key}"
        );
    }
}

#[test]
fn reject_cross_platform_packages_and_incomplete_signed_metadata() {
    let mut m = entry("2.0.0");
    let index = json!({"platforms":{"windows-x86_64":m}});
    assert!(check_manifest_for(index.to_string().as_bytes(), "1.0", "windows-x86_64").is_err());
    for key in [
        "tag",
        "channel",
        "signature",
        "kind",
        "size",
        "sha256",
        "url",
    ] {
        m = entry("2.0.0");
        m.as_object_mut().unwrap().remove(key);
        assert!(
            check_manifest(m.to_string().as_bytes(), "1.0").is_err(),
            "{key}"
        );
    }
}

#[test]
fn prerelease_is_opt_in_and_only_newer_versions_are_offered() {
    let bytes = serde_json::to_vec(&entry("2.0.0-rc.2")).unwrap();
    assert_eq!(check_manifest(&bytes, "1.0").unwrap(), None);
    assert_eq!(
        check_manifest_with_prerelease(&bytes, "2.0.0", true).unwrap(),
        None
    );
    assert_eq!(
        check_manifest_with_prerelease(&bytes, "2.0.0-rc.1", true)
            .unwrap()
            .unwrap()
            .version,
        "2.0.0-rc.2"
    );
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in bytes {
        write!(out, "{b:02x}").unwrap();
    }
    out
}

#[test]
fn platform_archive_and_installer_are_independently_signed() {
    let mut windows = entry("2.0.0");
    windows["url"] = json!("https://example.org/piggy.zip");
    windows["installer"] = json!({"kind":"installer","url":"https://example.org/Piggy-Setup-2.0.0-windows-x86_64.exe","size":5,"sha256":sha256_hex(b"setup"),"signature":""});
    windows["pan_url"] = json!("https://pan.quark.cn/s/example");
    let key = SigningKey::from_bytes(&[7; 32]);
    let public = hex(key.verifying_key().as_bytes());
    let m: UpdateManifest = serde_json::from_value(windows.clone()).unwrap();
    let sign = |p| json!(hex(&key.sign(&package_payload(&m, p)).to_bytes()));
    windows["signature"] = sign(&m.archive);
    windows["installer"]["signature"] = sign(m.installer.as_ref().unwrap());
    let index = serde_json::to_vec(
        &json!({"platforms":{"linux-x86_64":entry("2.0.0"),"windows-x86_64":windows}}),
    )
    .unwrap();
    let parse = |platform| check_manifest_for(&index, "1.0", platform);
    assert!(parse("linux-aarch64").is_err());
    let linux = parse("linux-x86_64").unwrap().unwrap();
    assert!(linux.installer.is_none() && linux.pan_url.is_none());
    let m = parse("windows-x86_64").unwrap().unwrap();
    assert_eq!(m.archive.url, "https://example.org/piggy.zip");
    assert_eq!(m.installer.as_ref().unwrap().size, 5);
    verify_package(&m, b"test", &public, false).unwrap();
    assert!(verify_package(&m, b"evil", &public, false).is_err());
    for field in [
        "size",
        "url",
        "sha256",
        "installer",
        "version",
        "signature",
        "channel",
        "tag",
    ] {
        let mut bad = m.clone();
        match field {
            "size" => bad.archive.size += 1,
            "url" => bad.archive.url = "https://example.org/other.zip".into(),
            "sha256" => bad.archive.sha256 = sha256_hex(b"evil"),
            "installer" => {
                bad.installer.as_mut().unwrap().url = "https://example.org/bad.exe".into()
            }
            "version" => {
                bad.version = "2.0.1".into();
                bad.tag = Some("v2.0.1".into());
            }
            "signature" => bad.archive.signature = m.installer.as_ref().unwrap().signature.clone(),
            "channel" => bad.channel = Some("prerelease".into()),
            _ => bad.tag = None,
        }
        assert!(
            verify_package_signature(&bad, &public, false).is_err(),
            "{field}"
        );
    }
}
