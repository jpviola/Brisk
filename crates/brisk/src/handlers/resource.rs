//! The family filter on every request: blocked pages, cancelled subresources, forced
//! SafeSearch and the YouTube restricted-mode header; then Shield on subresources.
//! Runs on CEF's IO thread.

use super::Role;
use crate::shield_runtime::{self, RequestKind};
use brisk_core::family::matcher::{BlockReason, Filter, Verdict};
use brisk_core::family::safesearch::{enforce_safe_search, youtube_restrict_header};
use brisk_core::tabs::TabId;
use cef::*;

/// Host mappings passed to Chromium's resolver: Google's documented way to lock
/// SafeSearch (forcesafesearch.google.com), YouTube's restricted host, and Bing's strict host.
pub const SAFE_HOST_RULES: &str = "MAP www.google.* forcesafesearch.google.com, \
MAP google.* forcesafesearch.google.com, \
MAP www.youtube.com restrict.youtube.com, \
MAP m.youtube.com restrict.youtube.com, \
MAP youtubei.googleapis.com restrict.youtube.com, \
MAP youtube.googleapis.com restrict.youtube.com, \
MAP www.youtube-nocookie.com restrict.youtube.com, \
MAP www.bing.com strict.bing.com, \
MAP bing.com strict.bing.com";

/// A URL that never resolves (`.invalid` is reserved), for blocked redirects of subresources.
const DEAD_END: &str = "https://blocked.invalid/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestDecision {
    Continue { header: Option<(&'static str, &'static str)> },
    Redirect(String),
    BlockPage(String, BlockReason),
    Cancel,
}

/// What to do with one request: blocked → block screen (main frame) or cancel;
/// a search page that isn't strict → redirect; a subresource Shield blocks (`shield`, asked
/// only then) → cancel; otherwise continue (YouTube gets its header).
pub fn decide(filter: &Filter, url: &str, is_main_frame: bool, now_ms: u64, shield: impl FnOnce() -> bool) -> RequestDecision {
    if let Verdict::Block { domain, reason } = filter.check(url, is_main_frame, now_ms) {
        return if is_main_frame { RequestDecision::BlockPage(domain, reason) } else { RequestDecision::Cancel };
    }
    if let Some(strict) = enforce_safe_search(url) {
        return RequestDecision::Redirect(strict);
    }
    if !is_main_frame && shield() {
        return RequestDecision::Cancel;
    }
    RequestDecision::Continue { header: youtube_restrict_header(url) }
}

/// `decide` with the shared filter and Shield; fails closed (cancels) if the filter isn't
/// loaded. `page_url` is the tab's top-level page, `kind` the resource type.
pub fn decide_now(url: &str, is_main_frame: bool, page_url: &str, kind: RequestKind) -> RequestDecision {
    let Some(filter) = crate::family_runtime::FILTER.get() else {
        return if url.starts_with("brisk:") { RequestDecision::Continue { header: None } } else { RequestDecision::Cancel };
    };
    let f = filter.read().unwrap_or_else(|e| e.into_inner());
    decide(&f, url, is_main_frame, crate::controller::now_ms(), || shield_runtime::should_block(url, page_url, kind))
}

/// The adblock request type for a CEF resource type.
pub fn request_kind(t: ResourceType) -> RequestKind {
    match t {
        ResourceType::SCRIPT => RequestKind::Script,
        ResourceType::IMAGE | ResourceType::FAVICON => RequestKind::Image,
        ResourceType::STYLESHEET => RequestKind::Stylesheet,
        ResourceType::SUB_FRAME => RequestKind::SubFrame,
        ResourceType::XHR => RequestKind::Xhr,
        ResourceType::MEDIA => RequestKind::Media,
        ResourceType::FONT_RESOURCE => RequestKind::Font,
        ResourceType::PING | ResourceType::CSP_REPORT => RequestKind::Ping,
        _ => RequestKind::Other,
    }
}

