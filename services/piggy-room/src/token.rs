//! Join credential (token) generation and hashing.
//!
//! The wire token is 32 random bytes encoded as lowercase hex. The server keeps
//! only its SHA-256 hash, both in memory and in any future persistence, so a
//! leaked table or log line does not expose usable credentials.

use sha2::{Digest, Sha256};

/// Token length in hex characters (32 random bytes).
pub const TOKEN_HEX_LEN: usize = 64;

/// Generate a fresh token. `None` means the OS random source failed.
pub fn generate() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).ok()?;
    let mut out = String::with_capacity(TOKEN_HEX_LEN);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    Some(out)
}

/// SHA-256 of the token text, lowercase hex. This is the only form kept
/// server-side; lookups are constant work regardless of token contents.
pub fn hash(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut out = String::with_capacity(TOKEN_HEX_LEN);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Cheap shape check before hashing a client-supplied token.
pub fn is_well_formed(token: &str) -> bool {
    token.len() == TOKEN_HEX_LEN
        && token
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_tokens_are_well_formed_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..128 {
            let token = generate().unwrap();
            assert!(is_well_formed(&token), "{token}");
            seen.insert(token);
        }
        assert_eq!(seen.len(), 128);
    }

    #[test]
    fn hash_is_stable_and_hex() {
        let token = "a".repeat(TOKEN_HEX_LEN);
        let first = hash(&token);
        assert_eq!(first, hash(&token));
        assert_eq!(first.len(), TOKEN_HEX_LEN);
        assert!(first.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(first, token);
        assert_ne!(hash(&token), hash(&("b".repeat(TOKEN_HEX_LEN))));
    }

    #[test]
    fn rejects_malformed_tokens() {
        for bad in ["", "abc", &"A".repeat(64), &"g".repeat(64), &"a".repeat(63)] {
            assert!(!is_well_formed(bad), "{bad}");
        }
    }
}
