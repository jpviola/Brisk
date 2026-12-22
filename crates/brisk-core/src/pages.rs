//! Rules for brisk:// internal pages: which files they serve, which may use the
//! bridge, what each may send, and where web content may navigate.

use crate::protocol::UiMessage;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    TopBar,
    NewTab,
    Blocked,
    Family,
    Setup,
}

/// brisk:// host → (page, folder in ui/dist).
const PAGES: &[(&str, Page, &str)] = &[
    ("ui", Page::TopBar, "topbar"),
    ("newtab", Page::NewTab, "newtab"),
    ("blocked", Page::Blocked, "blocked"),
    ("family", Page::Family, "family"),
    ("setup", Page::Setup, "setup"),
];

fn brisk_host(url: &str) -> Option<(Url, &'static (&'static str, Page, &'static str))> {
    let parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "brisk" {
        return None;
    }
    let host = parsed.host_str()?.to_string();
    let entry = PAGES.iter().find(|(h, _, _)| *h == host)?;
    Some((parsed, entry))
}

/// The internal page a frame shows, if it may use the bridge.
pub fn bridge_page(url: &str) -> Option<Page> {
    brisk_host(url).map(|(_, (_, page, _))| *page)
}

/// Whether `page` may send `msg`.
pub fn message_allowed(page: Page, msg: &UiMessage) -> bool {
    match page {
        Page::TopBar => true,
        Page::NewTab => matches!(msg, UiMessage::NewtabReady | UiMessage::Navigate { .. }),
        // Family messages arrive in Task 13; until then these pages may send nothing.
        Page::Blocked | Page::Family | Page::Setup => false,
    }
}

/// The file inside ui/dist for a brisk:// URL, and its MIME type.
pub fn asset_path(url: &str) -> Option<(String, &'static str)> {
    let (parsed, (_, _, folder)) = brisk_host(url)?;
    let path = parsed.path();
    if path == "/" || path.is_empty() {
        return Some((format!("{folder}/index.html"), "text/html"));
    }
    let file = path.strip_prefix("/assets/")?;
    let safe = !file.is_empty()
        && !file.starts_with('.')
        && file.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !safe {
        return None;
    }
    let mime = match file.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => return None,
    };
    Some((format!("assets/{file}"), mime))
}

/// Whether a content (tab) browser may navigate to `to_url`.
pub fn content_navigation_allowed(to_url: &str, app_initiated: bool, debug_build: bool) -> bool {
    let lower = to_url.trim().to_ascii_lowercase();
    if lower.starts_with("devtools:") {
        return false;
    }
    if lower.starts_with("chrome:") {
        let is_sandbox = lower.trim_end_matches('/') == "chrome://sandbox";
        return is_sandbox && debug_build;
    }
    if lower.starts_with("brisk:") {
        return match bridge_page(to_url) {
            Some(Page::TopBar) => false,
            Some(_) => app_initiated,
            None => false,
        };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::UiMessage;

    #[test]
    fn bridge_only_on_brisk_pages() {
        assert_eq!(bridge_page("brisk://ui/"), Some(Page::TopBar));
        assert_eq!(bridge_page("brisk://newtab/"), Some(Page::NewTab));
        assert_eq!(bridge_page("brisk://blocked/?domain=x"), Some(Page::Blocked));
        for url in ["https://ui/", "brisk://evil/", "https://example.com"] {
            assert_eq!(bridge_page(url), None, "{url}");
        }
    }

    #[test]
    fn newtab_cannot_send_tab_commands() {
        assert!(!message_allowed(Page::NewTab, &UiMessage::CloseTab { tab_id: 1 }));
        assert!(message_allowed(Page::NewTab, &UiMessage::Navigate { input: "x".into() }));
        assert!(message_allowed(Page::TopBar, &UiMessage::Navigate { input: "x".into() }));
        assert!(!message_allowed(Page::Setup, &UiMessage::NewTab));
    }

    #[test]
    fn asset_paths() {
        assert_eq!(asset_path("brisk://ui/"), Some(("topbar/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://newtab/"), Some(("newtab/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://blocked/?domain=x.test"), Some(("blocked/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://ui/assets/main-1a2b.js"), Some(("assets/main-1a2b.js".into(), "text/javascript")));
        assert_eq!(asset_path("brisk://newtab/assets/style.css"), Some(("assets/style.css".into(), "text/css")));
        assert_eq!(asset_path("brisk://evil/"), None);
    }

    #[test]
    fn asset_rejects_traversal() {
        for url in ["brisk://ui/assets/../../secret", "brisk://ui/assets/..%5Cx", "brisk://ui/assets/a/b.js", "brisk://ui/secret.txt"] {
            assert_eq!(asset_path(url), None, "{url}");
        }
    }

    #[test]
    fn content_cannot_open_ui() {
        assert!(!content_navigation_allowed("brisk://ui/", true, true));
    }

    #[test]
    fn web_cannot_link_to_newtab() {
        assert!(!content_navigation_allowed("brisk://newtab/", false, false));
    }

    #[test]
    fn app_can_open_newtab() {
        assert!(content_navigation_allowed("brisk://newtab/", true, false));
    }

    #[test]
    fn normal_urls_allowed() {
        assert!(content_navigation_allowed("https://example.com/", false, false));
    }

    #[test]
    fn devtools_never() {
        assert!(!content_navigation_allowed("devtools://devtools/inspector.html", true, true));
    }

    #[test]
    fn chrome_pages_blocked_in_release() {
        assert!(!content_navigation_allowed("chrome://settings", true, false));
        assert!(!content_navigation_allowed("chrome://settings", true, true));
        assert!(content_navigation_allowed("chrome://sandbox", true, true));
        assert!(!content_navigation_allowed("chrome://sandbox", true, false));
    }
}
