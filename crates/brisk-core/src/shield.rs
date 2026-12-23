//! Shield: ad and tracker blocking with Brave's adblock engine and the EasyList lists.

use std::collections::HashSet;

use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use adblock::Engine;
use serde::{Deserialize, Serialize};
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

/// The process message a web page's renderer sends when its script context is created.
pub const PAGE_MESSAGE: &str = "brisk-shield-page";
/// The process message carrying a page's class and id names.
pub const IDS_MESSAGE: &str = "brisk-shield-ids";
/// Browser to renderer: start the class and id watcher in this frame.
pub const RUN_MESSAGE: &str = "brisk-shield-run";
/// Most class names, and most ids, taken from one call.
pub const MAX_CLASS_IDS: usize = 2000;
/// Longer names are dropped.
pub const MAX_NAME_CHARS: usize = 200;
/// Calls a page may make before the rest are ignored.
pub const MAX_ID_CALLS: u32 = 50;

fn names(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    for n in s.split_ascii_whitespace() {
        if out.len() == MAX_CLASS_IDS {
            break;
        }
        let ok = n.len() <= MAX_NAME_CHARS && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
        if ok && seen.insert(n) {
            out.push(n.to_string());
        }
    }
    out
}

/// Class and id names from a page (space-separated), keeping only plain names
/// (`[A-Za-z0-9_-]`, at most `MAX_NAME_CHARS`), without repeats, at most `MAX_CLASS_IDS` each.
pub fn parse_class_ids(classes: &str, ids: &str) -> (Vec<String>, Vec<String>) {
    (names(classes), names(ids))
}

/// Whether `selector` stays inside its own `selector{display:none!important}` rule: no
/// braces, `;`, `@` or comment outside quotes, no control character, a backslash only as an
/// escape of the next character, quotes closed and `()` / `[]` balanced outside them.
/// Anything else could add CSS of its own or swallow the rules after it.
pub fn safe_selector(selector: &str) -> bool {
    let (mut quote, mut parens, mut brackets) = (None::<char>, 0i32, 0i32);
    let mut prev = '\0';
    let mut chars = selector.chars();
    while let Some(ch) = chars.next() {
        if ch.is_control() {
            return false;
        }
        if ch == '\\' {
            // An escape stands for one literal character; a trailing one would escape the
            // `{` Brisk appends.
            match chars.next() {
                Some(next) if !next.is_control() => {
                    prev = next;
                    continue;
                }
                _ => return false,
            }
        }
        match quote {
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '{' | '}' | ';' | '@' => return false,
                '*' if prev == '/' => return false,
                '(' => parens += 1,
                ')' => parens -= 1,
                '[' => brackets += 1,
                ']' => brackets -= 1,
                _ => {}
            },
        }
        if parens < 0 || brackets < 0 {
            return false;
        }
        prev = ch;
    }
    quote.is_none() && parens == 0 && brackets == 0 && !selector.trim().is_empty()
}

/// JS that adds one `<style data-brisk-shield>` hiding `selectors`, one rule each, leaving
/// out any selector that isn't `safe_selector`. `None` when there is nothing to hide.
pub fn hide_style_script(selectors: &[String]) -> Option<String> {
    let css: String = selectors.iter().filter(|s| safe_selector(s)).map(|s| format!("{s}{{display:none!important}}\n")).collect();
    if css.is_empty() {
        return None;
    }
    let css = serde_json::to_string(&css).ok()?;
    Some(format!(
        "(function(css){{var add=function(){{var s=document.createElement('style');\
s.setAttribute('data-brisk-shield','');s.textContent=css;document.documentElement.appendChild(s);}};\
if(document.documentElement){{add();}}else{{document.addEventListener('readystatechange',add,{{once:true}});}}}})({css});"
    ))
}

/// A function expression the renderer calls with Brisk's capped native function: it reports
/// the page's class and id names (now, at DOMContentLoaded and after DOM changes, 300 ms
/// apart), each name once, so generic hiding rules can be matched. The native function is
/// never stored on `window`, so pages can neither call it nor see it.
pub const OBSERVER_SCRIPT: &str = r#"(function (send) {
  "use strict";
  var seenC = new Set(), seenI = new Set(), timer = null;
  var scan = function () {
    var c = [], i = [], els = document.querySelectorAll("[class],[id]");
    for (var k = 0; k < els.length; k++) {
      var e = els[k];
      if (e.id && !seenI.has(e.id)) { seenI.add(e.id); i.push(e.id); }
      var cl = e.classList;
      for (var j = 0; cl && j < cl.length; j++) {
        if (!seenC.has(cl[j])) { seenC.add(cl[j]); c.push(cl[j]); }
      }
    }
    if (c.length || i.length) send(c.join(" "), i.join(" "));
  };
  var later = function () {
    if (timer) return;
    timer = setTimeout(function () { timer = null; scan(); }, 300);
  };
  var watch = function () {
    scan();
    new MutationObserver(later).observe(document.documentElement,
      { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "id"] });
  };
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", watch, { once: true });
  } else {
    watch();
  }
})"#;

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

