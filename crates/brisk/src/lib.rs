//! Brisk browser: CEF wiring. Sandboxed Windows builds start here: CEF's
//! bootstrap.exe (renamed brisk.exe) loads brisk.dll and calls RunWinMain for
//! every process (browser, renderer, GPU, ...).

mod api;
mod app;
mod bridge_browser;
mod bridge_renderer;
mod clock;
mod controller;
mod draw_api;
mod family_runtime;
mod handlers;
mod identity;
mod keyfile;
mod kind_lists;
mod l10n_runtime;
mod media;
mod net;
mod notify;
mod panel;
mod pdf_bridge;
mod portable;
mod scheme;
mod shield_runtime;
mod trust_runtime;
mod ui_task;
mod update_install;
mod update_key;
mod updater;
mod window;

use brisk_core::settings::Settings as BriskSettings;
use cef::*;
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

/// When this process entered RunWinMain (for startup timing).
pub(crate) static START: OnceLock<std::time::Instant> = OnceLock::new();

/// Settings loaded at startup (the controller takes them over in Task 8).
pub(crate) static SETTINGS: OnceLock<BriskSettings> = OnceLock::new();

/// `%LOCALAPPDATA%\Brisk`, or `Data` beside brisk.exe in a portable copy.
pub(crate) fn data_dir() -> PathBuf {
    let local = dirs::data_local_dir().unwrap_or_else(std::env::temp_dir).join("Brisk");
    match portable::exe_dir() {
        Some(dir) => portable::choose_data_dir(&dir, updater::PORTABLE_BUILD, local),
        None => local,
    }
}

/// Appends a line to C:/brisk-build/brisk.log (development log; the bootstrap exe has no console).
pub(crate) fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open("C:/brisk-build/brisk.log") {
        let _ = writeln!(f, "[{}] {msg}", std::process::id());
    }
}

/// Called by CEF's bootstrap.exe for every process.
#[unsafe(no_mangle)]
unsafe extern "C" fn RunWinMain(
    instance: sys::HINSTANCE,
    _command_line: *const u8,
    _command_show: i32,
    sandbox_info: *mut u8,
) -> i32 {
    let _ = START.set(std::time::Instant::now());
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let args = args::Args::from(MainArgs { instance });
    let Some(cmd_line) = args.as_cmd_line() else { return 1 };
    let is_browser = cmd_line.has_switch(Some(&CefString::from("type"))) != 1;

    // Every process gets the app: renderers need the scheme and the bridge.
    let mut app = app::BriskApp::new();
    let code = execute_process(Some(args.as_main_args()), Some(&mut app), sandbox_info);
    if !is_browser {
        return code;
    }

    let data = data_dir();
    let cache = data.join("cache");
    if let Err(e) = std::fs::create_dir_all(&cache) {
        log(&format!("can't create {}: {e}", cache.display()));
    }
    let _ = SETTINGS.set(BriskSettings::load(&data.join("settings.json")));
    l10n_runtime::start(SETTINGS.get().expect("just set"));
    let lang = l10n_runtime::current();
    let accept = brisk_core::l10n::accept_languages(lang, &l10n_runtime::windows_locale());

    let cache = cache.to_string_lossy().to_string();
    let settings = Settings {
        no_sandbox: 0,
        locale: CefString::from(brisk_core::l10n::chromium_locale(lang)),
        accept_language_list: CefString::from(accept.as_str()),
        root_cache_path: CefString::from(cache.as_str()),
        cache_path: CefString::from(cache.as_str()),
        ..Default::default()
    };
    if initialize(Some(args.as_main_args()), Some(&settings), Some(&mut app), sandbox_info) != 1 {
        // Also how a second start ends: CEF hands it to the running Brisk
        // (on_already_running_app_relaunch) and returns false here.
        log("initialize returned false (or Brisk was already running and got this start)");
        return 1;
    }
    run_message_loop();
    shutdown();
    0
}
