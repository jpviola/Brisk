//! Shield at run time: the shared ad-blocking engine and the parent's settings, read by the
//! request check (IO thread), the pop-up check and the tabs' menu state.

use brisk_core::shield::{ads_allowed_on, cache_key, choose_list, load_cached, ShieldEngine};
pub use brisk_core::shield::RequestKind;
pub use brisk_core::tabs::ShieldTab;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

/// (file name in the data folder's shield folder, download address, snapshot built into Brisk)
pub const SHIELD_LISTS: [(&str, &str, &str); 3] = [
    ("easylist.txt", "https://easylist.to/easylist/easylist.txt", include_str!("../assets/lists/shield/easylist.txt")),
    ("easyprivacy.txt", "https://easylist.to/easylist/easyprivacy.txt", include_str!("../assets/lists/shield/easyprivacy.txt")),
    (
        "easylist-spanish.txt",
        "https://easylist-downloads.adblockplus.org/easylistspanish.txt",
        include_str!("../assets/lists/shield/easylist-spanish.txt"),
    ),
];
const DIR: &str = "shield";
const CACHE: &str = "engine.dat";
const KEY: &str = "engine.key";

/// The engine once loaded; requests pass until then.
static ENGINE: OnceLock<ShieldEngine> = OnceLock::new();
/// (Shield on, sites where ads are allowed), from the family settings.
static SETTINGS: RwLock<(bool, Vec<String>)> = RwLock::new((true, Vec::new()));

fn web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

fn host(url: &str) -> Option<String> {
    url::Url::parse(url).ok()?.host_str().map(str::to_string)
}

/// Shield's state for a page with these settings.
pub fn state_for(url: &str, on: bool, allowed: &[String]) -> ShieldTab {
    if !web(url) {
        return ShieldTab::None;
    }
    if !on {
        return ShieldTab::Off;
    }
    if host(url).is_some_and(|h| ads_allowed_on(&h, allowed)) {
        ShieldTab::Allowed
    } else {
        ShieldTab::On
    }
}

/// Whether Shield checks a request for `url` made by the page `page_url`: both must be web
/// addresses (http, https, ws, wss for the request), Shield on and the page's site not allowed.
pub fn applies(url: &str, page_url: &str, on: bool, allowed: &[String]) -> bool {
    let request_ok = web(url) || url.starts_with("wss://") || url.starts_with("ws://");
    request_ok && state_for(page_url, on, allowed) == ShieldTab::On
}

/// Builds the engine from the snapshots (or newer accepted downloads in the data folder),
/// reusing the saved engine when it was built from the same lists. True = cache hit.
pub fn load_engine(data_dir: &Path) -> (ShieldEngine, bool) {
    let dir = data_dir.join(DIR);
    let downloads: Vec<Option<String>> = SHIELD_LISTS.iter().map(|(file, _, _)| std::fs::read_to_string(dir.join(file)).ok()).collect();
    let lists: Vec<&str> = SHIELD_LISTS.iter().zip(&downloads).map(|((_, _, snap), dl)| choose_list(snap, dl.as_deref())).collect();
    let cache = std::fs::read(dir.join(CACHE)).ok();
    let key = std::fs::read_to_string(dir.join(KEY)).ok();
    let (engine, rewrite) = load_cached(cache.as_deref(), key.as_deref(), &lists);
    if rewrite {
        if let Err(e) = save_cache(&dir, &engine.serialize(), &cache_key(&lists)) {
            crate::log(&format!("shield: could not save the engine cache: {e}"));
        }
    }
    (engine, !rewrite)
}

