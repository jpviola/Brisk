# CEF notes (Task 1 findings)

Verified on 2026-12-22 on Windows 11 x64, with `cef` crate 158.1.1+158.0.7
(CEF 158.0.7, Chromium 158.0.8127.108). Every later task uses the names here.

## Build environment

- Needs Visual Studio's "Desktop development with C++" workload (MSVC, Windows SDK 10.0.26100,
  CMake, Ninja). `cef-dll-sys` builds `libcef_dll_wrapper` with CMake + Ninja.
- Load the environment in each PowerShell session: `. .\scripts\dev-env.ps1`. It enters the VS
  x64 dev shell and sets `CEF_PATH=$env:USERPROFILE/.local/share/cef` (prints a harmless
  "vswhere.exe is not recognized" line).
- CEF binaries were exported once with
  `cargo run -p export-cef-dir -- --force $env:USERPROFILE/.local/share/cef` from
  `C:/brisk-build/cef-rs` (the cef-rs checkout at tag release v158.1.1+158.0.7).
- Bundler: installed once with
  `cargo install --path C:/brisk-build/cef-rs/cef --bin bundle-cef-app --features "build-util sandbox" --root C:/brisk-build/tools`.
  (`cargo run -p cef ...` doesn't work from our workspace: cef isn't a member.)
- Bundle Brisk from the repo root: `C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle`.
  It runs `cargo build -p brisk --lib`, copies the CEF runtime, `brisk.dll`, `brisk.pdb`, a
  manifest, and CEF's `bootstrap.exe` renamed to `brisk.exe`. Run `C:/brisk-build/bundle/brisk.exe`.
  Close any running brisk.exe first, or the copy fails with "file used by another process".

## Answers

### 1. Views windows on Windows: yes

`window_create_top_level` + `browser_view_create` work. Layout: `window.set_to_box_layout(&BoxLayoutSettings { horizontal: 0, cross_axis_alignment: AxisAlignment::STRETCH, .. })`,
`window.add_child_view(&mut View::from(&browser_view))`, `layout.set_flex_for_view(&mut view, 1)`
for the view that fills the rest. A fixed-height view gets its height from its
`ViewDelegate::preferred_size`. Heights are in DIP (76 DIP rendered as 114 px at 150% scaling).
The Win32 fallback is not needed.

### 2. Chrome style page views: not possible for tabs

CEF's own docs (`include/internal/cef_types_runtime.h`): "Alloy style Windows with the Views
framework can host only Alloy style BrowserViews but Chrome style Windows can host both style
BrowserViews. Additionally, a Chrome style Window can host at most one Chrome style BrowserView".
In the spike, a Chrome-style page view next to Alloy views was never created. Brisk needs one
page view per tab, so **every view is Alloy style** and the window is Alloy style
(`WindowDelegate::window_runtime_style` and `BrowserViewDelegate::browser_runtime_style`
return `RuntimeStyle::ALLOY`).

Consequences (Alloy style lacks Chrome's UI layer): no built-in permission prompts (camera, mic,
location, notifications are denied unless we add a `PermissionHandler` with our own prompt),
no certificate-error interstitial with "proceed anyway" (load fails with an error), no Chrome
print preview. Alloy still has default JS dialogs, file pickers, a context menu and the PDF
viewer; check each in Task 8's manual checklist.

### 3. Showing, hiding and the overlay

- Show/hide a view: `View::set_visible(0|1)` (on `View::from(&browser_view)`).
- Overlay: `window.add_overlay_view(&mut view, DockingMode::CUSTOM, can_activate)` returns an
  `OverlayController`. **Use `DockingMode::CUSTOM`**: with other modes `set_bounds` is ignored
  and `bounds()` reads 0x0. Then `controller.set_bounds(&Rect{..})`, `controller.set_visible(1)`,
  and later `controller.set_size(&Size{..})` to grow it (verified 400x60 → 400x300). Add the
  overlay after the other child views. Pass `can_activate = 1` for a view that takes typing.
