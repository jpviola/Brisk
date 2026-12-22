//! The CEF app: custom scheme registration, browser-process startup and the
//! renderer-side bridge.

use crate::controller::Controller;
use crate::bridge_renderer::BriskRenderHandler;
use crate::{scheme, window};
use brisk_core::storage::Store;
use cef::*;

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
            window::BriskWindow::create();
        }
    }
}

/// Called once the window exists: opens history and starts the controller.
pub fn on_window_ready() {
    let path = crate::data_dir().join("brisk.db");
    let store = Store::open(&path).or_else(|e| {
        crate::log(&format!("can't open {}: {e}; history is off this session", path.display()));
        Store::open_in_memory()
    });
    let Ok(store) = store else { return };
    let settings = crate::SETTINGS.get().cloned().unwrap_or_default();
    // Debug builds accept --start-url for manual checks.
    let mut first: Option<String> = None;
    if cfg!(debug_assertions) {
        if let Some(cmd) = command_line_get_global() {
            let v = CefString::from(&cmd.switch_value(Some(&CefString::from("start-url")))).to_string();
            if !v.is_empty() {
                first = Some(v);
            }
        }
    }
    Controller::start(store, settings, first.as_deref());
}
