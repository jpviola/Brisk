//! Title, address and favicon changes → the tab model and the top bar.

use crate::controller;
use brisk_core::tabs::TabId;
use cef::*;

/// Same scheme, host and port (unparseable URLs never match).
pub fn same_origin(a: &str, b: &str) -> bool {
    match (url::Url::parse(a), url::Url::parse(b)) {
        (Ok(a), Ok(b)) => a.origin() == b.origin() && a.scheme() == b.scheme() && a.host() == b.host(),
        _ => false,
    }
}

wrap_display_handler! {
    pub struct BriskDisplay {
        tab: TabId,
    }
    impl DisplayHandler {
        fn on_address_change(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, url: Option<&CefString>) {
            if frame.is_some_and(|f| f.is_main() != 0) {
                let url = url.map(|u| u.to_string()).unwrap_or_default();
                if let Some(c) = controller::current() {
                    c.update_tab(self.tab, |t| {
                        // Pages without an icon send no favicon event: drop the old
                        // site's icon when the origin changes.
                        if !same_origin(&t.url, &url) {
                            t.favicon_url = None;
                        }
                        t.lens = crate::trust_runtime::lens_for(&url);
                        t.shield = crate::shield_runtime::tab_state(&url);
                        t.url = url;
                    });
                }
            }
        }
        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            let title = title.map(|t| t.to_string()).unwrap_or_default();
            if let Some(c) = controller::current() {
                let mut url = String::new();
                c.update_tab(self.tab, |t| {
                    t.title = title.clone();
                    url = t.url.clone();
                });
                c.record_title(&url, &title);
            }
        }
        fn on_favicon_urlchange(&self, _browser: Option<&mut Browser>, icon_urls: Option<&mut CefStringList>) {
            let first = icon_urls.and_then(|list| {
                let raw: *mut sys::_cef_string_list_t = list.into();
                // A mutable borrow of CEF's list (the *const form copies the opaque
                // struct and reads garbage); CEF keeps ownership.
                CefStringList::from(raw).into_iter().next()
            });
            // Only web icons; never let a page point the top bar at file: or brisk: URLs.
            let first = first.filter(|u| u.starts_with("https://") || u.starts_with("http://") || u.starts_with("data:image/"));
            if let Some(c) = controller::current() {
                c.update_tab(self.tab, |t| t.favicon_url = first);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::same_origin;

    #[test]
    fn origin_changes_clear_the_icon() {
        assert!(same_origin("https://duckduckgo.com/?q=a", "https://duckduckgo.com/?q=b#x"));
        assert!(!same_origin("https://duckduckgo.com/", "brisk://newtab/"));
        assert!(!same_origin("https://a.example/", "https://b.example/"));
        assert!(!same_origin("", "https://a.example/"));
    }
}
