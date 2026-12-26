//! The family filter at run time: encrypted settings (DPAPI), forced DNS over HTTPS,
//! the blocklist (built-in snapshot or the weekly download), PIN unlock tokens, and
//! command-line hardening.

use brisk_core::family::ages::{AgeGroup, CategoryLists};
use brisk_core::family::blocklist::{accept_update, update_due};
use brisk_core::family::config::{seal, unseal, FamilyConfig};
use brisk_core::family::matcher::{DomainSet, Filter};
use brisk_core::family::pin::{hash_pin, new_salt, valid_pin, verify_pin};
use brisk_core::family::school::{self, SchoolPolicy};
use brisk_core::protocol::{AllowFor, FamilyChange, FamilyView};
use cef::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

pub const LIST_URL: &str = "https://raw.githubusercontent.com/hagezi/dns-blocklists/main/wildcard/nsfw-onlydomains.txt";
const SNAPSHOT_FILE: &str = "blocklist-snapshot.txt";
const TOKEN_MS: u64 = 600_000;
const UPDATE_CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(6 * 3600);
const DOWNLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
const DOWNLOAD_CAP: u64 = 50 * 1024 * 1024;
const HOUR_MS: u64 = 3_600_000;
/// The category lists, built into brisk.dll so deleting a file can't empty a category.
const SOCIAL_LIST: &str = include_str!("../assets/lists/social.txt");
const STRANGERS_LIST: &str = include_str!("../assets/lists/strangers-chat.txt");
const DATING_LIST: &str = include_str!("../assets/lists/dating.txt");

/// The room settings file on Linux (spec: docs/superpowers/specs/2026-12-24-brisk-linux-schools-design.md).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub const ROOM_FILE: &str = "/etc/brisk/school.json";

/// Whether this computer is a school room, and in what state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Room {
    /// No room file: a family computer.
    Home,
    /// A valid room file sets the rules.
    Managed,
    /// A room file that can't be used: the strictest settings apply.
    Unreadable,
}

/// What reading the room file found.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Debug, Clone, PartialEq)]
pub enum RoomRead {
    Absent,
    Policy(SchoolPolicy),
    Unreadable(String),
}

/// Reads the room file. Only "not found" means there is no room: any other read error
/// (permissions, a directory) or a bad file fails closed.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn read_room(path: &Path) -> RoomRead {
    match std::fs::read(path) {
        Ok(bytes) => match school::parse(&bytes) {
            Ok(policy) => RoomRead::Policy(policy),
            Err(e) => RoomRead::Unreadable(e.to_string()),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => RoomRead::Absent,
        Err(e) => RoomRead::Unreadable(e.to_string()),
    }
}

/// How the settings are written: as they are at home; in a room, the user's own home
/// settings plus the state that can't let anything through (`school::persisted`).
#[derive(Clone)]
struct SaveAs {
    room: Room,
    home: Arc<FamilyConfig>,
    /// Where the Linux key file lives (`platform_protector`).
    data_dir: PathBuf,
}

impl SaveAs {
    fn seal(&self, running: &FamilyConfig) -> Vec<u8> {
        let protector = platform_protector(&self.data_dir);
        match self.room {
            Room::Home => seal(running, &protector),
            Room::Managed | Room::Unreadable => seal(&school::persisted(&self.home, running), &protector),
        }
    }
}

/// How the family settings are sealed: DPAPI on Windows; on Linux a key file in the data
/// folder (crate::keyfile).
#[cfg(windows)]
pub fn platform_protector(_data_dir: &Path) -> DpapiProtector {
    DpapiProtector
}

#[cfg(not(windows))]
pub fn platform_protector(data_dir: &Path) -> crate::keyfile::KeyFileProtector {
    crate::keyfile::KeyFileProtector { path: data_dir.join("key") }
}

/// Why first-run setup was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    /// Setup is already complete (a PIN and an age group exist).
    AlreadySet,
    /// The PIN isn't 4 to 8 digits.
    InvalidPin,
}

/// DPAPI, current-user scope, with a fixed Brisk entropy value.
#[cfg(windows)]
pub struct DpapiProtector;

#[cfg(windows)]
mod dpapi {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    const ENTROPY: &[u8] = b"Brisk family settings v1";

