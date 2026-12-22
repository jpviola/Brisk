# Brisk Browser Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Brisk, a fast, minimal Windows family web browser on CEF/Chromium that blocks pornography by default, with an HTML/CSS top bar and a Rust core.

**Architecture:** One Rust executable runs every CEF process. A CEF Views window stacks a small "UI view" (our top bar, loaded from `brisk://ui/`) over one browser view per awake tab. All state and logic (tabs, input classification, suggestions, history, session, settings, message protocol, and the family filter: domain matching, SafeSearch rewriting, PIN, family config) lives in a CEF-free crate, `brisk-core`, which is unit-tested. The `brisk` crate wires that logic to CEF: every network request passes through the filter, and Chromium's DNS is forced to a family DoH service.

**Tech Stack:** Rust 1.100 (stable), `cef` crate `=158.1.1` (tauri-apps/cef-rs, Chromium 158), `rusqlite` (bundled), `serde`/`serde_json`, `url`, `include_dir`, `argon2`, `ureq` (rustls), `windows` (DPAPI); TypeScript + Vite + Vitest for the interface; Windows 11 x64.

**Spec:** [docs/superpowers/specs/2026-12-22-cef-browser-design.md](../specs/2026-12-22-cef-browser-design.md). Read it before starting any task.

## Global Constraints

- Windows 11 x64 only. Commands are PowerShell.
- Pin `cef = "=158.1.1"`. Upgrading Chromium = bump the crate + re-bundle, as its own change.
- Build output stays outside OneDrive: `.cargo/config.toml` sets `[build] target-dir = "C:/brisk-build/target"`. CEF binaries go to `$env:USERPROFILE/.local/share/cef` with `CEF_PATH` pointing there. The cef-rs checkout goes to `C:/brisk-build/cef-rs`.
- Chromium's sandbox is on in every build we call done (the crate's `sandbox` feature).
- No telemetry. The only network request our own code makes is the weekly blocklist download; everything else is pages the user loads.
- Data directory: `%LOCALAPPDATA%\Brisk\` (history DB `brisk.db`, `settings.json`, `family.json` (DPAPI-protected), `blocklist.txt`, CEF cache under `cache\`).
- Default search template: `https://duckduckgo.com/?q={query}&kp=1`. Default sleep timeout: 30 minutes.
- Family filter fails closed: if the DNS service is unreachable, pages don't load; if the list download fails, the previous list (or the built-in snapshot) stays; if `family.json` is missing or tampered with, the strictest defaults apply.
- DoH templates: CleanBrowsing Family `https://doh.cleanbrowsing.org/doh/family-filter/` (default), Cloudflare for Families `https://family.cloudflare-dns.com/dns-query`. Mode "secure" (no fallback).
- PIN: 4–6 ASCII digits, Argon2id hash with a 16-byte random salt. Lockout after 5 consecutive failures: 5 minutes, then doubling on each further failure, capped at 24 hours. The lockout state persists across restarts.
- Domain check under 50 µs per URL; startup with the list loaded still under 1 s.
- Suggestions: at most 8 items; returned within 30 ms with 100,000 history entries (release build).
- Closed-tab stack keeps the last 25 tabs.
- Session save debounced to at most once per second, plus on exit.
- UI view height: 76 px at 100% scaling (CSS px; CEF Views scales for DPI).
- Interface: plain TypeScript and CSS, no framework. Light/dark follows Windows (`prefers-color-scheme`).
- The JS bridge exists only in frames whose URL is `brisk://ui/`, `brisk://newtab/`, `brisk://blocked/`, `brisk://family/` or `brisk://setup/`, and each page may send only its own message types.
- Every commit message ends with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **Odd or dangerous address bar input** (`javascript:alert(1)`, `data:text/html,...`, `C++ tutorial`, `3.14`, an IDN like `münchen.de`, 2,000-character input): script and data schemes are searched, never executed; IDNs navigate; nothing panics. Tests in Task 2.
2. **Web pages reaching our internals** (a site calling `window.brisk`, linking to `brisk://ui/`, or sending a malformed or 10 MB bridge message): the bridge is absent outside `brisk://` pages, web-initiated navigation to any `brisk://` URL is blocked, and bad messages are dropped. Tests in Tasks 5 and 7.
3. **Edge tab operations** (closing the last tab, closing the active tab, Ctrl+Shift+T with an empty stack, Ctrl+9 with one tab, moving a tab to an out-of-range index, activating a sleeping tab): each has a defined result. Tests in Task 3.
4. **First run and damaged files** (no data folder, `settings.json` with invalid JSON or a bad search template, a session saved with zero tabs, a DB from an interrupted write): the browser starts with defaults and one new tab, and never crashes. Tests in Task 4.
5. **Filter bypass tricks** (uppercase host, a trailing dot `example-adult.com.`, deep subdomains `a.b.example-adult.com`, `user:pass@` in the URL, punycode and Unicode forms of the same host, a public IP literal, `ws://` to a blocked host, a redirect chain ending on a blocked host, a pop-up without a click, `safe=off` added to a Google search by hand): all blocked or forced strict. Tests in Tasks 13 and 15.

(Unusual page metadata, such as an empty or 500-character title, is covered by tests in Task 6.)

---

## File Structure

```
Cargo.toml                      workspace: members crates/brisk, crates/brisk-core
.cargo/config.toml              target-dir outside OneDrive
.gitignore                      /ui/node_modules, /ui/dist, target
crates/brisk-core/
  src/lib.rs                    re-exports
  src/input.rs                  URL vs search classification
  src/tabs.rs                   TabModel: order, active tab, closed stack, sleep
  src/storage.rs                SQLite history + session
  src/settings.rs               settings.json load/save with defaults
  src/suggest.rs                merge tabs + history + search entry
  src/protocol.rs               bridge messages (serde), parsing limits
  src/pages.rs                  brisk:// asset mapping, bridge + navigation rules
  src/debounce.rs               session save debouncer
  src/family/mod.rs             re-exports
  src/family/matcher.rs         DomainSet, Filter, Verdict
  src/family/safesearch.rs      search URL rewriting, YouTube header
  src/family/pin.rs             PIN format, Argon2id hash, lockout guard
  src/family/config.rs          FamilyConfig, DnsChoice, seal/unseal via a Protector
  src/family/blocklist.rs       update rules (due, accept)
crates/brisk/
  build.rs                      requires ui/dist, rerun-if-changed
  src/main.rs                   execute_process, settings, initialize, run loop
  src/app.rs                    CEF App + BrowserProcessHandler + RenderProcessHandler
  src/window.rs                 Views window, UI view, content views, overlay height
  src/scheme.rs                 brisk:// scheme handler serving embedded assets
  src/bridge_renderer.rs        injects window.brisk in allowed frames (renderer process)
  src/bridge_browser.rs         receives process messages, dispatches, sends to UI
  src/controller.rs             owns TabModel/Store/Settings; applies commands to CEF browsers
  src/handlers/mod.rs           Client implementation combining the handlers below
  src/handlers/keyboard.rs      global shortcuts
  src/handlers/life_span.rs     popups -> tabs, browser created/closed
  src/handlers/display.rs       title, url, favicon, audible
  src/handlers/load.rs          loading state, history recording
  src/handlers/request.rs       brisk:// navigation blocking
  src/handlers/download.rs      default Save As in Downloads
  src/handlers/find.rs          find results -> UI
  src/handlers/resource.rs      filter + SafeSearch on every request and redirect
  src/handlers/context_menu.rs  removes Inspect / View source
  src/family_runtime.rs         DPAPI Protector, DoH prefs, list loading and weekly update, unlock tokens
  assets/blocklist-snapshot.txt built-in list (refreshed by scripts/update-snapshot.ps1)
ui/
  package.json, tsconfig.json, vite.config.ts
  topbar/index.html, topbar/main.ts, topbar/style.css
  topbar/tabstrip.ts            render tabs, drag reorder
  topbar/addressbar.ts          address bar state machine (pure) + DOM binding
  topbar/findbar.ts             find bar
  newtab/index.html, newtab/main.ts, newtab/style.css
  blocked/, family/, setup/     block screen, family settings, first-run PIN setup
  shared/pinpad.ts              PIN entry component
  shared/protocol.ts            TS mirror of protocol.rs
  shared/bridge.ts              send/onMessage wrapper
  shared/format.ts              tab label, truncation
  tests/*.test.ts               Vitest
docs/cef-notes.md               findings from Task 1: exact cef crate API used
docs/manual-checklist.md        Windows manual test checklist
```

---

### Task 1: Repository setup and foundation check

This task decides the window layout. Do it before anything else and record what you find.

**Files:**
- Create: `Cargo.toml`, `.cargo/config.toml`, `.gitignore`, `crates/brisk/Cargo.toml`, `crates/brisk/src/main.rs`, `crates/brisk-core/Cargo.toml`, `crates/brisk-core/src/lib.rs`, `docs/cef-notes.md`

**Interfaces:**
- Produces: `docs/cef-notes.md` with the answers below. Every later CEF task follows it for exact crate type and function names.