- **Browser views are not transparent**: an `rgba()` page background renders opaque. So the
  top bar can't be a short view with a transparent area below it. Design used from Task 7: the
  top bar is a full-width CUSTOM overlay at y=0, height 76 DIP; the box layout has an empty
  76 DIP spacer `Panel` above the content views; while suggestions are open the overlay grows
  (opaque, full width) over the top of the page, and shrinks back afterwards.

### 4. Bundling and the sandbox

- Crate layout (copied from cefsimple): `[lib] crate-type = ["cdylib"]` exporting
  `#[unsafe(no_mangle)] extern "C" fn RunWinMain(instance: sys::HINSTANCE, _cmd: *const u8, _show: i32, sandbox_info: *mut u8) -> i32`,
  plus a `[[bin]]` that only matters for non-sandbox builds. Feature `sandbox = ["cef/sandbox"]`, on by default.
- The bundle's `brisk.exe` is CEF's `bootstrap.exe`; it loads `brisk.dll` for every process.
- Sandbox: cefsimple's and the spike's renderer/GPU/utility processes start without
  `--no-sandbox`. Final confirmation with `chrome://sandbox` is Task 17 (Alloy may not serve it;
  if not, check process integrity levels with Process Explorer).

### 5. API names (all in `cef::*`)

| Need | Item |
|---|---|
| Startup | `api_hash(sys::CEF_API_VERSION_LAST, 0)`, `args::Args::from(MainArgs { instance })`, `execute_process(Some(args.as_main_args()), None, sandbox_info)` (returns -1 in the browser process), `initialize(Some(main_args), Some(&Settings{..}), Some(&mut app), sandbox_info)` (1 = ok), `run_message_loop()`, `quit_message_loop()`, `shutdown()` |
| Process type | `cmd_line.has_switch(Some(&CefString::from("type")))` |
| Global switches | `command_line_get_global()`, `.switch_value(..)` |
| App | `wrap_app!` with `impl App { fn browser_process_handler(&self) -> Option<BrowserProcessHandler>; fn render_process_handler(..); fn on_register_custom_schemes(&self, registrar: Option<&mut SchemeRegistrar>); fn on_before_command_line_processing(..) }` |
| Browser process | `wrap_browser_process_handler!` → `on_context_initialized` (runs on the UI thread) |
| Views | `wrap_window_delegate!` (`ViewDelegate`, `PanelDelegate`, `WindowDelegate`: `on_window_created`, `can_close`, `on_window_destroyed`, `window_runtime_style`), `wrap_browser_view_delegate!` (`browser_runtime_style`), `browser_view_create(client, url, settings, extra_info, request_context, delegate)`, `browser_view_get_for_browser` |
| Client | `wrap_client!` with `life_span_handler`, `load_handler`, `display_handler`, `keyboard_handler`, `request_handler`, `context_menu_handler`, `download_handler`, `find_handler`, `on_process_message_received` |
| Handlers | `wrap_life_span_handler!` (`on_after_created`, `do_close`, `on_before_close`, `on_before_popup(.., target_url, target_frame_name, target_disposition, user_gesture: i32, ..)`), `wrap_load_handler!` (`on_load_end(browser, frame, status)`, `on_load_error(browser, frame, code, text, url)`), `ImplRequestHandler::on_before_browse`, `ImplResourceRequestHandler::on_before_resource_load` / `on_resource_redirect`, `on_pre_key_event`, `on_before_context_menu`, `on_before_download`, `on_find_result`, `on_audio_stream_started` |
| Tasks | `wrap_task! { struct T { .. } impl Task { fn execute(&self) { .. } } }`, `post_task(ThreadId::UI, Some(&mut t))`, `post_delayed_task(ThreadId::UI, Some(&mut t), ms)`, `currently_on(ThreadId::UI)` |
| Schemes | `on_register_custom_schemes` (all processes), `register_scheme_handler_factory(..)` |
| JS / IPC | `Frame::execute_java_script`, `Frame::send_process_message(ProcessId, Some(&mut ProcessMessage))`, `ImplRenderProcessHandler::on_context_created` |
| Preferences | `preference_manager_get_global()` → `has_preference`, `can_set_preference`, `preference`, `set_preference(name, value, error)`; `value_create()` + `set_string` / `set_bool` |