    fn blob(data: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: data.len() as u32, pbData: data.as_ptr() as *mut u8 }
    }

    fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
        // SAFETY: on success DPAPI returns a LocalAlloc'ed buffer of cbData bytes.
        unsafe {
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as _);
            v
        }
    }

    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        let input = blob(data);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: all pointers are valid for the call; out is freed in take().
        let ok = unsafe {
            CryptProtectData(&input, std::ptr::null(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        (ok != 0).then(|| take(out))
    }

    pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
        let input = blob(data);
        let entropy = blob(ENTROPY);
        let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        // SAFETY: as above.
        let ok = unsafe {
            CryptUnprotectData(&input, std::ptr::null_mut(), &entropy, std::ptr::null(), std::ptr::null(), CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        (ok != 0).then(|| take(out))
    }
}

#[cfg(windows)]
impl brisk_core::family::config::Protector for DpapiProtector {
    fn protect(&self, data: &[u8]) -> Vec<u8> {
        // An empty result can't be unprotected, so a failure here reads back as
        // "tampered" and the strictest defaults apply.
        dpapi::protect(data).unwrap_or_default()
    }
    fn unprotect(&self, data: &[u8]) -> Option<Vec<u8>> {
        dpapi::unprotect(data)
    }
}

pub struct FamilyRuntime {
    data_dir: PathBuf,
    /// Shared with the updater thread (it sets `list_updated_ms`).
    config: Arc<Mutex<FamilyConfig>>,
    /// Shared with the IO-thread request handler.
    filter: Arc<RwLock<Filter>>,
    /// token → (browser id, expires ms)
    tokens: HashMap<String, (i32, u64)>,
    /// Social sites, strangers-chat and dating lists (built in).
    categories: CategoryLists,
    save_as: SaveAs,
}

impl FamilyRuntime {
    /// Unseals family.json and loads the blocklist: the downloaded blocklist.txt if it
    /// is acceptable against the snapshot, else the snapshot shipped next to brisk.exe.
    pub fn load(data_dir: &Path, now_ms: u64) -> FamilyRuntime {
        let snapshot = snapshot_paths()
            .into_iter()
            .find_map(|p| std::fs::read_to_string(&p).ok())
            .unwrap_or_else(|| {
                crate::log("no blocklist snapshot found; only DNS filtering until the list downloads");
                String::new()
            });
        #[cfg(target_os = "linux")]
        let room = read_room(Path::new(ROOM_FILE));
        #[cfg(not(target_os = "linux"))]
        let room = RoomRead::Absent;
        Self::load_with(data_dir, now_ms, &snapshot, built_in_categories(data_dir), room)
    }

    #[cfg(test)]
    pub fn load_with_snapshot(data_dir: &Path, now_ms: u64, snapshot: &str) -> FamilyRuntime {
        Self::load_with(data_dir, now_ms, snapshot, CategoryLists::default(), RoomRead::Absent)
    }

    pub fn load_with(data_dir: &Path, now_ms: u64, snapshot: &str, categories: CategoryLists, room: RoomRead) -> FamilyRuntime {
        let path = data_dir.join("family.json");
        let home = match std::fs::read(&path) {
            Ok(bytes) => unseal(&bytes, &platform_protector(data_dir), now_ms),
            // No file yet: a first run, not tampering.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => FamilyConfig::default(),
            Err(_) => unseal(&[], &platform_protector(data_dir), now_ms),
        };
        let (config, room) = match &room {
            RoomRead::Absent => {
                crate::log("family: room home");
                (home.clone(), Room::Home)
            }
            RoomRead::Policy(policy) => {
                crate::log(&format!("family: room managed ({:?})", policy.age_group));
                (school::apply(policy, &home), Room::Managed)
            }
            RoomRead::Unreadable(why) => {
                crate::log(&format!("family: room unreadable ({why}); the strictest settings apply"));
                (school::strictest(&home), Room::Unreadable)
            }
        };
        let mut config = config;
        if room != Room::Home && config.list_updated_ms.is_some_and(|t| t > now_ms) {
            // A date in the future, which a student could write, would stop the refresh.
            config.list_updated_ms = None;
        }
        // Parse the snapshot only when it's needed: counting its entries is enough to
        // judge a downloaded list (saves ~150 ms at startup with 315k domains).
        let blocklist = match std::fs::read_to_string(data_dir.join("blocklist.txt")) {
            Ok(text) => {
                let mut downloaded = DomainSet::parse(&text);
                if !accept_update(count_entries(snapshot), &downloaded) {
                    DomainSet::parse(snapshot)
                } else if room != Room::Home {
                    // In a room the saved file could be planted: it only adds to the shipped list.
                    downloaded.extend(&DomainSet::parse(snapshot));
                    downloaded
                } else {
                    downloaded
                }
            }
            Err(_) => DomainSet::parse(snapshot),
        };
        let filter = config.to_filter(blocklist, &categories);
        let rt = FamilyRuntime {
            data_dir: data_dir.to_path_buf(),
            config: Arc::new(Mutex::new(config)),
            filter: Arc::new(RwLock::new(filter)),
            tokens: HashMap::new(),
            categories,
            save_as: SaveAs { room, home: Arc::new(home), data_dir: data_dir.to_path_buf() },
        };
        if !path.exists() {
            rt.save();
        }
        rt
    }

    /// Whether this computer is a school room (the pages show it: scheme::PageFlags).
    pub fn room(&self) -> Room {
        self.save_as.room
    }

    fn in_room(&self) -> bool {
        self.save_as.room != Room::Home
    }

    pub fn filter(&self) -> Arc<RwLock<Filter>> {
        self.filter.clone()
    }

    #[allow(dead_code)] // used by the family pages (Task 16)
    pub fn config(&self) -> FamilyConfig {
        self.config.lock().unwrap().clone()
    }

    /// Forces Chromium's DNS to the family DoH service (no fallback), or turns DoH off
    /// when the parent chose "Off". Must run before any browser is created.
    pub fn apply_doh(&self) {
        let dns = self.config.lock().unwrap().dns;
        let (mode, template) = match dns.doh_template() {
            Some(t) => ("secure", t),
            None => ("off", ""),
        };
        let Some(prefs) = preference_manager_get_global() else {
            crate::log("no global preference manager: DoH not applied");
            return;
        };
        for (name, value) in [("dns_over_https.mode", mode), ("dns_over_https.templates", template)] {
            let Some(mut v) = value_create() else { return };
            v.set_string(Some(&CefString::from(value)));
            // A non-empty error string: the crate passes null for an empty one and the call fails.
            let mut err = CefString::from("-");
            let ok = prefs.set_preference(Some(&CefString::from(name)), Some(&mut v), Some(&mut err));
            if ok != 1 {
                crate::log(&format!("set_preference {name} failed: {err}"));
            }
        }
        crate::log(&format!("DoH mode {mode} {template}"));
    }

    /// Writes the sealed settings atomically (temp file, then rename).
    pub fn save(&self) {
        let bytes = self.save_as.seal(&self.config.lock().unwrap());
        save_sealed(&self.data_dir, &bytes);
    }

    /// First run (or settings without a PIN or an age group): setup must run.
    pub fn needs_setup(&self) -> bool {
        !self.in_room() && self.config.lock().unwrap().needs_setup()
    }

    /// Saves the parent PIN and the age group, then rebuilds the filter. Refused once
    /// setup is complete; an earlier build's file with a PIN but no age group may set both.
    /// Every setup records its date, so settings made again after a deleted family.json
    /// show the parent a "set up" date they don't recognise.
    pub fn complete_setup(&mut self, pin: &str, age: AgeGroup, now_ms: u64) -> Result<(), SetupError> {
        {
            let mut cfg = self.config.lock().unwrap();
            if self.save_as.room != Room::Home || !cfg.needs_setup() {
                return Err(SetupError::AlreadySet);
            }
            if !valid_pin(pin) {
                return Err(SetupError::InvalidPin);
            }
            cfg.pin = Some(hash_pin(pin, new_salt()));
            cfg.set_age_group(age);
            cfg.last_reset_ms = Some(now_ms);
        }
        self.save();
        self.rebuild_filter();
        Ok(())
    }

    /// The family page's view of the settings (no PIN hash).
    pub fn view(&self) -> FamilyView {
        crate::l10n_runtime::with(|w| FamilyView::new(&self.config.lock().unwrap(), &self.categories, w))
    }

    /// Checks the PIN against the lockout guard and records the attempt (saved).
    /// `Err(Some(retry_at))` while locked out, `Err(None)` for a wrong PIN or none set.
    fn check_pin(&mut self, pin: &str, now_ms: u64) -> Result<(), Option<u64>> {
        let ok = {
            let mut cfg = self.config.lock().unwrap();
            cfg.pin_guard.check(now_ms).map_err(Some)?;
            let Some(hash) = cfg.pin.clone() else { return Err(None) };
            let ok = verify_pin(pin, &hash);
            cfg.pin_guard.record(ok, now_ms);
            ok
        };
        self.save();
        if ok { Ok(()) } else { Err(self.config.lock().unwrap().pin_guard.check(now_ms).err()) }
    }

    /// "Ask a parent" on the block screen: with the right PIN, allows `domain` for an hour
    /// or always. Wrong PINs count toward the same lockout as the family page.
    /// In a school room only "today" is offered: until the next local midnight; other
    /// durations are refused before the PIN is checked, so they don't count as wrong PINs.
    pub fn allow_with_pin(&mut self, pin: &str, domain: &str, duration: AllowFor, now_ms: u64) -> Result<(), Option<u64>> {
        if self.in_room() && duration != AllowFor::Today {
            return Err(None);
        }
        self.check_pin(pin, now_ms)?;
        {
            let mut cfg = self.config.lock().unwrap();
            match duration {
                AllowFor::Today if self.save_as.room != Room::Home => {
                    cfg.allow_until(domain, crate::clock::next_local_midnight_ms(now_ms))
                }
                AllowFor::Hour | AllowFor::Today => cfg.allow_until(domain, now_ms + HOUR_MS),
                AllowFor::Always => cfg.add_allowed(domain),
            };
        }
        self.save();
        self.rebuild_filter();
        Ok(())
    }

    /// Applies a family-page change if `token` is still valid for that browser.
    pub fn apply_with_token(&mut self, token: &str, browser_id: i32, change: FamilyChange, now_ms: u64) -> bool {
        if self.in_room() || !self.token_valid(token, browser_id, now_ms) {
            return false;
        }
        self.apply_change(change);
        true
    }

    /// Sets a new PIN; needs a valid token and a 4-8 digit PIN.
    pub fn change_pin(&mut self, token: &str, browser_id: i32, new_pin: &str, now_ms: u64) -> bool {
        if self.in_room() || !self.token_valid(token, browser_id, now_ms) || !valid_pin(new_pin) {
            return false;
        }
        self.config.lock().unwrap().pin = Some(hash_pin(new_pin, new_salt()));
        self.save();
        true
    }

    /// Checks the PIN. `Ok(token)` (valid 10 minutes for that browser), `Err(Some(retry_at))`
    /// while locked out, `Err(None)` for a wrong PIN or none set.
    pub fn unlock(&mut self, pin: &str, browser_id: i32, now_ms: u64) -> Result<String, Option<u64>> {
        self.check_pin(pin, now_ms)?;
        self.tokens.retain(|_, (_, exp)| *exp > now_ms);
        let token: String = [new_salt(), new_salt()].concat().iter().map(|b| format!("{b:02x}")).collect();
        self.tokens.insert(token.clone(), (browser_id, now_ms + TOKEN_MS));
        Ok(token)
    }

    pub fn token_valid(&self, token: &str, browser_id: i32, now_ms: u64) -> bool {
        self.tokens.get(token).is_some_and(|&(b, exp)| b == browser_id && now_ms < exp)
    }

    /// Counts one blocked page on `day` and saves.
    pub fn record_block(&mut self, day: &str) {
        self.config.lock().unwrap().record_block(day);
        self.save();
    }

    /// Applies one change from the family page, saves, and rebuilds the filter.
    pub fn apply_change(&mut self, change: FamilyChange) {
        if self.in_room() {
            crate::log("family: a change was refused (this computer's settings come from the school)");
            return;
        }
        {
            let mut cfg = self.config.lock().unwrap();
            match change {
                FamilyChange::SetDns { dns } => cfg.dns = dns,
                FamilyChange::SetLocalBlocking { on } => cfg.local_blocking = on,
                FamilyChange::Allow { domain } => {
                    cfg.add_allowed(&domain);
                }
                FamilyChange::Block { domain } => {
                    cfg.add_blocked(&domain);
                }
                FamilyChange::Remove { domain } => cfg.remove(&domain),
                FamilyChange::SetAgeGroup { age_group } => cfg.set_age_group(age_group),
                FamilyChange::SetSocial { site_id, on } => cfg.set_social(&site_id, on),
                FamilyChange::SetKind { kind, on } => cfg.set_kind(kind, on),
                FamilyChange::SetShield { on } => cfg.shield_on = on,
                FamilyChange::AllowAds { domain } => {
                    cfg.allow_ads(&domain);
                }
                FamilyChange::RemoveAds { domain } => cfg.remove_ads(&domain),
            }
        }
        self.save();
        self.rebuild_filter();
        self.push_shield();
    }

    /// "Allow ads here" in the top bar menu: with the right PIN, allows ads on `domain`
    /// and its subdomains for good. Wrong PINs count toward the same lockout.
    pub fn allow_ads_with_pin(&mut self, pin: &str, domain: &str, now_ms: u64) -> Result<(), Option<u64>> {
        if self.in_room() {
            return Err(None);
        }
        self.check_pin(pin, now_ms)?;
        self.config.lock().unwrap().allow_ads(domain);
        self.save();
        self.push_shield();
        Ok(())
    }

    /// Hands the Shield settings to the request check.
    pub fn push_shield(&self) {
        let cfg = self.config.lock().unwrap();
        crate::shield_runtime::set_settings(cfg.shield_on, cfg.ads_allowed.clone());
    }

    /// Rebuilds the filter from the settings, keeping the loaded blocklist.
    pub fn rebuild_filter(&self) {
        let cfg = self.config.lock().unwrap();
        let mut f = self.filter.write().unwrap();
        let list = std::mem::take(&mut f.blocklist);
        *f = cfg.to_filter(list, &self.categories);
    }

    /// Background thread: at start and every 6 hours, downloads the blocklist and the
    /// ratings list when each is a week old.
    pub fn start_updater(&self) {
        let config = self.config.clone();
        let filter = self.filter.clone();
        let dir = self.data_dir.clone();
        let save_as = self.save_as.clone();
        let spawned = std::thread::Builder::new().name("brisk-blocklist".into()).spawn(move || loop {
            let last = config.lock().unwrap().list_updated_ms;
            if update_due(last, crate::controller::now_ms()) {
                match download_list() {
                    Ok(text) => {
                        let list = DomainSet::parse(&text);
                        let current = filter.read().unwrap().blocklist.len();
                        if accept_update(current, &list) {
                            write_atomic(&dir.join("blocklist.txt"), text.as_bytes());
                            let n = list.len();
                            filter.write().unwrap().blocklist = list;
                            let bytes = {
                                let mut cfg = config.lock().unwrap();
                                cfg.list_updated_ms = Some(crate::controller::now_ms());
                                save_as.seal(&cfg)
                            };
                            save_sealed(&dir, &bytes);
                            crate::log(&format!("blocklist updated: {n} domains"));
                        } else {
                            crate::log(&format!("blocklist download rejected: {} domains (have {current})", list.len()));
                        }
                    }
                    Err(e) => crate::log(&format!("blocklist download failed: {e}")),
                }
            }
            crate::trust_runtime::update_if_due(&dir, crate::controller::now_ms());
            crate::kind_lists::update_if_due(&dir, crate::controller::now_ms());
            crate::updater::check_if_due(&dir);
            let trust = config.lock().unwrap().shield_trust.clone();
            let written = crate::shield_runtime::update_if_due(&dir, crate::controller::now_ms(), &trust);
            if !written.is_empty() {
                update_sealed(&config, &dir, &save_as, |c| written.into_iter().for_each(|(file, print)| c.shield_trust.record(&file, print)));
            }
            std::thread::sleep(UPDATE_CHECK_EVERY);
        });
        if let Err(e) = spawned {
            crate::log(&format!("can't start the blocklist updater: {e}"));
        }
    }
}

/// Lines that could be list entries (not blank, not comments).
fn count_entries(text: &str) -> usize {
    text.lines().filter(|l| {
        let l = l.trim();
        !l.is_empty() && !l.starts_with('#') && !l.starts_with('!')
    }).count()
}

/// The social sites, chat-with-strangers and dating lists built into Brisk.
pub fn built_in_categories(data_dir: &Path) -> CategoryLists {
    crate::kind_lists::build(data_dir, SOCIAL_LIST, STRANGERS_LIST, DATING_LIST)
}

fn snapshot_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        paths.push(dir.join(SNAPSHOT_FILE));
    }
    if cfg!(debug_assertions) {
        paths.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(SNAPSHOT_FILE));
    }
    paths
}

