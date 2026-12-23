//! Verify a stable update manifest signature with a public key file or hex.
//!
//! Usage:
//!   cargo run -q -p piggy-core --example verify-update-manifest -- \
//!     <manifest.json> <pubkey-file-or-hex>

use std::path::Path;

use piggy_core::update::{UpdateManifest, verify_package_signature};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: verify-update-manifest <manifest.json> <pubkey-file-or-hex>");
        std::process::exit(2);
    }
    let bytes = std::fs::read(&args[0]).expect("read manifest");
    let index: serde_json::Value = serde_json::from_slice(&bytes).expect("parse release index");
    let key = if Path::new(&args[1]).is_file() {
        std::fs::read_to_string(&args[1]).expect("read public key")
    } else {
        args[1].clone()
    };
    for platform in ["linux-x86_64", "windows-x86_64"] {
        let manifest: UpdateManifest =
            serde_json::from_value(index["platforms"][platform].clone()).expect("parse platform");
        verify_package_signature(&manifest, key.trim(), true).expect("signature verify failed");
        println!(
            "OK {platform} version={} sha256={}",
            manifest.version, manifest.archive.sha256
        );
    }
}
