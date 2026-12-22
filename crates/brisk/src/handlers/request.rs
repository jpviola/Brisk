//! Navigation rules: the top bar stays on brisk://ui/, and web content can't
//! reach internal pages unless the app opened them.

use super::{PendingLoad, Role};
use brisk_core::pages::{bridge_page, content_navigation_allowed, Page};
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
    match role {
        Role::Ui => bridge_page(url) == Some(Page::TopBar),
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
        pending: PendingLoad,
    }
    impl RequestHandler {
        fn on_before_browse(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _user_gesture: i32,
            _is_redirect: i32,
        ) -> i32 {
            let Some(request) = request else { return 1 };
            let url = CefString::from(&request.url()).to_string();
            if navigation_allowed(self.role, &url, &self.pending, is_history_navigation(request)) {
                0
            } else {
                crate::log(&format!("blocked {:?} navigation to {}", self.role, url.chars().take(80).collect::<String>()));
                1 // cancel
            }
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
    fn back_forward_and_reload_may_return_to_internal_pages() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Content, "brisk://newtab/", &p, true));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p, true));
    }
}
