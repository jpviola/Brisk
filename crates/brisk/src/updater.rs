//! Brisk's own updates: the daily check, the bar in the top bar, and the install.

use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use brisk_core::protocol::RustMessage;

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
const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
const NOTES_MAX_CHARS: usize = 140;

/// The verified manifest waiting to be offered or installed.
pub(crate) static PENDING: Mutex<Option<Manifest>> = Mutex::new(None);
/// The bar was shown in this run.
static SHOWN: AtomicBool = AtomicBool::new(false);

/// From the updater thread: checks for a new version when a day has passed since the last
/// successful check.
pub fn check_if_due(data_dir: &Path) {
    check(data_dir, crate::update_key::UPDATE_PUBLIC_KEY, crate::controller::now_ms());
}

fn check(data_dir: &Path, key: Option<[u8; 32]>, now_ms: u64) {
    let Some(key) = key else {
        crate::log("update check skipped: no update key built in");
        return;
    };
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
    let current = Version::parse(env!("CARGO_PKG_VERSION")).expect("the workspace version is semantic");
    match verify_manifest(&json, &sig, &key, &current) {
        Ok(m) => {
            crate::log(&format!("update {} is available", m.version));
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

/// UI thread, **Update now**: downloads the offered installer on a thread of its own, checks
/// it against the signed manifest, starts it and closes Brisk. Any failure shows the failure bar.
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
static INSTALLING: AtomicBool = AtomicBool::new(false);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);
/// Time for the installer's UAC prompt to appear before Brisk's window closes.
const CLOSE_AFTER_LAUNCH_MS: i64 = 2000;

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
        update_install::launch_installer(&path)?;
        // Held until the installer is running, so it can't be swapped before Windows opens it.
        drop(held);
        crate::ui_task::post_ui(CLOSE_AFTER_LAUNCH_MS, || {
            if let Some(w) = crate::window::current() {
                w.close();
            }
        });
        Ok(())
    })();
    if result.is_err() {
        update_install::discard(&path);
    }
    result
}

/// The file name at the end of the release URL, e.g. `Brisk-Setup-0.2.0.exe`.
fn installer_name(url: &str) -> String {
    let name = url.rsplit('/').next().unwrap_or("");
    if !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) && name.ends_with(".exe") {
        name.to_string()
    } else {
        "Brisk-Setup.exe".to_string()
    }
}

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

/// Today's local date, `YYYY-MM-DD`.
fn local_today() -> String {
    // SAFETY: GetLocalTime only fills in the returned struct.
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay)
}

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

    #[test]
    fn installer_name_comes_from_the_url_when_plain() {
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Setup-0.2.0.exe"), "Brisk-Setup-0.2.0.exe");
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/..%5Cx.exe"), "Brisk-Setup.exe");
        assert_eq!(installer_name("https://github.com/jpviola/Brisk/releases/download/v0.2.0/a.bat"), "Brisk-Setup.exe");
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
