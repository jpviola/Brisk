# Brisk Shield (ad and tracker blocking) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Block ads and trackers on every web page with EasyList, EasyPrivacy and EasyList Spanish through Brave's engine, hide the empty ad boxes, and let only a parent with the PIN switch Shield off or allow ads on single sites.

**Architecture:**
- A pure `shield` module in brisk-core wraps Brave's `adblock` engine. It covers building from lists, checking a request, cosmetic selectors, the engine cache and list choice.
- A new `shield_runtime.rs` in the shell holds the shared engine and the parent's settings. The existing request check (`handlers/resource.rs`) and pop-up check (`life_span.rs`) consult it after the family filter.
- Cosmetic hiding: the renderer asks the browser process for a page's hiding CSS when a web page's script context is created. The browser runs a small script in that frame that adds the style and reports the page's classes and ids back for generic rules.
- Settings live in the encrypted `FamilyConfig`. The UI adds a Family settings section and a ⋯ menu item with a PIN pad.

**Tech Stack:** Rust (`adblock` 0.14 with default features off, CEF 158), TypeScript UI (Vite, Vitest), Python snapshot script.

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-shield-design.md`

## Global Constraints

- **Lists**, snapshot inside Brisk and downloaded weekly:
  - EasyList `https://easylist.to/easylist/easylist.txt`;
  - EasyPrivacy `https://easylist.to/easylist/easyprivacy.txt`;
  - EasyList Spanish `https://easylist-downloads.adblockplus.org/easylistspanish.txt`.

  Confirm each list's licence from its header when snapshotting, and record it in `NOTICE.txt` and THIRD-PARTY-NOTICES.
- **Engine:** `adblock = { version = "0.14", default-features = false, features = ["embedded-domain-resolver", "full-regex-handling"] }`. Without `single-thread` the engine is `Send + Sync`.
- **The family filter always runs first.** Shield never turns a family block into a continue, and never changes SafeSearch handling.
- **Main-frame navigations are never checked by Shield.** Pop-ups opened on a click are checked with `$popup` rules. `brisk:` URLs and Brisk's own pages are never checked.
- **Shield is off for a request** when the parent's switch is off, or when the tab's top-level host is an allowed site or a subdomain of one. Allowed domains are stored normalised with `normalize_domain` and a leading `www.` removed.
- **While the engine is loading** Shield lets requests through.
- **Settings** live in `FamilyConfig`: `shield_on` (default `true`) and `ads_allowed: Vec<String>`, both `#[serde(default)]`.
- **Only a parent with the PIN can change Shield.** A wrong PIN counts toward the existing `PinGuard` lockout.
- **List choice:**
  - a downloaded list is used only if its `! Version:` number is greater than the snapshot's and it has at least half the snapshot's rules;
  - a weekly download is accepted only with at least half the current list's rules;
  - downloads apply at the next start.
- **Network:** three HTTPS GETs at most weekly through `net::agent`, sending nothing about the user. Nothing else is new.
- **Hiding** is `display: none !important` only, with no scriptlets (`injected_script` is ignored). `window.brisk` stays limited to `brisk://` pages. The page channel can only make Brisk hide elements in that same frame, with caps: 2,000 classes and 2,000 ids per call, 200 characters each, 50 calls per page.
- **Performance budgets:**
  - family + Shield check under 50 µs average (ignored release test);
  - optimised warm start under 1 s;
  - memory growth about 40 MB or less.
- **Exact copy:**
  - menu item "Site not working? Allow ads here…", and "Ads are allowed here" on an allowed site (opens Family settings);
  - PIN pad title "Allow ads on {site}?" with line "A parent's PIN is needed.";
  - Family section heading "Ads and trackers", switch "Block ads and trackers", list heading "Sites where ads are allowed", field placeholder "Add a site, like news.example".
- **Line endings:**
  - CRLF: crates/brisk* `.rs` (except brisk-core `tabs.rs`, `family/config.rs`, `family/mod.rs`: LF); `ui/topbar/main.ts`, `style.css`, `index.html`; `ui/shared/protocol.ts`.
  - LF: new ui files, `ui/family/*`, `ui/topbar/menu.ts`, `scripts/*`, list assets, docs.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **Ads served from the news site's own address** (`elpais.com/ads/…`) are blocked, not only third-party ad servers. Test `first_party_ad_path_is_blocked` in Task 1.
