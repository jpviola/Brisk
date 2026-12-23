//! Shield: ad and tracker blocking with Brave's adblock engine and the EasyList lists.

use std::collections::HashSet;

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use sha2::{Digest, Sha256};

/// Changes whenever the engine crate or the way lists are built changes, so an old cache is
/// rebuilt instead of loaded.
pub const ENGINE_FORMAT: &str = "adblock-0.14/1";

/// What kind of resource a page asked for, in adblock's terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestKind {
    Script,
    Image,
    Stylesheet,
    SubFrame,
    Xhr,
    Media,
    Font,
    Ping,
    WebSocket,
    Other,
}

impl RequestKind {
    pub fn as_str(self) -> &'static str {
        match self {
            RequestKind::Script => "script",
            RequestKind::Image => "image",
            RequestKind::Stylesheet => "stylesheet",
            RequestKind::SubFrame => "sub_frame",
            RequestKind::Xhr => "xmlhttprequest",
            RequestKind::Media => "media",
            RequestKind::Font => "font",
            RequestKind::Ping => "ping",
            RequestKind::WebSocket => "websocket",
            RequestKind::Other => "other",
        }
    }
}

/// The hiding rules for one page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageCosmetics {
    /// Selectors to hide on this page, sorted.
    pub hide: Vec<String>,
    /// Generic selectors this page excepts; pass them to `class_id_selectors`.
    pub exceptions: HashSet<String>,
    /// True when the page turns generic hiding off (`$generichide`).
    pub generichide: bool,
}

/// The built engine. Safe to share between threads.
pub struct ShieldEngine {
    engine: Engine,
}

const _: fn() = || {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<ShieldEngine>();
};

impl ShieldEngine {
    pub fn from_lists(lists: &[&str]) -> ShieldEngine {
        let mut set = FilterSet::new(false);
        for list in lists {
            set.add_filter_list(list.to_string(), ParseOptions::default());
        }
        ShieldEngine { engine: Engine::new_with_filter_set(set) }
    }

    fn check(&self, url: &str, page_url: &str, kind: &str) -> bool {
        match Request::new(url, page_url, kind, "GET") {
            Ok(request) => self.engine.check_network_request(&request).should_block(),
            Err(_) => false,
        }
    }

    pub fn blocks(&self, url: &str, page_url: &str, kind: RequestKind) -> bool {
        self.check(url, page_url, kind.as_str())
    }

    pub fn blocks_popup(&self, url: &str, opener_url: &str) -> bool {
        self.check(url, opener_url, "popup")
    }

    pub fn page_css(&self, page_url: &str) -> PageCosmetics {
        let res = self.engine.url_cosmetic_resources(page_url);
        let mut hide: Vec<String> = res.hide_selectors.into_iter().collect();
        hide.sort();
        PageCosmetics { hide, exceptions: res.exceptions, generichide: res.generichide }
    }

    pub fn class_id_selectors(
        &self,
        classes: &[String],
        ids: &[String],
        exceptions: &HashSet<String>,
    ) -> Vec<String> {
        self.engine.hidden_class_id_selectors(classes, ids, exceptions)
    }

    pub fn serialize(&self) -> Vec<u8> {
        self.engine.serialize()
    }

    pub fn deserialize(bytes: &[u8]) -> Option<ShieldEngine> {
        let mut engine = Engine::default();
        engine.deserialize(bytes).ok()?;
        Some(ShieldEngine { engine })
    }
}

/// A site as stored in the ads-allowed list: normalised, without a leading `www.`.
pub fn ads_domain(s: &str) -> Option<String> {
    let d = crate::family::matcher::normalize_domain(s)?;
    match d.strip_prefix("www.") {
        Some(rest) if rest.contains('.') => Some(rest.to_string()),
        _ => Some(d),
    }
}

/// Whether `host` is an allowed site or a subdomain of one.
pub fn ads_allowed_on(host: &str, allowed: &[String]) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    allowed.iter().any(|d| host == *d || host.strip_suffix(d.as_str()).is_some_and(|p| p.ends_with('.')))
}

