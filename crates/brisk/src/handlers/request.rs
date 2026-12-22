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

/// The decision for one navigation. Returns true to allow it.
pub fn navigation_allowed(role: Role, url: &str, pending: &PendingLoad) -> bool {
    match role {
        Role::Ui => bridge_page(url) == Some(Page::TopBar),
        Role::Content => {
            let app_initiated = pending.borrow_mut().take_if(|p| same_url(p, url)).is_some();
            content_navigation_allowed(url, app_initiated, cfg!(debug_assertions))
        }
    }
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
            if navigation_allowed(self.role, &url, &self.pending) {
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
        assert!(navigation_allowed(Role::Ui, "brisk://ui/", &p));
        assert!(!navigation_allowed(Role::Ui, "https://example.com/", &p));
        assert!(!navigation_allowed(Role::Ui, "brisk://newtab/", &p));
    }

    #[test]
    fn web_links_to_internal_pages_are_blocked() {
        let p = pending(None);
        assert!(navigation_allowed(Role::Content, "https://example.com/", &p));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p));
        assert!(!navigation_allowed(Role::Content, "brisk://newtab/", &p));
    }

    #[test]
    fn app_loads_of_internal_pages_are_allowed_once() {
        let p = pending(Some("brisk://newtab"));
        assert!(navigation_allowed(Role::Content, "brisk://newtab/", &p));
        assert!(!navigation_allowed(Role::Content, "brisk://newtab/", &p));
        let p = pending(Some("brisk://ui/"));
        assert!(!navigation_allowed(Role::Content, "brisk://ui/", &p), "top bar never loads in a tab");
    }
}