/// SHA-256 of `bytes`, as lowercase hex.
pub fn fingerprint(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// What the sealed family settings vouch for: the downloads Brisk accepted and the saved
/// engine. Files in the data folder that don't match are ignored, so editing them can't
/// weaken Shield.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ShieldTrust {
    /// (list file name, fingerprint of the accepted download)
    pub lists: Vec<(String, String)>,
    /// (cache key of the lists the engine was built from, fingerprint of engine.dat)
    pub cache: Option<(String, String)>,
}

impl ShieldTrust {
    /// The saved download of `file`, only when it is the one Brisk accepted.
    pub fn trusted<'a>(&self, file: &str, saved: Option<&'a str>) -> Option<&'a str> {
        let saved = saved?;
        let print = fingerprint(saved.as_bytes());
        self.lists.iter().any(|(f, p)| f == file && *p == print).then_some(saved)
    }

    /// Records an accepted download of `file`, replacing the previous one.
    pub fn record(&mut self, file: &str, print: String) {
        self.lists.retain(|(f, _)| f != file);
        self.lists.push((file.to_string(), print));
    }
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
pub fn load_cached(cache: Option<&[u8]>, trusted: Option<&(String, String)>, lists: &[&str]) -> (ShieldEngine, bool) {
    if let (Some(bytes), Some((key, print))) = (cache, trusted) {
        if *key == cache_key(lists) && *print == fingerprint(bytes) {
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
        let good = engine().serialize();
        let trusted = (key.clone(), fingerprint(&good));
        let (e, rewrite) = load_cached(Some(b"junk"), Some(&trusted), &[RULES]);
        assert!(rewrite);
        assert!(e.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
        let (_, rewrite) = load_cached(Some(&good), Some(&("old-key".to_string(), fingerprint(&good))), &[RULES]);
        assert!(rewrite);
        let (_, rewrite) = load_cached(Some(&good), None, &[RULES]);
        assert!(rewrite, "an engine the settings don't vouch for");
        let (e, rewrite) = load_cached(Some(&good), Some(&trusted), &[RULES]);
        assert!(!rewrite);
        assert!(e.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn swapped_cache_with_the_right_key_is_not_loaded() {
        let good = engine().serialize();
        let trusted = (cache_key(&[RULES]), fingerprint(&good));
        let empty = ShieldEngine::from_lists(&[""]).serialize();
        let (e, rewrite) = load_cached(Some(&empty), Some(&trusted), &[RULES]);
        assert!(rewrite);
        assert!(e.blocks("https://ads.example/x.js", "https://news.example/", RequestKind::Script));
    }

    #[test]
    fn edited_download_is_not_trusted() {
        let accepted = list(9, 10);
        let mut trust = ShieldTrust::default();
        trust.record("easylist.txt", fingerprint(accepted.as_bytes()));
        assert_eq!(trust.trusted("easylist.txt", Some(&accepted)), Some(accepted.as_str()));
        let edited = format!("{accepted}@@*\n");
        assert_eq!(trust.trusted("easylist.txt", Some(&edited)), None);
        assert_eq!(trust.trusted("easyprivacy.txt", Some(&accepted)), None);
        assert_eq!(trust.trusted("easylist.txt", None), None);
        trust.record("easylist.txt", fingerprint(edited.as_bytes()));
        assert_eq!(trust.lists.len(), 1, "a new download replaces the old fingerprint");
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

    #[test]
    fn class_id_input_is_capped() {
        let many: Vec<String> = (0..5000).map(|i| format!("c{i}")).collect();
        let (classes, _) = parse_class_ids(&many.join(" "), "");
        assert_eq!(classes.len(), MAX_CLASS_IDS);
        let long = "x".repeat(MAX_NAME_CHARS + 100);
        let (classes, ids) = parse_class_ids(&format!("ok {long} a\"b <x> a b a"), "main main side_bar-2");
        assert_eq!(classes, vec!["ok".to_string(), "a".into(), "b".into()]);
        assert_eq!(ids, vec!["main".to_string(), "side_bar-2".into()]);
        let (c, i) = parse_class_ids("", "");
        assert!(c.is_empty() && i.is_empty());
    }

    #[test]
    fn hide_style_script_escapes() {
        let script = hide_style_script(&[".ad".into(), "div[title=\"x</style>\"]".into()]).expect("a script");
        assert!(script.contains("data-brisk-shield"));
        let start = script.rfind("})(").expect("argument start") + 3;
        let end = script.rfind(");").expect("argument end");
        let css: String = serde_json::from_str(&script[start..end]).expect("a JSON string");
        assert!(css.contains(".ad{display:none!important}"));
        assert!(css.contains("div[title=\"x</style>\"]{display:none!important}"));
    }

    #[test]
    fn no_selectors_no_script() {
        assert_eq!(hide_style_script(&[]), None);
    }

    #[test]
    fn observer_gets_the_function_as_an_argument_only() {
        assert!(OBSERVER_SCRIPT.starts_with("(function (send) {"));
        assert!(OBSERVER_SCRIPT.trim_end().ends_with("})"), "an expression the renderer calls");
        assert!(!OBSERVER_SCRIPT.contains("window"));
        assert!(!OBSERVER_SCRIPT.contains("__brisk"));
        assert!(OBSERVER_SCRIPT.contains("\"use strict\";"), "no .caller / .arguments path back to the function");
        assert_ne!(RUN_MESSAGE, PAGE_MESSAGE);
        assert_ne!(RUN_MESSAGE, IDS_MESSAGE);
    }

    #[test]
    #[ignore]
    fn shield_check_under_50us() {
        use crate::family::matcher::{DomainSet, Filter};
        let lists = [
            include_str!("../../brisk/assets/lists/shield/easylist.txt"),
            include_str!("../../brisk/assets/lists/shield/easyprivacy.txt"),
            include_str!("../../brisk/assets/lists/shield/easylist-spanish.txt"),
        ];
        let engine = ShieldEngine::from_lists(&lists);
        let text: String = (0..500_000).map(|i| format!("site{i}.adult{}.example\n", i % 100)).collect();
        let filter = Filter { blocklist: DomainSet::parse(&text), ..Filter::default() };
        let page = "https://elpais.com/espana/";
        let urls: Vec<(String, RequestKind)> = (0..10_000)
            .map(|i| match i % 3 {
                0 => (format!("https://securepubads.g.doubleclick.net/tag/js/gpt.js?v={i}"), RequestKind::Script),
                1 => (format!("https://www.google-analytics.com/collect?v=1&cid={i}"), RequestKind::Ping),
                _ => (format!("https://static.elpais.com/dist/img/photo{i}.jpg"), RequestKind::Image),
            })
            .collect();
        let start = std::time::Instant::now();
        let mut blocked = 0;
        for (u, kind) in &urls {
            let family = filter.check(u, false, 0);
            if matches!(family, crate::family::matcher::Verdict::Allow) && engine.blocks(u, page, *kind) {
                blocked += 1;
            }
        }
        let avg = start.elapsed().as_secs_f64() * 1e6 / urls.len() as f64;
        println!("average family + Shield check: {avg:.2} us ({blocked} of {} blocked)", urls.len());
        assert!(blocked >= 6_000, "ads and trackers blocked: {blocked}");
        assert!(avg < 50.0, "average {avg} us");
    }

    #[test]
    fn selectors_that_could_leave_their_rule_are_dropped() {
        let hostile = [
            "div}body{display:none",
            "div;x",
            "@import url(x)",
            ".a/*",
            "p\\",
            "div:not(.x",
            "a[title=x",
            "a[title=\"x]",
            "div)",
            "a\nb",
        ];
        for s in hostile {
            assert!(!safe_selector(s), "{s:?}");
        }
        for s in [".ad", "#top > .banner", "a[href*=\"(ads)\"]", "div:not([class*=\"x]\"])", "a[title='{x}']", ".\\!min-h-\\[250px\\]", "a[title=\"\\\"\"]"] {
            assert!(safe_selector(s), "{s:?}");
        }
        let script = hide_style_script(&["div}body{x:y".into(), ".ok".into()]).expect("a script");
        assert!(script.contains(".ok{display:none!important}"));
        assert!(!script.contains("body{"));
        assert_eq!(hide_style_script(&["div}body{x:y".into()]), None);
    }
}
