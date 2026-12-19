//! Print a hex Ed25519 signature for a release executable or archive.
//!
//! Usage:
//!   PIGGY_RELEASE_KEY_HEX=<64 hex chars> \
//!     cargo run -q -p piggy-core --example sign-update-manifest -- \
//!     <version> <size> <sha256> <channel> <tag> [archive <url>]

use ed25519_dalek::{Signer, SigningKey};

fn main() {
    let key_hex = std::env::var("PIGGY_RELEASE_KEY_HEX")
        .expect("PIGGY_RELEASE_KEY_HEX must contain 32-byte hex seed");
    let key_bytes = from_hex(&key_hex).expect("PIGGY_RELEASE_KEY_HEX is not hex");
    let key: [u8; 32] = key_bytes
        .try_into()
        .expect("PIGGY_RELEASE_KEY_HEX must be 32 bytes");
    let key = SigningKey::from_bytes(&key);
    if let Ok(public) = std::env::var("PIGGY_RELEASE_PUBKEY_HEX") {
        assert!(
            to_hex(key.verifying_key().as_bytes()).eq_ignore_ascii_case(public.trim()),
            "release signing seed does not match the packaged public key"
        );
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 5 && args.len() != 7 {
        eprintln!(
            "usage: sign-update-manifest <version> <size> <sha256> <channel> <tag> [archive <url>]"
        );
        std::process::exit(2);
    }
    let size: u64 = args[1].parse().expect("size must be an integer");
    let payload = if args.len() == 7 {
        let package = piggy_core::update::PackageManifest {
            kind: args[5].clone(),
            url: args[6].clone(),
            size,
            sha256: args[2].clone(),
            signature: String::new(),
        };
        let manifest = piggy_core::update::UpdateManifest {
            version: args[0].clone(),
            channel: Some(args[3].clone()),
            tag: Some(args[4].clone()),
            notes: None,
            url: None,
            sha256: None,
            size: None,
            signature: None,
            mirrors: vec![],
            pan_url: None,
            pan_label: None,
            package: Some(package),
        };
        piggy_core::update::package_payload(&manifest, manifest.package.as_ref().unwrap())
    } else {
        piggy_core::update::stable_manifest_payload(&args[0], size, &args[2], &args[3], &args[4])
    };
    let signature = key.sign(&payload).to_bytes();
    println!("{}", to_hex(&signature));
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    let mut index = 0;
    while index < text.len() {
        bytes.push(u8::from_str_radix(&text[index..index + 2], 16).ok()?);
        index += 2;
    }
    Some(bytes)
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}
