//! Per-process Ed25519 signatures for panel <-> scene event files.
//!
//! Each process keeps its secret key in memory and publishes only the public
//! key next to the save. This stops reading the shared secret from disk, but a
//! same-user process can still replace the public key file and sign with its
//! own key. It is event-integrity, not process authentication.

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Panel,
    Scene,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Self::Panel => "panel",
            Self::Scene => "scene",
        }
    }
}

/// A process-local signing key plus the role whose public key it publishes.
pub struct ProcessSigner {
    key: SigningKey,
    role: Role,
}

impl ProcessSigner {
    /// Generate a fresh keypair and publish the public key for this role.
    pub fn start(root: &Path, role: Role) -> Result<Self, std::io::Error> {
        fs::create_dir_all(root)?;
        let mut seed = [0u8; 32];
        getrandom::getrandom(&mut seed)
            .map_err(|error| std::io::Error::other(format!("random source failed: {error}")))?;
        let key = SigningKey::from_bytes(&seed);
        write_public_key(
            &public_key_path(root, role),
            &key.verifying_key().to_bytes(),
        )?;
        Ok(Self { key, role })
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn sign(&self, seq: i64, kind: &str, ts: i64, nonce: &str) -> String {
        let signature: Signature = self.key.sign(payload(seq, kind, ts, nonce).as_bytes());
        to_hex(&signature.to_bytes())
    }
}

/// Verify against the public key the sender published for `role`.
pub fn verify_signature(
    root: &Path,
    role: Role,
    seq: i64,
    kind: &str,
    ts: i64,
    nonce: &str,
    signature: &str,
) -> bool {
    let Some(public) = read_public_key(&public_key_path(root, role)) else {
        return false;
    };
    let Ok(public) = <[u8; 32]>::try_from(public.as_slice()) else {
        return false;
    };
    let Ok(verifying) = VerifyingKey::from_bytes(&public) else {
        return false;
    };
    let Some(bytes) = from_hex(signature) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&bytes) else {
        return false;
    };
    verifying
        .verify(payload(seq, kind, ts, nonce).as_bytes(), &signature)
        .is_ok()
}

/// Canonical bytes covered by the signature.
pub fn payload(seq: i64, kind: &str, ts: i64, nonce: &str) -> String {
    format!("{seq}|{kind}|{ts}|{nonce}")
}

/// Fresh random nonce for one event.
pub fn new_nonce() -> String {
    let mut bytes = [0u8; 16];
    if getrandom::getrandom(&mut bytes).is_err() {
        return String::new();
    }
    to_hex(&bytes)
}

/// Process-local replay cache with a clock-skew window.
#[derive(Debug)]
pub struct ReplayCache {
    window_ms: i64,
    seen: HashMap<String, i64>,
}

impl ReplayCache {
    pub fn new(window_ms: i64) -> Self {
        Self {
            window_ms: window_ms.max(0),
            seen: HashMap::new(),
        }
    }

    pub fn window_ms(&self) -> i64 {
        self.window_ms
    }

    /// Accept a nonce once within the time window, pruning old entries.
    pub fn accept(&mut self, nonce: &str, ts: i64, now_ms: i64) -> bool {
        self.prune(now_ms);
        if nonce.is_empty() {
            return false;
        }
        if ts > now_ms.saturating_add(self.window_ms) || now_ms.saturating_sub(ts) > self.window_ms
        {
            return false;
        }
        if self.seen.contains_key(nonce) {
            return false;
        }
        self.seen.insert(nonce.to_string(), ts);
        true
    }

    fn prune(&mut self, now_ms: i64) {
        let cutoff = now_ms.saturating_sub(self.window_ms);
        self.seen.retain(|_, ts| *ts >= cutoff);
    }
}

fn public_key_path(root: &Path, role: Role) -> PathBuf {
    root.join(format!("piggy.event-key-{}.pub", role.label()))
}

fn write_public_key(path: &Path, key: &[u8; 32]) -> Result<(), std::io::Error> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(to_hex(key).as_bytes())?;
    file.sync_all()
}

