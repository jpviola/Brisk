//! Brisk's own updates: the daily check, the bar in the top bar, and the install.

use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use brisk_core::protocol::RustMessage;

#[cfg(windows)]
use crate::update_install::{self, InstallError};
use brisk_core::update::{
    check_due, later_hides, release_page, verify_manifest, Manifest, Version, MANIFEST_URL, MAX_MANIFEST_BYTES, SIGNATURE_URL,
};

/// Built with the `portable` feature: a portable copy can't install itself.
pub const PORTABLE_BUILD: bool = cfg!(feature = "portable");

/// When the last check succeeded (decimal ms), in the data folder.
const CHECKED_FILE: &str = "update-checked.txt";
/// The local day **Later** was pressed (`YYYY-MM-DD`), in the data folder.
const LATER_FILE: &str = "update-later.txt";
/// A newer version found by a check, with its signature, re-verified and offered at each start
/// until it is installed (then it falls out as not newer).
const FOUND_FILE: &str = "update-found.json";
const FOUND_SIG_FILE: &str = "update-found.json.sig";
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const NOTES_MAX_CHARS: usize = 140;

/// The verified manifest waiting to be offered or installed.
pub(crate) static PENDING: Mutex<Option<Manifest>> = Mutex::new(None);
/// The bar was shown in this run.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// From the updater thread: checks for a new version when a day has passed since the last
/// successful check.
pub fn check_if_due(data_dir: &Path) {
    // On Linux apt updates Brisk: no checks and no bar.
    if cfg!(target_os = "linux") {
        return;
    }
    check(data_dir, crate::update_key::UPDATE_PUBLIC_KEY, crate::controller::now_ms());
}

fn check(data_dir: &Path, key: Option<[u8; 32]>, now_ms: u64) {
    let Some(key) = key else {
        crate::log("update check skipped: no update key built in");
        return;
    };
    let current = Version::parse(env!("CARGO_PKG_VERSION")).expect("the workspace version is semantic");
    let pending_empty = PENDING.lock().unwrap_or_else(|e| e.into_inner()).is_none();
    if pending_empty {
        if let Some(m) = load_found(data_dir, &key, &current) {
            crate::log(&format!("update {} found earlier is still available", m.version));
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(m);
            crate::ui_task::post_ui(0, offer);
        }
    }
    let last = std::fs::read_to_string(data_dir.join(CHECKED_FILE)).ok().and_then(|s| s.trim().parse().ok());
    if !check_due(last, now_ms) {
        return;
    }
    let fetched = fetch(MANIFEST_URL).and_then(|json| Ok((json, fetch(SIGNATURE_URL)?)));
    let (json, sig) = match fetched {
        Ok(both) => both,
        Err(e) => {
            crate::log(&format!("update check failed: {e}"));
            return;
        }
    };
    match verify_manifest(&json, &sig, &key, &current) {
        Ok(m) => {
            crate::log(&format!("update {} is available", m.version));
            save_found(data_dir, &json, &sig);
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(m);
            record_check(data_dir, now_ms);
            crate::ui_task::post_ui(0, offer);
        }
        Err(brisk_core::update::UpdateRejected::NotNewer) => {
            crate::log("update check: Brisk is up to date");
            record_check(data_dir, now_ms);
        }
        Err(e) => crate::log(&format!("update manifest rejected: {e:?}")),
    }
}

/// Keeps a verified manifest and its signature for the next starts.
fn save_found(data_dir: &Path, json: &[u8], sig: &[u8]) {
    let saved = std::fs::write(data_dir.join(FOUND_FILE), json).and_then(|()| std::fs::write(data_dir.join(FOUND_SIG_FILE), sig));
    if let Err(e) = saved {
        crate::log(&format!("can't keep the found update: {e}"));
    }
}

/// The saved manifest, verified again with the built-in key and against the running version.
/// One that no longer passes (already installed, or changed) is deleted.
fn load_found(data_dir: &Path, key: &[u8; 32], current: &Version) -> Option<Manifest> {
    let json = std::fs::read(data_dir.join(FOUND_FILE)).ok()?;
    let sig = std::fs::read(data_dir.join(FOUND_SIG_FILE)).ok()?;
    match verify_manifest(&json, &sig, key, current) {
        Ok(m) => Some(m),
        Err(_) => {
            let _ = std::fs::remove_file(data_dir.join(FOUND_FILE));
            let _ = std::fs::remove_file(data_dir.join(FOUND_SIG_FILE));
            None
        }
    }
}

