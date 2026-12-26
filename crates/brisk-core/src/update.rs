//! Brisk's own updates: version compare, the signed `latest.json` and file hashes.
//! No network here; the shell fetches and this module decides.

use std::fmt;
use std::io::Read;

use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Where every release file must come from.
pub const RELEASES_PREFIX: &str = "https://github.com/jpviola/Brisk/releases/download/";
/// The newest release's manifest and its signature.
pub const MANIFEST_URL: &str = "https://github.com/jpviola/Brisk/releases/latest/download/latest.json";
pub const SIGNATURE_URL: &str = "https://github.com/jpviola/Brisk/releases/latest/download/latest.json.sig";
/// Cap on each of the two downloads.
pub const MAX_MANIFEST_BYTES: usize = 5 * 1024;

const DAY_MS: u64 = 24 * 3600 * 1000;

/// A semantic version, `MAJOR.MINOR.PATCH`, compared number by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// `1.2.3` or `v1.2.3`; digits only, exactly three parts.
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.strip_prefix('v').unwrap_or(s);
        let mut parts = s.split('.');
        let mut next = || -> Option<u64> {
            let p = parts.next()?;
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            p.parse().ok()
        };
        let v = Version { major: next()?, minor: next()?, patch: next()? };
        if parts.next().is_some() {
            return None;
        }
        Some(v)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// One release file: where it is, how big, and its SHA-256 (hex).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

/// `latest.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub date: String,
    pub notes: String,
    pub installer: Asset,
    pub portable: Asset,
}

/// Why a manifest was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateRejected {
    BadSignature,
    Malformed,
    NotNewer,
    BadUrl,
}

/// Accepts `json` only when `sig` (128 hex characters) is the built-in key's signature of its
/// exact bytes, it parses, its version is newer than `current` and both files come from the
/// repository's releases.
pub fn verify_manifest(json: &[u8], sig: &[u8], public_key: &[u8; 32], current: &Version) -> Result<Manifest, UpdateRejected> {
    let sig_text = std::str::from_utf8(sig).map_err(|_| UpdateRejected::BadSignature)?.trim();
    let sig_bytes: [u8; 64] = hex::decode(sig_text)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or(UpdateRejected::BadSignature)?;
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| UpdateRejected::BadSignature)?;
    key.verify_strict(json, &Signature::from_bytes(&sig_bytes)).map_err(|_| UpdateRejected::BadSignature)?;
    if json.len() > MAX_MANIFEST_BYTES {
        return Err(UpdateRejected::Malformed);
    }
    let m: Manifest = serde_json::from_slice(json).map_err(|_| UpdateRejected::Malformed)?;
    let version = Version::parse(&m.version).ok_or(UpdateRejected::Malformed)?;
    if version <= *current {
        return Err(UpdateRejected::NotNewer);
    }
    if !m.installer.url.starts_with(RELEASES_PREFIX) || !m.portable.url.starts_with(RELEASES_PREFIX) {
        return Err(UpdateRejected::BadUrl);
    }
    Ok(m)
}

/// SHA-256 of everything `r` yields, as lowercase hex.
pub fn sha256_hex(r: &mut impl Read) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// A check is due a day after the last successful one, or at once if the clock went back.
pub fn check_due(last_ok_ms: Option<u64>, now_ms: u64) -> bool {
    match last_ok_ms {
        None => true,
        Some(last) => now_ms < last || now_ms - last >= DAY_MS,
    }
}

/// "Later" hides the bar for the rest of the day it was pressed.
pub fn later_hides(later_day: Option<&str>, today: &str) -> bool {
    later_day == Some(today)
}

