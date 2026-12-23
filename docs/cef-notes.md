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

### 7b. Lens: where the rating is set (Trust Layer Phase 1)

- The display handler's `on_address_change` (main frame only) sets the tab's `lens` from
  `trust_runtime::lens_for(url)` next to the address itself, so every address change,
  including same-document navigations and the switch to `brisk://blocked/`, updates the
  badge with the next state push. Working out a rating is a hash lookup; it makes no request.
- The family updater thread (every 6 hours) now makes a second download after the blocklist
  step: `data/ratings.txt` from the repository's `main` branch, when the saved copy is missing
  or a week old (30 s timeout, 5 MiB cap). Both downloads use `net::agent`, which sets the
  User-Agent `Brisk/<version> (+https://github.com/jpviola/Brisk)` and keeps no cookies.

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

## Lite spikes (Lite plan, Task 1)

Checked on 2026-12-22 with throwaway code; none of it is kept in the repo.

### 1. Excalidraw offline under the strict CSP: works, no relaxation needed

- `@excalidraw/excalidraw` 0.18.1 with `react`/`react-dom` 18.3.1, built with Vite, served from a
  temporary `brisk://spike/` page under the normal CSP (`default-src 'self'; img-src 'self' https:
  http: data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'`).
- The canvas renders, Excalifont and the CJK font (Xiaolai) load, and `exportToSvg` and
  `exportToBlob` (PNG) both work. No CSP violation and no request to the internet was logged.
  Excalidraw's fallback font URL (esm.sh) is only tried if a local font fails, and the CSP blocks it.
- **The draw page keeps the strict CSP.** No `unsafe-eval`, `wasm-unsafe-eval` or inline styles.
- **Serving needs:** set `window.EXCALIDRAW_ASSET_PATH = "/"` before importing Excalidraw. Copy
  `node_modules/@excalidraw/excalidraw/dist/prod/fonts/` into the build output. Fonts are fetched
  as `/fonts/<Family>/<file>.woff2`, so the draw page's file rule must allow that one extra folder
  level under `/fonts/`. Types used: `.js`, `.css`, `.woff2` (all already served).
- **Size:** the built page is about 21 MB: 141 JS chunks, many of them Mermaid/KaTeX for
  "text to diagram", plus 238 font files, mostly Chinese/Japanese subsets. Embedded with
  `include_dir!`, brisk.dll grows by about 21 MB. That is mapped, not read at start, so startup
  doesn't change.
