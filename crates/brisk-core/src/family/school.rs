//! The school room settings file (`/etc/brisk/school.json` on Linux): parsing, checking,
//! and how its rules replace the user's own family settings while it is present.

use crate::family::ages::AgeGroup;
use crate::family::config::{DnsChoice, FamilyConfig};
use crate::family::matcher::normalize_domain;
use crate::family::pin::{hash_pin, PinHash};
use serde::Deserialize;

pub const ROOM_PIN_MIN: usize = 8;
pub const ROOM_PIN_MAX: usize = 12;

/// 8 to 12 ASCII digits: a room PIN is longer than a home one, because students can read the
/// file and try PINs away from the keyboard.
pub fn valid_room_pin(pin: &str) -> bool {
    (ROOM_PIN_MIN..=ROOM_PIN_MAX).contains(&pin.len()) && pin.bytes().all(|b| b.is_ascii_digit())
}

/// A valid room file.
#[derive(Debug, Clone, PartialEq)]
pub struct SchoolPolicy {
    pub age_group: AgeGroup,
    pub pin: PinHash,
    pub allowed: Vec<String>,
    pub blocked: Vec<String>,
    pub dns: DnsChoice,
}

/// Why a room file was refused (it then fails closed: see `strictest`).
#[derive(Debug, Clone, PartialEq)]
pub enum SchoolError {
    Json(String),
    Version(u64),
    MissingAgeGroup,
    BadPin,
    DnsOff,
    BadDomain(String),
}

impl std::fmt::Display for SchoolError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SchoolError::Json(e) => write!(f, "not valid JSON: {e}"),
            SchoolError::Version(v) => write!(f, "unknown version {v}"),
            SchoolError::MissingAgeGroup => write!(f, "no valid ageGroup"),
            SchoolError::BadPin => write!(f, "no valid pin"),
            SchoolError::DnsOff => write!(f, "dns \"off\" isn't allowed in a room"),
            SchoolError::BadDomain(d) => write!(f, "not a domain: {d}"),
        }
    }
}