2. **A child empties the downloaded list file** in the data folder. Brisk falls back to the built-in snapshot and Shield keeps blocking. Test `emptied_download_falls_back_to_snapshot` in Task 1.
3. **A family-blocked address on a site where ads are allowed** still gets the family block. Test `family_block_wins_even_when_ads_are_allowed` in Task 2.
4. **A web page calls the class/id channel with huge or junk input.** It is capped and ignored past the caps, never crashes, and only adds hiding CSS to that frame. Test `class_id_input_is_capped` in Task 3.
5. **The engine cache is corrupt or from an older engine.** Brisk rebuilds from the lists, doesn't crash, and doesn't skip blocking. Test `corrupt_cache_is_rebuilt` in Task 1.

---

### Task 1: The engine wrapper and the list snapshots

**Files:**
- Create: `crates/brisk-core/src/shield.rs` (CRLF)
- Modify: `crates/brisk-core/src/lib.rs` (`pub mod shield;`), `crates/brisk-core/Cargo.toml` (adblock, as in Global Constraints)
- Create: `scripts/shield_snapshot.py`, `crates/brisk/assets/lists/shield/{easylist.txt,easyprivacy.txt,easylist-spanish.txt,NOTICE.txt}` (LF)
- Modify: `scripts/notices.py` and `THIRD-PARTY-NOTICES.txt` (section 8, "EasyList, EasyPrivacy and EasyList Spanish")

**Interfaces:**
- Produces (brisk-core `shield`):
  - `pub enum RequestKind { Script, Image, Stylesheet, SubFrame, Xhr, Media, Font, Ping, WebSocket, Other }` with `fn as_str(self) -> &'static str`, mapping to adblock's `"script" | "image" | "stylesheet" | "sub_frame" | "xmlhttprequest" | "media" | "font" | "ping" | "websocket" | "other"`.
  - `pub struct ShieldEngine` (wraps `adblock::Engine`; `Send + Sync`):
    - `pub fn from_lists(lists: &[&str]) -> ShieldEngine`;
    - `pub fn blocks(&self, url: &str, page_url: &str, kind: RequestKind) -> bool`: false for a URL adblock can't parse;
    - `pub fn blocks_popup(&self, url: &str, opener_url: &str) -> bool`: request type `"popup"`;
    - `pub fn page_css(&self, page_url: &str) -> PageCosmetics`;
    - `pub fn class_id_selectors(&self, classes: &[String], ids: &[String], exceptions: &HashSet<String>) -> Vec<String>`;
    - `pub fn serialize(&self) -> Vec<u8>`;
    - `pub fn deserialize(bytes: &[u8]) -> Option<ShieldEngine>`.
  - `pub struct PageCosmetics { pub hide: Vec<String>, pub exceptions: HashSet<String>, pub generichide: bool }`, sorted `hide`.
  - `pub fn rule_count(list: &str) -> usize`: non-empty lines not starting with `!` or `[`.
  - `pub fn list_version(list: &str) -> Option<u64>`: from a header line `! Version: <digits>`.
  - `pub fn choose_list<'a>(snapshot: &'a str, downloaded: Option<&'a str>) -> &'a str`.
  - `pub fn accept_download(current: &str, new: &str) -> bool`: `rule_count(new) * 2 >= rule_count(current)` and `rule_count(new) > 0`.
  - `pub fn cache_key(lists: &[&str]) -> String`: SHA-256 hex over `ENGINE_FORMAT` then each list's bytes, with `pub const ENGINE_FORMAT: &str = "adblock-0.14/1"`.
  - `pub fn load_cached(cache: Option<&[u8]>, key_file: Option<&str>, lists: &[&str]) -> (ShieldEngine, bool)`: returns the deserialized engine with `false` when `key_file == cache_key(lists)` and the cache loads; otherwise builds from the lists and returns `true` ("rewrite the cache").

