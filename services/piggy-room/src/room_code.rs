//! Room-code generation and validation.
//!
//! Codes are six symbols from a 32-symbol alphabet that omits `0/O/1/I` so a
//! code read aloud or typed by hand stays unambiguous. Validation normalizes
//! case, surrounding whitespace and `-` separators before checking the format.

use getrandom::getrandom;

/// Unambiguous alphabet: digits 2-9 plus A-Z without I and O.
pub const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// Number of symbols in a room code.
pub const CODE_LEN: usize = 6;

/// Longest raw input we are willing to normalize.
const MAX_INPUT_LEN: usize = 32;

/// Normalize a user-supplied code. Returns `None` when the result cannot be a
/// valid code; callers map that onto `BAD_ROOM_CODE`.
pub fn normalize(input: &str) -> Option<String> {
    if input.len() > MAX_INPUT_LEN {
        return None;
    }
    let mut out = String::with_capacity(CODE_LEN);
    for ch in input.chars() {
        if ch == '-' || ch.is_whitespace() {
            continue;
        }
        let upper = ch.to_ascii_uppercase();
        if !upper.is_ascii() || !ALPHABET.contains(&(upper as u8)) {
            return None;
        }
        out.push(upper);
    }
    if out.len() == CODE_LEN {
        Some(out)
    } else {
        None
    }
}

/// True when `normalize` would accept `input`.
pub fn is_valid(input: &str) -> bool {
    normalize(input).is_some()
}

/// Generate one random code. The alphabet size divides 256 exactly, so the
/// modulo of a uniform byte is uniform over the alphabet.
pub fn generate() -> Option<String> {
    let mut out = String::with_capacity(CODE_LEN);
    while out.len() < CODE_LEN {
        let mut bytes = [0u8; 16];
        getrandom(&mut bytes).ok()?;
        for byte in bytes {
            if out.len() == CODE_LEN {
                break;
            }
            out.push(ALPHABET[(byte as usize) % ALPHABET.len()] as char);
        }
    }
    Some(out)
}

/// Generate a code that `exists` rejects, retrying up to `retries` times.
/// `None` means either the random source failed or every candidate collided;
/// both map onto `INTERNAL` at the call site.
pub fn generate_unique(mut exists: impl FnMut(&str) -> bool, retries: usize) -> Option<String> {
    for _ in 0..retries.max(1) {
        let code = generate()?;
        if !exists(&code) {
            return Some(code);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabet_is_unambiguous_and_32_symbols() {
        assert_eq!(ALPHABET.len(), 32);
        for banned in *b"0O1I" {
            assert!(!ALPHABET.contains(&banned), "{}", banned as char);
        }
        let mut sorted = ALPHABET.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ALPHABET.len());
    }

    #[test]
    fn normalizes_case_space_and_dash() {
        assert_eq!(normalize("abc234").as_deref(), Some("ABC234"));
        assert_eq!(normalize(" ABC-234 ").as_deref(), Some("ABC234"));
        assert_eq!(normalize("AB C 234").as_deref(), Some("ABC234"));
    }

    #[test]
    fn rejects_bad_codes() {
        for bad in [
            "", "ABC23", "ABC2345", "ABC23O", "ABC230", "ABC23I", "ABC231", "ABC23!",
        ] {
            assert!(!is_valid(bad), "{bad}");
        }
        assert!(!is_valid(&"A".repeat(33)));
    }

    #[test]
    fn generated_codes_are_valid_and_varied() {
        let mut seen = std::collections::HashSet::new();
        for _ in 0..256 {
            let code = generate().unwrap();
            assert!(is_valid(&code), "{code}");
            seen.insert(code);
        }
        assert!(seen.len() > 200, "codes should not collide heavily");
    }

    #[test]
    fn generate_unique_retries_on_collision() {
        let mut calls = 0;
        let code = generate_unique(
            |_| {
                calls += 1;
                calls == 1
            },
            4,
        )
        .unwrap();
        assert!(is_valid(&code));
        assert_eq!(calls, 2);
    }

    #[test]
    fn generate_unique_gives_up() {
        assert!(generate_unique(|_| true, 3).is_none());
    }
}