- **Worker:** Excalidraw's font-subsetting worker fails when rebundled by Vite ("document is not
  defined") and Excalidraw falls back to the main thread. Export still works. Fixing the worker
  build is optional (Task 10, builder's call).

- **Built (Task 10):** the draw page gets its own CSP (`pages::DRAW_CSP`): the same as every
  other page except `img-src 'self' data: blob:`. It adds `blob:` for pasted pictures and drops
  `https:`/`http:` (the draw page never shows web images). Every other page keeps the strict
  policy. The fonts are copied to `ui/dist/fonts/` by a small Vite plugin and served only on
  `brisk://draw/fonts/<Family>/<file>.woff2`. Excalidraw itself loads only when a drawing opens
  (dynamic import); the draw page's own script at start is about 4 KB.

### 2. `fetch()` to `brisk://` needs `FETCH_ENABLED`

- With the scheme registered as `STANDARD | SECURE | CORS_ENABLED`, `fetch("brisk://...")` fails:
  "URL scheme "brisk" is not supported".
- Adding `SchemeOptions::FETCH_ENABLED` fixes it. A GET returned the file (200), and a POST with a
  200 KB body reached Brisk's scheme handler.
- Consequence: once fetch is enabled, a web page could also send requests to `brisk://` (a no-cors
  POST still reaches the handler). The frame check in Task 9 is therefore required, not optional.

### 3. Reminders while Brisk is closed: work, no fallback needed

Scratch exe: AppUserModelID + Start menu shortcut + HKCU protocol + `ScheduledToastNotification`
(`windows` crate 0.62).

- A scheduled toast appears with the exe closed. Clicking it (or its "Open" button) launches
  `"<exe>" "<scheme>:reminder/<id>"`.
- `scenario="reminder"` with two actions (Open = protocol, Dismiss = system) keeps the toast on
  screen until handled. Use it for Brisk's reminders.
- **The shortcut must exist and be indexed by the Start menu before Windows shows the app's
  toasts.** That takes a few seconds; `Get-StartApps` lists the AppID once it's done. Toasts sent
  before that are dropped silently: they leave the schedule but aren't shown or kept in the
  notification centre, and `ToastNotifier.Setting` fails with "Element not found".
  → Create the identity at first launch, long before any reminder is due.
- **Rewriting the shortcut just before a scheduled toast fires also drops that toast.**
  → Write the shortcut only when it's missing or points elsewhere (as the plan says).
- Also registered `HKCU\Software\Classes\AppUserModelId\<id>` with `DisplayName`. It's harmless,
  and it sets the name shown on the toast. Keep it.
- One click produced two launches with the same argument → handling an activation must be
  idempotent.
- Windows features used: `UI_Notifications`, `Data_Xml_Dom`, `Foundation`,
  `Foundation_Collections`, `Win32_UI_Shell`, `Win32_UI_Shell_PropertiesSystem`, `Win32_System_Com`,
  `Win32_System_Com_StructuredStorage`, `Win32_Storage_EnhancedStorage`, `Win32_System_Registry`,
  `Win32_Security`, `Win32_Foundation`, `Win32_System_Variant`. `PROPVARIANT::from(&str)` works for
  `PKEY_AppUserModel_ID`.
- `ToastNotifier.Setting` returns 0 (enabled) once the app is registered: a cheap check to log.

### 4. PDF engine and password protection: PDFium + lopdf

- PDFium: prebuilt from the pdfium-binaries project, `pdfium-win-x64.tgz` (chromium/8218,
  161.0.8218.0), at `C:/brisk-build/pdfium/bin/pdfium.dll`. Built with `pdf_enable_v8 = false` and
  `pdf_enable_xfa = false`, so PDF JavaScript can't run. `pdfium-render` 0.9.8 binds to it.
- **Protect: lopdf 0.48** `Document::encrypt` with `EncryptionVersion::V5` (AES-256, one
  `Aes256CryptFilter` named `StdCF` for streams and strings, a random 32-byte file key, the same
  password as user and owner, printing and copying allowed). It works on bytes saved by PDFium.
  Afterwards PDFium refuses the file without the password or with a wrong one (`PasswordError`)
  and opens it with the right one; Edge shows its password prompt.
- **Unlock: lopdf** `Document::load_with_password(path, pw)` (a wrong password gives
  `InvalidPassword`), then `trailer.remove(b"Encrypt")`, `encryption_state = None`, and save.
  PDFium then opens it without a password.
  - Not PDFium: `pdfium-render` hard-codes the save flags to 0, so `FPDF_REMOVE_SECURITY` can't be
    used, and a saved copy stays encrypted.
  - Not `Document::load` + `decrypt`: on an encrypted file this produced a document with no objects.
- A plain lopdf load/save round trip of a PDFium-made file opens fine in PDFium.
- Brisk Lite ships **no Unlock** (the owner's decision, Task 12). A file written from a document
  opened with a password is locked with that password again: PDFium keeps the original
  encryption when it can, and Brisk re-locks with AES-256 after edits that rebuild the file
  (moving pages, filling forms, Compress).
- Form fields are read and set with lopdf (`/V`, `/AS`, `/NeedAppearances true`), since
  pdfium-render can't set a choice field. PDFium redraws the filled fields from those values.
- PDFium reports AES-256 files (security handler revision 6) as an unknown revision, not as
  unprotected.
- Pages taken out of a locked file (Split) are locked with the same password when saved.
- Editing commands take points on the page **as shown** (rotation applied, origin bottom-left),
  the same sizes `DocInfo.pages` reports; the engine turns them into the page's own coordinates
  and turns text and pictures so they show upright on rotated pages (Task 13).

### 5. The PDF page and Edit PDF (Task 13)

- The engine starts on the first PDF call, not at startup. pdfium.dll loads from next to
  `brisk.exe`; debug builds fall back to `C:/brisk-build/pdfium/bin/pdfium.dll`.
  `scripts/bundle.ps1` copies it into the release bundle.
- Engine calls run in order on one bridge thread; results go back to the UI thread with a posted
  task. The page's busy note shows when a call takes over 300 ms.
- Open, Merge and Images to PDF use `BrowserHost::run_file_dialog` (filters `PDF files|.pdf` and
  `Pictures|.png;.jpg;.jpeg;.webp`); Save as uses its SAVE mode.
- Each PDF page owns its documents; a message naming another page's document is ignored. A page
  reload (`pdfReady`) or closing its tab closes them. PDF tabs never sleep, since their documents
  live only in memory.
- Edit PDF: `on_resource_response` marks a tab `isPdf` from its main-frame mime type, and every
  later main-frame response clears it. `BrowserHost::start_download(url)` then fetches the file
  with the tab's cookies; `on_before_download` recognises the URL and saves without a dialog to
  `%LOCALAPPDATA%\Brisk\tmp\`, and `on_download_updated` opens a new PDF tab with it when it
  completes. `tmp\` is emptied at start, and a handed-over file is deleted once read.
- Merging protected files isn't offered: open the protected file on its own, then use Add PDFs.