fn record_check(data_dir: &Path, now_ms: u64) {
    if let Err(e) = std::fs::write(data_dir.join(CHECKED_FILE), now_ms.to_string()) {
        crate::log(&format!("can't record the update check: {e}"));
    }
}

/// One small file from GitHub, refused past `MAX_MANIFEST_BYTES`.
fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let mut response = crate::net::agent(CHECK_TIMEOUT).get(url).call().map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(MAX_MANIFEST_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_MANIFEST_BYTES {
        return Err(format!("{url} is over {MAX_MANIFEST_BYTES} bytes"));
    }
    Ok(bytes)
}

/// UI thread: shows the bar once per run, unless **Later** was pressed today.
pub fn offer() {
    if SHOWN.load(Ordering::SeqCst) || later_hides(later_day(&crate::data_dir()).as_deref(), &local_today()) {
        return;
    }
    let Some(m) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).clone() else { return };
    let Some(controller) = crate::controller::current() else { return };
    controller.send(&RustMessage::UpdateAvailable { version: m.version, notes: one_line(&m.notes), portable: PORTABLE_BUILD });
    SHOWN.store(true, Ordering::SeqCst);
}

/// **Later**: hide the bar for the rest of today.
pub fn later(data_dir: &Path) {
    if let Err(e) = std::fs::write(data_dir.join(LATER_FILE), local_today()) {
        crate::log(&format!("can't record Later: {e}"));
    }
}

fn later_day(data_dir: &Path) -> Option<String> {
    std::fs::read_to_string(data_dir.join(LATER_FILE)).ok().map(|s| s.trim().to_string())
}

/// The offered release's page (portable copies download from there).
pub fn release_page_url() -> Option<String> {
    PENDING.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|m| release_page(&m.version))
}

/// No installer on Linux (apt updates Brisk; the bar is never offered there).
#[cfg(not(windows))]
pub fn install() {}

/// UI thread, **Update now**: downloads the offered installer on a thread of its own, checks
/// it against the signed manifest, starts it and closes Brisk. Any failure shows the failure bar.
#[cfg(windows)]
pub fn install() {
    if PORTABLE_BUILD || INSTALLING.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(m) = PENDING.lock().unwrap_or_else(|e| e.into_inner()).clone() else {
        INSTALLING.store(false, Ordering::SeqCst);
        return;
    };
    let spawned = std::thread::Builder::new().name("brisk-update".into()).spawn(move || {
        if let Err(e) = download_and_launch(&m.installer) {
            crate::log(&format!("update install failed: {e}"));
            INSTALLING.store(false, Ordering::SeqCst);
            send_from_thread(RustMessage::UpdateFailed);
        }
    });
    if let Err(e) = spawned {
        crate::log(&format!("can't start the update download: {e}"));
        INSTALLING.store(false, Ordering::SeqCst);
        send_from_thread(RustMessage::UpdateFailed);
    }
}

/// An install is under way (a second **Update now** does nothing).
#[cfg(windows)]
static INSTALLING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

#[cfg(windows)]
fn download_and_launch(asset: &brisk_core::update::Asset) -> Result<(), InstallError> {
    if !update_install::download_url_allowed(&asset.url) {
        return Err(InstallError::Network(format!("refused URL {}", asset.url)));
    }
    let dir = update_install::fresh_dir(&std::env::temp_dir())?;
    let path = dir.join(installer_name(&asset.url));
    let result = (|| -> Result<(), InstallError> {
        let mut response = crate::net::agent(DOWNLOAD_TIMEOUT)
            .get(&asset.url)
            .call()
            .map_err(|e| InstallError::Network(e.to_string()))?;
        let mut body = response.body_mut().with_config().limit(asset.size.saturating_add(1)).reader();
        update_install::save_capped(&mut body, &path, asset.size, |percent| {
            send_from_thread(RustMessage::UpdateProgress { percent });
        })?;
        let held = update_install::verify_and_hold(&path, asset)?;
        crate::log("update installer verified; starting it");
        send_from_thread(RustMessage::UpdateInstalling);
        // Held locked while the installer runs. If it returns, Brisk is still running, so the
        // install didn't happen (a declined administrator prompt, or an error).
        update_install::run_and_wait(&path, held, update_install::launch_installer)
    })();
    if result.is_err() {
        update_install::discard(&path);
    }
    result
}