- [ ] **Step 1: Write `scripts/shield_snapshot.py` and take the snapshot.**
  - It downloads the three URLs and writes them byte for byte into `crates/brisk/assets/lists/shield/`.
  - It prints each list's `! Version:`, `! Last modified:`, rule count and licence header lines.
  - It writes `NOTICE.txt`: each list's name, URL, version and licence as its header states, plus the dual GPL-3.0 / CC BY-SA 3.0 note for EasyList and EasyPrivacy.

  Run: `python -I scripts/shield_snapshot.py`.
  Expected: three files, each with tens of thousands of rules for EasyList and EasyPrivacy (fewer for Spanish), and a licence line per list. If EasyList Spanish's licence isn't GPL-compatible, stop and record a ruling before continuing.

- [ ] **Step 2: Write the failing tests** in `shield.rs`, using a fixed rule set `RULES`:
  ```text
  ||ads.example^
  /ads/banner.js
  ||tracker.example^$third-party
  @@||ads.example^$domain=friendly.example
  ||popads.example^$popup
  news.example##.ad-slot
  ##.ad-banner
  news.example#@#.ad-banner
  ```
  - `third_party_ad_script_is_blocked`: `blocks("https://ads.example/x.js", "https://news.example/", Script)`.
  - `first_party_ad_path_is_blocked`: `blocks("https://news.example/ads/banner.js", "https://news.example/", Script)`.
  - `tracker_pixel_is_blocked_only_third_party`:
    - `blocks("https://tracker.example/p.gif", "https://news.example/", Image)` is true;
    - the same URL from page `https://tracker.example/` is false.
  - `exception_rule_applies`: `blocks("https://ads.example/x.js", "https://friendly.example/", Script)` is false.
  - `popup_rule_only_for_popups`:
    - `blocks_popup("https://popads.example/", "https://news.example/")` is true;
    - `blocks("https://popads.example/", …, Script)` is false.
  - `unparsable_url_is_not_blocked`: `blocks("not a url", "https://news.example/", Other)` is false.
  - `site_css_has_site_rules`: `page_css("https://news.example/a").hide` contains `.ad-slot`.
  - `generic_selectors_only_for_present_classes`, with the exceptions taken from `page_css` of the page URL:
    - `class_id_selectors(&["ad-banner".into()], &[], &exceptions_of("https://other.example/"))` == `[".ad-banner"]`;
    - for `news.example` it is empty (`#@#` exception);
    - for class `story` it is empty.
  - `rule_count_skips_comments`: `rule_count("[Adblock Plus 2.0]\n! Version: 1\n||a.example^\n\n##.x\n")` == 2.
  - `list_version_reads_header`: `list_version("! Version: 202612231200\n||a^")` == `Some(202612231200)`; no header gives `None`.
  - `emptied_download_falls_back_to_snapshot`: with `snap` = `"! Version: 5\n"` + 10 rules:
    - `choose_list(snap, Some(""))` == snap;
    - `choose_list(snap, Some("! Version: 9\n||a.example^"))` == snap (too few rules);
    - a version-9 download with 10 rules is chosen;
    - a version-4 download with 20 rules is not chosen.
  - `accept_download_needs_half`: 10 → 5 accepted, 10 → 4 refused, 10 → 0 refused.
  - `cached_engine_round_trips`: `serialize` then `deserialize` gives an engine that still blocks `https://ads.example/x.js`.
  - `corrupt_cache_is_rebuilt`:
    - `load_cached(Some(b"junk"), Some(&cache_key(&[RULES])), &[RULES])` returns `(engine, true)`, and the engine blocks the ad script;
    - `load_cached(Some(&good), Some("old-key"), …)` also returns `true`;
    - a matching key and good bytes return `false`.
  - `snapshot_lists_load` (reads the three asset files via `include_str!("../../brisk/assets/lists/shield/…")`):
    - each `rule_count` exceeds 1,000, except Spanish, which exceeds 100;
    - an engine from all three blocks one rule copied from each file. Pick a plain `||domain^` line per list while writing the test, and name it in a comment.

- [ ] **Step 3: Run them to verify they fail.**
  Run (bash): `export CEF_PATH="$USERPROFILE/.local/share/cef"; cargo test -p brisk-core shield:: -q`
  Expected: compile errors (module missing).