fn download_list() -> Result<String, ureq::Error> {
    crate::net::agent(DOWNLOAD_TIMEOUT).get(LIST_URL).call()?.body_mut().with_config().limit(DOWNLOAD_CAP).read_to_string()
}

fn save_sealed(dir: &Path, bytes: &[u8]) {
    if bytes.is_empty() {
        crate::log("DPAPI protect failed: family settings not saved");
        return;
    }
    write_atomic(&dir.join("family.json"), bytes);
}

/// Changes the shared settings and writes them sealed (from a background thread).
fn update_sealed(config: &Mutex<FamilyConfig>, dir: &Path, save_as: &SaveAs, change: impl FnOnce(&mut FamilyConfig)) {
    let bytes = {
        let mut cfg = config.lock().unwrap();
        change(&mut cfg);
        save_as.seal(&cfg)
    };
    save_sealed(dir, &bytes);
}

pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) {
    let tmp = path.with_extension("tmp");
    let result = std::fs::write(&tmp, bytes).and_then(|_| std::fs::rename(&tmp, path));
    if let Err(e) = result {
        crate::log(&format!("can't write {}: {e}", path.display()));
    }
}

/// Switches that could route around the filter or expose the browser; removed at startup.
const FORBIDDEN_SWITCHES: &[&str] = &[
    "remote-debugging-port",
    "remote-debugging-pipe",
    "remote-debugging-address",
    "remote-allow-origins",
    "proxy-server",
    "proxy-pac-url",
    "proxy-bypass-list",
    "proxy-auto-detect",
    "host-resolver-rules",
    "host-rules",
    "disable-web-security",
    "user-data-dir",
    "dns-over-https-templates",
    "allow-running-insecure-content",
    "ignore-certificate-errors",
];

