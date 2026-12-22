//! The CEF app: custom scheme registration, browser-process startup and the
//! renderer-side bridge.

use crate::bridge_browser::{set_sink, UiMessageSink};
use crate::bridge_renderer::BriskRenderHandler;
use crate::{scheme, window};
use brisk_core::protocol::UiMessage;
use cef::*;
use std::rc::Rc;

wrap_app! {
    pub struct BriskApp;
    impl App {
        fn on_register_custom_schemes(&self, registrar: Option<&mut SchemeRegistrar>) {
            if let Some(registrar) = registrar {
                scheme::register_scheme(registrar);
            }
        }
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(BriskBrowserProcessHandler::new())
        }
        fn render_process_handler(&self) -> Option<RenderProcessHandler> {
            Some(BriskRenderHandler::new())
        }
    }
}

wrap_browser_process_handler! {
    struct BriskBrowserProcessHandler;
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            scheme::register_factory();
            set_sink(Rc::new(LogSink));
            window::BriskWindow::create();
        }
    }
}

/// Called once the window exists.
pub fn on_window_ready() {
    // Debug builds accept --start-url for manual checks.
    let mut url = "https://example.com/".to_string();
    if cfg!(debug_assertions) {
        if let Some(cmd) = command_line_get_global() {
            let v = CefString::from(&cmd.switch_value(Some(&CefString::from("start-url")))).to_string();
            if !v.is_empty() {
                url = v;
            }
        }
    }
    if let Some(w) = window::current() {
        w.add_content(1, &url);
        w.show_content(1);
    }
}

/// Until the controller exists (Task 8): log every message, and apply height changes.
struct LogSink;

impl UiMessageSink for LogSink {
    fn on_ui_message(&self, _from: &Browser, msg: UiMessage) {
        crate::log(&format!("ui message: {msg:?}"));
        if let UiMessage::SetUiHeight { px } = msg {
            if let Some(w) = window::current() {
                w.set_ui_height(px);
            }
        }
    }
}