/// The URL of the tab's top-level page, or "" without one.
pub fn page_url_of(browser: Option<&mut Browser>) -> String {
    browser
        .and_then(|b| b.main_frame())
        .map(|f| CefString::from(&f.url()).to_string())
        .unwrap_or_default()
}

wrap_resource_request_handler! {
    pub struct BriskResourceHandler {
        role: Role,
        tab: Option<TabId>,
    }
    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            let Some(request) = request else { return ReturnValue::CANCEL };
            let url = CefString::from(&request.url()).to_string();
            let kind = request.resource_type();
            let main = kind == ResourceType::MAIN_FRAME;
            let page = if main { String::new() } else { page_url_of(browser) };
            match decide_now(&url, main, &page, request_kind(kind)) {
                RequestDecision::Continue { header } => {
                    if let Some((name, value)) = header {
                        request.set_header_by_name(Some(&CefString::from(name)), Some(&CefString::from(value)), 1);
                    }
                    ReturnValue::CONTINUE
                }
                RequestDecision::Redirect(to) => {
                    request.set_url(Some(&CefString::from(to.as_str())));
                    ReturnValue::CONTINUE
                }
                RequestDecision::BlockPage(domain, reason) => {
                    // Normally caught earlier in on_before_browse; this covers anything else.
                    if let (Role::Content, Some(tab)) = (self.role, self.tab) {
                        post_block_page(tab, url, domain, reason);
                    }
                    ReturnValue::CANCEL
                }
                RequestDecision::Cancel => ReturnValue::CANCEL,
            }
        }
        fn on_resource_response(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            response: Option<&mut Response>,
        ) -> ::std::os::raw::c_int {
            let main = request.is_some_and(|r| r.resource_type() == ResourceType::MAIN_FRAME);
            if let (true, Role::Content, Some(tab), Some(response)) = (main, self.role, self.tab, response) {
                post_main_frame_response(tab, CefString::from(&response.mime_type()).to_string());
            }
            0
        }
        fn on_resource_redirect(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _response: Option<&mut Response>,
            new_url: Option<&mut CefString>,
        ) {
            let Some(new_url) = new_url else { return };
            let kind = request.map(|r| r.resource_type()).unwrap_or(ResourceType::SUB_RESOURCE);
            let main = kind == ResourceType::MAIN_FRAME;
            let page = if main { String::new() } else { page_url_of(browser) };
            match decide_now(&new_url.to_string(), main, &page, request_kind(kind)) {
                RequestDecision::Redirect(to) => *new_url = CefString::from(to.as_str()),
                RequestDecision::BlockPage(domain, reason) => {
                    if let (Role::Content, Some(tab)) = (self.role, self.tab) {
                        post_block_page(tab, new_url.to_string(), domain, reason);
                    }
                    *new_url = CefString::from(DEAD_END);
                }
                RequestDecision::Cancel => *new_url = CefString::from(DEAD_END),
                RequestDecision::Continue { .. } => {}
            }
        }
    }
}

/// Shows the block screen in `tab` (from any thread).
pub fn post_block_page(tab: TabId, url: String, domain: String, reason: BlockReason) {
    let mut task = ShowBlockPage::new(tab, url, domain, reason);
    post_task(ThreadId::UI, Some(&mut task));
}

/// Tells the controller a tab's main frame got a response of type `mime` (from any thread).
fn post_main_frame_response(tab: TabId, mime: String) {
    let mut task = MainFrameResponse::new(tab, mime);
    post_task(ThreadId::UI, Some(&mut task));
}

wrap_task! {
    struct MainFrameResponse {
        tab: TabId,
        mime: String,
    }
    impl Task {
        fn execute(&self) {
            if let Some(c) = crate::controller::current() {
                c.on_main_frame_response(self.tab, &self.mime);
            }
        }
    }
}