/// Switches that would turn Chromium's sandbox off; removed on Linux (Brisk never runs a
/// page unsandboxed). On Windows the sandbox is part of bootstrap.exe and these do nothing.
const LINUX_SANDBOX_SWITCHES: &[&str] = &[
    "no-sandbox",
    "disable-setuid-sandbox",
    "disable-namespace-sandbox",
    "no-zygote",
    "single-process",
    "disable-gpu-sandbox",
];

pub fn forbidden_switch(name: &str) -> bool {
    forbidden_switch_on(name, cfg!(target_os = "linux"))
}

/// Whether `name` is removed at startup, on Linux (`linux`) or elsewhere.
pub fn forbidden_switch_on(name: &str, linux: bool) -> bool {
    FORBIDDEN_SWITCHES.contains(&name) || (linux && LINUX_SANDBOX_SWITCHES.contains(&name))
}

/// Drops feature entries that touch DNS over HTTPS from an enable/disable-features list.
pub fn strip_doh_features(list: &str) -> String {
    list.split(',')
        .filter(|f| !f.is_empty() && !f.to_ascii_lowercase().contains("dnsoverhttps"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Browser process only: removes dangerous switches and forces direct connections, so
/// neither a shortcut's arguments nor Windows' proxy setting can bypass the family DNS.
pub fn harden_command_line(cmd: &mut CommandLine) {
    let mut map = CefStringMap::new();
    cmd.switches(Some(&mut map));
    let names: Vec<String> = map.into_iter().map(|(k, _)| k).collect();
    for name in names {
        if forbidden_switch(&name) {
            cmd.remove_switch(Some(&CefString::from(name.as_str())));
            crate::log(&format!("removed --{name}"));
        } else if name == "enable-features" || name == "disable-features" {
            let key = CefString::from(name.as_str());
            let value = CefString::from(&cmd.switch_value(Some(&key))).to_string();
            let kept = strip_doh_features(&value);
            if kept != value {
                cmd.remove_switch(Some(&key));
                if !kept.is_empty() {
                    cmd.append_switch_with_value(Some(&key), Some(&CefString::from(kept.as_str())));
                }
                crate::log(&format!("removed DoH entries from --{name}"));
            }
        }
    }
    cmd.append_switch(Some(&CefString::from("no-proxy-server")));
    // Our own resolver rules (any from the command line were removed above).
    cmd.append_switch_with_value(
        Some(&CefString::from("host-resolver-rules")),
        Some(&CefString::from(crate::handlers::resource::SAFE_HOST_RULES)),
    );
}

impl std::fmt::Debug for FamilyRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FamilyRuntime")
    }
}

thread_local! {
    /// The runtime, owned by the browser UI thread.
    static RUNTIME: std::cell::RefCell<Option<FamilyRuntime>> = const { std::cell::RefCell::new(None) };
}

/// The filter, for request handlers on any thread (set once at startup).
pub static FILTER: std::sync::OnceLock<Arc<RwLock<Filter>>> = std::sync::OnceLock::new();

/// The room, for the brisk:// pages served on CEF's IO thread (set once at startup).
pub static ROOM: std::sync::OnceLock<Room> = std::sync::OnceLock::new();

/// Loads the runtime, forces DoH and starts the updater. Call on the UI thread before
/// any browser exists.
pub fn start(data_dir: &Path) {
    let t = std::time::Instant::now();
    let rt = FamilyRuntime::load(data_dir, crate::controller::now_ms());
    crate::log(&format!(
        "family: {} listed domains, local blocking {}, loaded in {} ms",
        rt.filter.read().unwrap().blocklist.len(),
        rt.config.lock().unwrap().local_blocking,
        t.elapsed().as_millis()
    ));
    rt.apply_doh();
    crate::trust_runtime::start(data_dir);
    rt.push_shield();
    let trust = rt.config.lock().unwrap().shield_trust.clone();
    let (config, dir, save_as) = (rt.config.clone(), data_dir.to_path_buf(), rt.save_as.clone());
    crate::shield_runtime::start(data_dir, trust, move |entry| update_sealed(&config, &dir, &save_as, |c| c.shield_trust.cache = Some(entry)));
    rt.start_updater();
    let _ = FILTER.set(rt.filter());
    let _ = ROOM.set(rt.room());
    RUNTIME.with(|r| *r.borrow_mut() = Some(rt));
}

/// Runs `f` with the runtime (UI thread only); `None` before `start`.
pub fn with_runtime<T>(f: impl FnOnce(&mut FamilyRuntime) -> T) -> Option<T> {
    RUNTIME.with(|r| r.borrow_mut().as_mut().map(f))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    use brisk_core::family::config::Protector;
    use brisk_core::family::ages::AgeGroup;
    use brisk_core::family::pin::hash_pin;
    use brisk_core::protocol::AllowFor;

    #[cfg(windows)]
    #[test]
    fn dpapi_round_trip() {
        let p = DpapiProtector;
        let sealed = p.protect(b"x");
        assert_ne!(sealed, b"x");
        assert_eq!(p.unprotect(&sealed), Some(b"x".to_vec()));
        let mut bad = sealed.clone();
        let mid = bad.len() / 2;
        bad[mid] ^= 0x01;
        assert_eq!(p.unprotect(&bad), None);
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("brisk-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn token_expires_and_is_bound() {
        let dir = temp_dir("token");
        let mut rt = FamilyRuntime::load_with_snapshot(&dir, 0, "");
        rt.config.lock().unwrap().pin = Some(hash_pin("1234", [3; 16]));
        assert_eq!(rt.unlock("9999", 7, 1_000), Err(None));
        let token = rt.unlock("1234", 7, 1_000).unwrap();
        assert_eq!(token.len(), 64);
        assert!(rt.token_valid(&token, 7, 1_000 + 599_999));
        assert!(!rt.token_valid(&token, 8, 2_000));
        assert!(!rt.token_valid(&token, 7, 1_000 + 600_000));
        assert!(!rt.token_valid("nope", 7, 2_000));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lockout_reported_and_saved() {
        let dir = temp_dir("lock");
        let mut rt = FamilyRuntime::load_with_snapshot(&dir, 0, "");
        rt.config.lock().unwrap().pin = Some(hash_pin("1234", [3; 16]));
        for _ in 0..4 {
            assert_eq!(rt.unlock("0000", 1, 0), Err(None));
        }
        assert_eq!(rt.unlock("0000", 1, 0), Err(Some(300_000)), "the failure that locks reports when to retry");
        assert_eq!(rt.unlock("1234", 1, 10), Err(Some(300_000)));
        let again = FamilyRuntime::load_with_snapshot(&dir, 20, "");
        assert_eq!(again.config.lock().unwrap().pin_guard.locked_until_ms, 300_000, "lockout persists across restarts");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn policy(blocked: &[&str]) -> brisk_core::family::school::SchoolPolicy {
        brisk_core::family::school::SchoolPolicy {
            age_group: AgeGroup::Teen,
            pin: hash_pin("12345678", [5; 16]),
            allowed: vec![],
            blocked: blocked.iter().map(|s| s.to_string()).collect(),
            dns: brisk_core::family::config::DnsChoice::CleanBrowsing,
        }
    }

    fn room_runtime(dir: &Path, room: RoomRead) -> FamilyRuntime {
        FamilyRuntime::load_with(dir, 0, "adult.example\n", CategoryLists::default(), room)
    }

    fn room_blocked(rt: &FamilyRuntime, url: &str, now_ms: u64) -> bool {
        matches!(rt.filter().read().unwrap().check(url, true, now_ms), brisk_core::family::matcher::Verdict::Block { .. })
    }

    fn seal_home(dir: &Path, cfg: &FamilyConfig) {
        std::fs::write(dir.join("family.json"), seal(cfg, &platform_protector(dir))).unwrap();
    }

    fn saved(dir: &Path) -> FamilyConfig {
        unseal(&std::fs::read(dir.join("family.json")).unwrap(), &platform_protector(dir), 0)
    }

    #[test]
    fn room_skips_setup_and_refuses_changes() {
        use brisk_core::protocol::FamilyChange;
        for room in [RoomRead::Policy(policy(&[])), RoomRead::Unreadable("test".into())] {
            let dir = temp_dir("room-refuse");
            let mut rt = room_runtime(&dir, room);
            assert_ne!(rt.room(), Room::Home);
            assert!(!rt.needs_setup());
            assert_eq!(rt.complete_setup("123456", AgeGroup::Adult, 0), Err(SetupError::AlreadySet));
            let before = rt.config();
            rt.apply_change(FamilyChange::SetShield { on: false });
            assert_eq!(rt.config(), before, "apply_change changes nothing in a room");
            let token = rt.unlock("12345678", 1, 0).ok();
            if let Some(token) = token {
                assert!(!rt.apply_with_token(&token, 1, FamilyChange::Allow { domain: "x.example".into() }, 0));
                assert!(!rt.change_pin(&token, 1, "1111", 0));
            }
            assert_eq!(rt.allow_ads_with_pin("12345678", "news.example", 0), Err(None));
            assert_eq!(rt.config(), before);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn room_allow_today_lasts_until_midnight() {
        let dir = temp_dir("room-today");
        let mut rt = room_runtime(&dir, RoomRead::Policy(policy(&[])));
        let now = 1_766_000_000_000;
        let midnight = crate::clock::next_local_midnight_ms(now);
        assert!(room_blocked(&rt, "https://adult.example/", now));
        assert_eq!(rt.allow_with_pin("12345678", "adult.example", AllowFor::Hour, now), Err(None));
        assert_eq!(rt.allow_with_pin("12345678", "adult.example", AllowFor::Always, now), Err(None));
        assert_eq!(rt.config().pin_guard, Default::default(), "a refused duration isn't counted");
        assert_eq!(rt.allow_with_pin("12345678", "adult.example", AllowFor::Today, now), Ok(()));
        assert!(!room_blocked(&rt, "https://adult.example/", midnight - 1));
        assert!(room_blocked(&rt, "https://adult.example/", midnight));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn room_ignores_forged_local_state() {
        let dir = temp_dir("room-forged");
        let forged = FamilyConfig {
            temp_allowed: vec![("adult.example".into(), u64::MAX)],
            allowed: vec!["games.example".into()],
            age_group: Some(AgeGroup::Adult),
            ..Default::default()
        };
        seal_home(&dir, &forged);
        let rt = room_runtime(&dir, RoomRead::Policy(policy(&["games.example"])));
        assert!(room_blocked(&rt, "https://adult.example/", 1_000));
        assert!(room_blocked(&rt, "https://games.example/", 1_000));
        assert_eq!(rt.config().pin_guard, Default::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn room_ignores_forged_list_state() {
        let dir = temp_dir("room-forged-list");
        // A date in the future would stop the blocklist from ever refreshing.
        seal_home(&dir, &FamilyConfig { list_updated_ms: Some(u64::MAX), ..Default::default() });
        // A planted list big enough to pass as a download, without the shipped entry.
        let planted: String = (0..brisk_core::family::blocklist::MIN_ENTRIES).map(|i| format!("d{i}.example\n")).collect();
        std::fs::write(dir.join("blocklist.txt"), planted).unwrap();
        let rt = room_runtime(&dir, RoomRead::Policy(policy(&[])));
        assert_eq!(rt.config().list_updated_ms, None, "a future date makes the list due");
        assert!(room_blocked(&rt, "https://adult.example/", 1_000), "the shipped list still applies");
        assert!(room_blocked(&rt, "https://d7.example/", 1_000), "a saved list only adds");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn room_lockout_is_not_saved() {
        let dir = temp_dir("room-lock");
        let home = FamilyConfig { pin: Some(hash_pin("1234", [1; 16])), age_group: Some(AgeGroup::Child), ..Default::default() };
        seal_home(&dir, &home);
        let mut rt = room_runtime(&dir, RoomRead::Policy(policy(&[])));
        for _ in 0..5 {
            let _ = rt.unlock("00000000", 1, 0);
        }
        assert!(rt.config().pin_guard.locked_until_ms > 0, "locked in memory");
        rt.record_block("2026-12-24");
        assert_eq!(saved(&dir).pin_guard, home.pin_guard, "the lockout never reaches family.json");
        assert_eq!(saved(&dir).blocks_per_day, vec![("2026-12-24".to_string(), 1)], "harmless state is saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn room_file_permission_denied_is_unreadable() {
        let dir = temp_dir("room-read");
        assert!(matches!(read_room(&dir), RoomRead::Unreadable(_)), "a read error other than not-found");
        assert!(matches!(read_room(&dir.join("missing.json")), RoomRead::Absent));
        std::fs::write(dir.join("bad.json"), "{").unwrap();
        assert!(matches!(read_room(&dir.join("bad.json")), RoomRead::Unreadable(_)));
        let good = brisk_core::family::school::make_file(AgeGroup::Child, "12345678", &[], &[], [2; 16]).unwrap();
        std::fs::write(dir.join("good.json"), good).unwrap();
        assert!(matches!(read_room(&dir.join("good.json")), RoomRead::Policy(_)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_room_is_child_without_pin() {
        let dir = temp_dir("room-unreadable");
        let mut rt = room_runtime(&dir, RoomRead::Unreadable("bad json".into()));
        assert_eq!(rt.room(), Room::Unreadable);
        assert_eq!(rt.allow_with_pin("12345678", "adult.example", AllowFor::Today, 0), Err(None));
        assert_eq!(rt.view().age_group, Some(AgeGroup::Child));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn removing_the_room_file_returns_home_settings() {
        let dir = temp_dir("room-removed");
        let home = FamilyConfig { pin: Some(hash_pin("1234", [1; 16])), age_group: Some(AgeGroup::Adult), ..Default::default() };
        seal_home(&dir, &home);
        let mut rt = room_runtime(&dir, RoomRead::Policy(policy(&["games.example"])));
        rt.record_block("2026-12-24");
        drop(rt);
        let back = room_runtime(&dir, RoomRead::Absent);
        assert_eq!(back.room(), Room::Home);
        let cfg = back.config();
        assert_eq!(cfg.pin, home.pin);
        assert_eq!(cfg.age_group, Some(AgeGroup::Adult));
        assert!(cfg.blocked.is_empty(), "no school list left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn change_rebuilds_filter_and_keeps_list() {
        use brisk_core::family::matcher::Verdict;
        use brisk_core::protocol::FamilyChange;
        let dir = temp_dir("change");
        let mut rt = FamilyRuntime::load_with_snapshot(&dir, 0, "adult.example\n");
        let blocked = |rt: &FamilyRuntime, u: &str| matches!(rt.filter().read().unwrap().check(u, true, 0), Verdict::Block { .. });
        assert!(blocked(&rt, "https://adult.example/"));
        rt.apply_change(FamilyChange::Block { domain: "games.example".into() });
        assert!(blocked(&rt, "https://games.example/"));
        assert!(blocked(&rt, "https://adult.example/"), "the blocklist survives a rebuild");
        rt.apply_change(FamilyChange::SetLocalBlocking { on: false });
        assert!(!blocked(&rt, "https://adult.example/"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn downloaded_list_used_only_if_acceptable() {
        let dir = temp_dir("list");
        let snapshot: String = (0..1500).map(|i| format!("s{i}.example\n")).collect();
        std::fs::write(dir.join("blocklist.txt"), "tiny.example\n").unwrap();
        let rt = FamilyRuntime::load_with_snapshot(&dir, 0, &snapshot);
        assert_eq!(rt.filter().read().unwrap().blocklist.len(), 1500);
        let bigger: String = (0..120_000).map(|i| format!("d{i}.example\n")).collect();
        std::fs::write(dir.join("blocklist.txt"), bigger).unwrap();
        let rt = FamilyRuntime::load_with_snapshot(&dir, 0, &snapshot);
        assert_eq!(rt.filter().read().unwrap().blocklist.len(), 120_000);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_snapshot_does_not_lower_the_floor() {
        let dir = temp_dir("nosnap");
        let small: String = (0..2000).map(|i| format!("d{i}.example\n")).collect();
        std::fs::write(dir.join("blocklist.txt"), small).unwrap();
        let rt = FamilyRuntime::load_with_snapshot(&dir, 0, "");
        assert_eq!(rt.filter().read().unwrap().blocklist.len(), 0, "a 2,000-domain file is refused");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn setup_stamps_the_reset_date() {
        // Deleting family.json and running setup again must leave a date the parent can see.
        let dir = temp_dir("stamp");
        let mut rt = FamilyRuntime::load_with_snapshot(&dir, 0, "");
        assert_eq!(rt.config().last_reset_ms, None);
        assert_eq!(rt.complete_setup("1234", AgeGroup::Child, 77_000), Ok(()));
        assert_eq!(rt.config().last_reset_ms, Some(77_000));
        let again = FamilyRuntime::load_with_snapshot(&dir, 80_000, "");
        assert_eq!(again.config().last_reset_ms, Some(77_000), "saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn cats() -> CategoryLists {
        let mut c = CategoryLists::parse("TikTok: tiktok.com\nReddit: reddit.com\n", "omegle.com\n", "tinder.com\n");
        c.kinds.add(brisk_core::family::kinds::Kind::Cults, &DomainSet::parse("cults.example"));
        c
    }

    fn rt_with(name: &str, snapshot: &str) -> (FamilyRuntime, std::path::PathBuf) {
        let dir = temp_dir(name);
        let rt = FamilyRuntime::load_with(&dir, 0, snapshot, cats(), RoomRead::Absent);
        (rt, dir)
    }

    fn is_blocked(rt: &FamilyRuntime, u: &str, now: u64) -> bool {
        matches!(rt.filter().read().unwrap().check(u, true, now), brisk_core::family::matcher::Verdict::Block { .. })
    }

    #[test]
    fn fresh_runtime_needs_setup() {
        let (rt, dir) = rt_with("fresh", "");
        assert!(rt.needs_setup());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn setup_then_refused_twice() {
        let (mut rt, dir) = rt_with("setup", "");
        assert_eq!(rt.complete_setup("1234", AgeGroup::Teen, 0), Ok(()));
        assert!(!rt.needs_setup());
        assert_eq!(rt.view().age_group, Some(AgeGroup::Teen));
        assert_eq!(rt.complete_setup("5678", AgeGroup::Adult, 0), Err(SetupError::AlreadySet));
        assert!(rt.unlock("1234", 1, 0).is_ok(), "the first PIN still works");
        let again = FamilyRuntime::load_with(&dir, 0, "", cats(), RoomRead::Absent);
        assert!(!again.needs_setup(), "setup is saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn setup_rejects_bad_pin() {
        let (mut rt, dir) = rt_with("badpin", "");
        assert_eq!(rt.complete_setup("12", AgeGroup::Child, 0), Err(SetupError::InvalidPin));
        assert_eq!(rt.complete_setup("abcd", AgeGroup::Child, 0), Err(SetupError::InvalidPin));
        assert!(rt.needs_setup());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn allow_with_pin_hour_then_expires() {
        let (mut rt, dir) = rt_with("allowhour", "adult.example\n");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        assert!(room_blocked(&rt, "https://tiktok.com/", 1_000));
        assert_eq!(rt.allow_with_pin("1234", "tiktok.com", AllowFor::Hour, 1_000), Ok(()));
        assert!(!room_blocked(&rt, "https://tiktok.com/", 1_000 + 3_599_999));
        assert!(room_blocked(&rt, "https://tiktok.com/", 1_000 + 3_600_000));
        assert_eq!(rt.allow_with_pin("1234", "reddit.com", AllowFor::Always, 2_000), Ok(()));
        assert!(!room_blocked(&rt, "https://reddit.com/", 10_000_000_000));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn allow_with_wrong_pin_counts_toward_lockout() {
        let (mut rt, dir) = rt_with("allowlock", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        for _ in 0..4 {
            assert_eq!(rt.allow_with_pin("0000", "tiktok.com", AllowFor::Hour, 0), Err(None));
        }
        let locked = rt.allow_with_pin("0000", "tiktok.com", AllowFor::Hour, 0);
        assert!(matches!(locked, Err(Some(_))), "{locked:?}");
        assert!(matches!(rt.unlock("1234", 1, 10), Err(Some(_))));
        assert!(matches!(rt.allow_with_pin("1234", "tiktok.com", AllowFor::Hour, 10), Err(Some(_))));
        assert!(room_blocked(&rt, "https://tiktok.com/", 10));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn age_change_rebuilds_filter() {
        let (mut rt, dir) = rt_with("age", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        assert!(room_blocked(&rt, "https://tiktok.com/", 0));
        rt.apply_change(FamilyChange::SetAgeGroup { age_group: AgeGroup::Teen });
        assert!(!room_blocked(&rt, "https://tiktok.com/", 0));
        assert!(room_blocked(&rt, "https://tinder.com/", 0), "dating stays blocked for teens");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn social_switch_rebuilds_filter() {
        let (mut rt, dir) = rt_with("social", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        rt.apply_change(FamilyChange::SetSocial { site_id: "reddit.com".into(), on: true });
        assert!(!room_blocked(&rt, "https://www.reddit.com/", 0));
        assert!(room_blocked(&rt, "https://tiktok.com/", 0), "only the switched site opens");
        let v = rt.view();
        assert!(v.social.iter().any(|s| s.id == "reddit.com" && s.on));
        assert!(v.social.iter().any(|s| s.id == "tiktok.com" && !s.on));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn expired_token_cannot_change() {
        let (mut rt, dir) = rt_with("expired", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        let token = rt.unlock("1234", 3, 0).unwrap();
        let change = FamilyChange::SetAgeGroup { age_group: AgeGroup::Adult };
        assert!(!rt.apply_with_token(&token, 3, change.clone(), TOKEN_MS));
        assert!(!rt.apply_with_token(&token, 4, change.clone(), 1));
        assert!(room_blocked(&rt, "https://tiktok.com/", 0));
        assert_eq!(rt.view().age_group, Some(AgeGroup::Child));
        assert!(rt.apply_with_token(&token, 3, change, 1));
        assert_eq!(rt.view().age_group, Some(AgeGroup::Adult));
        assert!(!rt.change_pin("nope", 3, "9999", 1));
        assert!(!rt.change_pin(&token, 3, "99", 1), "invalid new PIN");
        assert!(rt.change_pin(&token, 3, "9999", 1));
        assert!(rt.unlock("9999", 3, 2).is_ok());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn category_lists_are_built_in() {
        // No loose files: deleting lists next to brisk.exe can't empty a category.
        let dir = temp_dir("builtin-cats");
        let c = built_in_categories(&dir);
        assert!(c.social.len() >= 12, "social sites");
        use brisk_core::family::kinds::Kind;
        assert!(!c.kinds.get(Kind::Strangers).is_empty() && !c.kinds.get(Kind::Dating).is_empty());
    }

    #[test]
    fn hardening_drops_dangerous_switches() {
        assert!(forbidden_switch("remote-debugging-port"));
        assert!(forbidden_switch("proxy-server"));
        assert!(forbidden_switch("host-resolver-rules"));
        assert!(!forbidden_switch("start-url"));
        assert_eq!(strip_doh_features("Foo,DnsOverHttps,Bar<Trial"), "Foo,Bar<Trial");
        assert_eq!(strip_doh_features("DnsOverHttpsUpgrade"), "");
    }

    #[test]
    fn linux_forbids_sandbox_switches() {
        for name in ["no-sandbox", "disable-setuid-sandbox", "disable-namespace-sandbox", "no-zygote", "single-process", "disable-gpu-sandbox"] {
            assert!(forbidden_switch_on(name, true), "{name} on Linux");
            assert!(!forbidden_switch_on(name, false), "{name} elsewhere");
        }
        for name in FORBIDDEN_SWITCHES {
            assert!(forbidden_switch_on(name, true) && forbidden_switch_on(name, false), "{name}");
        }
        assert!(!forbidden_switch_on("start-url", true));
    }

    #[test]
    fn set_kind_rebuilds_filter() {
        use brisk_core::family::kinds::Kind;
        let (mut rt, dir) = rt_with("setkind", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        assert!(room_blocked(&rt, "https://cults.example/", 0));
        rt.apply_change(FamilyChange::SetKind { kind: Kind::Cults, on: true });
        assert!(!room_blocked(&rt, "https://cults.example/", 0));
        assert!(rt.view().kinds.iter().any(|k| k.id == Kind::Cults && k.on));
        let again = FamilyRuntime::load_with(&dir, 0, "", cats(), RoomRead::Absent);
        assert!(!is_blocked(&again, "https://cults.example/", 0), "the switch is saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn allow_ads_with_pin_needs_the_pin() {
        let (mut rt, dir) = rt_with("adspin", "");
        rt.complete_setup("1234", AgeGroup::Child, 0).unwrap();
        assert_eq!(rt.allow_ads_with_pin("0000", "www.elpais.com", 0), Err(None));
        assert!(rt.view().ads_allowed.is_empty());
        assert_eq!(rt.allow_ads_with_pin("1234", "www.elpais.com", 0), Ok(()));
        assert_eq!(rt.view().ads_allowed, vec!["elpais.com".to_string()]);
        for _ in 0..4 {
            assert_eq!(rt.allow_ads_with_pin("0000", "news.example", 0), Err(None));
        }
        assert!(matches!(rt.allow_ads_with_pin("0000", "news.example", 0), Err(Some(_))));
        assert!(matches!(rt.allow_ads_with_pin("1234", "news.example", 10), Err(Some(_))));
        assert_eq!(rt.view().ads_allowed, vec!["elpais.com".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