- [ ] **Step 4: Implement `shield.rs`.**
  - Build with `FilterSet::new(false)` and `add_filter_list(list, ParseOptions::default())` per list, then `Engine::from_filter_set(set, true)` (or the 0.14 equivalent `new_with_filter_set`).
  - `blocks` uses `Request::new(url, page_url, kind.as_str(), "GET")` and `check_network_request(..).matched`.
  - `page_css` maps `url_cosmetic_resources`.
  - Hash with `sha2`.

- [ ] **Step 5: Run the tests to verify they pass.**
  Run: `cargo test -p brisk-core shield:: -q`
  Expected: all pass.

- [ ] **Step 6: Add the notices section 8** to `scripts/notices.py`, from `NOTICE.txt`, and append the same text to `THIRD-PARTY-NOTICES.txt`, as the harmful-sites work did.

- [ ] **Step 7: Commit**
  ```bash
  git add crates/brisk-core scripts/shield_snapshot.py scripts/notices.py THIRD-PARTY-NOTICES.txt crates/brisk/assets/lists/shield Cargo.lock
  git commit -m "Shield engine wrapper and list snapshots"
  ```

---

### Task 2: Network blocking, pop-ups and the settings

**Files:**
- Create: `crates/brisk/src/shield_runtime.rs` (CRLF)
- Modify:
  - `crates/brisk/src/lib.rs`;
  - `crates/brisk/src/app.rs` (start Shield beside `family_runtime::start`);
  - `crates/brisk/src/handlers/resource.rs`;
  - `crates/brisk/src/handlers/life_span.rs`;
  - `crates/brisk/src/family_runtime.rs`;
  - `crates/brisk-core/src/family/config.rs`;
  - `crates/brisk-core/src/protocol.rs`;
  - `crates/brisk-core/src/pages.rs`;
  - `crates/brisk/src/controller.rs`.