/// Rules in a list: non-empty lines that are not comments (`!`) or the `[Adblock ...]` header.
pub fn rule_count(list: &str) -> usize {
    list.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('!') && !l.starts_with('['))
        .count()
}

/// The number in a `! Version: <digits>` header line.
pub fn list_version(list: &str) -> Option<u64> {
    list.lines().take(50).find_map(|line| {
        let rest = line.trim().strip_prefix('!')?.trim_start();
        let (key, value) = rest.split_once(':')?;
        if key.trim().eq_ignore_ascii_case("version") {
            value.trim().parse().ok()
        } else {
            None
        }
    })
}

/// The downloaded list when it is newer than the snapshot and has at least half its rules;
/// otherwise the snapshot.
pub fn choose_list<'a>(snapshot: &'a str, downloaded: Option<&'a str>) -> &'a str {
    let Some(new) = downloaded else { return snapshot };
    let newer = match (list_version(new), list_version(snapshot)) {
        (Some(n), Some(s)) => n > s,
        (Some(_), None) => true,
        (None, _) => false,
    };
    if newer && accept_download(snapshot, new) {
        new
    } else {
        snapshot
    }
}

/// A download replaces the current list only with at least half its rules.
pub fn accept_download(current: &str, new: &str) -> bool {
    let n = rule_count(new);
    n > 0 && n * 2 >= rule_count(current)
}

/// Names the exact lists and engine format a cache was built from.
pub fn cache_key(lists: &[&str]) -> String {
    let mut hash = Sha256::new();
    hash.update(ENGINE_FORMAT.as_bytes());
    for list in lists {
        hash.update((list.len() as u64).to_le_bytes());
        hash.update(list.as_bytes());
    }
    hex::encode(hash.finalize())
}

