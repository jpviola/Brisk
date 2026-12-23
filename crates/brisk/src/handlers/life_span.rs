//! Browser lifetime: quitting after the last browser closes, and popups → tabs.

use super::resource::{decide_now, page_url_of, post_block_page, RequestDecision};
use crate::shield_runtime::{self, RequestKind};
use crate::controller;
use brisk_core::pages::content_navigation_allowed;
use brisk_core::tabs::TabId;
use cef::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static OPEN_BROWSERS: AtomicUsize = AtomicUsize::new(0);

wrap_life_span_handler! {
    pub struct BriskLifeSpan {
        tab: Option<TabId>,
    }
    impl LifeSpanHandler {
        fn on_before_popup(
            &self,
            browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: i32,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            target_disposition: WindowOpenDisposition,
            user_gesture: i32,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut i32>,
        ) -> i32 {
            let url = target_url.map(|u| u.to_string()).unwrap_or_default();
            // Pop-ups need a click or key press.
            if user_gesture == 0 {
                crate::log(&format!("blocked pop-up without a user gesture: {}", url.chars().take(80).collect::<String>()));
                return 1;
            }
            // A blocked site shows the block screen in the opener's tab, not a new tab.
            if let (RequestDecision::BlockPage(domain, reason), Some(opener)) = (decide_now(&url, true, "", RequestKind::Other), self.tab) {
                post_block_page(opener, url.clone(), domain, reason);
                return 1;
            }
            // Ad pop-ups ($popup rules), even when opened by a click.
            if shield_runtime::blocks_popup(&url, &page_url_of(browser)) {
                crate::log(&format!("shield blocked a pop-up: {}", url.chars().take(80).collect::<String>()));
                return 1;
            }
            // A page may not open internal pages, even as a popup.
            if let Some(opener) = self.tab.filter(|_| content_navigation_allowed(&url, false, cfg!(debug_assertions))) {
                let activate = target_disposition != WindowOpenDisposition::NEW_BACKGROUND_TAB;
                let mut task = OpenTab::new(opener, url, activate);
                post_task(ThreadId::UI, Some(&mut task));
            }
            1 // never a separate window
        }
        fn on_after_created(&self, _browser: Option<&mut Browser>) {
            OPEN_BROWSERS.fetch_add(1, Ordering::SeqCst);
        }
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            // Closing the window closes every browser; quit after the last one.
            let left = OPEN_BROWSERS.fetch_sub(1, Ordering::SeqCst) - 1;
            crate::log(&format!("browser closed, {left} left"));
            if left == 0 {
                quit_message_loop();
            }
        }
    }
}

wrap_task! {
    struct OpenTab {
        opener: TabId,
        url: String,
        activate: bool,
    }
    impl Task {
        fn execute(&self) {
            if let Some(c) = controller::current() {
                c.open_after(self.opener, &self.url, self.activate);
            }
        }
    }
}
