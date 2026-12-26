//! The parent PIN: format, Argon2id hash, and lockout after repeated failures.

use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};
use subtle::ConstantTimeEq;

const LOCK_AFTER: u32 = 5;
const FIRST_LOCK_MS: u64 = 300_000;
const MAX_LOCK_MS: u64 = 86_400_000;

/// 4 to 6 ASCII digits.
pub fn valid_pin(pin: &str) -> bool {
    (4..=6).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinHash {
    pub salt: [u8; 16],
    pub hash: [u8; 32],
}

impl PinHash {
    /// The salt and hash as lowercase hex (32 and 64 digits), as the room file stores them.
    pub fn to_hex(&self) -> (String, String) {
        (hex::encode(self.salt), hex::encode(self.hash))
    }

    /// Reads the room file's hex form; `None` for a wrong length or a non-hex digit.
    pub fn from_hex(salt: &str, hash: &str) -> Option<PinHash> {
        let mut s = [0u8; 16];
        let mut h = [0u8; 32];
        hex::decode_to_slice(salt, &mut s).ok()?;
        hex::decode_to_slice(hash, &mut h).ok()?;
        Some(PinHash { salt: s, hash: h })
    }
}

/// A fresh random salt.
pub fn new_salt() -> [u8; 16] {
    rand::random()
}

/// Argon2id, m = 19456 KiB, t = 2, p = 1.
pub fn hash_pin(pin: &str, salt: [u8; 16]) -> PinHash {
    let params = Params::new(19_456, 2, 1, Some(32)).expect("valid Argon2 parameters");
    let mut hash = [0u8; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(pin.as_bytes(), &salt, &mut hash)
        .expect("Argon2 hashing with a 16-byte salt");
    PinHash { salt, hash }
}

/// Constant-time comparison against the stored hash.
pub fn verify_pin(pin: &str, h: &PinHash) -> bool {
    hash_pin(pin, h.salt).hash.ct_eq(&h.hash).into()
}

/// Failed-attempt counter. After 5 consecutive failures entry is locked for 5 minutes,
/// doubling with each further failure, up to 24 hours.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinGuard {
    pub consecutive_failures: u32,
    pub locked_until_ms: u64,
}

impl PinGuard {
    /// `Err(retry_at_ms)` while locked.
    pub fn check(&self, now_ms: u64) -> Result<(), u64> {
        if now_ms < self.locked_until_ms {
            Err(self.locked_until_ms)
        } else {
            Ok(())
        }
    }

    pub fn record(&mut self, ok: bool, now_ms: u64) {
        if ok {
            *self = PinGuard::default();
            return;
        }
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
        if self.consecutive_failures >= LOCK_AFTER {
            let doublings = (self.consecutive_failures - LOCK_AFTER).min(20);
            let lock = (FIRST_LOCK_MS << doublings).min(MAX_LOCK_MS);
            self.locked_until_ms = now_ms.saturating_add(lock);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_hash_hex_round_trips() {
        let h = hash_pin("1234", [3; 16]);
        let (salt, hash) = h.to_hex();
        assert_eq!((salt.len(), hash.len()), (32, 64));
        assert_eq!(PinHash::from_hex(&salt, &hash), Some(h));
        assert_eq!(PinHash::from_hex(&salt[..30], &hash), None);
        assert_eq!(PinHash::from_hex(&salt, &hash[..62]), None);
        assert_eq!(PinHash::from_hex(&"g".repeat(32), &hash), None);
    }

    #[test]
    fn format() {
        assert!(valid_pin("1234"));
        assert!(valid_pin("123456"));
        for bad in ["123", "1234567", "12a4", "١٢٣٤", "", " 1234"] {
            assert!(!valid_pin(bad), "{bad}");
        }
    }

    #[test]
    fn hash_verify_round_trip() {
        let h = hash_pin("2468", [7; 16]);
        assert!(verify_pin("2468", &h));
        assert_ne!(h.hash, hash_pin("2468", [8; 16]).hash, "salt must matter");
    }

    #[test]
    fn wrong_pin_fails() {
        let h = hash_pin("2468", [7; 16]);
        assert!(!verify_pin("2469", &h));
        assert!(!verify_pin("", &h));
    }

    #[test]
    fn lockout_after_5() {
        let mut g = PinGuard::default();
        for _ in 0..4 {
            g.record(false, 1_000);
            assert_eq!(g.check(1_000), Ok(()));
        }
        g.record(false, 1_000);
        assert_eq!(g.check(1_000), Err(301_000));
        assert_eq!(g.check(300_999), Err(301_000));
        assert_eq!(g.check(301_000), Ok(()));
    }

    #[test]
    fn lockout_doubles_and_caps() {
        let mut g = PinGuard::default();
        for _ in 0..5 {
            g.record(false, 0);
        }
        g.record(false, 300_000);
        assert_eq!(g.check(300_000), Err(900_000));
        let mut now = 900_000;
        for _ in 0..30 {
            g.record(false, now);
            now = g.locked_until_ms;
        }
        let before = now;
        g.record(false, before);
        assert_eq!(g.locked_until_ms - before, 86_400_000);
    }

    #[test]
    fn success_resets() {
        let mut g = PinGuard::default();
        for _ in 0..4 {
            g.record(false, 0);
        }
        g.record(true, 0);
        assert_eq!(g, PinGuard::default());
        g.record(false, 0);
        assert_eq!(g.check(0), Ok(()));
    }
}