fn read_public_key(path: &Path) -> Option<Vec<u8>> {
    let bytes = fs::read(path).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?.trim();
    from_hex(text)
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

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct LedgerEntry {
    nonce: String,
    ts: i64,
    sig: String,
}

/// Append-only, signed nonce ledger for one receiver.
pub struct PersistentReplayCache {
    cache: ReplayCache,
    path: PathBuf,
    key: SigningKey,
    tampered: bool,
}

impl PersistentReplayCache {
    pub fn open(path: PathBuf, window_ms: i64, now_ms: i64) -> Self {
        let key = load_or_create_ledger_key(&path.with_extension("key"));
        let mut cache = ReplayCache::new(window_ms);
        let mut tampered = false;
        if let Ok(text) = fs::read_to_string(&path) {
            for line in text.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                let Ok(entry) = serde_json::from_str::<LedgerEntry>(line) else {
                    tampered = true;
                    break;
                };
                if !verify_ledger_entry(&key, &entry) {
                    tampered = true;
                    break;
                }
                if now_ms.saturating_sub(entry.ts) <= window_ms
                    && now_ms.saturating_sub(entry.ts) >= -window_ms
                {
                    cache.seen.insert(entry.nonce, entry.ts);
                }
            }
            if tampered {
                cache.seen.clear();
            }
        }
        Self {
            cache,
            path,
            key,
            tampered,
        }
    }

    /// Accept once, append a signed line, and fail closed if the ledger was
    /// previously tampered with.
    pub fn accept(&mut self, nonce: &str, ts: i64, now_ms: i64) -> bool {
        if self.tampered || !self.cache.accept(nonce, ts, now_ms) {
            return false;
        }
        let signature = sign_ledger_entry(&self.key, nonce, ts);
        if self.append(nonce, ts, &signature).is_err() {
            return false;
        }
        true
    }

    fn append(&self, nonce: &str, ts: i64, signature: &str) -> Result<(), std::io::Error> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let entry = serde_json::to_vec(&LedgerEntry {
            nonce: nonce.to_string(),
            ts,
            sig: signature.to_string(),
        })
        .map_err(|error| std::io::Error::other(error.to_string()))?;
        let mut options = OpenOptions::new();
        options.append(true).create(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&self.path)?;
        file.write_all(&entry)?;
        file.write_all(b"\n")?;
        file.sync_all()
    }
}

