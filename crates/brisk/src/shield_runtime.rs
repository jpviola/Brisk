//! Shield at run time: the shared ad-blocking engine and the parent's settings, read by the
//! request check (IO thread), the pop-up check and the tabs' menu state.

use brisk_core::family::blocklist::update_due;
use brisk_core::shield::{
    accept_download, ads_allowed_on, cache_key, choose_list, fingerprint, hide_style_script, load_cached, parse_class_ids, ShieldEngine, IDS_MESSAGE,
    PAGE_MESSAGE, RUN_MESSAGE,
};
use cef::*;
pub use brisk_core::shield::{RequestKind, ShieldTrust};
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
/// Written by earlier builds; the key now lives in the sealed settings.
const OLD_KEY: &str = "engine.key";
/// When the lists were last updated, in decimal milliseconds since 1970.
const UPDATED: &str = "updated.txt";
const DOWNLOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
const DOWNLOAD_CAP: u64 = 10 * 1024 * 1024;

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

/// The list each engine is built from: the snapshot, or a newer download that the sealed
/// settings vouch for.
fn chosen_lists(dir: &Path, trust: &ShieldTrust) -> Vec<String> {
    SHIELD_LISTS
        .iter()
        .map(|(file, _, snap)| {
            let saved = std::fs::read_to_string(dir.join(file)).ok();
            choose_list(snap, trust.trusted(file, saved.as_deref())).to_string()
        })
        .collect()
}

/// Builds the engine from the chosen lists, reusing the saved engine only when the sealed
/// settings vouch for it. Returns the new cache entry for the settings when it rebuilt.
pub fn load_engine(data_dir: &Path, trust: &ShieldTrust) -> (ShieldEngine, Option<(String, String)>) {
    let dir = data_dir.join(DIR);
    let owned = chosen_lists(&dir, trust);
    let lists: Vec<&str> = owned.iter().map(String::as_str).collect();
    let cache = std::fs::read(dir.join(CACHE)).ok();
    let (engine, rewrite) = load_cached(cache.as_deref(), trust.cache.as_ref(), &lists);
    if !rewrite {
        return (engine, None);
    }
    let bytes = engine.serialize();
    if let Err(e) = save_cache(&dir, &bytes) {
        crate::log(&format!("shield: could not save the engine cache: {e}"));
        return (engine, None);
    }
    (engine, Some((cache_key(&lists), fingerprint(&bytes))))
}

