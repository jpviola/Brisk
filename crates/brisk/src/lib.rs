//! Brisk browser process entry point (Windows, sandboxed).

mod spike;

use cef::*;
use std::io::Write;

/// When this process entered RunWinMain (for startup timing).
pub(crate) static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// Appends a line to C:/brisk-build/brisk.log (the bootstrap exe has no console).
pub(crate) fn log(msg: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open("C:/brisk-build/brisk.log")
    {
        let _ = writeln!(f, "[{}] {msg}", std::process::id());
    }
}

/// Called by CEF's bootstrap.exe for every process (browser, renderer, GPU, ...).
#[unsafe(no_mangle)]
unsafe extern "C" fn RunWinMain(
    instance: sys::HINSTANCE,
    _command_line: *const u8,
    _command_show: i32,
    sandbox_info: *mut u8,
) -> i32 {
    let _ = START.set(std::time::Instant::now());
    let _ = api_hash(sys::CEF_API_VERSION_LAST, 0);

    let main_args = MainArgs { instance };
    let args = args::Args::from(main_args);
    let Some(cmd_line) = args.as_cmd_line() else {
        return 1;
    };
    let is_browser = cmd_line.has_switch(Some(&CefString::from("type"))) != 1;

    let code = execute_process(Some(args.as_main_args()), None, sandbox_info);
    if !is_browser {
        return code;
    }

    let mut app = spike::SpikeApp::new();
    let settings = Settings {
        no_sandbox: 0,
        chrome_policy_id: CefString::from("SOFTWARE\\Policies\\BriskSpike"),
        ..Default::default()
    };
    if initialize(Some(args.as_main_args()), Some(&settings), Some(&mut app), sandbox_info) != 1 {
        log("initialize failed");
        return 1;
    }
    run_message_loop();
    shutdown();
    0
}
