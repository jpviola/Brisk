//! The CEF client shared by the top bar and tab browsers.

pub mod context_menu;
pub mod display;
pub mod download;
pub mod find;
pub mod keyboard;
pub mod life_span;
pub mod load;
pub mod request;
pub mod resource;

use crate::bridge_browser::handle_process_message;
use crate::media;
use brisk_core::tabs::TabId;
use cef::*;
use std::cell::RefCell;
use std::rc::Rc;

/// What a browser is for. Navigation and bridge rules differ per role.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// The top bar (brisk://ui/ only).
    Ui,
    /// A tab.
    Content,
    /// The side panel (brisk://panel/ only).
    Panel,
}

/// A URL the app itself asked a content browser to load; consumed by the next
/// matching navigation (see `request.rs`).
pub type PendingLoad = Rc<RefCell<Option<String>>>;

wrap_client! {
    pub struct BriskClient {
        role: Role,
        tab: Option<TabId>,
        pending: PendingLoad,
    }
    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(life_span::BriskLifeSpan::new(self.tab))
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(load::BriskLoad::new(self.tab))
        }
        fn display_handler(&self) -> Option<DisplayHandler> {
            self.tab.map(display::BriskDisplay::new)
        }
        fn download_handler(&self) -> Option<DownloadHandler> {
            Some(download::BriskDownload::new())
        }
        fn keyboard_handler(&self) -> Option<KeyboardHandler> {
            Some(keyboard::BriskKeyboard::new(self.role))
        }
        fn context_menu_handler(&self) -> Option<ContextMenuHandler> {
            Some(context_menu::BriskContextMenu::new())
        }
        fn find_handler(&self) -> Option<FindHandler> {
            Some(find::BriskFind::new())
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(request::BriskRequestHandler::new(self.role, self.tab, self.pending.clone()))
        }
        fn on_process_message_received(
            &self,
            browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _source_process: ProcessId,
            message: Option<&mut ProcessMessage>,
        ) -> i32 {
            if let (Some(tab), Some(playing)) = (self.tab, media::parse_reply(message.as_deref())) {
                if let Some(c) = crate::controller::current() {
                    c.on_media_reply(tab, playing);
                }
                return 1;
            }
            let (mut browser, mut frame, mut message) = (browser, frame, message);
            if crate::shield_runtime::handle_message(browser.as_deref_mut(), frame.as_deref_mut(), message.as_deref_mut()) {
                return 1;
            }
            handle_process_message(self.role, browser, frame, message) as i32
        }
    }
}