/// Loads the cached engine when its key matches these lists; otherwise builds from the lists.
/// The flag says whether the cache should be written again.
pub fn load_cached(cache: Option<&[u8]>, key_file: Option<&str>, lists: &[&str]) -> (ShieldEngine, bool) {
    if let (Some(bytes), Some(key)) = (cache, key_file) {
        if key.trim() == cache_key(lists) {
            if let Some(engine) = ShieldEngine::deserialize(bytes) {
                return (engine, false);
            }
        }
    }
    (ShieldEngine::from_lists(lists), true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const RULES: &str = "||ads.example^
/ads/banner.js
||tracker.example^$third-party
@@||ads.example^$domain=friendly.example
||popads.example^$popup
news.example##.ad-slot
##.ad-banner
news.example#@#.ad-banner
";

    fn engine() -> ShieldEngine {
        ShieldEngine::from_lists(&[RULES])
    }

    fn exceptions_of(e: &ShieldEngine, url: &str) -> HashSet<String> {
        e.page_css(url).exceptions
    }

    fn list(version: u64, rules: usize) -> String {
        let mut s = format!("! Version: {version}\n");
        for i in 0..rules {
            s.push_str(&format!("||r{i}.example^\n"));
        }
        s
    }

    #[test]
    fn third_party_ad_script_is_blocked() {
        assert!(engine().blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn first_party_ad_path_is_blocked() {
        assert!(engine().blocks("https://news.example/ads/banner.js", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn tracker_pixel_is_blocked_only_third_party() {
        let e = engine();
        assert!(e.blocks("https://tracker.example/p.gif", "https://news.example/", RequestKind::Image));
        assert!(!e.blocks("https://tracker.example/p.gif", "https://tracker.example/", RequestKind::Image));
    }

    #[test]
    fn exception_rule_applies() {
        assert!(!engine().blocks("https://ads.example/x.js", "https://friendly.example/", RequestKind::Script));
    }

    #[test]
    fn popup_rule_only_for_popups() {
        let e = engine();
        assert!(e.blocks_popup("https://popads.example/", "https://news.example/"));
        assert!(!e.blocks("https://popads.example/", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn unparsable_url_is_not_blocked() {
        assert!(!engine().blocks("not a url", "https://news.example/", RequestKind::Other));
    }

    #[test]
    fn site_css_has_site_rules() {
        assert!(engine().page_css("https://news.example/a").hide.contains(&".ad-slot".to_string()));
    }

    #[test]
    fn generic_selectors_only_for_present_classes() {
        let e = engine();
        let other = exceptions_of(&e, "https://other.example/");
        assert_eq!(e.class_id_selectors(&["ad-banner".into()], &[], &other), vec![".ad-banner".to_string()]);
        let news = exceptions_of(&e, "https://news.example/");
        assert!(e.class_id_selectors(&["ad-banner".into()], &[], &news).is_empty());
        assert!(e.class_id_selectors(&["story".into()], &[], &other).is_empty());
    }

    #[test]
    fn rule_count_skips_comments() {
        assert_eq!(rule_count("[Adblock Plus 2.0]\n! Version: 1\n||a.example^\n\n##.x\n"), 2);
    }

    #[test]
    fn list_version_reads_header() {
        assert_eq!(list_version("! Version: 202612231200\n||a^"), Some(202612231200));
        assert_eq!(list_version("||a^\n"), None);
    }

    #[test]
    fn emptied_download_falls_back_to_snapshot() {
        let snap = list(5, 10);
        assert_eq!(choose_list(&snap, Some("")), snap.as_str());
        assert_eq!(choose_list(&snap, Some("! Version: 9\n||a.example^")), snap.as_str());
        let newer = list(9, 10);
        assert_eq!(choose_list(&snap, Some(&newer)), newer.as_str());
        let older = list(4, 20);
        assert_eq!(choose_list(&snap, Some(&older)), snap.as_str());
        assert_eq!(choose_list(&snap, None), snap.as_str());
    }

    #[test]
    fn accept_download_needs_half() {
        let cur = list(1, 10);
        assert!(accept_download(&cur, &list(2, 5)));
        assert!(!accept_download(&cur, &list(2, 4)));
        assert!(!accept_download(&cur, &list(2, 0)));
    }

    #[test]
    fn cached_engine_round_trips() {
        let bytes = engine().serialize();
        let back = ShieldEngine::deserialize(&bytes).expect("loads");
        assert!(back.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn corrupt_cache_is_rebuilt() {
        let key = cache_key(&[RULES]);
        let (e, rewrite) = load_cached(Some(b"junk"), Some(&key), &[RULES]);
        assert!(rewrite);
        assert!(e.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
        let good = engine().serialize();
        let (_, rewrite) = load_cached(Some(&good), Some("old-key"), &[RULES]);
        assert!(rewrite);
        let (e, rewrite) = load_cached(Some(&good), Some(&key), &[RULES]);
        assert!(!rewrite);
        assert!(e.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
    }

    const EASYLIST: &str = include_str!("../../brisk/assets/lists/shield/easylist.txt");
    const EASYPRIVACY: &str = include_str!("../../brisk/assets/lists/shield/easyprivacy.txt");
    const SPANISH: &str = include_str!("../../brisk/assets/lists/shield/easylist-spanish.txt");

    #[test]
    fn snapshot_lists_load() {
        assert!(rule_count(EASYLIST) > 1000);
        assert!(rule_count(EASYPRIVACY) > 1000);
        assert!(rule_count(SPANISH) > 100);
        let e = ShieldEngine::from_lists(&[EASYLIST, EASYPRIVACY, SPANISH]);
        let page = "https://news.example/";
        // EasyList: ||0019x.com^
        assert!(e.blocks("https://0019x.com/a.js", page, RequestKind::Script));
        // EasyPrivacy: ||1bliq.io^
        assert!(e.blocks("https://1bliq.io/t.gif", page, RequestKind::Image));
        // EasyList Spanish: ||adzonestatic.com^
        assert!(e.blocks("https://adzonestatic.com/b.js", page, RequestKind::Script));
    }

    #[test]
    fn ads_allowed_on_covers_subdomains() {
        let allowed = vec!["elpais.com".to_string()];
        assert!(ads_allowed_on("www.elpais.com", &allowed));
        assert!(ads_allowed_on("elpais.com", &allowed));
        assert!(!ads_allowed_on("notelpais.com", &allowed));
        assert!(!ads_allowed_on("elpais.com.evil.example", &allowed));
        assert!(!ads_allowed_on("elpais.com", &[]));
    }
}
