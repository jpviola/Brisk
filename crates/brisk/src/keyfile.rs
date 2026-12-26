//! The family settings' protector on Linux: ChaCha20-Poly1305 with a 32-byte key kept in a
//! file only its owner can read (Windows uses DPAPI: family_runtime::DpapiProtector).
//!
//! The key file is made on the first `protect`, from 32 random bytes, and never replaced: a
//! damaged or missing key makes the sealed settings unreadable, and unreadable settings fall
//! back to the strictest defaults (family::config::unseal).

// Used on Linux (family_runtime::platform_protector); its tests run everywhere.
#![cfg_attr(windows, allow(dead_code))]

use brisk_core::family::config::Protector;
use chacha20poly1305::aead::{Aead, AeadCore, KeyInit, OsRng};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use std::io::Write;
use std::path::PathBuf;

const KEY_LEN: usize = 32;
const NONCE_LEN: usize = 12;

/// Seals with the key in `path` (made with mode 0600 if it doesn't exist).
pub struct KeyFileProtector {
    pub path: PathBuf,
}

impl KeyFileProtector {
    fn read_key(&self) -> Option<ChaCha20Poly1305> {
        let bytes = std::fs::read(&self.path).ok()?;
        (bytes.len() == KEY_LEN).then(|| ChaCha20Poly1305::new(Key::from_slice(&bytes)))
    }

    /// The existing key, or a new one written only if no file is there (`create_new`).
    fn key_or_create(&self) -> Option<ChaCha20Poly1305> {
        if self.path.exists() {
            return self.read_key();
        }
        let key = ChaCha20Poly1305::generate_key(&mut OsRng);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&self.path) {
            Ok(mut file) => {
                file.write_all(&key).ok()?;
                file.sync_all().ok()?;
                Some(ChaCha20Poly1305::new(&key))
            }
            // Made meanwhile by another Brisk: use that one.
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => self.read_key(),
            Err(_) => None,
        }
    }
}

impl Protector for KeyFileProtector {
    /// A 12-byte nonce followed by the ciphertext and tag; empty if no key can be had (the
    /// settings then read back as the strictest defaults).
    fn protect(&self, data: &[u8]) -> Vec<u8> {
        let Some(cipher) = self.key_or_create() else { return Vec::new() };
        let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
        let Ok(sealed) = cipher.encrypt(&nonce, data) else { return Vec::new() };
        let mut out = nonce.to_vec();
        out.extend_from_slice(&sealed);
        out
    }

    fn unprotect(&self, data: &[u8]) -> Option<Vec<u8>> {
        if data.len() < NONCE_LEN {
            return None;
        }
        let cipher = self.read_key()?;
        let (nonce, sealed) = data.split_at(NONCE_LEN);
        cipher.decrypt(Nonce::from_slice(nonce), sealed).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn protector(name: &str) -> (tempfile::TempDir, KeyFileProtector) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(name);
        (dir, KeyFileProtector { path })
    }

    #[test]
    fn keyfile_round_trips() {
        let (_dir, p) = protector("family.key");
        let sealed = p.protect(b"the family settings");
        assert_eq!(sealed.len(), 12 + b"the family settings".len() + 16, "nonce, ciphertext, tag");
        assert_ne!(&sealed[12..12 + 19], b"the family settings");
        assert_eq!(p.unprotect(&sealed).as_deref(), Some(&b"the family settings"[..]));
        assert_ne!(p.protect(b"the family settings"), sealed, "a fresh nonce each time");
    }

    #[test]
    fn keyfile_wrong_key_is_none() {
        let (_dir, p) = protector("family.key");
        let sealed = p.protect(b"settings");
        std::fs::write(&p.path, [7u8; 32]).unwrap();
        assert_eq!(p.unprotect(&sealed), None);
        let (_dir2, missing) = protector("absent.key");
        assert_eq!(missing.unprotect(&sealed), None);
        let mut damaged = p.protect(b"settings");
        let last = damaged.len() - 1;
        damaged[last] ^= 1;
        assert_eq!(p.unprotect(&damaged), None);
        assert_eq!(p.unprotect(&[1, 2, 3]), None);
        std::fs::write(&p.path, [7u8; 5]).unwrap();
        assert_eq!(p.unprotect(&sealed), None, "a key file of the wrong length");
    }

    #[test]
    fn keyfile_keeps_existing_key() {
        let (_dir, p) = protector("family.key");
        std::fs::write(&p.path, [9u8; 32]).unwrap();
        let sealed = p.protect(b"settings");
        assert_eq!(std::fs::read(&p.path).unwrap(), vec![9u8; 32]);
        let other = KeyFileProtector { path: p.path.clone() };
        assert_eq!(other.unprotect(&sealed).as_deref(), Some(&b"settings"[..]));
    }

    #[cfg(unix)]
    #[test]
    fn keyfile_mode_is_0600() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, p) = protector("family.key");
        p.protect(b"settings");
        assert_eq!(std::fs::metadata(&p.path).unwrap().permissions().mode() & 0o777, 0o600);
    }
}