- [ ] **Step 1: Initialize the repo.** Run `git init` in the project root. Create the workspace `Cargo.toml` (resolver 2, the two members), `.cargo/config.toml` with the target dir from Global Constraints, and `.gitignore`. Add the spec and plan files to the first commit.
- [ ] **Step 2: Get CEF and the sample running.** Clone `https://github.com/tauri-apps/cef-rs` into `C:/brisk-build/cef-rs` and check out the tag or commit matching crate `158.1.1`. Run `cargo run -p export-cef-dir -- --force $env:USERPROFILE/.local/share/cef`, then set `CEF_PATH` (user env var) and add it to `PATH`. Run `cargo run --bin bundle-cef-app -- cefsimple -o target/bundle` with the sandbox feature on.
  Expected: `target/bundle/cefsimple.exe` opens a window showing a web page; `chrome://sandbox` in it shows the renderer sandboxed.
- [ ] **Step 3: Spike in `crates/brisk`.** Make `brisk` a bin depending on `cef = { version = "=158.1.1", features = ["sandbox"] }`. Build a Views top-level window holding two browser views stacked vertically: a top one 76 px tall loading `data:text/html,<h1>bar</h1>` and a bottom one loading `https://example.com`, filling the rest. Then try making the bottom view Chrome style and the top one Alloy style. Then try an overlay view whose height can change at runtime.
- [ ] **Step 4: Write `docs/cef-notes.md`.** Answer each, with the exact crate items used:
  1. Do Views windows with browser views work on Windows through the crate? (If not: use the Win32 fallback from the spec. Note which `WindowInfo` call makes a child browser.)
  2. Can Chrome-style page views and an Alloy-style UI view share one window? If not, which prompts are missing in Alloy (permission prompts, JS dialogs, PDF, print)?
  3. How to show/hide a browser view and how to change the overlay height.
  4. How our own crate is bundled (`bundle-cef-app` arguments or equivalent), and where the sandbox `bootstrap.exe` ends up.
  5. Names of: `execute_process`, `initialize`, `run_message_loop`, `quit_message_loop`, scheme registration (`on_register_custom_schemes`), `register_scheme_handler_factory`, process messages (`ProcessMessage`, `Frame::send_process_message`), `on_context_created`, V8 function creation, `Frame::execute_java_script`, and the Client handler traits.
  6. Measured: cold and warm start to first paint of the top view.
  7. Family filter hooks:
     - Setting DoH via the global request context's `set_preference` (`dns_over_https.mode` = `"secure"`, `dns_over_https.templates` = the template). Confirm with `chrome://net-internals/#dns` or by loading a domain CleanBrowsing blocks and seeing it fail. These preference names are unverified, so check them against Chromium 158.
     - Names of the resource request handler hooks (`on_before_resource_load`, `on_resource_redirect`, changing a request's URL and headers).
     - `on_before_popup`'s user-gesture parameter.
     - The context menu handler.
     - `on_before_command_line_processing`.
     - How to stop DevTools from opening.
  8. Family filter sources, verified on their official pages:
     - the HaGeZi NSFW list's plain-domain URL and license
     - Google `safe=active`, Bing `adlt=strict`, DuckDuckGo `kp=1`
     - the YouTube hosts that take `YouTube-Restrict: Strict`
     Write the confirmed values into `docs/cef-notes.md`. Tasks 13–15 use them, and replace any value in this plan that turns out wrong.
- [ ] **Step 5: Verify.** Run the bundled `brisk.exe`. Expected: both views visible, the page view scrolls, closing the window exits the process (no stray `brisk.exe` in Task Manager).
- [ ] **Step 6: Commit** `docs/cef-notes.md`, workspace files and the spike: `git commit -m "Set up workspace and verify CEF on Windows"`.

---

### Task 2: Address bar input classification

**Files:**
- Create: `crates/brisk-core/src/input.rs`
- Modify: `crates/brisk-core/src/lib.rs`, `crates/brisk-core/Cargo.toml` (add `url`, `percent-encoding`)
- Test: inline `#[cfg(test)] mod tests` in `input.rs`

**Interfaces:**
- Produces:
  - `pub enum Input { Url(String), Search(String) }` (derive Debug, Clone, PartialEq)
  - `pub fn classify(raw: &str) -> Option<Input>`: `None` for empty or whitespace-only input; trims; `Url` holds the normalized URL.
  - `pub fn search_url(template: &str, query: &str) -> String`: replaces `{query}` with the query percent-encoded as a URL component (space becomes `%20`).
  - `pub fn resolve(raw: &str, template: &str) -> Option<String>`: the URL to load.

Rules:
- A URL if it has a scheme in the allowlist `http`, `https`, `file`, `about`, `chrome`, `brisk`, `view-source`. Any other scheme (including `javascript:` and `data:`) means a search.
- Otherwise a URL if it has no whitespace and is `localhost` or an IPv4 address (optional `:port` and path), or is `host.tld` where the TLD is 2+ letters (optional port, path, query). `https://` is prepended, but `http://` for `localhost` and IP addresses. This is a deviation from the spec, which says https for every bare host: local dev servers rarely speak https. The owner should be told about it.
- Anything else is a search.

- [ ] **Step 1: Write the failing tests.**

```rust
#[test] fn bare_domain() { assert_eq!(classify("example.com"), Some(Input::Url("https://example.com/".into()))); }
#[test] fn domain_with_path_and_query() { assert_eq!(classify("example.com/a?b=1"), Some(Input::Url("https://example.com/a?b=1".into()))); }
#[test] fn keeps_explicit_scheme() { assert_eq!(classify("http://foo.dev/x"), Some(Input::Url("http://foo.dev/x".into()))); }
#[test] fn localhost_port_gets_http() { assert_eq!(classify("localhost:3000"), Some(Input::Url("http://localhost:3000/".into()))); }
#[test] fn ip_gets_http() { assert_eq!(classify("192.168.1.1/admin"), Some(Input::Url("http://192.168.1.1/admin".into()))); }
#[test] fn internal_schemes() { assert!(matches!(classify("chrome://sandbox"), Some(Input::Url(_)))); assert!(matches!(classify("about:blank"), Some(Input::Url(_)))); }
#[test] fn idn_domain() { assert_eq!(classify("münchen.de"), Some(Input::Url("https://xn--mnchen-3ya.de/".into()))); }
#[test] fn words_are_search() { assert_eq!(classify("rust lang"), Some(Input::Search("rust lang".into()))); }
#[test] fn decimal_is_search() { assert_eq!(classify("3.14"), Some(Input::Search("3.14".into()))); }
#[test] fn javascript_is_search() { assert_eq!(classify("javascript:alert(1)"), Some(Input::Search("javascript:alert(1)".into()))); }
#[test] fn data_is_search() { assert!(matches!(classify("data:text/html,<b>x</b>"), Some(Input::Search(_)))); }
#[test] fn empty_is_none() { assert_eq!(classify("   "), None); }
#[test] fn trims() { assert_eq!(classify("  example.com  "), Some(Input::Url("https://example.com/".into()))); }
#[test] fn long_input_no_panic() { let s = "a ".repeat(1000); assert!(matches!(classify(&s), Some(Input::Search(_)))); }
#[test] fn search_encoding() { assert_eq!(search_url("https://duckduckgo.com/?q={query}", "c++ & ñ"), "https://duckduckgo.com/?q=c%2B%2B%20%26%20%C3%B1"); }
#[test] fn resolve_search() { assert_eq!(resolve("hello world", "https://s.test/?q={query}"), Some("https://s.test/?q=hello%20world".into())); }
```

- [ ] **Step 2: Run** `cargo test -p brisk-core input`. Expected: FAIL (items not defined).
- [ ] **Step 3: Implement** `classify`, `search_url`, `resolve` in `input.rs`, using `url::Url::parse` for normalization (which also handles IDN to punycode).
- [ ] **Step 4: Run** `cargo test -p brisk-core input`. Expected: all PASS.
- [ ] **Step 5: Commit** `git commit -m "Add address bar input classification"`.

---

### Task 3: Tab model

**Files:**
- Create: `crates/brisk-core/src/tabs.rs`
- Test: inline tests in `tabs.rs`

**Interfaces:**
- Produces:
  - `pub type TabId = u64;`
  - `pub struct Tab { pub id: TabId, pub url: String, pub title: String, pub favicon_url: Option<String>, pub loading: bool, pub can_go_back: bool, pub can_go_forward: bool, pub asleep: bool, pub audible: bool, pub last_viewed_ms: u64 }` (Debug, Clone, Serialize with camelCase)
  - `pub struct TabModel` with:
    - `new() -> Self`
    - `open(&mut self, url: &str, activate: bool, now_ms: u64) -> TabId`: appends at the end.
    - `open_after(&mut self, opener: TabId, url: &str, activate: bool, now_ms: u64) -> TabId`: inserts right after `opener` (popups and `target=_blank`).
    - `close(&mut self, id: TabId) -> CloseResult`, where `pub enum CloseResult { Activated(Option<TabId>), WasLast, NotFound }`. Closing the active tab activates the right neighbour, else the left. `Activated(None)` means a background tab was closed. `WasLast` means the window should close. The closed tab (url, title, index) is pushed onto a stack capped at 25.
    - `reopen_closed(&mut self, now_ms: u64) -> Option<TabId>`: reopens at the original index (clamped), active and asleep (the controller loads it). Returns `None` if the stack is empty.
    - `activate(&mut self, id: TabId, now_ms: u64) -> Option<Activation>`, where `pub struct Activation { pub id: TabId, pub needs_wake: bool }`. Sets `last_viewed_ms` on both the old and new active tab.
    - `move_tab(&mut self, id: TabId, to_index: usize)`: clamps `to_index`.
    - `next(&self) -> Option<TabId>`, `prev(&self) -> Option<TabId>`: wrap around.
    - `nth(&self, n: usize) -> Option<TabId>`: 1-based. `n >= 9` means the last tab.
    - `tabs_to_sleep(&self, now_ms: u64, timeout_ms: u64) -> Vec<TabId>`: not active, not asleep, not audible, and `now_ms - last_viewed_ms >= timeout_ms`.
    - `set_asleep(&mut self, id: TabId, asleep: bool)`, `update(&mut self, id: TabId, f: impl FnOnce(&mut Tab))`, `get(&self, id) -> Option<&Tab>`, `active(&self) -> Option<TabId>`, `tabs(&self) -> &[Tab]`, `len(&self) -> usize`
    - `restore(tabs: Vec<(String, String)>, active_index: usize, now_ms: u64) -> Self`: all tabs asleep except the active one.

- [ ] **Step 1: Write the failing tests.** Names and assertions:
  - `close_active_activates_right_neighbour`: tabs A,B,C, active B; `close(B)` → `Activated(Some(C))`.
  - `close_rightmost_active_activates_left`: active C; `close(C)` → `Activated(Some(B))`.
  - `close_background_keeps_active`: active A; `close(C)` → `Activated(None)`, active still A.
  - `close_last_tab_reports_was_last`: one tab; `close` → `WasLast`, `len() == 0`.
  - `close_unknown_is_not_found`.
  - `reopen_restores_index_and_url`: close B (index 1), `reopen_closed` → new id at index 1 with B's url, active, `asleep == true`.
  - `reopen_with_empty_stack_is_none`.
  - `closed_stack_capped_at_25`: open and close 30 tabs; 25 reopens succeed, the 26th returns `None`.
  - `nth_9_is_last_even_with_one_tab`: one tab → `nth(9) == Some(that)`; `nth(2) == None`.
  - `next_and_prev_wrap`.
  - `move_tab_clamps_out_of_range`: `move_tab(A, 99)` puts A last.
  - `open_after_inserts_next_to_opener`.
  - `activate_sleeping_tab_needs_wake`: `set_asleep(B, true)`; `activate(B)` → `needs_wake == true`.
  - `sleep_candidates_respect_rules`: timeout 30 min = 1_800_000 ms; the active, audible and recently viewed tabs are excluded; one old background tab is returned.
  - `restore_marks_inactive_tabs_asleep`.
- [ ] **Step 2: Run** `cargo test -p brisk-core tabs`. Expected: FAIL.
- [ ] **Step 3: Implement** `TabModel` in `tabs.rs` (a `Vec<Tab>` for order, `VecDeque` for the closed stack, a counter for ids).
- [ ] **Step 4: Run** `cargo test -p brisk-core tabs`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add tab model"`.

---

### Task 4: Storage, settings and the save debouncer

**Files:**
- Create: `crates/brisk-core/src/storage.rs`, `crates/brisk-core/src/settings.rs`, `crates/brisk-core/src/debounce.rs`
- Modify: `crates/brisk-core/Cargo.toml` (add `rusqlite` with `bundled`, `serde`, `serde_json`, `tempfile` dev-dependency)

**Interfaces:**
- Produces:
  - `pub struct HistoryEntry { pub url: String, pub title: String, pub visit_count: u32, pub last_visit_ms: u64 }`
  - `pub struct SessionTab { pub url: String, pub title: String }`, `pub struct Session { pub tabs: Vec<SessionTab>, pub active_index: usize }`
  - `pub struct Store` with:
    - `open(path: &Path) -> rusqlite::Result<Store>`: creates the schema; WAL mode. If the file is unreadable or corrupt, renames it to `brisk.db.corrupt-<ms>` and creates a fresh one.
    - `open_in_memory() -> rusqlite::Result<Store>`
    - `record_visit(&self, url: &str, title: &str, now_ms: u64) -> rusqlite::Result<()>`: upsert; `visit_count += 1`. Ignores URLs whose scheme isn't `http`, `https` or `file` (returns `Ok`).
    - `update_title(&self, url: &str, title: &str) -> rusqlite::Result<()>`
    - `search_history(&self, text: &str, limit: usize) -> rusqlite::Result<Vec<HistoryEntry>>`: case-insensitive substring match on url or title, ordered by `visit_count DESC, last_visit_ms DESC`. Escape `%` and `_` in `text`.
    - `most_visited(&self, limit: usize) -> rusqlite::Result<Vec<HistoryEntry>>`
    - `save_session(&self, s: &Session) -> rusqlite::Result<()>`: in one transaction.
    - `load_session(&self) -> rusqlite::Result<Option<Session>>`: `None` if there's no session or it has zero tabs. `active_index` is clamped to the tab count.
  - `pub struct Settings { pub search_template: String, pub sleep_timeout_minutes: u64 }`, with `Default` per Global Constraints; serde camelCase.
    - `Settings::load(path: &Path) -> Settings`: missing file or invalid JSON → default. A `search_template` that doesn't start with `https://` or lacks `{query}` → default template. `sleep_timeout_minutes == 0` → 30. Never panics.
    - `Settings::save(&self, path: &Path) -> std::io::Result<()>`: write to `settings.json.tmp`, then rename.
  - `pub struct Debouncer { interval_ms: u64, last_ms: Option<u64>, dirty: bool }`, with `new(interval_ms)`, `mark_dirty(&mut self)`, and `should_fire(&mut self, now_ms: u64) -> bool` (true when dirty and at least the interval has passed since the last fire; clears dirty).

- [ ] **Step 1: Write the failing tests.**
  - `record_visit_increments_count`: two visits → `visit_count == 2`, `last_visit_ms` is the second time.
  - `record_visit_skips_internal_urls`: `brisk://newtab/`, `about:blank`, `chrome://sandbox` → no rows.
  - `search_is_case_insensitive_and_ranked`: rows with counts 5 and 2 both containing "Rust" → query "rust" returns the count-5 row first.
  - `search_escapes_wildcards`: query `"100%"` doesn't match `"1000"`.
  - `search_100k_under_30ms` (`#[ignore]`, run with `--release -- --ignored`): insert 100,000 rows; `search_history("exa", 8)` elapsed < 30 ms.
  - `session_round_trip` and `empty_session_loads_as_none`, `active_index_clamped`.
  - `corrupt_db_is_replaced`: write garbage bytes to `brisk.db`; `Store::open` succeeds and a `brisk.db.corrupt-*` file exists.
  - `settings_missing_file_is_default`, `settings_invalid_json_is_default`, `settings_bad_template_falls_back` (`"http://x/?q={query}"` and `"https://x/"` both → default template), `settings_round_trip`.
  - `debouncer_fires_at_most_once_per_interval`: interval 1000; mark at 0 → fires at 0; mark at 100 → not at 500, fires at 1000; not dirty → no fire at 5000.
- [ ] **Step 2: Run** `cargo test -p brisk-core`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement** the three modules. Schema: `history(url TEXT PRIMARY KEY, title TEXT, visit_count INTEGER, last_visit_ms INTEGER)`, plus an index on `(visit_count DESC, last_visit_ms DESC)`; `session(position INTEGER PRIMARY KEY, url TEXT, title TEXT, active INTEGER)`.
- [ ] **Step 4: Run** `cargo test -p brisk-core` and `cargo test -p brisk-core --release -- --ignored`. Expected: PASS. If the 30 ms test fails, switch `search_history` to an FTS5 trigram index for queries of 3+ characters (prefix match on url for shorter ones) and rerun.
- [ ] **Step 5: Commit** `git commit -m "Add history, session and settings storage"`.

---

### Task 5: Suggestions, bridge protocol and internal page rules

**Files:**
- Create: `crates/brisk-core/src/suggest.rs`, `crates/brisk-core/src/protocol.rs`, `crates/brisk-core/src/pages.rs`

**Interfaces:**
- Consumes: `Tab`, `TabId` (Task 3); `HistoryEntry` (Task 4); `classify` (Task 2).
- Produces:
  - `pub enum SuggestionKind { Tab, History, Search }`; `pub struct Suggestion { pub kind: SuggestionKind, pub title: String, pub url: String, pub tab_id: Option<TabId> }` (Serialize, camelCase; kind serialized lowercase)
  - `pub fn suggest(text: &str, tabs: &[Tab], history: &[HistoryEntry], template: &str) -> Vec<Suggestion>`: open tabs whose title or url contains the text (case-insensitive, at most 3), then history entries whose url isn't already listed, then one `Search` entry ("Search for …", url from `search_url`) when the text classifies as a search. At most 8 in total, and the search entry is always kept when present. Empty text → empty list.
  - `protocol.rs`:
    - `pub enum UiMessage` (Deserialize, `#[serde(tag = "type", rename_all = "camelCase")]`): `Ready`, `Navigate { input: String }`, `NewTab`, `CloseTab { tab_id: TabId }`, `ActivateTab { tab_id: TabId }`, `MoveTab { tab_id: TabId, to_index: usize }`, `Back`, `Forward`, `Reload`, `Stop`, `Suggest { text: String }`, `SetUiHeight { px: u32 }`, `Find { text: String, forward: bool }`, `StopFind`, `NewtabReady`. Fields are camelCase on the wire.
    - `pub enum RustMessage` (Serialize, same tagging): `State { tabs: Vec<Tab>, active_tab_id: Option<TabId> }`, `TabUpdated { tab: Tab }`, `Suggestions { text: String, items: Vec<Suggestion> }` (`text` echoes the query so the UI can drop stale replies), `FocusAddressBar`, `ShowFind`, `FindResult { count: u32, active_index: u32 }`, `MostVisited { items: Vec<HistoryEntry> }`.
    - `pub const MAX_MESSAGE_BYTES: usize = 65_536;`
    - `pub fn parse_ui_message(json: &str) -> Option<UiMessage>`: `None` if over the limit, invalid, or an unknown type.
    - `SetUiHeight.px` is clamped by the controller to 76..=600.
  - `pages.rs`:
    - `pub enum Page { TopBar, NewTab, Blocked, Family, Setup }`
    - `pub fn bridge_page(url: &str) -> Option<Page>`: `Some` only for scheme `brisk` with host `ui`, `newtab`, `blocked`, `family` or `setup`.
    - `pub fn message_allowed(page: Page, msg: &UiMessage) -> bool`: TopBar may send everything except the family messages; NewTab only `NewtabReady` and `Navigate`; Blocked only `AllowDomain` and `Navigate`; Family only `UnlockFamily`, `UpdateFamily` and `ChangePin`; Setup only `SetPin`. (The family message variants are added in Task 13; until then, Blocked, Family and Setup allow nothing.)
    - `pub fn asset_path(url: &str) -> Option<(String, &'static str)>`: maps to a path inside `ui/dist` plus a MIME type. `brisk://<host>/` → `<dir>/index.html` with `ui`→`topbar` and `newtab`, `blocked`, `family`, `setup` mapping to folders of the same name (the query string is ignored); `brisk://<host>/assets/<file>` → `assets/<file>`. Rejects `..`, backslashes and unknown hosts. MIME from extension: html, js, css, svg, png, woff2.
    - `pub fn content_navigation_allowed(to_url: &str, app_initiated: bool, debug_build: bool) -> bool`:
      - `brisk://ui`: never.
      - Any other `brisk://` URL: only when `app_initiated`.
      - `devtools://`: never.
      - `chrome://`: only `chrome://sandbox`, and only when `debug_build`.
      - Everything else: true.

- [ ] **Step 1: Write the failing tests.**
  - `suggest_orders_tabs_history_search` and `suggest_caps_at_8_keeping_search`: 3 matching tabs + 10 history rows → 8 items, the last one is `Search`.
  - `suggest_dedupes_tab_urls`: a history url equal to an open tab's url appears once.
  - `suggest_url_input_has_no_search_entry`: "example.com" → no `Search` item.
  - `suggest_empty_text_is_empty`.
  - `parse_navigate`: `{"type":"navigate","input":"x"}` → `Navigate { input: "x" }`; `parse_move_tab_camel_case`: `{"type":"moveTab","tabId":3,"toIndex":0}`.
  - `parse_rejects_unknown_and_malformed`: `{"type":"evil"}`, `not json`, `{"type":"closeTab"}` → `None`.
  - `parse_rejects_oversized`: a 70,000-byte string → `None`.
  - `serialize_state_shape`: `State` → JSON has `"type":"state"`, `"activeTabId"`, and tabs with `"faviconUrl"`.
  - `bridge_only_on_brisk_pages`: `brisk://ui/` → TopBar; `brisk://newtab/` → NewTab; `brisk://blocked/?domain=x` → Blocked; `https://ui/`, `brisk://evil/`, `https://example.com` → `None`.
  - `newtab_cannot_send_tab_commands`: `message_allowed(NewTab, &CloseTab{..}) == false`; `message_allowed(TopBar, &Navigate{..}) == true`.
  - `asset_paths`, `asset_rejects_traversal`: `brisk://ui/assets/../../secret` and `brisk://ui/assets/..%5Cx` → `None`.
  - `content_cannot_open_ui`, `web_cannot_link_to_newtab`, `app_can_open_newtab`, `normal_urls_allowed`, `devtools_never`, `chrome_pages_blocked_in_release` (`chrome://settings` false in both builds; `chrome://sandbox` true only with `debug_build`).
- [ ] **Step 2: Run** `cargo test -p brisk-core`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement** the three modules.
- [ ] **Step 4: Run** `cargo test -p brisk-core`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add suggestions, bridge protocol and internal page rules"`.

---

### Task 6: Top bar interface

**Files:**
- Create: `ui/package.json` (scripts: `dev`, `build`, `test` = `vitest run`), `ui/tsconfig.json` (strict), `ui/vite.config.ts` (multi-page inputs `topbar/index.html`, `newtab/index.html`; `base: "/"`; output `dist/` with shared `assets/`), `ui/shared/protocol.ts`, `ui/shared/bridge.ts`, `ui/shared/format.ts`, `ui/topbar/index.html`, `ui/topbar/main.ts`, `ui/topbar/style.css`, `ui/topbar/tabstrip.ts`, `ui/topbar/addressbar.ts`, `ui/topbar/findbar.ts`
- Test: `ui/tests/addressbar.test.ts`, `ui/tests/format.test.ts`, `ui/tests/tabstrip.test.ts`

**Interfaces:**
- Consumes: the wire format of `UiMessage` / `RustMessage` (Task 5), mirrored as TS union types in `shared/protocol.ts`.
- Produces:
  - `shared/bridge.ts`: `send(msg: UiMessage): void` (calls `window.brisk.send(JSON.stringify(msg))`; logs to the console when `window.brisk` is missing, so `npm run dev` works in a normal browser) and `onMessage(handler: (msg: RustMessage) => void): void` (installs `window.brisk.onMessage`).
  - `shared/format.ts`: `tabLabel(tab: Tab): string` (the title, or the URL host if the title is empty, or "New tab" for `brisk://newtab/`) and `truncate(s: string, max: number): string` (adds `…`).
  - `topbar/addressbar.ts`, a pure reducer: `type AbState = { text: string; url: string; open: boolean; items: Suggestion[]; highlighted: number /* -1 = none */ }` and `reduce(state: AbState, ev: AbEvent): { state: AbState; effects: UiMessage[] }`, where `AbEvent` is `{kind:"focus"} | {kind:"input", text} | {kind:"key", key} | {kind:"suggestions", items} | {kind:"urlChanged", url}`. The DOM binding calls `reduce`, sends `effects`, and sends `setUiHeight` with the dropdown's height when `open` changes.
  - The UI must call `send({type:"ready"})` on load.

Behaviour the reducer must implement:
- `input` sets the text, opens the dropdown and emits `suggest`.
- ArrowDown/ArrowUp move `highlighted` (wrapping, -1 included).
- Enter with a highlighted `tab` item emits `activateTab`; with another highlighted item it emits `navigate` with that item's url; with nothing highlighted it emits `navigate` with the text. Enter closes the dropdown.
- Escape closes the dropdown if it's open; otherwise it reverts the text to `url`.
- `urlChanged` updates `url`, and updates `text` only when the field isn't being edited (dropdown closed).

- [ ] **Step 1: Scaffold.** `npm create vite@latest` is not used. Write `package.json` by hand with `vite`, `vitest`, `typescript` and `jsdom` dev dependencies. Run `npm install` in `ui/`.
- [ ] **Step 2: Write the failing tests.**
  - `addressbar.test.ts`: `typing emits suggest and opens`; `arrow down then enter navigates to highlighted url`; `enter on tab suggestion activates the tab` (`{type:"activateTab", tabId: 7}`); `enter without highlight navigates typed text`; `escape closes then reverts`; `url change does not clobber text while editing`; `arrow keys wrap`.
  - `format.test.ts`: `empty title shows host` (`{title:"", url:"https://news.ycombinator.com/item?id=1"}` → `"news.ycombinator.com"`); `newtab label`; `truncate long title` (500 chars, max 60 → length 60, ends with `…`); `emoji title kept intact` (truncation never splits a surrogate pair: use `Array.from`).
  - `tabstrip.test.ts` (jsdom): `renders one element per tab with active class`; `close button sends closeTab`; `drop sends moveTab with target index`.
- [ ] **Step 3: Run** `npm test` in `ui/`. Expected: FAIL.
- [ ] **Step 4: Implement** the modules and the top bar layout: tabs on the left (each up to 220 px wide, shrinking evenly, minimum 72 px; favicon, label and close button; a spinner while loading; a dimmed look when asleep), the address bar in the middle, and back, forward and reload (which becomes stop while loading) on the right; a find bar row hidden until `showFind`. The total height is 76 px; the dropdown is drawn below it on a transparent page background. CSS custom properties for colours, plus a `prefers-color-scheme: dark` block.
- [ ] **Step 5: Run** `npm test` and `npm run build`. Expected: tests PASS; `ui/dist/topbar/index.html` and `ui/dist/assets/` exist. Also check `npm run dev` in a normal browser: the bar renders and the console logs sent messages.
- [ ] **Step 6: Commit** `git commit -m "Add top bar interface"`.

---

### Task 7: Window, internal pages and the bridge

**Files:**
- Create: `crates/brisk/build.rs`, `crates/brisk/src/app.rs`, `crates/brisk/src/window.rs`, `crates/brisk/src/scheme.rs`, `crates/brisk/src/bridge_renderer.rs`, `crates/brisk/src/bridge_browser.rs`, `crates/brisk/src/handlers/mod.rs`, `crates/brisk/src/handlers/request.rs`
- Modify: `crates/brisk/src/main.rs`, `crates/brisk/Cargo.toml` (add `brisk-core`, `include_dir`, `serde_json`, `dirs`)

**Interfaces:**
- Consumes: `docs/cef-notes.md` (Task 1); `asset_path`, `bridge_page`, `content_navigation_allowed`, `parse_ui_message`, `UiMessage`, `RustMessage` (Task 5).
- Produces:
  - `scheme.rs`: `pub static UI_DIST: include_dir::Dir` (embedding `ui/dist`) and the scheme handler factory for `brisk`, registered as standard + secure + CORS-enabled. It returns 404 for anything `asset_path` rejects.
  - `bridge_browser.rs`: `pub fn send_to_ui(browser: &Browser, msg: &RustMessage)`, which runs `window.brisk.onMessage(<json>)` in the main frame; `pub trait UiMessageSink { fn on_ui_message(&self, from: &Browser, msg: UiMessage); }`, which the controller (Task 8) implements.
  - `window.rs`: `pub struct BriskWindow` with `ui_browser() -> Browser`, `add_content_view(view) `, `show_content(id)`, `remove_content(id)`, `set_ui_height(px: u32)`.
  - Process message name `"brisk.ui"`, with a single string argument (the JSON).

- [ ] **Step 1: `build.rs`.** Fail with the message ``ui/dist not found: run `npm run build` in ui/ first`` if `ui/dist/topbar/index.html` is missing. Emit `cargo:rerun-if-changed=../../ui/dist`.
- [ ] **Step 2: Scheme.** Register `brisk` in `on_register_custom_schemes` (in every process) and the handler factory after `initialize`, using the item names from `docs/cef-notes.md`.
- [ ] **Step 3: Renderer bridge.** In `on_context_created`, if `bridge_page(frame.url())` is `Some`, define `window.brisk = { send(json) {...}, onMessage: null }`, where `send` posts a `"brisk.ui"` process message to the browser process. Do nothing for any other frame.
- [ ] **Step 4: Browser bridge.** In `on_process_message_received`, accept `"brisk.ui"` only if `bridge_page` of the sending frame's URL is `Some` (check again in the browser process), then `parse_ui_message`, then `message_allowed(page, &msg)`; drop it otherwise.
- [ ] **Step 5: Navigation rule.** In `on_before_browse` for content browsers, cancel when `content_navigation_allowed(url, app_initiated, cfg!(debug_assertions))` is false, where `app_initiated` is true only for loads the controller started (track a pending URL per browser).
- [ ] **Step 6: CEF settings in `main.rs`.** Set CEF's root cache path to `%LOCALAPPDATA%\Brisk\cache` (create the folders on first run), so cookies and site data persist. Load `Settings` from `%LOCALAPPDATA%\Brisk\settings.json`.
- [ ] **Step 7: Window.** Following Task 1's findings (Views or the Win32 fallback; Chrome style for page views if supported), build `BriskWindow` with the UI view at 76 px and a content area. For now, add one content view loading `https://example.com` and log every bridge message.
- [ ] **Step 8: Verify manually.** Run `npm run build` in `ui/`, then build, bundle and run `brisk.exe`. Expected: the top bar renders from `brisk://ui/`; typing in the address bar logs `suggest` messages in the Rust log; in the content view, the DevTools console shows `typeof window.brisk === "undefined"`; a page link to `brisk://ui/` is blocked. Record this in `docs/manual-checklist.md` (create it with a "Bridge and internal pages" section).
- [ ] **Step 9: Commit** `git commit -m "Add window, brisk:// pages and the UI bridge"`.

---

### Task 8: Controller: tabs, navigation and page state

**Files:**
- Create: `crates/brisk/src/controller.rs`, `crates/brisk/src/handlers/display.rs`, `crates/brisk/src/handlers/load.rs`, `crates/brisk/src/handlers/life_span.rs`
- Modify: `crates/brisk/src/main.rs`, `crates/brisk/src/handlers/mod.rs`

**Interfaces:**
- Consumes: `TabModel`, `CloseResult`, `Activation` (Task 3); `Store`, `Settings` (Task 4); `resolve` (Task 2); `BriskWindow`, `send_to_ui`, `UiMessageSink` (Task 7).
- Produces: `pub struct Controller` (one instance, owned on the CEF UI thread; reached through a thread-local or an `Rc` held by the handlers), with `handle(&self, from: &Browser, msg: UiMessage)` and these methods used by later tasks: `new_tab(&self, url: Option<&str>)`, `close_tab(&self, id: TabId)`, `activate(&self, id: TabId)`, `navigate_active(&self, input: &str)`, `tab_for_browser(&self, browser_id: i32) -> Option<TabId>`, `push_state(&self)`. Each awake tab maps to one CEF browser (`HashMap<TabId, Browser>` plus the reverse map).

Behaviour:
- `Ready` → `push_state`. `NewTab` → opens `brisk://newtab/`, active, and sends `FocusAddressBar`.
- `Navigate` from the top bar applies to the active tab; from a new-tab page it applies to that page's own tab. Navigating uses `resolve(input, settings.search_template)`.
- `CloseTab`: `WasLast` → close the window, which exits the app.
- `ActivateTab` with `needs_wake` → create the browser for its url.
- `Back` / `Forward` / `Reload` / `Stop` → act on the active tab.
- Display and load handlers update the tab (title, url, favicon, loading, back and forward) and send `TabUpdated`. On a main-frame load end, call `record_visit`.
- `on_before_popup` → cancel the popup and call `open_after(opener, url, activate = true for user-gesture popups and `target=_blank`, false for background-tab dispositions)`.

- [ ] **Step 1: Implement** `Controller` and the three handlers.
- [ ] **Step 2: Verify manually** (add a "Tabs and navigation" section to `docs/manual-checklist.md`): a new tab shows the new-tab page; typing `example.com` loads it, and the tab shows title and favicon; `rust lang` searches DuckDuckGo; back and forward enable correctly; switching tabs keeps scroll position (no reload); dragging tabs reorders them; closing the last tab exits; a `target=_blank` link opens a tab right after the current one.
- [ ] **Step 3: Run** `cargo test --workspace`. Expected: PASS (the core tests still pass).
- [ ] **Step 4: Commit** `git commit -m "Wire tabs, navigation and page state"`.

---

### Task 9: Shortcuts, find in page and zoom

**Files:**
- Create: `crates/brisk/src/handlers/keyboard.rs`, `crates/brisk/src/handlers/find.rs`
- Modify: `crates/brisk/src/controller.rs`, `ui/topbar/findbar.ts`, `ui/topbar/main.ts`

**Interfaces:**
- Consumes: the `Controller` methods (Task 8); `nth`, `next`, `prev`, `reopen_closed` (Task 3).
- Produces: `pub fn shortcut_for(key_code: i32, ctrl: bool, shift: bool, alt: bool) -> Option<Shortcut>` in `keyboard.rs`, with `pub enum Shortcut { FocusAddress, NewTab, CloseTab, NextTab, PrevTab, GoToTab(usize), ReopenClosed, Back, Forward, Reload, StopOrEscape, Find, ZoomIn, ZoomOut, ZoomReset }`. The key map is exactly the spec's Goals list. Esc is not swallowed when a page needs it: only stop loading when the active tab is loading.

- [ ] **Step 1: Write the failing test** `shortcut_map` in `keyboard.rs` (a pure function, so it runs under `cargo test -p brisk`): Ctrl+L, Ctrl+K and F6 → `FocusAddress`; Ctrl+Shift+T → `ReopenClosed`; Ctrl+Tab → `NextTab`; Ctrl+Shift+Tab → `PrevTab`; Ctrl+1 → `GoToTab(1)`; Ctrl+9 → `GoToTab(9)`; Alt+Left → `Back`; F5 and Ctrl+R → `Reload`; Ctrl+= and Ctrl+Plus (numpad) → `ZoomIn`; plain `L` → `None`.
- [ ] **Step 2: Run** `cargo test -p brisk keyboard`. Expected: FAIL.
- [ ] **Step 3: Implement** `shortcut_for`, and in `on_pre_key_event` (for both the UI and content browsers) handle every shortcut before the page sees it. Find: `ShowFind` → the find bar sends `Find` / `StopFind` → `browser.host().find(...)` / `stop_finding`; `on_find_result` → `FindResult` to the UI. Zoom steps by 0.5 zoom level per keypress (Ctrl+0 resets to 0).
- [ ] **Step 4: Run** `cargo test -p brisk keyboard`. Expected: PASS. Then verify each shortcut manually and add them to `docs/manual-checklist.md`.
- [ ] **Step 5: Commit** `git commit -m "Add keyboard shortcuts, find in page and zoom"`.

---

### Task 10: Suggestions dropdown and history

**Files:**
- Modify: `crates/brisk/src/controller.rs`, `crates/brisk/src/window.rs`, `ui/topbar/addressbar.ts`, `ui/topbar/style.css`

**Interfaces:**
- Consumes: `suggest`, `search_history` (Tasks 4–5), `set_ui_height` (Task 7).

- [ ] **Step 1: Implement.** `Suggest { text }` → `search_history(text, 8)` → `suggest(...)` → `Suggestions`. Drop stale replies: the UI ignores a `Suggestions` message whose `text` no longer matches its current text. `SetUiHeight { px }` → clamp to 76..=600 → `set_ui_height`, so the dropdown overlays the page.
- [ ] **Step 2: Add the failing test** `stale_suggestions_ignored` to `ui/tests/addressbar.test.ts`, run it (FAIL), implement, and run it again (PASS). Run `cargo test --workspace`. Expected: PASS.
- [ ] **Step 3: Verify manually:** typing shows open tabs, then history, then "Search for …"; arrow keys and Enter work; the dropdown draws over the page with no flicker; it closes on Esc, on Enter, and when clicking into the page. Add these checks to `docs/manual-checklist.md`.
- [ ] **Step 4: Commit** `git commit -m "Add address bar suggestions"`.

---

### Task 11: Session restore, sleeping tabs, reopen and downloads

**Files:**
- Create: `crates/brisk/src/handlers/download.rs`
- Modify: `crates/brisk/src/controller.rs`, `crates/brisk/src/main.rs`

**Interfaces:**
- Consumes: `Store::save_session`, `load_session` (Task 4); `Debouncer` (Task 4); `TabModel::restore`, `tabs_to_sleep`, `set_asleep`, `reopen_closed` (Task 3).

- [ ] **Step 1: Implement.**
  - Startup: `load_session` → `TabModel::restore`; with no session, open one `brisk://newtab/` tab. Create a browser only for the active tab.
  - Saving: call `mark_dirty` on every tab change; a 1-second repeating task (CEF `post_delayed_task`) checks `should_fire` and saves. Save on window close before quitting.
  - Sleep: a 60-second repeating task calls `tabs_to_sleep(now, settings.sleep_timeout_minutes * 60_000)`, closes those browsers, and calls `set_asleep(id, true)`. Audible state comes from `on_audio_state_change` (or the display handler's equivalent per cef-notes).
  - Ctrl+Shift+T → `reopen_closed` → create its browser.
  - Downloads: `on_before_download` → `callback.cont(<Downloads folder>/<suggested name>, show_dialog = true)`.
- [ ] **Step 2: Verify manually** (add to the checklist): open 4 tabs, close the app, reopen it → the 4 tabs are back with the same one active, and the background tabs load only when clicked; set `sleepTimeoutMinutes` to 1 in `settings.json` → after about 2 minutes, background tabs show as asleep, Task Manager shows fewer renderer processes, and clicking one reloads it; a tab playing a YouTube video doesn't sleep; Ctrl+Shift+T reopens closed tabs in order; downloading a file shows the Save As dialog in Downloads; deleting `%LOCALAPPDATA%\Brisk\` → the app starts fresh with one new tab.
- [ ] **Step 3: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 4: Commit** `git commit -m "Add session restore, sleeping tabs, reopen and downloads"`.

---

### Task 12: New-tab page

**Files:**
- Create: `ui/newtab/index.html`, `ui/newtab/main.ts`, `ui/newtab/style.css`
- Test: `ui/tests/newtab.test.ts`
- Modify: `crates/brisk/src/controller.rs`

**Interfaces:**
- Consumes: `NewtabReady` → `MostVisited { items }` (Task 5); `most_visited(8)` (Task 4); `tabLabel`, `truncate` (Task 6).

- [ ] **Step 1: Write the failing tests** in `newtab.test.ts` (jsdom): `renders up to 8 tiles from mostVisited`; `submitting the search box sends navigate with the text`; `empty history shows only the search box`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement** the page: a centred search box (autofocused) and a 4×2 grid of tiles (favicon from `https://<host>/favicon.ico` loaded by the page, label, and the host underneath). Tiles are plain links (`<a href>`), so normal navigation applies. In the controller, answer `NewtabReady` with `MostVisited`.
- [ ] **Step 4: Run** `npm test` and `npm run build`. Expected: PASS. Then verify manually: Ctrl+T shows the page with the address bar focused, tiles open sites, and the search box searches.
- [ ] **Step 5: Commit** `git commit -m "Add new-tab page"`.

---

### Task 13: Family filter core (matching, SafeSearch, PIN, config)

**Files:**
- Create: `crates/brisk-core/src/family/{mod,matcher,safesearch,pin,config,blocklist}.rs`
- Modify: `crates/brisk-core/src/lib.rs`, `crates/brisk-core/Cargo.toml` (add `argon2`, `rand`, `subtle`), `crates/brisk-core/src/protocol.rs`, `crates/brisk-core/src/pages.rs` (allow the new messages per page)

**Interfaces:**
- Produces, in `matcher.rs`:
  - `pub struct DomainSet`:
    - `parse(text: &str) -> DomainSet`: one domain per line. Ignores blank lines and `#` comments; accepts hosts-file lines (`0.0.0.0 domain`) and adblock-style lines (`||domain^`). Lowercases, strips a trailing dot, converts to punycode, and skips lines that aren't valid hostnames.
    - `len(&self) -> usize`
    - `contains_host(&self, host: &str) -> bool`: true if the host or any parent domain is in the set. Never matches a bare TLD.
  - `pub enum Verdict { Allow, Block { domain: String } }`
  - `pub struct Filter { pub blocklist: DomainSet, pub extra_blocked: DomainSet, pub allowed: DomainSet, pub temp_allowed: HashMap<String, u64>, pub local_blocking: bool }`
  - `Filter::check(&self, url: &str, is_main_frame: bool, now_ms: u64) -> Verdict`. Only `http`, `https`, `ws` and `wss` are checked; any other scheme returns `Allow`. The host is normalized (lowercase, no trailing dot, punycode, credentials ignored). The order is:
    1. Allowed (permanent, or temporary and not expired): `Allow`.
    2. `extra_blocked` matches: `Block`.
    3. `local_blocking` is on and the blocklist matches: `Block`.
    4. A public IP literal in the main frame: `Block`. Private, loopback and link-local IPs are allowed.
    5. Otherwise: `Allow`.
- Produces, in `safesearch.rs`:
  - `pub fn enforce_safe_search(url: &str) -> Option<String>`: returns the rewritten URL, or `None` if it's already strict or not a search page.
    - Google (`google.<tld>`, `www.google.<tld>`, including `google.co.uk` and `google.com.mx`; paths `/search` and `/images`): `safe=active`.
    - Bing (`www.bing.com`, `bing.com`; paths `/search`, `/images/search`, `/videos/search`): `adlt=strict`.
    - DuckDuckGo (`duckduckgo.com`, `html.duckduckgo.com`, with a `q` parameter): `kp=1`.
    - An existing weaker value (`safe=off`, `adlt=off`, `kp=-2`) is replaced.
  - `pub fn youtube_restrict_header(url: &str) -> Option<(&'static str, &'static str)>`: `Some(("YouTube-Restrict", "Strict"))` for `www.youtube.com`, `m.youtube.com`, `youtubei.googleapis.com`, `youtube.googleapis.com` and `www.youtube-nocookie.com`.
  - Use the values Task 1 verified.
- Produces, in `pin.rs`:
  - `pub fn valid_pin(pin: &str) -> bool`
  - `pub struct PinHash { pub salt: [u8; 16], pub hash: [u8; 32] }` (serde)
  - `pub fn hash_pin(pin: &str, salt: [u8; 16]) -> PinHash`: Argon2id, m = 19456 KiB, t = 2, p = 1.
  - `pub fn verify_pin(pin: &str, h: &PinHash) -> bool`: constant-time comparison.
  - `pub struct PinGuard { pub consecutive_failures: u32, pub locked_until_ms: u64 }` (serde, `Default`), with `check(&self, now_ms: u64) -> Result<(), u64>` (`Err(retry_at_ms)` while locked) and `record(&mut self, ok: bool, now_ms: u64)`.
- Produces, in `config.rs`:
  - `pub enum DnsChoice { CleanBrowsing, Cloudflare, Off }`, with `doh_template(&self) -> Option<&'static str>`
  - `pub struct FamilyConfig { pub dns: DnsChoice, pub local_blocking: bool, pub allowed: Vec<String>, pub blocked: Vec<String>, pub temp_allowed: Vec<(String, u64)>, pub pin: Option<PinHash>, pub pin_guard: PinGuard, pub blocks_per_day: Vec<(String, u32)>, pub last_reset_ms: Option<u64>, pub list_updated_ms: Option<u64> }`
    - `Default`: CleanBrowsing, `local_blocking: true`, empty lists, no PIN.
    - `add_allowed` and `add_blocked` keep the two lists disjoint.
    - `record_block(day: &str)` keeps the last 7 days.
    - `to_filter(&self, blocklist: DomainSet) -> Filter`
  - `pub trait Protector { fn protect(&self, data: &[u8]) -> Vec<u8>; fn unprotect(&self, data: &[u8]) -> Option<Vec<u8>>; }`
  - `pub fn seal(cfg: &FamilyConfig, p: &dyn Protector) -> Vec<u8>`
  - `pub fn unseal(bytes: &[u8], p: &dyn Protector, now_ms: u64) -> FamilyConfig`: returns the default with `last_reset_ms = Some(now_ms)` if decryption or parsing fails.
- Produces, in `blocklist.rs`:
  - `pub fn update_due(last_ms: Option<u64>, now_ms: u64) -> bool`: 7 days.
  - `pub fn accept_update(current_len: usize, new: &DomainSet) -> bool`: `new.len() >= 1000 && new.len() * 2 >= current_len`.
- Produces, in `protocol.rs` (new `UiMessage` variants):
  - `SetPin { pin }`
  - `UnlockFamily { pin }`
  - `UpdateFamily { token: String, change: FamilyChange }`, where `FamilyChange` is `SetDns { dns }`, `SetLocalBlocking { on }`, `Allow { domain }`, `Block { domain }`, or `Remove { domain }`
  - `ChangePin { token, new_pin }`
  - `AllowDomain { pin, domain, duration: AllowFor }`, where `AllowFor` is `Hour` or `Always`
- Produces, in `protocol.rs` (new `RustMessage` variants):
  - `FamilyUnlocked { token, view: FamilyView }`, where `FamilyView` holds dns, local_blocking, allowed, blocked, blocks_per_day, last_reset_ms and list_updated_ms (no PIN hash)
  - `PinRejected { retry_at_ms: Option<u64> }`
  - `PinSet`
  - `DomainAllowed`

- [ ] **Step 1: Write the failing tests.**
  - `matcher`: `blocks_listed_domain_and_subdomains` (list `example-adult.com` → `a.b.example-adult.com` blocked; `notexample-adult.com` allowed); `normalizes_host` (`HTTPS://EXAMPLE-ADULT.COM./x` and `https://user:pw@example-adult.com/` blocked); `unicode_and_punycode_match`; `ws_checked`; `other_schemes_allowed` (`data:`, `brisk://newtab/`); `allow_overrides_list`; `temp_allow_expires` (allowed until `now + 3_600_000`, then blocked after); `extra_blocked_without_list` (`local_blocking: false` still blocks extra_blocked); `public_ip_main_frame_blocked` (`http://203.0.113.5/` blocked, `http://192.168.1.1/` and `http://127.0.0.1:8080/` allowed, a public IP in a subresource allowed); `parse_formats` (plain, hosts and adblock lines, comments and garbage skipped); `never_matches_tld` (a list containing `com` doesn't block `example.com`; `parse` drops single-label entries); `check_under_50us` (`#[ignore]`, release: 500,000 domains, average check time < 50 µs).
  - `safesearch`: `google_forced` (`https://www.google.com/search?q=x&safe=off` → contains `safe=active` and not `safe=off`); `google_cctld` (`google.co.uk`); `bing_forced`; `ddg_forced` (`kp=-2` → `kp=1`); `already_strict_is_none`; `non_search_untouched` (`https://www.google.com/maps` → `None`); `youtube_header_hosts`.
  - `pin`: `format` (`"1234"` and `"123456"` valid; `"123"`, `"1234567"`, `"12a4"`, `"١٢٣٤"` (Arabic-Indic digits) invalid); `hash_verify_round_trip`; `wrong_pin_fails`; `lockout_after_5` (5 failures → `check` is `Err(now + 300_000)`); `lockout_doubles_and_caps` (the next failure after the lock expires → 600,000 ms; repeated failures cap at 86,400,000); `success_resets`.
  - `config`: `default_is_strict`; `lists_disjoint`; `seal_unseal_round_trip` (with a fake XOR `Protector`); `tampered_reverts_to_default_with_reset_date`; `blocks_per_day_keeps_7`.
  - `blocklist`: `due_after_7_days`; `rejects_tiny_or_halved_list`.
  - `pages`: `family_messages_only_on_family_pages` (`message_allowed(TopBar, &UnlockFamily{..}) == false`; `message_allowed(Setup, &SetPin{..}) == true`; `message_allowed(Blocked, &UpdateFamily{..}) == false`).
- [ ] **Step 2: Run** `cargo test -p brisk-core family pages`. Expected: FAIL.
- [ ] **Step 3: Implement** the modules.
- [ ] **Step 4: Run** `cargo test -p brisk-core` and `cargo test -p brisk-core --release -- --ignored`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add family filter core"`.

---

### Task 14: Family runtime (protected config, DoH, blocklist loading and updates)

**Files:**
- Create: `crates/brisk/src/family_runtime.rs`, `crates/brisk/assets/blocklist-snapshot.txt`, `scripts/update-snapshot.ps1`
- Modify: `crates/brisk/src/main.rs`, `crates/brisk/src/app.rs`, `crates/brisk/Cargo.toml` (add `ureq` with rustls, and `windows` with the `Win32_Security_Cryptography` feature)

**Interfaces:**
- Consumes: the whole of Task 13; `docs/cef-notes.md` items 7–8.
- Produces:
  - `pub struct DpapiProtector`, implementing `Protector` with `CryptProtectData` / `CryptUnprotectData` (current user scope).
  - `pub struct FamilyRuntime { config: FamilyConfig, filter: Arc<RwLock<Filter>>, tokens: HashMap<String, (i32 /*browser id*/, u64 /*expires*/)> }`, with:
    - `load(data_dir: &Path, now_ms: u64) -> FamilyRuntime`: unseals `family.json`; loads `blocklist.txt` if it parses and `accept_update` passes against the snapshot, otherwise the snapshot from `include_str!`.
    - `filter(&self) -> Arc<RwLock<Filter>>`: shared with the IO-thread request handler.
    - `apply_doh(&self, ctx: &RequestContext)`: sets mode `"secure"` and the template, or mode `"off"` when `DnsChoice::Off`.
    - `save(&self)`: atomic write of the sealed config.
    - `unlock(&mut self, pin: &str, browser_id: i32, now_ms: u64) -> Result<String, Option<u64>>`: uses the `PinGuard` and returns a random 32-byte hex token valid for 10 minutes for that browser.
    - `token_valid(&self, token: &str, browser_id: i32, now_ms: u64) -> bool`
    - `apply_change(&mut self, change: FamilyChange)`: rebuilds the filter.
    - `start_updater()`: a background thread. On startup and every 6 hours, if `update_due`, it downloads the list URL (30 s timeout, 50 MB cap), then parses it, checks `accept_update`, writes `blocklist.txt`, swaps the filter's blocklist and sets `list_updated_ms`.
  - Command-line hardening in `on_before_command_line_processing`: remove `remote-debugging-port`, `remote-debugging-pipe`, `proxy-server`, `proxy-pac-url`, `proxy-bypass-list`, `host-resolver-rules`, `disable-web-security`, `user-data-dir`, `dns-over-https-templates` and `enable-features`/`disable-features` entries that touch DoH, and `allow-running-insecure-content`.

- [ ] **Step 1: Write `scripts/update-snapshot.ps1`.** It downloads the verified list URL into `crates/brisk/assets/blocklist-snapshot.txt`, refuses to save it if it has fewer than 1,000 lines, and prints the domain count. Run it, then commit the snapshot.
- [ ] **Step 2: Write the failing test** `dpapi_round_trip` in `family_runtime.rs` (`#[cfg(windows)]`): `unprotect(protect(b"x"))` returns `Some(b"x")`, and corrupting one byte returns `None`. Also `token_expires_and_is_bound` (a token is valid for the same browser before 10 minutes, invalid for another browser id, and invalid after 10 minutes).
- [ ] **Step 3: Run** `cargo test -p brisk family_runtime`. Expected: FAIL. Then **implement** it, and run again. Expected: PASS.
- [ ] **Step 4: Wire into startup.** Load `FamilyRuntime` before creating any browser, call `apply_doh` on the global request context once it exists, and call `start_updater`.
- [ ] **Step 5: Verify manually** (add a "Family filter: DNS" section to the checklist): with default settings and local blocking temporarily off in a debug build, a domain CleanBrowsing blocks fails to resolve; blocking outbound access to `doh.cleanbrowsing.org` with Windows Firewall makes pages fail to load instead of falling back; launching with `--proxy-server=...` and `--remote-debugging-port=9222` has no effect.
- [ ] **Step 6: Commit** `git commit -m "Add family runtime: protected config, forced DoH, blocklist updates"`.

---

### Task 15: Filtering every request, pop-ups and DevTools

**Files:**
- Create: `crates/brisk/src/handlers/resource.rs`, `crates/brisk/src/handlers/context_menu.rs`
- Modify: `crates/brisk/src/handlers/mod.rs`, `crates/brisk/src/handlers/life_span.rs`, `crates/brisk/src/handlers/keyboard.rs`, `crates/brisk/src/controller.rs`

**Interfaces:**
- Consumes: `Filter::check`, `enforce_safe_search`, `youtube_restrict_header` (Task 13); `FamilyRuntime::filter` (Task 14).
- Produces: `pub fn decide(filter: &Filter, url: &str, is_main_frame: bool, now_ms: u64) -> RequestDecision` in `resource.rs`, where `pub enum RequestDecision { Continue { header: Option<(&'static str, &'static str)> }, Redirect(String), BlockPage(String /*domain*/), Cancel }`. A pure function, unit-tested. The order is:
  1. The filter blocks: `BlockPage` in the main frame, `Cancel` otherwise.
  2. `enforce_safe_search` returns a URL: `Redirect`.
  3. Otherwise: `Continue`, with the YouTube header when it applies.

- [ ] **Step 1: Write the failing tests** for `decide`: `main_frame_block_shows_page`; `subresource_block_cancels`; `google_search_redirects_strict`; `youtube_gets_header`; `allowed_domain_still_gets_safe_search` (allowing `google.com` doesn't disable `safe=active`).
- [ ] **Step 2: Run** `cargo test -p brisk resource`. Expected: FAIL.
- [ ] **Step 3: Implement.**
  - `on_before_resource_load`: call `decide`. For `BlockPage`, cancel and have the controller load `brisk://blocked/?domain=<urlencoded>` into that tab (app-initiated), then call `record_block(today)`. For `Redirect`, set the request URL. For a header, add it. `on_resource_redirect`: run `decide` on the new URL with the same handling, so redirect chains are covered.
  - `on_before_popup`: block when there was no user gesture; otherwise run `decide`, and if it blocks, open the block page in the opener's tab rather than a new tab.
  - Keyboard: F12, Ctrl+Shift+I, Ctrl+Shift+J and Ctrl+U are swallowed.
  - Context menu: remove Inspect, View page source and any DevTools items.
  - `show_dev_tools` is never called; a DevTools window, if one is ever requested, is refused (per cef-notes item 7).
- [ ] **Step 4: Run** `cargo test -p brisk`. Expected: PASS.
- [ ] **Step 5: Verify manually** (add a "Family filter: blocking" section to the checklist):
  - 5 well-known adult domains, typed in the address bar, each show the block screen.
  - So does a `www.` and a deep-subdomain form of one of them.
  - A page that redirects to one of them shows the block screen.
  - A test page with `setTimeout(() => window.open("https://<blocked>"), 0)` opens nothing.
  - Google image search for a neutral word shows `safe=active` in the URL even after editing it to `safe=off`.
  - `youtube.com` shows Restricted Mode on.
  - F12, right-click → Inspect and Ctrl+U do nothing.
  - `chrome://settings` is blocked.
- [ ] **Step 6: Commit** `git commit -m "Filter every request, block pop-ups and DevTools"`.

---

### Task 16: First-run PIN, block screen and family settings page

**Files:**
- Create: `ui/setup/{index.html,main.ts,style.css}`, `ui/blocked/{index.html,main.ts,style.css}`, `ui/family/{index.html,main.ts,style.css}`, `ui/shared/pinpad.ts`
- Test: `ui/tests/pinpad.test.ts`, `ui/tests/family.test.ts`
- Modify: `ui/vite.config.ts` (three more inputs), `ui/shared/protocol.ts`, `crates/brisk/src/controller.rs`, `crates/brisk/src/handlers/keyboard.rs`

**Interfaces:**
- Consumes: the protocol variants (Task 13); `FamilyRuntime::unlock`, `token_valid`, `apply_change`, `save` (Task 14).

Behaviour:
- **First run:** while `config.pin` is `None`, the controller opens only `brisk://setup/`. It refuses `Navigate`, `NewTab` and session restore until `SetPin` succeeds. Setup asks for the PIN twice and explains in two sentences what the filter does; then `PinSet` → open the new-tab page. `SetPin` is refused once a PIN exists.
- **Block screen:** shows "This page isn't available in Brisk" and the domain. "Ask a parent" reveals the PIN pad and two buttons, "Allow for 1 hour" and "Always allow". `AllowDomain` → on success, `DomainAllowed`, and the controller reloads the original URL. On failure, `PinRejected`, and the page shows "Wrong PIN" or "Try again in N minutes".
- **Family page:** reached from a small shield icon at the right of the top bar (opens `brisk://family/` in a new tab), or Ctrl+Shift+F. It shows the PIN pad first. After `FamilyUnlocked`, it shows:
  - DNS choice (3 radio buttons, with one line on what each does)
  - local blocking toggle
  - allowed and blocked domain lists, with add and remove
  - change PIN
  - a 7-day bar chart of block counts
  - "Last reset" and "List updated" dates
  - the limitations text from the spec
  Every change sends `UpdateFamily` with the token. An expired token → back to the PIN pad.
- `pinpad.ts`: `createPinPad(onSubmit: (pin: string) => void): HTMLElement`. It accepts digits only (keyboard and on-screen), masks the input, enables submit at 4–6 digits, and sets `autocomplete="off"`.

- [ ] **Step 1: Write the failing tests.**
  - `pinpad.test.ts`: `ignores non digits`; `submit disabled under 4 digits`; `caps at 6 digits`; `submits entered pin`.
  - `family.test.ts`: `renders view after unlock`; `toggle sends UpdateFamily with token`; `PinRejected with retryAtMs shows wait message`; `last reset date shown when present`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL. Then **implement** the pages and the controller handling, and run `npm test`, `npm run build` and `cargo test --workspace`. Expected: PASS.
- [ ] **Step 3: Verify manually** (add a "Family filter: parents" section to the checklist):
  - A fresh data folder → only the setup page; typing in the address bar does nothing until the PIN is set.
  - The block screen: a wrong PIN 5 times locks for 5 minutes; the right PIN with "Allow for 1 hour" loads the site, and it's blocked again after the hour (test by setting the clock forward).
  - Family page changes take effect without restarting: switching DNS applies immediately, and blocking an extra domain blocks it.
  - Deleting `family.json` → strictest defaults, the setup page asks for a new PIN, and the family page shows the reset date.
  - Editing `family.json` by hand → treated as tampered, with the same result.
- [ ] **Step 4: Commit** `git commit -m "Add PIN setup, block screen and family settings"`.

---

### Task 17: Performance, sandbox check and portable bundle

**Files:**
- Create: `scripts/bundle.ps1`
- Modify: `docs/manual-checklist.md`, `README.md` (create: how to build, run and update Chromium)

- [ ] **Step 1: Write `scripts/bundle.ps1`.** It runs `npm ci` and `npm run build` in `ui/`, then `cargo build --release`, then the bundling command recorded in `docs/cef-notes.md`, writing to `C:/brisk-build/bundle/Brisk/`. It exits non-zero on any failure.
- [ ] **Step 2: Measure** against the success targets in a release bundle and write the numbers in `docs/manual-checklist.md`: warm start to a focused address bar (target < 1 s, measured from launch to the UI's `ready` message, logged with timestamps); tab switch to visible content (target ≤ 16 ms for awake tabs, timed from `ActivateTab` to `show_content` returning plus the next paint); `cargo test -p brisk-core --release -- --ignored` (the 30 ms suggestion test and the 50 µs domain check test); startup with the full blocklist loaded still under 1 s (if not, load the list on a background thread and fail closed, so main-frame requests wait for it until it's ready). If a target is missed, profile and fix before continuing, and record what changed.
- [ ] **Step 3: Check the sandbox:** `chrome://sandbox` in a tab shows the renderers sandboxed. Record it in the checklist.
- [ ] **Step 4: Run the whole manual checklist** on the bundle and record pass or fail per line.
- [ ] **Step 5: Commit** `git commit -m "Add bundle script, measurements and checklist results"`.