fn save_cache(dir: &Path, bytes: &[u8], key: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    // The key goes last: a crash in between leaves a key that doesn't match, so the
    // engine is rebuilt rather than loaded from half a file.
    let _ = std::fs::remove_file(dir.join(KEY));
    let tmp = dir.join("engine.dat.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, dir.join(CACHE))?;
    std::fs::write(dir.join(KEY), key)
}

/// Loads the engine on a background thread. Call once at startup.
pub fn start(data_dir: &Path) {
    let dir = data_dir.to_path_buf();
    let spawned = std::thread::Builder::new().name("shield-load".into()).spawn(move || {
        let t = std::time::Instant::now();
        let (engine, hit) = load_engine(&dir);
        let _ = ENGINE.set(engine);
        crate::log(&format!("shield ready in {} ms (cache: {})", t.elapsed().as_millis(), if hit { "hit" } else { "rebuilt" }));
    });
    if let Err(e) = spawned {
        crate::log(&format!("shield: could not start loading: {e}"));
    }
}

/// The parent's Shield settings; called by the family runtime at start and after changes.
pub fn set_settings(on: bool, allowed: Vec<String>) {
    *SETTINGS.write().unwrap_or_else(|e| e.into_inner()) = (on, allowed);
}

fn with_settings<T>(f: impl FnOnce(bool, &[String]) -> T) -> T {
    let s = SETTINGS.read().unwrap_or_else(|e| e.into_inner());
    f(s.0, &s.1)
}

/// Whether to cancel a subresource request made by the page `page_url`.
pub fn should_block(url: &str, page_url: &str, kind: RequestKind) -> bool {
    let Some(engine) = ENGINE.get() else { return false };
    with_settings(|on, allowed| applies(url, page_url, on, allowed)) && engine.blocks(url, page_url, kind)
}

/// Whether to drop a click-opened pop-up to `url` from the page `opener_url`.
pub fn blocks_popup(url: &str, opener_url: &str) -> bool {
    let Some(engine) = ENGINE.get() else { return false };
    with_settings(|on, allowed| applies(url, opener_url, on, allowed)) && engine.blocks_popup(url, opener_url)
}

/// Shield's state for a tab showing `url`.
pub fn tab_state(url: &str) -> ShieldTab {
    with_settings(|on, allowed| state_for(url, on, allowed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("brisk-shield-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn state_for_pages() {
        let allowed = vec!["elpais.com".to_string()];
        assert_eq!(state_for("brisk://newtab/", true, &allowed), ShieldTab::None);
        assert_eq!(state_for("file:///C:/a.pdf", true, &allowed), ShieldTab::None);
        assert_eq!(state_for("https://news.example/", false, &allowed), ShieldTab::Off);
        assert_eq!(state_for("https://www.elpais.com/a", true, &allowed), ShieldTab::Allowed);
        assert_eq!(state_for("https://news.example/", true, &allowed), ShieldTab::On);
    }

    #[test]
    fn checks_skip_brisk_pages_and_allowed_sites() {
        let allowed = vec!["elpais.com".to_string()];
        assert!(applies("https://ads.example/x.js", "https://news.example/", true, &allowed));
        assert!(!applies("https://ads.example/x.js", "https://www.elpais.com/", true, &allowed));
        assert!(!applies("https://ads.example/x.js", "https://news.example/", false, &allowed));
        assert!(!applies("https://ads.example/x.js", "brisk://newtab/", true, &allowed));
        assert!(!applies("brisk://topbar/x.js", "https://news.example/", true, &allowed));
        assert!(!applies("data:image/png;base64,AAAA", "https://news.example/", true, &allowed));
    }

    #[test]
    fn engine_cache_is_written_then_reused() {
        let dir = temp_dir("cache");
        let (engine, hit) = load_engine(&dir);
        assert!(!hit);
        assert!(dir.join("shield/engine.dat").exists() && dir.join("shield/engine.key").exists());
        assert!(engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        let (again, hit) = load_engine(&dir);
        assert!(hit);
        assert!(again.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn emptied_list_file_uses_the_snapshot() {
        let dir = temp_dir("empty");
        std::fs::create_dir_all(dir.join("shield")).unwrap();
        std::fs::write(dir.join("shield/easylist.txt"), "! Version: 999999999999\n").unwrap();
        let (engine, _) = load_engine(&dir);
        assert!(engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
