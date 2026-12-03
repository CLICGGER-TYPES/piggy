//! Local HMAC authentication for panel <-> scene event files.
//!
//! The key lives next to the save with 0600 permissions. This stops accidental
//! or other-user injection of event files, but it is not a boundary against a
//! process running as the same user (it can read the key) or root.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::Duration;

/// Key file name in the per-profile save directory.
pub const KEY_FILE: &str = "piggy.event.key";

#[derive(Clone)]
pub struct EventKey([u8; 32]);

impl EventKey {
    /// Read the shared key, creating it with restrictive permissions if missing.
    pub fn load_or_create(root: &Path) -> Result<Self, std::io::Error> {
        fs::create_dir_all(root)?;
        let path = root.join(KEY_FILE);
        for _ in 0..5 {
            if let Ok(bytes) = fs::read(&path)
                && let Some(key) = Self::from_hex(&bytes)
            {
                return Ok(key);
            }
            match create_key_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "event key file is not readable",
        ))
    }

    pub fn from_hex(bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok()?.trim();
        let mut key = [0u8; 32];
        if text.len() != 64 {
            return None;
        }
        for (index, chunk) in text.as_bytes().chunks_exact(2).enumerate() {
            let hi = hex_value(chunk[0])?;
            let lo = hex_value(chunk[1])?;
            key[index] = (hi << 4) | lo;
        }
        Some(Self(key))
    }

    pub fn sign(&self, seq: i64, kind: &str, ts: i64) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).expect("HMAC accepts 32-byte keys");
        mac.update(payload(seq, kind, ts).as_bytes());
        to_hex(&mac.finalize().into_bytes())
    }

    pub fn verify(&self, seq: i64, kind: &str, ts: i64, signature: &str) -> bool {
        let Some(bytes) = from_hex(signature) else {
            return false;
        };
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.0).expect("HMAC accepts 32-byte keys");
        mac.update(payload(seq, kind, ts).as_bytes());
        mac.verify_slice(&bytes).is_ok()
    }
}

/// Canonical bytes covered by the signature.
pub fn payload(seq: i64, kind: &str, ts: i64) -> String {
    format!("{seq}|{kind}|{ts}")
}

fn create_key_file(path: &Path) -> std::io::Result<()> {
    let mut key = [0u8; 32];
    getrandom::getrandom(&mut key)
        .map_err(|error| std::io::Error::other(format!("random source failed: {error}")))?;
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(to_hex(&key).as_bytes())?;
    file.sync_all()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 2);
    for chunk in text.as_bytes().chunks_exact(2) {
        out.push((hex_value(chunk[0])? << 4) | hex_value(chunk[1])?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_root(tag: &str) -> std::path::PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("piggy-auth-{tag}-{}-{id}", std::process::id()))
    }

    #[test]
    fn key_is_created_reused_and_restricted() {
        let root = temp_root("key");
        let _ = fs::remove_dir_all(&root);
        let first = EventKey::load_or_create(&root).unwrap();
        let again = EventKey::load_or_create(&root).unwrap();
        let signature = first.sign(1, "pet", 1000);
        assert!(again.verify(1, "pet", 1000, &signature));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(root.join(KEY_FILE))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tampered_fields_and_signature_are_rejected() {
        let root = temp_root("tamper");
        let key = EventKey::load_or_create(&root).unwrap();
        let signature = key.sign(7, "feed", 2000);
        assert!(key.verify(7, "feed", 2000, &signature));
        assert!(!key.verify(8, "feed", 2000, &signature));
        assert!(!key.verify(7, "pet", 2000, &signature));
        assert!(!key.verify(7, "feed", 2001, &signature));
        assert!(!key.verify(7, "feed", 2000, "00"));
        let _ = fs::remove_dir_all(&root);
    }
}
