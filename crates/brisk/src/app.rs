//! The CEF app: custom scheme registration, browser-process startup and the
//! renderer-side bridge.

use crate::controller::Controller;
use crate::bridge_renderer::BriskRenderHandler;
use crate::{scheme, window};
use brisk_core::activation::{parse_activation, Activation};
use brisk_core::storage::Store;
use cef::*;
use std::os::raw::c_int;

/// The reminders named by `brisk-app:reminder/<id>` arguments, in order; anything else is ignored.
fn reminder_activations(cmd: &CommandLine) -> Vec<i64> {
    let mut argv = CefStringList::new();
    cmd.argv(Some(&mut argv));
    argv.into_iter()
        .filter_map(|a| parse_activation(&a))
        .map(|a| match a {
            Activation::Reminder(id) => id,
        })
        .collect()
}

wrap_app! {
    pub struct BriskApp;
    impl App {
        fn on_before_command_line_processing(&self, process_type: Option<&CefString>, command_line: Option<&mut CommandLine>) {
            let is_browser = process_type.map_or(true, |t| t.to_string().is_empty());
            if let (true, Some(cmd)) = (is_browser, command_line) {
                crate::family_runtime::harden_command_line(cmd);
            }
        }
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
            // The family filter and forced DoH come before any browser exists.
            crate::family_runtime::start(&crate::data_dir());
            scheme::register_factory();
            // Before the window, so the taskbar groups it under Brisk's shortcut.
            #[cfg(windows)]
            crate::identity::set_app_id();
            match std::env::current_exe() {
                Ok(exe) => crate::notify::start(exe),
                Err(e) => crate::log(&format!("no exe path, so no reminder toasts: {e}")),
            }
            window::BriskWindow::create();
        }
        /// Brisk was started again while running (CEF found this profile in use), for example
        /// by a click on a reminder toast. CEF calls this on the UI thread. Handled here, so no
        /// second window opens; reminder links open the panel on that reminder.
        fn on_already_running_app_relaunch(&self, command_line: Option<&mut CommandLine>, _current_directory: Option<&CefString>) -> c_int {
            let reminders = command_line.map(|c| reminder_activations(c)).unwrap_or_default();
            if let Some(c) = crate::controller::current() {
                c.on_relaunch(reminders.last().copied());
            }
            1
        }
    }
}

/// Called once the window exists: opens history and starts the controller.
pub fn on_window_ready() {
    let path = crate::data_dir().join("brisk.db");
    let opened = Store::open(&path);
    // Only the real database may replace what Windows has scheduled.
    let on_disk = opened.is_ok();
    let store = opened.or_else(|e| {
        crate::log(&format!("can't open {}: {e}; history is off this session", path.display()));
        Store::open_in_memory()
    });
    let Ok(store) = store else { return };
    if on_disk {
        crate::notify::resync(&store, crate::controller::now_ms());
        crate::draw_api::start(&path);
    }
    crate::pdf_bridge::start();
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
    // Started by a click on a reminder toast while Brisk was closed.
    let reminder = command_line_get_global().and_then(|cmd| reminder_activations(&cmd).last().copied());
    Controller::start(store, settings, first.as_deref(), reminder);
}