/// The release's page on GitHub, for portable copies.
pub fn release_page(version: &str) -> String {
    format!("https://github.com/jpviola/Brisk/releases/tag/v{version}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn manifest_json(version: &str, installer: &str, portable: &str) -> Vec<u8> {
        format!(
            r#"{{"version":"{version}","date":"2027-01-15","notes":"Faster tabs.","installer":{{"url":"{installer}","size":10,"sha256":"00"}},"portable":{{"url":"{portable}","size":20,"sha256":"11"}}}}"#
        )
        .into_bytes()
    }

    fn good_json() -> Vec<u8> {
        manifest_json(
            "0.2.0",
            &format!("{RELEASES_PREFIX}v0.2.0/Brisk-Setup-0.2.0.exe"),
            &format!("{RELEASES_PREFIX}v0.2.0/Brisk-Portable-0.2.0.zip"),
        )
    }

    fn sign(json: &[u8], seed: u8) -> Vec<u8> {
        let key = SigningKey::from_bytes(&[seed; 32]);
        format!("{}\n", hex::encode(key.sign(json).to_bytes())).into_bytes()
    }

    fn public(seed: u8) -> [u8; 32] {
        SigningKey::from_bytes(&[seed; 32]).verifying_key().to_bytes()
    }

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap()
    }

    #[test]
    fn versions_compare_numerically() {
        assert!(v("0.10.0") > v("0.9.1"));
        assert!(v("1.0.0") > v("0.9.9"));
        assert_eq!(Version::parse("v0.2.0"), Version::parse("0.2.0"));
        for bad in ["0.2", "0.2.0-beta", "", "a.b.c"] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
        assert_eq!(v("1.2.3").to_string(), "1.2.3");
    }

    #[test]
    fn good_manifest_is_accepted() {
        let json = good_json();
        let m = verify_manifest(&json, &sign(&json, 7), &public(7), &v("0.1.0")).unwrap();
        assert_eq!(m.version, "0.2.0");
        assert_eq!(m.installer.size, 10);
    }

    #[test]
    fn tampered_byte_is_refused() {
        let json = good_json();
        let sig = sign(&json, 7);
        let mut bad = json.clone();
        let i = bad.iter().position(|&b| b == b'F').unwrap();
        bad[i] = b'G';
        assert_eq!(verify_manifest(&bad, &sig, &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::BadSignature);
    }

    #[test]
    fn other_key_is_refused() {
        let json = good_json();
        assert_eq!(verify_manifest(&json, &sign(&json, 8), &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::BadSignature);
    }

    #[test]
    fn truncated_or_malformed_is_refused() {
        let cut = b"{\"version\":".to_vec();
        assert_eq!(verify_manifest(&cut, &sign(&cut, 7), &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::Malformed);
        let json = good_json();
        assert_eq!(verify_manifest(&json, b"0123456789", &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::BadSignature);
        let not_hex = vec![b'z'; 128];
        assert_eq!(verify_manifest(&json, &not_hex, &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::BadSignature);
    }

    #[test]
    fn oversized_manifest_is_refused() {
        let mut json = good_json();
        json.pop();
        json.extend(std::iter::repeat_n(b' ', MAX_MANIFEST_BYTES));
        json.push(b'}');
        assert_eq!(verify_manifest(&json, &sign(&json, 7), &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::Malformed);
    }

    #[test]
    fn same_or_older_version_is_refused() {
        let json = good_json();
        let sig = sign(&json, 7);
        assert_eq!(verify_manifest(&json, &sig, &public(7), &v("0.2.0")).unwrap_err(), UpdateRejected::NotNewer);
        assert_eq!(verify_manifest(&json, &sig, &public(7), &v("0.3.0")).unwrap_err(), UpdateRejected::NotNewer);
        let short = manifest_json("0.2", &format!("{RELEASES_PREFIX}a.exe"), &format!("{RELEASES_PREFIX}a.zip"));
        assert_eq!(verify_manifest(&short, &sign(&short, 7), &public(7), &v("0.1.0")).unwrap_err(), UpdateRejected::Malformed);
    }

    #[test]
    fn prefix_lookalikes_are_refused() {
        let good_zip = format!("{RELEASES_PREFIX}v0.2.0/b.zip");
        let good_exe = format!("{RELEASES_PREFIX}v0.2.0/b.exe");
        for (installer, portable) in [
            ("https://github.com.evil.example/jpviola/Brisk/releases/download/x.exe".to_string(), good_zip.clone()),
            (good_exe.clone(), "https://github.com/someone/Brisk/releases/download/x.zip".to_string()),
            ("http://github.com/jpviola/Brisk/releases/download/x.exe".to_string(), good_zip.clone()),
        ] {
            let json = manifest_json("0.2.0", &installer, &portable);
            assert_eq!(
                verify_manifest(&json, &sign(&json, 7), &public(7), &v("0.1.0")).unwrap_err(),
                UpdateRejected::BadUrl,
                "{installer} {portable}"
            );
        }
    }

    #[test]
    fn sha256_matches_known_value() {
        assert_eq!(
            sha256_hex(&mut &b"abc"[..]).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn check_runs_daily() {
        const DAY: u64 = 24 * 3600 * 1000;
        assert!(check_due(None, 0));
        assert!(!check_due(Some(0), DAY - 1));
        assert!(check_due(Some(0), DAY));
        assert!(check_due(Some(1000), 10));
    }

    #[test]
    fn later_hides_until_the_next_day() {
        assert!(later_hides(Some("2026-12-23"), "2026-12-23"));
        assert!(!later_hides(Some("2026-12-23"), "2026-12-24"));
        assert!(!later_hides(None, "2026-12-23"));
    }

    #[test]
    fn release_script_manifest_is_accepted() {
        // The exact line scripts/release.ps1 wrote for two test files (with its trailing LF).
        let json = br#"{"version":"0.2.0","date":"2026-12-23","notes":"Faster \"tabs\".","installer":{"url":"https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Setup-0.2.0.exe","size":3,"sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"},"portable":{"url":"https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Portable-0.2.0.zip","size":4,"sha256":"a13ec7045f186aeb71219d63ebdbb9e7fdbbfa3e5dbd29bd1dc0a61f46147bfb"}}
"#;
        let m = verify_manifest(json, &sign(json, 7), &public(7), &v("0.1.0")).unwrap();
        assert_eq!(m.notes, "Faster \"tabs\".");
        assert_eq!((m.installer.size, m.portable.size), (3, 4));
    }

    #[test]
    fn release_page_names_the_tag() {
        assert_eq!(release_page("0.2.0"), "https://github.com/jpviola/Brisk/releases/tag/v0.2.0");
    }
}