### Closing the window (verified)

Multiple browser views in one window: in `can_close` return 1. Destroying the window closes
its browsers; count browsers in `on_after_created` / `on_before_close` and call
`quit_message_loop()` when the last one closes. Verified: 8 processes → 0 after closing.
The CEF-documented `close_browser(false)` + `do_close` sequence never reached `do_close` for
Views-hosted browsers, and `try_close_browser` per browser closed only one of three.
Side effect: pages' `beforeunload` prompts don't run on window close.

### 6. Startup timing (warm, debug build)

From entering `RunWinMain` to `on_load_end`: top view (data URL) 220–250 ms, a real page
(example.com) 270–330 ms. Cold start not measured (needs a reboot); Task 17 measures both.

### 7. Family filter hooks

- **Forced DoH works through the global preference manager**:
  `preference_manager_get_global().set_preference("dns_over_https.mode", "secure")` and
  `("dns_over_https.templates", "<template>")`. They aren't on the request context
  (`has_preference` = 0 there).
- **Crate pitfall**: pass a non-empty error string (`CefString::from("-")`). With
  `CefString::default()` the crate passes a null pointer and `set_preference` returns 0
  without doing anything.
- Verified: with template `https://example.org/dns-query` (a server that doesn't speak DoH),
  `https://www.wikipedia.org/` failed with `ERR_NAME_NOT_RESOLVED`, with no fallback. With
  `https://doh.cleanbrowsing.org/doh/family-filter/`, `https://www.mozilla.org/` loaded.
- The values persist in Chromium's Local State. Brisk reapplies them at every startup in
  `on_context_initialized`, before creating any browser.
- Chrome policies: `Settings.chrome_policy_id = "SOFTWARE\\Policies\\Brisk"` makes CEF read
  policies from that registry key, but `HKCU\SOFTWARE\Policies` needs admin rights to write.
  Not used in v1. It's a possible later hardening step (a parent-run elevated setup could lock
  `DnsOverHttpsMode` so a standard-account child can't change it).
- DevTools: Alloy has no F12 handling and no Inspect item by default; Task 15 still swallows
  the shortcuts and strips the switches.

### 8. Family filter sources

- HaGeZi NSFW list, domains only (no subdomains, `#` comments, one domain per line):
  `https://raw.githubusercontent.com/hagezi/dns-blocklists/main/wildcard/nsfw-onlydomains.txt`.
  It had 315,199 entries on 2026-12-22. GPL-3.0 licensed, updated daily.
  **Licensing**: ship it as a separate data file next to the executable (with its license
  notice), loaded at runtime; don't compile it into `brisk.exe` with `include_str!`.
- DuckDuckGo: `kp=1` = Safe Search "On" (verified on DuckDuckGo's URL parameters page;
  `kp=-1` moderate, `kp=-2` off).
- Google: the documented way to lock SafeSearch is mapping Google hosts to
  `forcesafesearch.google.com` (support.google.com/websearch/answer/186669). The `safe=active`
  parameter wasn't found on an official page; keep it as a second layer only.
- YouTube: header `YouTube-Restrict: Strict`, and/or mapping to `restrict.youtube.com`, for
  www.youtube.com, m.youtube.com, youtubei.googleapis.com, youtube.googleapis.com,
  www.youtube-nocookie.com (Google Workspace admin docs).
- Bing: `adlt=strict` / `strict.bing.com` not verified on an official page; CleanBrowsing's
  docs say it maps Bing to strict.bing.com. Keep `adlt=strict` as a best-effort layer.
