//! Browser side of the bridge: validates messages from internal pages and sends
//! messages to them.

use crate::handlers::Role;
use brisk_core::pages::{bridge_page, message_allowed, Page};
use brisk_core::protocol::{parse_ui_message, RustMessage, UiMessage};
use cef::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Process message name; one string argument holding the JSON.
pub const MESSAGE_NAME: &str = "brisk.ui";

/// Receives validated messages from internal pages (the controller, Task 8).
pub trait UiMessageSink {
    fn on_ui_message(&self, from: &Browser, msg: UiMessage);
}

thread_local! {
    static SINK: RefCell<Option<Rc<dyn UiMessageSink>>> = const { RefCell::new(None) };
}

/// Sets who receives UI messages. UI thread only.
pub fn set_sink(sink: Rc<dyn UiMessageSink>) {
    SINK.with(|s| *s.borrow_mut() = Some(sink));
}

/// Validates a process message from a renderer and, if it passes every check,
/// hands it to the sink. Returns true if the message was ours (even if dropped).
pub fn handle_process_message(role: Role, browser: Option<&mut Browser>, frame: Option<&mut Frame>, message: Option<&mut ProcessMessage>) -> bool {
    let Some(message) = message else { return false };
    if CefString::from(&message.name()).to_string() != MESSAGE_NAME {
        return false;
    }
    let (Some(browser), Some(frame)) = (browser, frame) else { return true };
    // Check the sender again here: a compromised renderer can send anything.
    let url = CefString::from(&frame.url()).to_string();
    let Some(page) = bridge_page(&url) else {
        crate::log(&format!("bridge: dropped message from non-internal frame {}", truncate(&url)));
        return true;
    };
    // The top bar and the panel live only in their own browsers; a tab claiming to be one is lying.
    if !page_matches_role(page, role) {
        crate::log(&format!("bridge: dropped {page:?} message from a {role:?} browser"));
        return true;
    }
    let json = message
        .argument_list()
        .filter(|a| a.size() == 1)
        .map(|a| CefString::from(&a.string(0)).to_string())
        .unwrap_or_default();
    let Some(msg) = parse_ui_message(&json) else {
        crate::log("bridge: dropped malformed message");
        return true;
    };
    if !message_allowed(page, &msg) {
        crate::log(&format!("bridge: {page:?} may not send {msg:?}"));
        return true;
    }
    let sink = SINK.with(|s| s.borrow().clone());
    if let Some(sink) = sink {
        sink.on_ui_message(browser, msg);
    }
    true
}

/// Whether a browser of `role` may host `page`: the top bar only in the UI browser,
/// the panel only in the panel browser, every other page only in a tab.
pub fn page_matches_role(page: Page, role: Role) -> bool {
    match page {
        Page::TopBar => role == Role::Ui,
        Page::Panel => role == Role::Panel,
        _ => role == Role::Content,
    }
}

/// Calls `window.brisk.onMessage(json)` in the browser's main frame.
pub fn send_to_ui(browser: &Browser, msg: &RustMessage) {
    let Ok(json) = serde_json::to_string(msg) else { return };
    let Ok(literal) = serde_json::to_string(&json) else { return };
    let script = format!("window.brisk && window.brisk.onMessage && window.brisk.onMessage({literal});");
    if let Some(frame) = browser.main_frame() {
        frame.execute_java_script(Some(&CefString::from(script.as_str())), None, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_speak_only_from_their_own_browser() {
        assert!(page_matches_role(Page::TopBar, Role::Ui));
        assert!(page_matches_role(Page::Panel, Role::Panel));
        assert!(page_matches_role(Page::NewTab, Role::Content));
        assert!(page_matches_role(Page::Draw, Role::Content));
        assert!(!page_matches_role(Page::TopBar, Role::Content));
        assert!(!page_matches_role(Page::Panel, Role::Content), "a tab claiming to be the panel");
        assert!(!page_matches_role(Page::Panel, Role::Ui));
        assert!(!page_matches_role(Page::NewTab, Role::Panel));
        assert!(!page_matches_role(Page::NewTab, Role::Ui));
    }
}

fn truncate(s: &str) -> &str {
    match s.char_indices().nth(80) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}