/// The file name at the end of the release URL, e.g. `Brisk-Setup-0.2.0.exe`.
#[cfg(windows)]
fn installer_name(url: &str) -> String {
    let name = url.rsplit('/').next().unwrap_or("");
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && name.ends_with(".exe") {
        name.to_string()
    } else {
        "Brisk-Setup.exe".to_string()
    }
}

#[cfg(windows)]
fn send_from_thread(msg: RustMessage) {
    crate::ui_task::post_ui(0, move || {
        if let Some(c) = crate::controller::current() {
            c.send(&msg);
        }
    });
}

/// The notes' first line, trimmed, shortened to fit the bar.
fn one_line(s: &str) -> String {
    let line = s.lines().next().unwrap_or("").trim();
    if line.chars().count() <= NOTES_MAX_CHARS {
        return line.to_string();
    }
    let mut cut: String = line.chars().take(NOTES_MAX_CHARS - 1).collect();
    cut.push('…');
    cut
}

use crate::clock::local_today;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_takes_the_first_line_and_shortens() {
        assert_eq!(one_line("a\nb"), "a");
        assert_eq!(one_line("  Faster tabs.  \r\nMore"), "Faster tabs.");
        let long = one_line(&"x".repeat(200));
        assert_eq!(long.chars().count(), 140);
        assert!(long.ends_with('…'));
        assert_eq!(one_line(&"x".repeat(140)), "x".repeat(140));
    }

    #[cfg(windows)]
    #[test]
    fn installer_name_comes_from_the_url_when_plain() {
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Setup-0.2.0.exe"), "Brisk-Setup-0.2.0.exe");
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/..%5Cx.exe"), "Brisk-Setup.exe");
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/a.bat"), "Brisk-Setup.exe");
    }

    fn signed(version: &str) -> (Vec<u8>, Vec<u8>, [u8; 32]) {
        use ed25519_dalek::{Signer, SigningKey};
        let p = brisk_core::update::RELEASES_PREFIX;
        let json = format!(
            r#"{{"version":"{version}","date":"2027-01-15","notes":"n","installer":{{"url":"{p}v{version}/Brisk-Setup-{version}.exe","size":3,"sha256":"00"}},"portable":{{"url":"{p}v{version}/b.zip","size":3,"sha256":"00"}}}}"#
        )
        .into_bytes();
        let key = SigningKey::from_bytes(&[5u8; 32]);
        let sig = format!("{}\n", hex::encode(key.sign(&json).to_bytes())).into_bytes();
        (json, sig, key.verifying_key().to_bytes())
    }

    #[test]
    fn found_update_is_offered_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let (json, sig, key) = signed("0.2.0");
        save_found(dir.path(), &json, &sig);
        let m = load_found(dir.path(), &key, &Version::parse("0.1.0").unwrap()).unwrap();
        assert_eq!(m.version, "0.2.0");
    }

    #[test]
    fn saved_update_already_installed_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let (json, sig, key) = signed("0.2.0");
        save_found(dir.path(), &json, &sig);
        assert!(load_found(dir.path(), &key, &Version::parse("0.2.0").unwrap()).is_none());
        assert!(!dir.path().join(FOUND_FILE).exists());
        assert!(!dir.path().join(FOUND_SIG_FILE).exists());
    }

    #[test]
    fn tampered_saved_update_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let (json, sig, key) = signed("0.2.0");
        save_found(dir.path(), &json, &sig);
        std::fs::write(dir.path().join(FOUND_FILE), String::from_utf8(json).unwrap().replace("\"n\"", "\"m\"")).unwrap();
        assert!(load_found(dir.path(), &key, &Version::parse("0.1.0").unwrap()).is_none());
        assert!(!dir.path().join(FOUND_FILE).exists());
    }

    #[test]
    fn hex32_decodes() {
        let k = crate::update_key::hex32("0000000000000000000000000000000000000000000000000000000000000001");
        assert_eq!(k[31], 1);
        assert_eq!(k[0], 0);
        let k = crate::update_key::hex32("ff000000000000000000000000000000000000000000000000000000000000Ab");
        assert_eq!((k[0], k[31]), (0xff, 0xab));
    }

    #[test]
    fn no_key_means_no_check() {
        let dir = tempfile::tempdir().unwrap();
        check(dir.path(), None, 1_000);
        assert!(!dir.path().join(CHECKED_FILE).exists());
    }

    #[test]
    fn later_is_kept_for_today() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(later_day(dir.path()), None);
        later(dir.path());
        assert_eq!(later_day(dir.path()), Some(local_today()));
        assert_eq!(local_today().len(), 10);
    }
}