fn load_or_create_ledger_key(path: &Path) -> SigningKey {
    if let Ok(bytes) = fs::read(path)
        && let Some(seed) = seed_from_hex(&bytes)
    {
        return SigningKey::from_bytes(&seed);
    }
    let mut seed = [0u8; 32];
    if getrandom::getrandom(&mut seed).is_err() {
        return SigningKey::from_bytes(&[0u8; 32]);
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    if let Ok(mut file) = options.open(path) {
        let _ = file.write_all(to_hex(&seed).as_bytes());
        let _ = file.sync_all();
    }
    SigningKey::from_bytes(&seed)
}

fn seed_from_hex(bytes: &[u8]) -> Option<[u8; 32]> {
    let text = std::str::from_utf8(bytes).ok()?.trim();
    let decoded = from_hex(text)?;
    <[u8; 32]>::try_from(decoded.as_slice()).ok()
}

fn ledger_payload(nonce: &str, ts: i64) -> String {
    format!("{nonce}|{ts}")
}

fn sign_ledger_entry(key: &SigningKey, nonce: &str, ts: i64) -> String {
    let signature: Signature = key.sign(ledger_payload(nonce, ts).as_bytes());
    to_hex(&signature.to_bytes())
}

fn verify_ledger_entry(key: &SigningKey, entry: &LedgerEntry) -> bool {
    let Some(bytes) = from_hex(&entry.sig) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&bytes) else {
        return false;
    };
    key.verifying_key()
        .verify(
            ledger_payload(&entry.nonce, entry.ts).as_bytes(),
            &signature,
        )
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    fn temp_root(tag: &str) -> PathBuf {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("piggy-auth-{tag}-{}-{id}", std::process::id()))
    }

    #[test]
    fn signatures_are_role_bound_and_rotate() {
        let root = temp_root("roles");
        let _ = fs::remove_dir_all(&root);
        let panel = ProcessSigner::start(&root, Role::Panel).unwrap();
        let scene = ProcessSigner::start(&root, Role::Scene).unwrap();

        let panel_sig = panel.sign(1, "petted", 1000, "n1");
        assert!(verify_signature(
            &root,
            Role::Panel,
            1,
            "petted",
            1000,
            "n1",
            &panel_sig
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            1,
            "petted",
            1000,
            "n1",
            &panel_sig
        ));

        let scene_sig = scene.sign(2, "pet", 2000, "n2");
        assert!(verify_signature(
            &root,
            Role::Scene,
            2,
            "pet",
            2000,
            "n2",
            &scene_sig
        ));
        assert!(!verify_signature(
            &root,
            Role::Panel,
            2,
            "pet",
            2000,
            "n2",
            &scene_sig
        ));

        let rotated = ProcessSigner::start(&root, Role::Panel).unwrap();
        assert!(!verify_signature(
            &root,
            Role::Panel,
            1,
            "petted",
            1000,
            "n1",
            &panel_sig
        ));
        let fresh = rotated.sign(3, "petted", 3000, "n3");
        assert!(verify_signature(
            &root,
            Role::Panel,
            3,
            "petted",
            3000,
            "n3",
            &fresh
        ));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let path = root.join("piggy.event-key-panel.pub");
            let mode = fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tampered_fields_are_rejected() {
        let root = temp_root("tamper");
        let key = ProcessSigner::start(&root, Role::Scene).unwrap();
        let signature = key.sign(7, "feed", 2000, "n");
        assert!(verify_signature(
            &root,
            Role::Scene,
            7,
            "feed",
            2000,
            "n",
            &signature
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            8,
            "feed",
            2000,
            "n",
            &signature
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            7,
            "pet",
            2000,
            "n",
            &signature
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            7,
            "feed",
            2001,
            "n",
            &signature
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            7,
            "feed",
            2000,
            "n2",
            &signature
        ));
        assert!(!verify_signature(
            &root,
            Role::Scene,
            7,
            "feed",
            2000,
            "n",
            "00"
        ));
        let _ = fs::remove_dir_all(&root);
    }
    #[test]
    fn replay_cache_rejects_duplicates_and_out_of_window() {
        let mut cache = ReplayCache::new(1_000);
        assert!(cache.accept("a", 10_000, 10_500));
        assert!(!cache.accept("a", 10_000, 10_600));
        assert!(!cache.accept("b", 9_000, 10_500));
        assert!(!cache.accept("c", 12_000, 10_500));
        assert!(cache.accept("b", 10_500, 10_600));
        assert!(!cache.accept("", 10_500, 10_600));
    }

    #[test]
    fn persistent_ledger_is_append_only_and_survives_reopen() {
        let root = temp_root("ledger");
        let path = root.join("ledger.jsonl");
        let mut first = PersistentReplayCache::open(path.clone(), 1_000, 10_000);
        assert!(first.accept("n", 10_000, 10_100));
        let before = fs::read_to_string(&path).unwrap();
        drop(first);
        let mut second = PersistentReplayCache::open(path.clone(), 1_000, 10_200);
        assert!(!second.accept("n", 10_000, 10_300));
        assert!(second.accept("m", 10_300, 10_300));
        let after = fs::read_to_string(&path).unwrap();
        assert!(after.starts_with(&before));
        assert_eq!(after.lines().count(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tampered_ledger_fails_closed() {
        let root = temp_root("ledger-tamper");
        let path = root.join("ledger.jsonl");
        let mut first = PersistentReplayCache::open(path.clone(), 1_000, 10_000);
        assert!(first.accept("n", 10_000, 10_100));
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, text.replace("\"n\"", "\"evil\"")).unwrap();
        let mut second = PersistentReplayCache::open(path, 1_000, 10_200);
        assert!(!second.accept("fresh", 10_200, 10_200));
        let _ = fs::remove_dir_all(&root);
    }
}
