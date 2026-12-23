//! The family settings, stored encrypted (DPAPI on Windows) in family.json.

use crate::family::ages::{social_default_on, AgeGroup, CategoryLists, SocialSite};
use crate::family::kinds::Kind;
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
    /// Chosen at first run; `None` (settings from before age groups) means setup runs again,
    /// and the filter treats it as `Child` meanwhile.
    pub age_group: Option<AgeGroup>,
    /// A parent's explicit social switches: (site id, on). Sites without one follow the
    /// age group's default.
    pub social_choices: Vec<(String, bool)>,
    /// A parent's explicit switches for kinds of site: (kind, on). Kinds without one
    /// follow the age group's default.
    pub kind_choices: Vec<(Kind, bool)>,
    /// Shield (ad and tracker blocking) is on; only a parent can switch it off.
    pub shield_on: bool,
    /// Sites where a parent allowed ads (normalised, no leading `www.`).
    pub ads_allowed: Vec<String>,
    /// Fingerprints of the Shield downloads and engine cache Brisk wrote itself.
    pub shield_trust: crate::shield::ShieldTrust,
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
            age_group: None,
            social_choices: Vec::new(),
            kind_choices: Vec::new(),
            shield_on: true,
            ads_allowed: Vec::new(),
            shield_trust: Default::default(),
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

    /// Allows ads on `domain` and its subdomains; false if it isn't a valid domain or is
    /// already allowed.
    pub fn allow_ads(&mut self, domain: &str) -> bool {
        let Some(d) = crate::shield::ads_domain(domain) else { return false };
        if self.ads_allowed.contains(&d) {
            return false;
        }
        self.ads_allowed.push(d);
        true
    }

    /// Takes `domain` off the sites where ads are allowed.
    pub fn remove_ads(&mut self, domain: &str) {
        let d = crate::shield::ads_domain(domain).unwrap_or_else(|| domain.to_string());
        self.ads_allowed.retain(|a| *a != d);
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

    /// First run (or settings from before age groups): no PIN or no age group yet.
    pub fn needs_setup(&self) -> bool {
        self.pin.is_none() || self.age_group.is_none()
    }

    /// Sets the age group; every social and kind switch goes back to that group's default.
    pub fn set_age_group(&mut self, age: AgeGroup) {
        self.age_group = Some(age);
        self.social_choices.clear();
        self.kind_choices.clear();
    }

    /// Records a parent's switch for one kind of site; always-blocked kinds can't be switched.
    pub fn set_kind(&mut self, kind: Kind, on: bool) {
        if !kind.is_switch() {
            return;
        }
        self.kind_choices.retain(|(k, _)| *k != kind);
        self.kind_choices.push((kind, on));
    }

    /// Whether a kind of site is allowed: the parent's switch, else the age group's default.
    /// Always false for always-blocked kinds.
    pub fn kind_on(&self, kind: Kind) -> bool {
        if !kind.is_switch() {
            return false;
        }
        self.kind_choices
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, on)| *on)
            .unwrap_or_else(|| kind.default_on(self.effective_age()))
    }

    /// Records a parent's switch for one social site.
    pub fn set_social(&mut self, site_id: &str, on: bool) {
        self.social_choices.retain(|(id, _)| id != site_id);
        self.social_choices.push((site_id.to_string(), on));
    }

    /// Whether a social site is allowed: the parent's switch, else the age group's default.
    pub fn social_on(&self, site: &SocialSite) -> bool {
        self.social_choices
            .iter()
            .find(|(id, _)| *id == site.id)
            .map(|(_, on)| *on)
            .unwrap_or_else(|| social_default_on(self.effective_age()))
    }

    fn effective_age(&self) -> AgeGroup {
        self.age_group.unwrap_or(AgeGroup::Child)
    }

    pub fn to_filter(&self, blocklist: DomainSet, cats: &CategoryLists) -> Filter {
        let off: Vec<&str> = cats
            .social
            .iter()
            .filter(|site| !self.social_on(site))
            .flat_map(|site| site.domains.iter().map(String::as_str))
            .collect();
        let switched =
            Kind::SWITCHES.into_iter().filter(|&k| !self.kind_on(k)).map(|k| (k, cats.kinds.get(k).clone())).collect();
        let harmful = Kind::ALWAYS[1..].iter().map(|&k| (k, cats.kinds.get(k).clone())).collect();
        Filter {
            blocklist,
            harmful,
            switched,
            social_blocked: DomainSet::parse(&off.join("\n")),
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

    use crate::family::ages::{AgeGroup, CategoryLists};
    use crate::family::matcher::{BlockReason, DomainSet, Verdict};

    fn cats() -> CategoryLists {
        let mut c = CategoryLists::parse(
            "TikTok: tiktok.com tiktokcdn.com\nInstagram: instagram.com cdninstagram.com\n",
            "strangers.example\n",
            "dating.example\n",
        );
        for k in [Kind::Cults, Kind::Esoteric, Kind::Pseudoscience, Kind::Drugs] {
            c.kinds.add(k, &DomainSet::parse(&format!("{}.example", k.id())));
        }
        c
    }

    fn reason(f: &crate::family::matcher::Filter, url: &str) -> Option<BlockReason> {
        match f.check(url, true, 0) {
            Verdict::Block { reason, .. } => Some(reason),
            Verdict::Allow => None,
        }
    }

    #[test]
    fn old_file_needs_setup() {
        let mut c = FamilyConfig::default();
        assert!(c.needs_setup());
        c.pin = Some(crate::family::pin::hash_pin("1234", [0; 16]));
        let json = serde_json::to_string(&c).unwrap().replace(",\"ageGroup\":null", "");
        assert!(!json.contains("ageGroup"));
        let old: FamilyConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(old.age_group, None);
        assert!(old.needs_setup());
        let mut done = old.clone();
        done.set_age_group(AgeGroup::Teen);
        assert!(!done.needs_setup());
    }

    #[test]
    fn child_defaults_block_social() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Child);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://www.tiktok.com/"), Some(BlockReason::Social));
        assert_eq!(reason(&f, "https://v16.tiktokcdn.com/x.mp4"), Some(BlockReason::Social));
        assert_eq!(reason(&f, "https://instagram.com/"), Some(BlockReason::Social));
        assert_eq!(reason(&f, "https://strangers.example/"), Some(BlockReason::Switched(Kind::Strangers)));
        assert_eq!(reason(&f, "https://dating.example/"), Some(BlockReason::Switched(Kind::Dating)));
        assert_eq!(reason(&f, "https://school.example/"), None);
    }

    #[test]
    fn missing_age_is_treated_as_child() {
        let c = FamilyConfig::default();
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://tiktok.com/"), Some(BlockReason::Social));
    }

    #[test]
    fn teen_allows_social_blocks_dating() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Teen);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://tiktok.com/"), None);
        assert_eq!(reason(&f, "https://dating.example/"), Some(BlockReason::Switched(Kind::Dating)));
        assert_eq!(reason(&f, "https://strangers.example/"), Some(BlockReason::Switched(Kind::Strangers)));
    }

    #[test]
    fn adult_blocks_only_harmful_lists() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Adult);
        let f = c.to_filter(DomainSet::parse("porn.example"), &cats());
        assert_eq!(reason(&f, "https://dating.example/"), None);
        assert_eq!(reason(&f, "https://strangers.example/"), None);
        assert_eq!(reason(&f, "https://tiktok.com/"), None);
        assert_eq!(reason(&f, "https://porn.example/"), Some(BlockReason::Harmful(Kind::Porn)));
    }

    #[test]
    fn switch_on_one_site_for_child() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Child);
        c.set_social("instagram.com", true);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://instagram.com/"), None);
        assert_eq!(reason(&f, "https://scontent.cdninstagram.com/a.jpg"), None);
        assert_eq!(reason(&f, "https://tiktok.com/"), Some(BlockReason::Social));
        let cats = cats();
        assert!(c.social_on(&cats.social[1]));
        assert!(!c.social_on(&cats.social[0]));
    }

    #[test]
    fn switch_off_one_site_for_teen() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Teen);
        c.set_social("tiktok.com", false);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://tiktok.com/"), Some(BlockReason::Social));
        assert_eq!(reason(&f, "https://instagram.com/"), None);
    }

    #[test]
    fn age_change_clears_choices() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Child);
        c.set_social("instagram.com", true);
        c.set_social("instagram.com", true);
        assert_eq!(c.social_choices, vec![("instagram.com".to_string(), true)]);
        c.set_age_group(AgeGroup::Teen);
        assert!(c.social_choices.is_empty());
        assert_eq!(c.age_group, Some(AgeGroup::Teen));
    }

    #[test]
    fn categories_ignore_local_blocking() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Teen);
        c.local_blocking = false;
        let f = c.to_filter(DomainSet::parse("adult.example"), &cats());
        assert_eq!(reason(&f, "https://dating.example/"), Some(BlockReason::Switched(Kind::Dating)));
        assert_eq!(reason(&f, "https://adult.example/"), None);
    }

    #[test]
    fn to_filter_carries_lists() {
        let mut c = FamilyConfig::default();
        c.add_blocked("games.example");
        c.temp_allowed.push(("adult.example".into(), 500));
        let f = c.to_filter(crate::family::matcher::DomainSet::parse("adult.example"), &CategoryLists::default());
        assert!(matches!(f.check("https://games.example/", true, 0), Verdict::Block { .. }));
        assert_eq!(f.check("https://adult.example/", true, 100), Verdict::Allow);
        assert!(matches!(f.check("https://adult.example/", true, 600), Verdict::Block { .. }));
    }

    #[test]
    fn old_settings_keep_todays_blocks() {
        let old = |age: &str| -> FamilyConfig { serde_json::from_str(&format!(r#"{{"ageGroup":"{age}"}}"#)).unwrap() };
        let f = old("teen").to_filter(DomainSet::default(), &cats());
        assert!(old("teen").kind_choices.is_empty());
        assert_eq!(reason(&f, "https://dating.example/"), Some(BlockReason::Switched(Kind::Dating)));
        assert_eq!(reason(&f, "https://strangers.example/"), Some(BlockReason::Switched(Kind::Strangers)));
        assert_eq!(reason(&f, "https://cults.example/"), Some(BlockReason::Switched(Kind::Cults)));
        let f = old("adult").to_filter(DomainSet::default(), &cats());
        for d in ["dating", "strangers", "cults", "esoteric", "pseudoscience"] {
            assert_eq!(reason(&f, &format!("https://{d}.example/")), None, "{d}");
        }
        assert_eq!(reason(&f, "https://drugs.example/"), Some(BlockReason::Harmful(Kind::Drugs)));
    }

    #[test]
    fn switch_unblocks_one_kind_for_child() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Child);
        c.set_kind(Kind::Cults, true);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://cults.example/"), None);
        assert_eq!(reason(&f, "https://esoteric.example/"), Some(BlockReason::Switched(Kind::Esoteric)));
        assert!(c.kind_on(Kind::Cults) && !c.kind_on(Kind::Esoteric));
    }

    #[test]
    fn adult_can_switch_a_kind_off() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Adult);
        c.set_kind(Kind::Pseudoscience, false);
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://pseudoscience.example/"), Some(BlockReason::Switched(Kind::Pseudoscience)));
        assert_eq!(reason(&f, "https://cults.example/"), None);
    }

    #[test]
    fn always_kinds_ignore_switches() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Adult);
        c.set_kind(Kind::Drugs, true);
        assert!(c.kind_choices.is_empty());
        assert!(!c.kind_on(Kind::Drugs));
        let f = c.to_filter(DomainSet::default(), &cats());
        assert_eq!(reason(&f, "https://drugs.example/"), Some(BlockReason::Harmful(Kind::Drugs)));
    }

    #[test]
    fn age_change_clears_kind_choices() {
        let mut c = FamilyConfig::default();
        c.set_kind(Kind::Dating, true);
        c.set_age_group(AgeGroup::Teen);
        assert!(c.kind_choices.is_empty());
    }

    #[test]
    fn old_settings_load_with_shield_on() {
        let c: FamilyConfig = serde_json::from_str(r#"{"dns":"cloudflare","localBlocking":true}"#).unwrap();
        assert!(c.shield_on);
        assert!(c.ads_allowed.is_empty());
        assert_eq!(c.shield_trust, crate::shield::ShieldTrust::default());
    }

    #[test]
    fn allow_ads_normalises() {
        let mut c = FamilyConfig::default();
        assert!(c.allow_ads("WWW.ElPais.com"));
        assert_eq!(c.ads_allowed, vec!["elpais.com".to_string()]);
        assert!(!c.allow_ads("elpais.com"), "no duplicates");
        assert!(!c.allow_ads("not a domain"));
        assert_eq!(c.ads_allowed.len(), 1);
    }

    #[test]
    fn remove_ads_removes() {
        let mut c = FamilyConfig::default();
        c.allow_ads("elpais.com");
        c.allow_ads("news.example");
        c.remove_ads("www.elpais.com");
        assert_eq!(c.ads_allowed, vec!["news.example".to_string()]);
    }
}
