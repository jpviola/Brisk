//! Find-in-page results → the find bar.

use crate::controller;
use brisk_core::protocol::RustMessage;
use cef::*;

wrap_find_handler! {
    pub struct BriskFind {}
    impl FindHandler {
        fn on_find_result(
            &self,
            _browser: Option<&mut Browser>,
            _identifier: i32,
            count: i32,
            _selection_rect: Option<&Rect>,
            active_match_ordinal: i32,
            final_update: i32,
        ) {
            if final_update == 0 {
                return;
            }
            if let Some(c) = controller::current() {
                if count > 0 && active_match_ordinal <= 0 {
                    c.find_select_first();
                    return;
                }
                c.send(&RustMessage::FindResult { count: count.max(0) as u32, active_index: active_match_ordinal.max(0) as u32 });
            }
        }
    }
}