**Interfaces:**
- Consumes: Task 1's `ShieldEngine`, `RequestKind`, `choose_list`, `load_cached`, `cache_key`.
- Produces:
  - **`FamilyConfig`** gains:
    - `#[serde(default = "yes")] pub shield_on: bool` and `#[serde(default)] pub ads_allowed: Vec<String>`;
    - `pub fn allow_ads(&mut self, domain: &str) -> bool`: normalises with `normalize_domain`, strips `www.`, no duplicates; false if invalid;
    - `pub fn remove_ads(&mut self, domain: &str)`.
  - **`pub fn ads_allowed_on(host: &str, allowed: &[String]) -> bool`** (brisk-core `shield`, added here): true when the host or a parent domain is in `allowed`.
  - **`FamilyChange`** gains `SetShield { on: bool }`, `AllowAds { domain: String }` and `RemoveAds { domain: String }`; serde ids `setShield`, `allowAds`, `removeAds`. `FamilyView` gains `shield_on: bool` and `ads_allowed: Vec<String>`.
  - **`UiMessage::AllowAdsWithPin { pin: String, domain: String }`** (`allowAdsWithPin`): top-bar-only in `pages.rs` (joins the line-56 list) and ignored during setup (the controller's setup gate). **`RustMessage::AdsAllowed`** (`adsAllowed`).
  - **`FamilyRuntime::allow_ads_with_pin(&mut self, pin: &str, domain: &str, now_ms: u64) -> Result<(), Option<u64>>`**: same PIN check and lockout as `allow_with_pin`.
  - **`shield_runtime`:**
    - `pub fn start(data_dir: &Path)`: loads on a background thread. It reads the downloaded lists from `data_dir/shield/` and chooses each against its snapshot. It then runs `load_cached` with `shield/engine.dat` and `shield/engine.key`, rewriting both when told to, and stores the engine in `static ENGINE: OnceLock<ShieldEngine>`. It logs `shield ready in N ms (cache: hit|rebuilt)`.
    - `pub fn set_settings(on: bool, allowed: Vec<String>)`: `static SETTINGS: RwLock<(bool, Vec<String>)>`. Called by `family_runtime` at start and after every change that touches Shield.
    - `pub fn should_block(url: &str, page_url: &str, kind: RequestKind) -> bool`: false when off, when the engine isn't ready, when `page_url`'s host is ads-allowed, or for non-http(s) URLs.
    - `pub fn blocks_popup(url: &str, opener_url: &str) -> bool`: the same exceptions.
    - `pub fn tab_state(url: &str) -> ShieldTab`.
  - **`resource.rs`:** `pub fn decide(filter: &Filter, url: &str, is_main_frame: bool, now_ms: u64, shield: impl FnOnce() -> bool) -> RequestDecision`. `shield` is called only when the family filter and SafeSearch would continue and `!is_main_frame`; `true` → `Cancel`. `decide_now` gains `page_url: &str, kind: RequestKind` and passes `|| shield_runtime::should_block(url, page_url, kind)`. The page URL is `browser.main_frame().url()`. Kind comes from `request.resource_type()` through `fn request_kind(t: ResourceType) -> RequestKind` in `resource.rs`.
  - **`life_span.rs`:** after the family check, `shield_runtime::blocks_popup(&url, &opener_main_frame_url)` returns 1 (no tab).
  - **`ShieldTab` and `Tab.shield`:** `pub enum ShieldTab { None, Off, On, Allowed }` in brisk-core `tabs.rs`, serde lowercase, `Default` = `None`. `Tab.shield: ShieldTab` is set where `display.rs` sets `t.lens`. `controller.refresh_shield()` recomputes every tab's `shield` and pushes state after Shield settings change. `None` covers `brisk:`, `file:` and other non-web pages.

- [ ] **Step 1: Write the failing tests**
  - `config.rs`:
    - `old_settings_load_with_shield_on`: a JSON `FamilyConfig` without the new fields deserialises with `shield_on == true` and `ads_allowed.is_empty()`;
    - `allow_ads_normalises`: `allow_ads("WWW.ElPais.com")` stores `elpais.com`, a second call returns false, and `allow_ads("not a domain")` is false;
    - `remove_ads_removes`.
  - `shield.rs`: `ads_allowed_on_covers_subdomains`: with `["elpais.com"]`, `www.elpais.com` and `elpais.com` are true, and `notelpais.com` and `elpais.com.evil.example` are false.
  - `resource.rs`:
    - `family_block_wins_even_when_ads_are_allowed`: for a family-blocked subresource, `decide(.., false, 0, || panic!("shield asked"))` == `Cancel`; for a main frame it is `BlockPage(..)`;
    - `shield_blocks_only_after_family_continues`: an allowed URL with `|| true` → `Cancel`, with `|| false` → `Continue{..}`;
    - `main_frame_is_never_shield_checked`: `decide(.., true, 0, || panic!())` → `Continue{..}`;
    - `safe_search_redirect_is_not_shield_checked`: a Google search URL with `|| panic!()` → `Redirect(..)`.
  - `family_runtime.rs`: `allow_ads_with_pin_needs_the_pin`:
    - the wrong PIN gives `Err(_)` and `ads_allowed` is unchanged;
    - the right PIN gives `Ok(())`, and `view().ads_allowed == ["elpais.com"]`;
    - five wrong PINs give `Err(Some(_))`, the same lockout as `allow_with_pin`.
  - `protocol.rs`:
    - `shield_messages_round_trip`: `allowAdsWithPin`, the three `FamilyChange`s and `adsAllowed`;
    - `Tab` serialises `"shield":"none"` by default.
  - `pages.rs`: `allow_ads_with_pin_only_from_top_bar`.

- [ ] **Step 2: Run them to verify they fail.**
  Run: `cargo test --workspace -q`
  Expected: compile errors for the new items.

- [ ] **Step 3: Implement the settings, protocol, guard, `shield_runtime`, the `decide` change, the pop-up check, `Tab.shield`, the controller arm** (`AllowAdsWithPin` → on `Ok`: send `AdsAllowed`, reload the active tab, `refresh_shield()`; on `Err`: `PinRejected { retry_at_ms }`) **and the start call.**

- [ ] **Step 4: Run all suites**
  Run: `cargo test --workspace -q` and `cd ui && npx tsc --noEmit -p .` (the TS protocol types are added in Task 4; a TS build failure here means a shared field leaked early).
  Expected: Rust passes; tsc clean.

- [ ] **Step 5: Commit**
  ```bash
  git add crates
  git commit -m "Shield network and pop-up blocking with parent settings"
  ```

---

### Task 3: Hiding the empty ad boxes

**Files:**
- Modify:
  - `crates/brisk-core/src/shield.rs`;
  - `crates/brisk/src/bridge_renderer.rs` (web frames: send `brisk-shield-page`, define the capped `__briskShieldIds` function);
  - `crates/brisk/src/handlers/mod.rs` (route the two messages);
  - `crates/brisk/src/shield_runtime.rs`.

**Interfaces:**
- Consumes: Task 1's `page_css`, `class_id_selectors`; Task 2's `ENGINE`, `SETTINGS`, ads-allowed check.
- Produces:
  - `pub const MAX_CLASS_IDS: usize = 2000;`, `pub const MAX_NAME_CHARS: usize = 200;`, `pub const MAX_ID_CALLS: u32 = 50;` (brisk-core `shield`).
  - `pub fn parse_class_ids(classes: &str, ids: &str) -> (Vec<String>, Vec<String>)`: space-separated input. It drops names over `MAX_NAME_CHARS`, or with characters outside `[A-Za-z0-9_-]`, then dedups and keeps at most `MAX_CLASS_IDS` of each.
  - `pub fn hide_style_script(selectors: &[String]) -> Option<String>`: `None` for an empty list. The JS appends one `<style data-brisk-shield>` to `document.documentElement`, with one rule per selector (`sel{display:none!important}`) so a bad selector can't void the rest. The CSS text is passed as a JSON string literal (`serde_json::to_string`).
  - `pub const OBSERVER_SCRIPT: &str`: JS that, if `window.__briskShieldIds` exists, collects classes and ids now, on `DOMContentLoaded`, and on DOM mutations (debounced 300 ms). It sends only names not sent before, as two space-joined strings.
  - Renderer, for frames whose URL starts with `http://` or `https://` and is not a bridge page:
    - send process message `brisk-shield-page` (no arguments);
    - define a non-enumerable `__briskShieldIds(classes, ids)` whose native handler counts calls per context (stops after `MAX_ID_CALLS`), truncates each argument to 64 KB, and sends `brisk-shield-ids` with the two strings.
  - Browser: `shield_runtime::on_page_message(frame: &Frame)` and `shield_runtime::on_ids_message(frame: &Frame, classes: &str, ids: &str)`. Both use `frame.url()`, return without action when Shield is off for that page, and run `frame.execute_java_script` in that same frame only.
    - The first runs `hide_style_script(page_css.hide)` plus `OBSERVER_SCRIPT` unless `generichide`.
    - The second runs `hide_style_script(class_id_selectors(parse_class_ids(..), page_css.exceptions))`.

- [ ] **Step 1: Write the failing tests** (brisk-core):
  - `class_id_input_is_capped`:
    - 5,000 distinct classes give 2,000;
    - a 300-character name is dropped;
    - `a"b`, `<x>` and `a b` (split into `a` and `b`) are handled;
    - duplicates collapse;
    - empty strings give empty vectors.
  - `hide_style_script_escapes`: for selectors `[".ad", "div[title=\"x</style>\"]"]` the script contains `data-brisk-shield`, holds the CSS as a valid JSON string (find it and `serde_json::from_str::<String>` it), and the decoded CSS has `.ad{display:none!important}`.
  - `no_selectors_no_script`: `hide_style_script(&[])` is `None`.
  - `observer_script_guards_the_function`: `OBSERVER_SCRIPT` contains `typeof window.__briskShieldIds === "function"`.

- [ ] **Step 2: Run them to verify they fail.**
  Run: `cargo test -p brisk-core shield:: -q`
  Expected: compile errors.

- [ ] **Step 3: Implement** the core functions, the renderer side, the routing, and the two `shield_runtime` handlers.

- [ ] **Step 4: Run the suites**
  Run: `cargo test --workspace -q`
  Expected: all pass.

- [ ] **Step 5: On-screen check, recorded only.** Leave the debug bundle for the owner and add the checklist rows in Task 5; don't drive the GUI.

- [ ] **Step 6: Commit**
  ```bash
  git add crates
  git commit -m "Shield cosmetic hiding"
  ```

---

### Task 4: Family settings section, menu item and PIN pad

**Files:**
- Modify:
  - `ui/shared/protocol.ts` (`ShieldTab`, `Tab.shield`, `allowAdsWithPin`, `adsAllowed`, the `FamilyChange`s, `FamilyView.shieldOn` / `adsAllowed`);
  - `ui/family/family.ts` (section; `siteList` gains a `remove: (d: string) => FamilyChange` parameter);
  - `ui/topbar/menu.ts`, `ui/topbar/main.ts`, `ui/topbar/index.html`, `ui/topbar/style.css`;
  - `ui/tests/family.test.ts`, `ui/tests/menu.test.ts`, `ui/tests/helpers.ts` (`shield: "on"` in `tab()`).
- Create: `ui/topbar/adspin.ts`, `ui/tests/adspin.test.ts`

**Interfaces:**
- Consumes: Task 2's messages and `Tab.shield`.
- Produces:
  - `setupMenu(button, menu, send, onToggle, onAllowAds: (site: string) => void)` returns `{ setTab(tab: { url: string; shield: ShieldTab } | null): void }`.
    - The item is absent for `none` and `off`.
    - `on`: "Site not working? Allow ads here…" calls `onAllowAds(siteOf(url))`.
    - `allowed`: "Ads are allowed here" sends `openFamily`.
  - `export function siteOf(url: string): string` in `adspin.ts`: the lowercase hostname without a leading `www.`.
  - `setupAdsPin(root: HTMLElement, send, onResize): { show(site: string): void; receive(msg: RustMessage): boolean; height(): number }`. The popover `#adspop` is placed like `#lenspop` and counted in `updateHeight()`.
    - The title is "Allow ads on {site}?" and the line "A parent's PIN is needed.", with `createPinPad` sending `allowAdsWithPin`.
    - `pinRejected` shows `pinRejectedText`; `adsAllowed` hides the popover. Esc or a click outside closes it.

- [ ] **Step 1: Write the failing tests**
  - `menu.test.ts`:
    - `shield item allows ads when on`: `setTab({url:"https://www.elpais.com/x", shield:"on"})`, clicking "Site not working? Allow ads here…" calls `onAllowAds("elpais.com")` and closes the menu;
    - `shield item opens family when allowed`: the "Ads are allowed here" click sends `openFamily`;
    - `no shield item on brisk pages or when off`: for `shield:"none"` and `"off"` no such item exists.
  - `adspin.test.ts`:
    - `shows the site and the parent line`;
    - `pin sends allowAdsWithPin` (using `pin-helpers.ts` `enterPin`): `{type:"allowAdsWithPin", pin:"2468", domain:"elpais.com"}`;
    - `wrong pin shows the lockout text`: `receive({type:"pinRejected", retryAtMs:null})` shows `pinRejectedText(null)`;
    - `adsAllowed hides it`;
    - `siteOf strips www and lowercases`: `siteOf("https://WWW.ElPais.com/a")` == `"elpais.com"`.
  - `family.test.ts`:
    - `ads section shows the switch and list`: the view with `shieldOn:true, adsAllowed:["elpais.com"]` shows the heading "Ads and trackers", a checked "Block ads and trackers" box and "elpais.com";
    - unchecking sends `update` with change `{type:"setShield", on:false}`;
    - Remove sends `{type:"removeAds", domain:"elpais.com"}`;
    - adding `news.example` sends `{type:"allowAds", domain:"news.example"}`;
    - the existing allowed-list Remove still sends `{type:"remove", …}`.

- [ ] **Step 2: Run them to verify they fail.**
  Run: `cd ui && npx vitest run tests/menu.test.ts tests/adspin.test.ts tests/family.test.ts`
  Expected: failures and missing module.

- [ ] **Step 3: Implement** the protocol types, the family section (after "Brisk's harmful-site lists"), the menu states, `adspin.ts`, its markup and CSS (same look as `#lenspop`), and the `main.ts` wiring (`setTab` on every state or tab update for the active tab; `adspin.receive` before `updateBar.receive`).

- [ ] **Step 4: Run the suites**
  Run: `cd ui && npm test && npm run build`, then `cargo test --workspace -q`.
  Expected: all pass; build OK.

- [ ] **Step 5: Commit**
  ```bash
  git add ui
  git commit -m "Shield settings section, menu item and PIN pad"
  ```

---

### Task 5: Weekly list updates, docs and measurements

**Files:**
- Modify: `crates/brisk/src/shield_runtime.rs` (`update_if_due`), `crates/brisk/src/family_runtime.rs` (call it in the updater loop after `updater::check_if_due`), `README.md` (a "Shield (ads and trackers)" section), `docs/manual-checklist.md` (a "Shield (2026-12-23)" section)

**Interfaces:**
- Consumes: Task 1's `accept_download`, `rule_count`; Task 2's data folder layout `data_dir/shield/`.
- Produces:
  - `shield_runtime::update_if_due(data_dir: &Path, now_ms: u64)`: weekly, per `shield/updated.txt` (decimal ms). For each of the three URLs it downloads with `net::agent(30 s)` and a 10 MB cap, then accepts against the current choice (`accept_download`). An accepted list is written atomically to `shield/<name>.txt`; anything else is logged. It writes `updated.txt` after a pass in which at least one list was accepted or all were unchanged. A failed pass retries at the next 6 h tick.
  - `pub const SHIELD_LISTS: [(&str, &str, &str); 3]`: (file name, URL, snapshot text).

- [ ] **Step 1: Write the failing tests** in `shield_runtime.rs`, against a pure helper:
  - `fn apply_download(dir: &Path, name: &str, current: &str, new: &str) -> bool`;
  - `rejected_download_keeps_the_file`: a 1-rule download against a 10-rule current returns false, and no file is written;
  - `accepted_download_is_written`: an 8-rule download is written to `dir/shield/<name>.txt`;
  - `update_due_weekly`: the `update_due` helper, as in `family_runtime`.

- [ ] **Step 2: Run them to verify they fail, implement, run them to verify they pass**
  Run: `cargo test -p brisk shield_runtime -q`
  Expected: first compile errors, then PASS.

- [ ] **Step 3: Performance test** (ignored, release) `shield_check_under_50us` in `shield_runtime.rs` or brisk-core:
  - build from the three snapshots;
  - time `blocks` on 10,000 mixed requests (ad, tracker, plain) plus the family `Filter::check` from the existing perf test's setup;
  - assert an average under 50 µs.

  Run: `cargo test -p brisk-core --release -- --ignored shield_check_under_50us --nocapture`.
  Expected: PASS, with the average printed.

- [ ] **Step 4: Measure** on an optimised scratch bundle: warm start (4 runs), `shield ready in N ms` with cache hit and rebuilt, and the process's private memory with and without Shield. Record the results in the checklist, delete the scratch bundle, and stop only the processes you started, by PID.

- [ ] **Step 5: Docs.**
  - **README:** what Shield blocks and hides; that it's on for every age group; parent-only switching off and per-site allowing; the lists, their licences and weekly updates; that YouTube video ads aren't promised; that cookie banners are out of scope.
  - **Checklist rows:**
    - elpais.com first: ads gone and no empty boxes;
    - two other news sites;
    - a video host;
    - an ad pop-up on click;
    - "Site not working? Allow ads here…" with a wrong then the right PIN (the site reloads with ads), then Remove in Family settings;
    - the Shield switch off and on;
    - `brisk://` pages untouched;
    - a family-blocked site still blocked with its ads allowed.

- [ ] **Step 6: Run everything**
  Run: `cargo test --workspace -q`, `cd ui && npm test && npm run build`, clippy (PowerShell: `. .\scripts\dev-env.ps1 *> $null; cargo clippy --workspace --all-targets -q`).
  Expected: all pass; only the pre-existing clippy warnings.

- [ ] **Step 7: Commit**
  ```bash
  git add crates README.md docs/manual-checklist.md
  git commit -m "Shield weekly list updates, docs and measurements"
  ```