fn save_cache(dir: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let _ = std::fs::remove_file(dir.join(OLD_KEY));
    let tmp = dir.join("engine.dat.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, dir.join(CACHE))
}

/// Loads the engine on a background thread. Call once at startup. `on_rebuilt` gets the
/// cache entry to seal into the settings when the engine was rebuilt and saved.
pub fn start(data_dir: &Path, trust: ShieldTrust, on_rebuilt: impl FnOnce((String, String)) + Send + 'static) {
    let dir = data_dir.to_path_buf();
    let spawned = std::thread::Builder::new().name("shield-load".into()).spawn(move || {
        let t = std::time::Instant::now();
        let (engine, rebuilt) = load_engine(&dir, &trust);
        let _ = ENGINE.set(engine);
        crate::log(&format!("shield ready in {} ms (cache: {})", t.elapsed().as_millis(), if rebuilt.is_none() { "hit" } else { "rebuilt" }));
        if let Some(entry) = rebuilt {
            on_rebuilt(entry);
        }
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

/// What a frame whose script context was just created gets.
#[derive(Debug, PartialEq)]
pub struct PageScript {
    /// The script hiding the site's rules, if it has any.
    pub hide: Option<String>,
    /// Start the renderer's class and id watcher (off when the page turns generic hiding off).
    pub watch: bool,
}

/// `top_url` is the tab's page, which decides whether Shield applies at all; the frame's own
/// address picks the rules.
pub fn page_script(engine: &ShieldEngine, top_url: &str, frame_url: &str, on: bool, allowed: &[String]) -> Option<PageScript> {
    if state_for(top_url, on, allowed) != ShieldTab::On || !web(frame_url) {
        return None;
    }
    let css = engine.page_css(frame_url);
    let page = PageScript { hide: hide_style_script(&css.hide), watch: !css.generichide };
    (page.hide.is_some() || page.watch).then_some(page)
}

/// The script hiding the generic rules that match the class and id names a frame reported.
pub fn ids_script(
    engine: &ShieldEngine,
    top_url: &str,
    frame_url: &str,
    classes: &str,
    ids: &str,
    on: bool,
    allowed: &[String],
) -> Option<String> {
    if state_for(top_url, on, allowed) != ShieldTab::On || !web(frame_url) {
        return None;
    }
    let css = engine.page_css(frame_url);
    if css.generichide {
        return None;
    }
    let (classes, ids) = parse_class_ids(classes, ids);
    hide_style_script(&engine.class_id_selectors(&classes, &ids, &css.exceptions))
}

/// Handles Shield's two messages from a renderer; false for any other message. The script
/// only ever runs in the frame that sent the message.
pub fn handle_message(browser: Option<&mut Browser>, frame: Option<&mut Frame>, message: Option<&mut ProcessMessage>) -> bool {
    let Some(message) = message else { return false };
    let name = CefString::from(&message.name()).to_string();
    if name != PAGE_MESSAGE && name != IDS_MESSAGE {
        return false;
    }
    let (Some(engine), Some(frame)) = (ENGINE.get(), frame) else { return true };
    let top = crate::handlers::resource::page_url_of(browser);
    let frame_url = CefString::from(&frame.url()).to_string();
    let js = if name == PAGE_MESSAGE {
        let Some(page) = with_settings(|on, allowed| page_script(engine, &top, &frame_url, on, allowed)) else { return true };
        if page.watch {
            let mut run = process_message_create(Some(&CefString::from(RUN_MESSAGE)));
            if let Some(run) = run.as_mut() {
                frame.send_process_message(ProcessId::RENDERER, Some(run));
            }
        }
        page.hide
    } else {
        let args = message.argument_list();
        let arg = |i| args.as_ref().map(|a| CefString::from(&a.string(i)).to_string()).unwrap_or_default();
        let (classes, ids) = (arg(0), arg(1));
        with_settings(|on, allowed| ids_script(engine, &top, &frame_url, &classes, &ids, on, allowed))
    };
    if let Some(js) = js {
        frame.execute_java_script(Some(&CefString::from(js.as_str())), Some(&CefString::from(frame_url.as_str())), 0);
    }
    true
}

/// Shield's state for a tab showing `url`.
pub fn tab_state(url: &str) -> ShieldTab {
    with_settings(|on, allowed| state_for(url, on, allowed))
}

/// True when the lists were never updated (or the date can't be read) or were updated a
/// week or more ago.
fn update_due_at(data_dir: &Path, now_ms: u64) -> bool {
    let last = std::fs::read_to_string(data_dir.join(DIR).join(UPDATED)).ok().and_then(|s| s.trim().parse().ok());
    update_due(last, now_ms)
}

/// Writes a downloaded list to the shield folder when it has at least half the current
/// list's rules; true if it was written.
fn apply_download(data_dir: &Path, name: &str, current: &str, new: &str) -> bool {
    if !accept_download(current, new) {
        return false;
    }
    let dir = data_dir.join(DIR);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        crate::log(&format!("shield: can't create {}: {e}", dir.display()));
        return false;
    }
    crate::family_runtime::write_atomic(&dir.join(name), new.as_bytes());
    true
}

/// Weekly: downloads the three lists and keeps each one that passes the size check. They
/// apply at the next start. A pass where every download failed or was rejected is tried
/// again at the next check. Returns (file, fingerprint) of each list written, for the caller
/// to seal into the settings.
pub fn update_if_due(data_dir: &Path, now_ms: u64, trust: &ShieldTrust) -> Vec<(String, String)> {
    let mut written = Vec::new();
    if !update_due_at(data_dir, now_ms) {
        return written;
    }
    let dir = data_dir.join(DIR);
    let (mut accepted, mut unchanged) = (0, 0);
    for (file, url, snapshot) in SHIELD_LISTS {
        let saved = std::fs::read_to_string(dir.join(file)).ok();
        let current = choose_list(snapshot, trust.trusted(file, saved.as_deref()));
        let text = match crate::net::agent(DOWNLOAD_TIMEOUT).get(url).call().and_then(|mut r| r.body_mut().with_config().limit(DOWNLOAD_CAP).read_to_string()) {
            Ok(text) => text,
            Err(e) => {
                crate::log(&format!("shield: {file} download failed: {e}"));
                continue;
            }
        };
        if text == current {
            unchanged += 1;
        } else if apply_download(data_dir, file, current, &text) {
            accepted += 1;
            written.push((file.to_string(), fingerprint(text.as_bytes())));
            crate::log(&format!("shield: {file} updated; applies at the next start"));
        } else {
            crate::log(&format!("shield: {file} download rejected ({} rules)", brisk_core::shield::rule_count(&text)));
        }
    }
    if accepted > 0 || unchanged == SHIELD_LISTS.len() {
        match std::fs::create_dir_all(&dir) {
            Ok(()) => crate::family_runtime::write_atomic(&dir.join(UPDATED), now_ms.to_string().as_bytes()),
            Err(e) => crate::log(&format!("shield: can't create {}: {e}", dir.display())),
        }
    }
    written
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
        let mut trust = ShieldTrust::default();
        let (engine, rebuilt) = load_engine(&dir, &trust);
        let cache = rebuilt.expect("built and saved");
        assert!(dir.join("shield/engine.dat").exists());
        assert!(!dir.join("shield/engine.key").exists(), "the key lives in the sealed settings");
        assert!(engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        trust.cache = Some(cache);
        let (again, rebuilt) = load_engine(&dir, &trust);
        assert!(rebuilt.is_none(), "loaded from the cache");
        assert!(again.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        let (_, rebuilt) = load_engine(&dir, &ShieldTrust::default());
        assert!(rebuilt.is_some(), "settings that don't vouch for the cache rebuild it");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn edited_download_with_global_exception_falls_back() {
        let dir = temp_dir("edited");
        std::fs::create_dir_all(dir.join("shield")).unwrap();
        let snapshot = SHIELD_LISTS[0].2;
        let version = brisk_core::shield::list_version(snapshot).unwrap();
        let edited = format!("{}\n@@||0019x.com^\n", snapshot.replace(&version.to_string(), "999999999999"));
        std::fs::write(dir.join("shield/easylist.txt"), &edited).unwrap();
        let (engine, _) = load_engine(&dir, &ShieldTrust::default());
        assert!(engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script), "the edit is ignored");
        let mut trust = ShieldTrust::default();
        trust.record("easylist.txt", brisk_core::shield::fingerprint(edited.as_bytes()));
        let (engine, _) = load_engine(&dir, &trust);
        assert!(!engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script), "an accepted download is used");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn emptied_list_file_uses_the_snapshot() {
        let dir = temp_dir("empty");
        std::fs::create_dir_all(dir.join("shield")).unwrap();
        std::fs::write(dir.join("shield/easylist.txt"), "! Version: 999999999999\n").unwrap();
        let (engine, _) = load_engine(&dir, &ShieldTrust::default());
        assert!(engine.blocks("https://0019x.com/a.js", "https://news.example/", RequestKind::Script));
        let _ = std::fs::remove_dir_all(&dir);
    }

    const RULES: &str = "news.example##.ad-slot\n##.ad-banner\n@@||quiet.example^$generichide\n";

    #[test]
    fn page_script_hides_site_rules_and_watches_names() {
        let e = ShieldEngine::from_lists(&[RULES]);
        let page = page_script(&e, "https://news.example/", "https://news.example/a", true, &[]).expect("a script");
        assert!(page.hide.expect("site rules").contains(".ad-slot{display:none!important}"));
        assert!(page.watch);
        let page = page_script(&e, "https://other.example/", "https://other.example/", true, &[]).expect("generic watch");
        assert_eq!(page, PageScript { hide: None, watch: true });
    }

    #[test]
    fn page_script_skips_generic_watch_with_generichide() {
        let e = ShieldEngine::from_lists(&[RULES]);
        assert_eq!(page_script(&e, "https://quiet.example/", "https://quiet.example/", true, &[]), None);
    }

    #[test]
    fn nothing_for_allowed_sites_off_or_brisk_pages() {
        let e = ShieldEngine::from_lists(&[RULES]);
        let allowed = vec!["news.example".to_string()];
        assert_eq!(page_script(&e, "https://news.example/", "https://news.example/", true, &allowed), None);
        assert_eq!(page_script(&e, "https://news.example/", "https://news.example/", false, &[]), None);
        assert_eq!(page_script(&e, "brisk://newtab/", "https://news.example/", true, &[]), None);
        assert_eq!(ids_script(&e, "https://other.example/", "https://other.example/", "ad-banner", "", false, &[]), None);
    }

    #[test]
    fn ids_script_hides_generic_matches_only() {
        let e = ShieldEngine::from_lists(&[RULES]);
        let js = ids_script(&e, "https://other.example/", "https://other.example/", "story ad-banner", "", true, &[]).expect("a script");
        assert!(js.contains(".ad-banner{display:none!important}"));
        assert!(!js.contains("story"));
        assert_eq!(ids_script(&e, "https://other.example/", "https://other.example/", "story", "", true, &[]), None);
    }

    fn rules(n: usize) -> String {
        (0..n).map(|i| format!("||ads{i}.example^\n")).collect()
    }

    #[test]
    fn rejected_download_keeps_the_file() {
        let d = temp_dir("rejected");
        assert!(!apply_download(&d, "easylist.txt", &rules(10), &rules(1)));
        assert!(!d.join("shield").join("easylist.txt").exists());
    }

    #[test]
    fn accepted_download_is_written() {
        let d = temp_dir("accepted");
        assert!(apply_download(&d, "easylist.txt", &rules(10), &rules(8)));
        assert_eq!(std::fs::read_to_string(d.join("shield").join("easylist.txt")).unwrap(), rules(8));
    }

    #[test]
    fn update_due_weekly() {
        let d = temp_dir("due");
        let week = 7 * 86_400_000;
        assert!(update_due_at(&d, 1_000), "never updated");
        std::fs::create_dir_all(d.join("shield")).unwrap();
        std::fs::write(d.join("shield").join("updated.txt"), "1000").unwrap();
        assert!(!update_due_at(&d, 1_000 + week - 1));
        assert!(update_due_at(&d, 1_000 + week));
        std::fs::write(d.join("shield").join("updated.txt"), "junk").unwrap();
        assert!(update_due_at(&d, 1_000), "an unreadable date counts as never");
    }
}
