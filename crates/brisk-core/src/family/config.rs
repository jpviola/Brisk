//! The family settings, stored encrypted (DPAPI on Windows) in family.json.

use crate::family::matcher::{normalize_domain, DomainSet, Filter};
use crate::family::pin::{PinGuard, PinHash};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DnsChoice {
    #[default]
    CleanBrowsing,
    Cloudflare,
    Off,
}

impl DnsChoice {
    pub fn doh_template(&self) -> Option<&'static str> {
        match self {
            DnsChoice::CleanBrowsing => Some("https://doh.cleanbrowsing.org/doh/family-filter/"),
            DnsChoice::Cloudflare => Some("https://family.cloudflare-dns.com/dns-query"),
            DnsChoice::Off => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FamilyConfig {
    pub dns: DnsChoice,
    pub local_blocking: bool,
    pub allowed: Vec<String>,
    pub blocked: Vec<String>,
    /// (domain, allowed until ms)
    pub temp_allowed: Vec<(String, u64)>,
    pub pin: Option<PinHash>,
    pub pin_guard: PinGuard,
    /// ("YYYY-MM-DD", blocked pages that day), oldest first, last 7 days
    pub blocks_per_day: Vec<(String, u32)>,
    pub last_reset_ms: Option<u64>,
    pub list_updated_ms: Option<u64>,
}

impl Default for FamilyConfig {
    fn default() -> Self {
        FamilyConfig {
            dns: DnsChoice::CleanBrowsing,
            local_blocking: true,
            allowed: Vec::new(),
            blocked: Vec::new(),
            temp_allowed: Vec::new(),
            pin: None,
            pin_guard: PinGuard::default(),
            blocks_per_day: Vec::new(),
            last_reset_ms: None,
            list_updated_ms: None,
        }
    }
}

const DAYS_KEPT: usize = 7;

impl FamilyConfig {
    /// Always allows `domain` (and its subdomains); removes it from the blocked list.
    /// False if it isn't a valid domain.
    pub fn add_allowed(&mut self, domain: &str) -> bool {
        let Some(d) = normalize_domain(domain) else { return false };
        self.blocked.retain(|b| *b != d);
        if !self.allowed.contains(&d) {
            self.allowed.push(d);
        }
        true
    }

    /// Always blocks `domain`; removes it from the allowed lists.
    pub fn add_blocked(&mut self, domain: &str) -> bool {
        let Some(d) = normalize_domain(domain) else { return false };
        self.allowed.retain(|a| *a != d);
        self.temp_allowed.retain(|(a, _)| *a != d);
        if !self.blocked.contains(&d) {
            self.blocked.push(d);
        }
        true
    }

    /// Takes `domain` off every list.
    pub fn remove(&mut self, domain: &str) {
        let d = normalize_domain(domain).unwrap_or_else(|| domain.to_string());
        self.allowed.retain(|a| *a != d);
        self.blocked.retain(|b| *b != d);
        self.temp_allowed.retain(|(a, _)| *a != d);
    }

    /// Allows `domain` until `until_ms`; false if it isn't a valid domain.
    pub fn allow_until(&mut self, domain: &str, until_ms: u64) -> bool {
        let Some(d) = normalize_domain(domain) else { return false };
        self.temp_allowed.retain(|(a, _)| *a != d);
        self.temp_allowed.push((d, until_ms));
        true
    }

    /// Counts one blocked page on `day` ("YYYY-MM-DD"), keeping the last 7 days.
    pub fn record_block(&mut self, day: &str) {
        match self.blocks_per_day.iter_mut().find(|(d, _)| d == day) {
            Some((_, n)) => *n = n.saturating_add(1),
            None => {
                self.blocks_per_day.push((day.to_string(), 1));
                self.blocks_per_day.sort_by(|a, b| a.0.cmp(&b.0));
            }
        }
        let excess = self.blocks_per_day.len().saturating_sub(DAYS_KEPT);
        self.blocks_per_day.drain(..excess);
    }

    pub fn to_filter(&self, blocklist: DomainSet) -> Filter {
        Filter {
            blocklist,
            extra_blocked: DomainSet::parse(&self.blocked.join("\n")),
            allowed: DomainSet::parse(&self.allowed.join("\n")),
            temp_allowed: self.temp_allowed.iter().cloned().collect(),
            local_blocking: self.local_blocking,
        }
    }
}

/// The UTC calendar date ("YYYY-MM-DD") of a time in ms since the epoch.
pub fn day_string(ms: u64) -> String {
    // Howard Hinnant's days-to-civil algorithm.
    let z = (ms / 86_400_000) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Encrypts and decrypts the stored settings (DPAPI on Windows).
pub trait Protector {
    fn protect(&self, data: &[u8]) -> Vec<u8>;
    fn unprotect(&self, data: &[u8]) -> Option<Vec<u8>>;
}

pub fn seal(cfg: &FamilyConfig, p: &dyn Protector) -> Vec<u8> {
    p.protect(&serde_json::to_vec(cfg).expect("FamilyConfig serializes"))
}

/// The stored settings; the strictest defaults (dated `now_ms`) if they can't be
/// decrypted or read.
pub fn unseal(bytes: &[u8], p: &dyn Protector, now_ms: u64) -> FamilyConfig {
    p.unprotect(bytes)
        .and_then(|plain| serde_json::from_slice(&plain).ok())
        .unwrap_or_else(|| FamilyConfig { last_reset_ms: Some(now_ms), ..FamilyConfig::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Xor;
    impl Protector for Xor {
        fn protect(&self, data: &[u8]) -> Vec<u8> {
            data.iter().map(|b| b ^ 0x5a).collect()
        }
        fn unprotect(&self, data: &[u8]) -> Option<Vec<u8>> {
            Some(data.iter().map(|b| b ^ 0x5a).collect())
        }
    }

    #[test]
    fn default_is_strict() {
        let c = FamilyConfig::default();
        assert_eq!(c.dns, DnsChoice::CleanBrowsing);
        assert_eq!(c.dns.doh_template(), Some("https://doh.cleanbrowsing.org/doh/family-filter/"));
        assert_eq!(DnsChoice::Cloudflare.doh_template(), Some("https://family.cloudflare-dns.com/dns-query"));
        assert_eq!(DnsChoice::Off.doh_template(), None);
        assert!(c.local_blocking);
        assert!(c.pin.is_none());
        assert!(c.allowed.is_empty() && c.blocked.is_empty() && c.temp_allowed.is_empty());
    }

    #[test]
    fn lists_disjoint() {
        let mut c = FamilyConfig::default();
        assert!(c.add_blocked("Games.Example"));
        assert_eq!(c.blocked, vec!["games.example".to_string()]);
        assert!(c.add_allowed("games.example"));
        assert!(c.blocked.is_empty());
        assert_eq!(c.allowed, vec!["games.example".to_string()]);
        assert!(c.add_blocked("games.example"));
        assert!(c.allowed.is_empty());
        assert!(!c.add_allowed("not a domain"));
        c.remove("games.example");
        assert!(c.blocked.is_empty());
    }

    #[test]
    fn seal_unseal_round_trip() {
        let mut c = FamilyConfig::default();
        c.dns = DnsChoice::Cloudflare;
        c.add_allowed("school.example");
        c.pin = Some(crate::family::pin::hash_pin("1234", [1; 16]));
        c.record_block("2026-12-22");
        let back = unseal(&seal(&c, &Xor), &Xor, 99);
        assert_eq!(back, c);
    }

    #[test]
    fn tampered_reverts_to_default_with_reset_date() {
        let mut c = FamilyConfig::default();
        c.local_blocking = false;
        let mut bytes = seal(&c, &Xor);
        let mid = bytes.len() / 2;
        bytes[mid] ^= 0xff;
        bytes.truncate(mid + 1);
        let back = unseal(&bytes, &Xor, 1234);
        assert!(back.local_blocking);
        assert_eq!(back.last_reset_ms, Some(1234));
        let none = unseal(b"", &Xor, 5);
        assert_eq!(none.last_reset_ms, Some(5));
    }

    #[test]
    fn blocks_per_day_keeps_7() {
        let mut c = FamilyConfig::default();
        for d in 1..=9 {
            c.record_block(&format!("2026-12-{d:02}"));
        }
        c.record_block("2026-12-09");
        assert_eq!(c.blocks_per_day.len(), 7);
        assert_eq!(c.blocks_per_day.first().unwrap().0, "2026-12-03");
        assert_eq!(c.blocks_per_day.last().unwrap(), &("2026-12-09".to_string(), 2));
    }

    #[test]
    fn day_string_is_utc_date() {
        assert_eq!(day_string(0), "1970-01-01");
        assert_eq!(day_string(951_782_400_000), "2000-02-29");
        assert_eq!(day_string(1_797_983_999_999), "2026-12-22");
        assert_eq!(day_string(1_797_984_000_000), "2026-12-23");
    }

    #[test]
    fn to_filter_carries_lists() {
        let mut c = FamilyConfig::default();
        c.add_blocked("games.example");
        c.temp_allowed.push(("adult.example".into(), 500));
        let f = c.to_filter(crate::family::matcher::DomainSet::parse("adult.example"));
        use crate::family::matcher::Verdict;
        assert!(matches!(f.check("https://games.example/", true, 0), Verdict::Block { .. }));
        assert_eq!(f.check("https://adult.example/", true, 100), Verdict::Allow);
        assert!(matches!(f.check("https://adult.example/", true, 600), Verdict::Block { .. }));
    }
}
