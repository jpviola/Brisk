//! The CEF client shared by the top bar and tab browsers.

pub mod request;

use crate::bridge_browser::handle_process_message;
use cef::*;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// What a browser is for. Navigation and bridge rules differ per role.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// The top bar (brisk://ui/ only).
    Ui,
    /// A tab.
    Content,
}

/// A URL the app itself asked a content browser to load; consumed by the next
/// matching navigation (see `request.rs`).
pub type PendingLoad = Rc<RefCell<Option<String>>>;

static OPEN_BROWSERS: AtomicUsize = AtomicUsize::new(0);

wrap_client! {
    pub struct BriskClient {
        role: Role,
        pending: PendingLoad,
    }
    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(BriskLifeSpan::new())
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(BriskLoad::new())
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(request::BriskRequestHandler::new(self.role, self.pending.clone()))
        }
        fn on_process_message_received(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _source_process: ProcessId,
            message: Option<&mut ProcessMessage>,
        ) -> i32 {
            handle_process_message(self.role, browser, frame, message) as i32
        }
    }
}

wrap_life_span_handler! {
    struct BriskLifeSpan;
    impl LifeSpanHandler {
        fn on_after_created(&self, _browser: Option<&mut Browser>) {
            OPEN_BROWSERS.fetch_add(1, Ordering::SeqCst);
        }
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            // Closing the window closes every browser; quit after the last one.
            if OPEN_BROWSERS.fetch_sub(1, Ordering::SeqCst) == 1 {
                quit_message_loop();
            }
        }
    }
}

wrap_load_handler! {
    struct BriskLoad;
    impl LoadHandler {
        fn on_load_end(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, status: i32) {
            if let Some(frame) = frame.filter(|f| f.is_main() != 0) {
                let url = CefString::from(&frame.url()).to_string();
                let ms = crate::START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
                crate::log(&format!("load end {status} after {ms} ms: {}", url.chars().take(80).collect::<String>()));
            }
        }
    }
}