#[derive(Deserialize)]
struct VersionOnly {
    version: Option<u64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RoomFile {
    age_group: Option<serde_json::Value>,
    pin: Option<RoomPin>,
    #[serde(default)]
    allowed: Vec<String>,
    #[serde(default)]
    blocked: Vec<String>,
    dns: Option<DnsChoice>,
}

#[derive(Deserialize)]
struct RoomPin {
    salt: String,
    hash: String,
}

fn domains(list: Vec<String>) -> Result<Vec<String>, SchoolError> {
    list.into_iter().map(|d| normalize_domain(&d).ok_or(SchoolError::BadDomain(d))).collect()
}

/// Reads and checks a room file.
pub fn parse(bytes: &[u8]) -> Result<SchoolPolicy, SchoolError> {
    let json = |e: serde_json::Error| SchoolError::Json(e.to_string());
    let version = serde_json::from_slice::<VersionOnly>(bytes).map_err(json)?.version;
    if version != Some(1) {
        return Err(SchoolError::Version(version.unwrap_or(0)));
    }
    let file: RoomFile = serde_json::from_slice(bytes).map_err(json)?;
    let age_group = file
        .age_group
        .and_then(|v| serde_json::from_value::<AgeGroup>(v).ok())
        .ok_or(SchoolError::MissingAgeGroup)?;
    let pin = file.pin.and_then(|p| PinHash::from_hex(&p.salt, &p.hash)).ok_or(SchoolError::BadPin)?;
    let dns = file.dns.unwrap_or(DnsChoice::CleanBrowsing);
    if dns == DnsChoice::Off {
        return Err(SchoolError::DnsOff);
    }
    Ok(SchoolPolicy { age_group, pin, allowed: domains(file.allowed)?, blocked: domains(file.blocked)?, dns })
}

/// The settings shared by `apply` and `strictest`: the user's own config with every switch a
/// room doesn't offer turned to its strict side, and nothing carried over from memory.
fn room_base(home: &FamilyConfig) -> FamilyConfig {
    let mut c = home.clone();
    c.social_choices.clear();
    c.kind_choices.clear();
    c.ads_allowed.clear();
    c.shield_on = true;
    c.local_blocking = true;
    c.temp_allowed.clear();
    c.pin_guard = Default::default();
    // Shield believes only files this run downloads or builds itself.
    c.shield_trust = Default::default();
    c
}

/// The running settings while a valid room file is present.
pub fn apply(policy: &SchoolPolicy, home: &FamilyConfig) -> FamilyConfig {
    let mut c = room_base(home);
    c.age_group = Some(policy.age_group);
    c.pin = Some(policy.pin.clone());
    c.allowed = policy.allowed.clone();
    c.blocked = policy.blocked.clone();
    c.dns = policy.dns;
    c
}

/// The running settings while a room file is present but can't be used: a child's settings,
/// no allowed sites and no PIN, so no teacher allow either.
pub fn strictest(home: &FamilyConfig) -> FamilyConfig {
    let mut c = room_base(home);
    c.age_group = Some(AgeGroup::Child);
    c.pin = None;
    c.allowed.clear();
    c.blocked.clear();
    c.dns = DnsChoice::CleanBrowsing;
    c
}

/// What a room writes to the user's family.json: their own home settings, plus the state that
/// can't let anything through if a student forges it.
pub fn persisted(home: &FamilyConfig, running: &FamilyConfig) -> FamilyConfig {
    let mut c = home.clone();
    c.blocks_per_day = running.blocks_per_day.clone();
    c.list_updated_ms = running.list_updated_ms;
    c.shield_trust = running.shield_trust.clone();
    c
}

/// A room file's text (for `brisk --make-school-file`).
pub fn make_file(age: AgeGroup, pin: &str, allowed: &[String], blocked: &[String], salt: [u8; 16]) -> Result<String, SchoolError> {
    if !valid_room_pin(pin) {
        return Err(SchoolError::BadPin);
    }
    let (salt, hash) = hash_pin(pin, salt).to_hex();
    let value = serde_json::json!({
        "version": 1,
        "ageGroup": age,
        "pin": { "salt": salt, "hash": hash },
        "allowed": domains(allowed.to_vec())?,
        "blocked": domains(blocked.to_vec())?,
    });
    Ok(serde_json::to_string_pretty(&value).expect("a JSON value serialises"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::ages::AgeGroup;
    use crate::family::config::{DnsChoice, FamilyConfig};
    use crate::family::kinds::Kind;
    use crate::family::pin::{hash_pin, verify_pin};

    const SALT: [u8; 16] = [7; 16];

    fn pin_json() -> String {
        let (salt, hash) = hash_pin("12345678", SALT).to_hex();
        format!(r#"{{"salt":"{salt}","hash":"{hash}"}}"#)
    }

    fn file(extra: &str) -> String {
        format!(r#"{{"version":1,"ageGroup":"child","pin":{}{extra}}}"#, pin_json())
    }

    #[test]
    fn parses_a_full_file() {
        let text = file(r#","allowed":["WWW.School.Example","classroom.example"],"blocked":["games.example"],"dns":"cloudflare""#);
        let p = parse(text.as_bytes()).unwrap();
        assert_eq!(p.age_group, AgeGroup::Child);
        assert!(verify_pin("12345678", &p.pin));
        // Normalised like the Family page's lists: lowercase, `www.` kept (it covers only itself).
        assert_eq!(p.allowed, vec!["www.school.example".to_string(), "classroom.example".to_string()]);
        assert_eq!(p.blocked, vec!["games.example".to_string()]);
        assert_eq!(p.dns, DnsChoice::Cloudflare);
    }

    #[test]
    fn defaults_dns_and_lists() {
        let p = parse(file("").as_bytes()).unwrap();
        assert_eq!(p.dns, DnsChoice::CleanBrowsing);
        assert!(p.allowed.is_empty() && p.blocked.is_empty());
    }

    #[test]
    fn rejects_bad_files() {
        assert!(matches!(parse(b"not json"), Err(SchoolError::Json(_))));
        let v2 = file("").replace(r#""version":1"#, r#""version":2"#);
        assert_eq!(parse(v2.as_bytes()), Err(SchoolError::Version(2)));
        let no_age = file("").replace(r#""ageGroup":"child","#, "");
        assert_eq!(parse(no_age.as_bytes()), Err(SchoolError::MissingAgeGroup));
        let (salt, hash) = hash_pin("12345678", SALT).to_hex();
        let short = file("").replace(&salt, &salt[..30]);
        assert_eq!(parse(short.as_bytes()), Err(SchoolError::BadPin));
        let not_hex = file("").replace(&hash, &"zz".repeat(32));
        assert_eq!(parse(not_hex.as_bytes()), Err(SchoolError::BadPin));
        assert_eq!(parse(file(r#","dns":"off""#).as_bytes()), Err(SchoolError::DnsOff));
        assert_eq!(
            parse(file(r#","allowed":["not a domain"]"#).as_bytes()),
            Err(SchoolError::BadDomain("not a domain".into()))
        );
    }

    #[test]
    fn ignores_unknown_fields() {
        assert!(parse(file(r#","schoolName":"Escuela 12","future":{"x":1}"#).as_bytes()).is_ok());
    }

    fn busy_home() -> FamilyConfig {
        let mut home = FamilyConfig {
            temp_allowed: vec![("x.example".into(), u64::MAX)],
            kind_choices: vec![(Kind::Dating, true)],
            ads_allowed: vec!["a.example".into()],
            shield_on: false,
            local_blocking: false,
            allowed: vec!["home.example".into()],
            pin: Some(hash_pin("1234", [1; 16])),
            age_group: Some(AgeGroup::Adult),
            ..Default::default()
        };
        home.pin_guard.consecutive_failures = 3;
        home
    }

    #[test]
    fn apply_takes_rules_from_the_file_and_resets_memory_state() {
        let p = parse(file(r#","allowed":["school.example"],"blocked":["games.example"]"#).as_bytes()).unwrap();
        let running = apply(&p, &busy_home());
        assert!(running.temp_allowed.is_empty());
        assert_eq!(running.pin_guard, Default::default());
        assert!(running.kind_choices.is_empty() && running.social_choices.is_empty());
        assert!(running.ads_allowed.is_empty());
        assert!(running.shield_on && running.local_blocking);
        assert_eq!(running.age_group, Some(AgeGroup::Child));
        assert_eq!(running.pin, Some(p.pin.clone()));
        assert_eq!(running.allowed, p.allowed);
        assert_eq!(running.blocked, p.blocked);
        assert_eq!(running.dns, DnsChoice::CleanBrowsing);
    }

    #[test]
    fn room_settings_drop_forged_shield_trust() {
        // A student can re-seal their own family.json; trust it vouches for must not carry
        // into a room, or planted Shield files would be believed.
        let mut home = busy_home();
        home.shield_trust.record("easylist.txt", "0".repeat(64));
        home.shield_trust.cache = Some(("key".into(), "print".into()));
        let p = parse(file("").as_bytes()).unwrap();
        assert_eq!(apply(&p, &home).shield_trust, Default::default());
        assert_eq!(strictest(&home).shield_trust, Default::default());
    }

    #[test]
    fn strictest_is_child_without_pin() {
        let s = strictest(&busy_home());
        assert_eq!(s.age_group, Some(AgeGroup::Child));
        assert_eq!(s.pin, None);
        assert!(s.allowed.is_empty() && s.blocked.is_empty() && s.temp_allowed.is_empty());
        assert_eq!(s.dns, DnsChoice::CleanBrowsing);
        assert!(s.shield_on && s.local_blocking && s.ads_allowed.is_empty() && s.kind_choices.is_empty());
    }

    #[test]
    fn persisted_keeps_home_and_copies_only_harmless_state() {
        let home = busy_home();
        let p = parse(file(r#","allowed":["school.example"]"#).as_bytes()).unwrap();
        let mut running = apply(&p, &home);
        running.blocks_per_day = vec![("2026-12-24".into(), 4)];
        running.list_updated_ms = Some(99);
        running.temp_allowed = vec![("today.example".into(), 5)];
        let saved = persisted(&home, &running);
        let mut expected = home.clone();
        expected.blocks_per_day = running.blocks_per_day.clone();
        expected.list_updated_ms = Some(99);
        expected.shield_trust = running.shield_trust.clone();
        assert_eq!(saved, expected);
        assert_ne!(saved.pin, Some(p.pin));
        assert!(!saved.allowed.contains(&"school.example".to_string()));
    }

    #[test]
    fn make_file_round_trips() {
        let text = make_file(AgeGroup::Teen, "12345678", &["School.example".into()], &["games.example".into()], SALT).unwrap();
        assert!(text.contains(r#""version": 1"#));
        let p = parse(text.as_bytes()).unwrap();
        assert_eq!(p.age_group, AgeGroup::Teen);
        assert!(verify_pin("12345678", &p.pin));
        assert_eq!(p.allowed, vec!["school.example".to_string()]);
        assert_eq!(p.blocked, vec!["games.example".to_string()]);
        assert_eq!(p.dns, DnsChoice::CleanBrowsing);
        assert_eq!(make_file(AgeGroup::Teen, "1234567", &[], &[], SALT), Err(SchoolError::BadPin));
    }

    #[test]
    fn room_pin_length() {
        assert!(!valid_room_pin("1234567"));
        assert!(!valid_room_pin("1234567890123"));
        assert!(valid_room_pin("12345678"));
        assert!(valid_room_pin("123456789012"));
        assert!(!valid_room_pin("1234567a"));
    }
}
