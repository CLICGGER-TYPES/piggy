//! Verify a stable update manifest signature with a public key file or hex.
//!
//! Usage:
//!   cargo run -q -p piggy-core --example verify-update-manifest -- \
//!     <manifest.json> <pubkey-file-or-hex>

use std::path::Path;

use piggy_core::update::{UpdateManifest, verify_manifest_signature};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("usage: verify-update-manifest <manifest.json> <pubkey-file-or-hex>");
        std::process::exit(2);
    }
    let bytes = std::fs::read(&args[0]).expect("read manifest");
    let manifest: UpdateManifest =
        serde_json::from_slice(&bytes).expect("parse update manifest");
    let key = if Path::new(&args[1]).is_file() {
        std::fs::read_to_string(&args[1]).expect("read public key")
    } else {
        args[1].clone()
    };
    verify_manifest_signature(&manifest, key.trim()).expect("signature verify failed");
    println!(
        "OK version={} size={} sha256={} tag={}",
        manifest.version,
        manifest.size.unwrap_or(0),
        manifest.sha256.unwrap_or_default(),
        manifest.tag.unwrap_or_default()
    );
}
