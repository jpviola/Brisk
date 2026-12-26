//! Navigation rules: the top bar stays on brisk://ui/, and web content can't
//! reach internal pages unless the app opened them.

use super::resource::{decide_now, BriskResourceHandler, RequestDecision};
use super::{PendingLoad, Role};
use brisk_core::tabs::TabId;
use brisk_core::pages::{blocked_external_scheme, bridge_page, content_navigation_allowed, Page};
use cef::*;

/// Whether two URLs are the same after parsing (CEF normalizes, e.g. adds a trailing slash).
/// brisk:// is a standard scheme to Chromium, so "brisk://newtab" arrives as "brisk://newtab/".
fn same_url(a: &str, b: &str) -> bool {
    let norm = |s: &str| {
        url::Url::parse(s).map(|mut u| {
            if u.path().is_empty() {
                u.set_path("/");
            }
            u
        })
    };
    match (norm(a), norm(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The decision for one navigation. Returns true to allow it. `history` is true
/// for back/forward and reload, which only revisit entries this tab already
/// passed this check for (e.g. Back to the new-tab page).
pub fn navigation_allowed(role: Role, url: &str, pending: &PendingLoad, history: bool) -> bool {
    // brisk-app: links are for Windows (reminder toasts), never for pages.
    if blocked_external_scheme(url) {
        return false;
    }
    match role {
        Role::Ui => bridge_page(url) == Some(Page::TopBar),
        Role::Panel => bridge_page(url) == Some(Page::Panel),
        Role::Content => {
            let app_initiated = pending.borrow_mut().take_if(|p| same_url(p, url)).is_some() || history;
            content_navigation_allowed(url, app_initiated, cfg!(debug_assertions))
        }
    }
}

// cef_transition_type_t bit values (include/internal/cef_types.h).
const TT_RELOAD: u32 = 8;
const TT_SOURCE_MASK: u32 = 0xFF;
const TT_FORWARD_BACK_FLAG: u32 = 0x0100_0000;

/// Back/forward or reload. The transition type is a source value plus flag bits,
/// which the crate's Rust enum can't hold, so read the C function's raw integer.
fn is_history_navigation(request: &Request) -> bool {
    let raw = request.get_raw();
    // SAFETY: raw is a live cef_request_t for the duration of this callback; the C
    // function returns a plain int, read here as u32 rather than as the Rust enum.
    let t = unsafe {
        let Some(f) = (*raw).get_transition_type else { return false };
        let f: unsafe extern "C" fn(*mut sys::_cef_request_t) -> u32 = std::mem::transmute(f);
        f(raw)
    };
    t & TT_FORWARD_BACK_FLAG != 0 || t & TT_SOURCE_MASK == TT_RELOAD
}

wrap_request_handler! {
    pub struct BriskRequestHandler {
        role: Role,
        tab: Option<TabId>,
        pending: PendingLoad,
    }
    impl RequestHandler {
        fn on_before_browse(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _user_gesture: i32,
            _is_redirect: i32,
        ) -> i32 {
            let Some(request) = request else { return 1 };
            let url = CefString::from(&request.url()).to_string();
            if !navigation_allowed(self.role, &url, &self.pending, is_history_navigation(request)) {
                crate::log(&format!("blocked {:?} navigation to {}", self.role, url.chars().take(80).collect::<String>()));
                return 1; // cancel
            }
            // Until first-run setup is done, tabs show only the setup page.
            if self.role == Role::Content
                && crate::controller::current().is_some_and(|c| c.setup_pending())
                && !brisk_core::pages::setup_navigation_allowed(&url)
            {
                crate::log("navigation cancelled: setup pending");
                return 1;
            }
            // The family filter, for every main-frame navigation including redirects.
            let main = frame.is_some_and(|f| f.is_main() != 0);
            if let RequestDecision::BlockPage(domain, reason) = decide_now(&url, main, "", crate::shield_runtime::RequestKind::Other) {
                crate::log(&format!("family filter blocked {domain}"));
                if let (Some(tab), Some(c)) = (self.tab, crate::controller::current()) {
                    c.show_block_page(tab, &url, &domain, reason);
                }
                return 1;
            }
            0
        }
        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: i32,
            _is_download: i32,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut i32>,
        ) -> Option<ResourceRequestHandler> {
            Some(BriskResourceHandler::new(self.role, self.tab))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn pending(url: Option<&str>) -> PendingLoad {
        Rc::new(RefCell::new(url.map(String::from)))
    }

    #[test]
    fn top_bar_stays_on_its_page() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Ui, "brisk://ui/", &p, false));
        assert!(!navigation_allowed(Role::Ui, "https://example.com/", &p, false));
        assert!(!navigation_allowed(Role::Ui, "brisk://newtab/", &p, false));
    }

    #[test]
    fn panel_stays_on_its_page() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Panel, "brisk://panel/", &p, false));
        for url in ["https://example.com/", "brisk://newtab/", "brisk://ui/", "brisk://family/", "file:///C:/x.html"] {
            assert!(!navigation_allowed(Role::Panel, url, &p, false), "{url}");
        }
        assert!(!navigation_allowed(Role::Content, "brisk://panel/", &pending(Some("brisk://panel/")), false));
    }

    #[test]
    fn web_links_to_internal_pages_are_blocked() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Content, "https://example.com/", &p, false));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p, false));
        assert!(!navigation_allowed(Role::Content, "brisk://newtab/", &p, false));
    }

    #[test]
    fn app_loads_of_internal_pages_are_allowed_once() {
        let p = pending(Some("brisk://newtab"));
        assert!(navigation_allowed(Role::Content, "brisk://newtab/", &p, false));
        assert!(!navigation_allowed(Role::Content, "brisk://newtab/", &p, false));
        let p = pending(Some("brisk://ui/"));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p, false), "top bar never loads in a tab");
    }

    #[test]
    fn brisk_app_links_cancelled() {
        for role in [Role::Content, Role::Ui, Role::Panel] {
            let p = pending(Some("brisk-app:reminder/1"));
            assert!(!navigation_allowed(role, "brisk-app:reminder/1", &p, false), "{role:?}");
            assert!(!navigation_allowed(role, "BRISK-APP:reminder/1", &p, true), "{role:?}");
        }
    }

    #[test]
    fn back_forward_and_reload_may_return_to_internal_pages() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Content, "brisk://newtab/", &p, true));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p, true));
    }
}
