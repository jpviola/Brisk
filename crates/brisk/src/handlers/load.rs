//! Loading state and history recording.

use crate::controller;
use brisk_core::tabs::TabId;
use cef::*;

wrap_load_handler! {
    pub struct BriskLoad {
        tab: Option<TabId>,
    }
    impl LoadHandler {
        fn on_loading_state_change(&self, _browser: Option<&mut Browser>, is_loading: i32, can_go_back: i32, can_go_forward: i32) {
            let (Some(tab), Some(c)) = (self.tab, controller::current()) else { return };
            c.update_tab(tab, |t| {
                t.loading = is_loading != 0;
                t.can_go_back = can_go_back != 0;
                t.can_go_forward = can_go_forward != 0;
            });
        }
        fn on_load_end(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, status: i32) {
            let Some(frame) = frame.filter(|f| f.is_main() != 0) else { return };
            let url = CefString::from(&frame.url()).to_string();
            let ms = crate::START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
            crate::log(&format!("load end {status} after {ms} ms: {}", url.chars().take(80).collect::<String>()));
            if let (Some(tab), Some(c)) = (self.tab, controller::current()) {
                c.record_visit(tab, &url);
                c.on_main_load_end(tab);
            }
        }
    }
}