wrap_task! {
    struct ShowBlockPage {
        tab: TabId,
        url: String,
        domain: String,
        reason: BlockReason,
    }
    impl Task {
        fn execute(&self) {
            if let Some(c) = crate::controller::current() {
                c.show_block_page(self.tab, &self.url, &self.domain, self.reason);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brisk_core::family::matcher::{DomainSet, Filter};

    fn filter() -> Filter {
        Filter { blocklist: DomainSet::parse("adult.example"), local_blocking: true, ..Default::default() }
    }

    #[test]
    fn main_frame_block_shows_page() {
        assert_eq!(decide(&filter(), "https://www.adult.example/x", true, 0, || false), RequestDecision::BlockPage("www.adult.example".into(), BlockReason::Harmful(brisk_core::family::kinds::Kind::Porn)));
    }

    #[test]
    fn subresource_block_cancels() {
        assert_eq!(decide(&filter(), "https://cdn.adult.example/a.jpg", false, 0, || false), RequestDecision::Cancel);
    }

    #[test]
    fn google_search_redirects_strict() {
        match decide(&filter(), "https://www.google.com/search?q=x&safe=off", true, 0, || false) {
            RequestDecision::Redirect(u) => assert!(u.contains("safe=active") && !u.contains("safe=off"), "{u}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn youtube_gets_header() {
        assert_eq!(
            decide(&filter(), "https://www.youtube.com/watch?v=1", true, 0, || false),
            RequestDecision::Continue { header: Some(("YouTube-Restrict", "Strict")) }
        );
        assert_eq!(decide(&filter(), "https://example.com/", false, 0, || false), RequestDecision::Continue { header: None });
    }

    #[test]
    fn allowed_domain_still_gets_safe_search() {
        let mut f = filter();
        f.allowed = DomainSet::parse("google.com");
        assert!(matches!(decide(&f, "https://www.google.com/search?q=x", true, 0, || false), RequestDecision::Redirect(_)));
    }

    #[test]
    fn host_resolver_rules_cover_search_and_youtube() {
        let r = SAFE_HOST_RULES;
        assert!(r.contains("MAP www.google.* forcesafesearch.google.com"));
        assert!(r.contains("MAP www.youtube.com restrict.youtube.com"));
        assert!(r.contains("MAP www.bing.com strict.bing.com"));
    }

    #[test]
    fn family_block_wins_even_when_ads_are_allowed() {
        assert_eq!(decide(&filter(), "https://cdn.adult.example/a.jpg", false, 0, || panic!("shield asked")), RequestDecision::Cancel);
        assert!(matches!(decide(&filter(), "https://www.adult.example/x", true, 0, || panic!("shield asked")), RequestDecision::BlockPage(..)));
    }

    #[test]
    fn shield_blocks_only_after_family_continues() {
        assert_eq!(decide(&filter(), "https://ads.example/x.js", false, 0, || true), RequestDecision::Cancel);
        assert_eq!(decide(&filter(), "https://ads.example/x.js", false, 0, || false), RequestDecision::Continue { header: None });
    }

    #[test]
    fn main_frame_is_never_shield_checked() {
        assert_eq!(decide(&filter(), "https://ads.example/", true, 0, || panic!("shield asked")), RequestDecision::Continue { header: None });
    }

    #[test]
    fn safe_search_redirect_is_not_shield_checked() {
        assert!(matches!(decide(&filter(), "https://www.google.com/search?q=x", false, 0, || panic!("shield asked")), RequestDecision::Redirect(_)));
    }

    #[test]
    fn request_kinds_map_to_adblock_types() {
        assert_eq!(request_kind(ResourceType::SCRIPT), RequestKind::Script);
        assert_eq!(request_kind(ResourceType::FAVICON), RequestKind::Image);
        assert_eq!(request_kind(ResourceType::SUB_FRAME), RequestKind::SubFrame);
        assert_eq!(request_kind(ResourceType::XHR), RequestKind::Xhr);
        assert_eq!(request_kind(ResourceType::FONT_RESOURCE), RequestKind::Font);
        assert_eq!(request_kind(ResourceType::CSP_REPORT), RequestKind::Ping);
        assert_eq!(request_kind(ResourceType::WORKER), RequestKind::Other);
    }
}
