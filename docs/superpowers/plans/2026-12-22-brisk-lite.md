# Brisk Lite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn the Brisk browser into Brisk Lite: the approved brand; a first run with age groups, a parent PIN, Ask a parent and a family page; notes and reminders in a side panel; Excalidraw and local PDF tools in their own tabs.

**Architecture:** Every tool is an internal `brisk://` page (plain TypeScript, except Excalidraw, which needs React), talking to Rust over the existing bridge for small messages and through `brisk://<page>/api/...` requests for anything large. `brisk-core` gains the pure logic (age groups and category lists, notes, reminders and drawings storage, API routes, activation links). A new crate, `brisk-pdf`, owns PDF work through PDFium on one worker thread. The `brisk` crate adds the side panel view, the API routes in the scheme handler, Windows notifications and the app identity.

**Tech Stack:** Rust stable, `cef` `=158.1.1`, `rusqlite` (bundled, FTS5), `pdfium-render` with a prebuilt `pdfium.dll`, `lopdf` (only if Task 1 says so), `windows` crate (toasts, shell link, registry), TypeScript + Vite 7 + Vitest 4 (jsdom), `@excalidraw/excalidraw` with `react` and `react-dom` (draw page only).

**Spec:** [docs/superpowers/specs/2026-12-22-brisk-lite-design.md](../specs/2026-12-22-brisk-lite-design.md). It builds on [2026-12-22-cef-browser-design.md](../specs/2026-12-22-cef-browser-design.md) and the code from [2026-12-22-brisk-browser.md](2026-12-22-brisk-browser.md) (Tasks 1–15 and 17 done; this plan replaces its Task 16). Read the Lite spec before starting any task.

## Global Constraints

- Everything in the v1 plan's Global Constraints still holds (Windows 11 x64, `cef = "=158.1.1"`, build output in `C:/brisk-build/target`, sandbox on, no telemetry, data in `%LOCALAPPDATA%\Brisk\`, PIN rules, fail closed, commit trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`).
- The blocklist download stays the only network request Brisk's own code makes. Every tool works offline; no tool loads code, fonts or data from the internet.
- Internal pages keep `default-src 'self'`. Any relaxation applies to one page only and is recorded in `docs/cef-notes.md` (Task 1 decides it for `brisk://draw/`).
- The bridge's 64 KB limit (`MAX_MESSAGE_BYTES`) stays. A note's text is at most 20,000 characters. Drawings, images, signatures and PDF pages go through `brisk://<page>/api/...` requests, never over the bridge.
- API requests are answered only when the requesting frame's URL is on the same `brisk://` page (`brisk://draw/` for draw APIs, `brisk://pdf/` for PDF APIs). Everything else gets 403.
- Brand tokens, copied into `ui/shared/brand.css` exactly: Brisk Teal `#0FA38A`, Action Teal `#0B7F6C`, Pressed Teal `#086657`, Teal Tint `#E6F7F3`, Signal Lime `#C6F36A`, Ink `#0B1220`, Graphite `#151D2B`, Slate `#2A3545`, Mist `#DDE5EE`, Cloud `#F6F8FA`, White `#FFFFFF`, Muted `#5A6676`, Danger `#C0392B`, Warning `#B7791F`, Success `#2E7D5B`, Focus `#0B7F6C` (light) / `#C6F36A` (dark), shown as a 2 px ring with offset. No gradients, no orange, no crab or gear.
- Side panel: 360 DIP wide, on the right, beside the tab content (never over it); one tool at a time.
- Files written for the user go to the Downloads folder (`dirs::download_dir()`), never overwriting: a clash adds ` (2)`, ` (3)`, and so on, before the extension.
- PDFs over 500 MB or 2,000 pages are refused with a message. PDF JavaScript never runs.
- Startup stays under 1 s with the tools present; tools load only when opened.
- The interface is plain TypeScript and CSS, except the draw page, which uses React because Excalidraw requires it.

## Review Focus

1. **Web pages reaching the new internals.** For example, a site POSTing to `brisk://draw/api/save?id=1`, an `<img>` of `brisk://pdf/api/render?...`, a link to `brisk-app:reminder/1`, or a link to `brisk://panel/`. API requests from any frame not on the same page get 403; web navigation to `brisk://panel|draw|pdf/` is refused; `brisk-app:` links in pages do nothing. Tests in Tasks 6, 9 and 10.
2. **Ways around the filter through the new parent flows.** For example, Ask a parent on a social block with a wrong PIN; an expired token changing the age group; a `family.json` from an earlier build with no `ageGroup`; switching one social site on for a child. None of these loosens the filter. The old file leads to setup, and switching a site on unblocks only that site's domains. Tests in Tasks 3 and 4.
3. **Hostile or broken PDFs.** For example, an unknown password, zero pages, a broken xref table, 2,001 pages, 600 MB, embedded JavaScript, or an image file renamed `.pdf`. Each gives a clear message, never a crash, and never runs script. Tests in Task 11.
4. **Odd notes and reminders.** For example, a 20,001-character note, the same page with different `#fragment`s, notes on `brisk://` and `file://` pages, a reminder in the past, a reminder across a daylight-saving change, or deleting a reminder that's already scheduled. Each has a defined result, and deleting removes the scheduled notification. Tests in Tasks 7 and 8.
5. **Large or interrupted saves.** For example, a 30 MB Excalidraw scene with pasted images, or Brisk killed during a drawing or PDF save. The previous drawing survives (the save is one transaction), and the PDF output is written to a temporary name and then renamed. Tests in Tasks 10 and 11.

---

## File Structure

```
crates/brisk-core/src/
  family/ages.rs           AgeGroup, CategoryLists, SocialSite, list parsing
  family/config.rs         + age_group, social_choices, needs_setup, to_filter(categories)
  family/matcher.rs        + category sets, BlockReason in Verdict
  tools/mod.rs             PageRef, page_key()
  tools/notes.rs           impl Store: notes + FTS
  tools/reminders.rs       impl Store: reminders; due/missed logic
  tools/drawings.rs        impl Store: drawings
  migrate.rs               schema versions (PRAGMA user_version)
  activation.rs            brisk-app: link parsing
  pages.rs                 + Panel, Draw, Pdf pages; api_route()
  protocol.rs              + messages per task
  files.rs                 unique_path() for Downloads
crates/brisk-pdf/          PDF engine (no CEF): worker thread, commands, fixtures
crates/brisk/src/
  panel.rs                 side panel view + state
  api.rs                   brisk://.../api/... handlers (POST bodies, frame check)
  notify.rs                scheduled toasts
  identity.rs              Start menu shortcut, AppUserModelID, brisk-app: protocol
  pdf_bridge.rs            PDF worker ↔ controller, Edit PDF downloads
crates/brisk/assets/lists/ social.txt, strangers-chat.txt, dating.txt
ui/shared/brand.css, ui/shared/logo.ts, ui/shared/pinpad.ts
ui/setup/, ui/family/, ui/blocked/ (rebuilt), ui/panel/, ui/draw/, ui/pdf/
THIRD-PARTY-NOTICES.txt    copied next to brisk.exe by the bundle script
```

---

### Task 1: Check the three risks first

Throwaway checks. No product code is kept, except notes in `docs/cef-notes.md`.

**Files:**
- Modify: `docs/cef-notes.md` (a "Lite spikes" section)

- [ ] **Step 1: Excalidraw under Brisk's CSP and offline.** In a scratch Vite page served from `brisk://` (a temporary host), render `@excalidraw/excalidraw` with `window.EXCALIDRAW_ASSET_PATH` pointing at locally served fonts. Use the network off and the real CSP, and watch the console. Record:
  - which CSP additions it needs (`'unsafe-eval'`, `'wasm-unsafe-eval'`, `style-src 'unsafe-inline'`, `blob:`, `worker-src`);
  - which file types and folders the scheme must serve (`.woff2`, `.wasm`, `.json`, subfolders);
  - whether any request goes to the internet.

  Expected: a working canvas, offline, with a list of exact CSP and serving changes for `brisk://draw/` only.
- [ ] **Step 2: Scheduled toast from the portable bundle.**
  - In a scratch Rust binary: set an AppUserModelID, create a Start menu shortcut carrying it, and register HKCU `brisk-app:`.
  - Schedule a toast 60 s ahead with `activationType="protocol"` and `launch="brisk-app:reminder/1"`.
  - Close the binary and wait. Click the toast.

  Expected: it appears with the binary closed, and the click launches the exe with `brisk-app:reminder/1` as an argument. If it doesn't, record what fails; the fallback is notifications only while Brisk runs.
- [ ] **Step 3: PDF encryption.** With `pdfium-render`, plus `lopdf` if needed, write an AES-256 or RC4-128 password-protected copy of a fixture, and check that Edge asks for the password. Open a protected file with its password and save it unprotected.

  Expected: a named library and function that writes password-protected PDFs, or the finding that none does. In that case Task 12 drops "Protect" and keeps "Unlock".
- [ ] **Step 4: Record** each result and the decision in `docs/cef-notes.md`, and add a `Ruling:` line to the ledger for each fallback taken. Commit `git commit -m "docs: Lite spike results"`.

---

### Task 2: Brand: tokens, logo, top bar, new-tab page, block screen

**Files:**
- Create: `ui/shared/brand.css` (tokens as CSS custom properties, light and dark, focus ring, buttons), `ui/shared/logo.ts`, `ui/tests/brand.test.ts`
- Modify: `ui/topbar/style.css`, `ui/newtab/style.css`, `ui/blocked/style.css`, each page's `index.html` (import brand.css), `crates/brisk/src/window.rs` (window icon if CEF Views exposes it; otherwise skip and note it)

**Interfaces:**
- Produces:
  - `logo.ts`: `speedB(size: number): SVGSVGElement`. At `size < 32` it draws the solid rounded square with a white b and no notch; at `size >= 32` it draws the 45° notch in the bowl's upper right.
  - `brand.css`: variables `--brisk-teal`, `--action`, `--pressed`, `--tint`, `--lime`, `--ink`, `--graphite`, `--slate`, `--mist`, `--cloud`, `--white`, `--muted`, `--danger`, `--warning`, `--success`, `--focus`, plus semantic ones (`--bg`, `--surface`, `--text`, `--text-muted`, `--border`) that switch under `prefers-color-scheme: dark` (Ink/Graphite surfaces, Mist secondary text, lime focus).
  - Classes `.btn-primary` (Action Teal, white text, Pressed on `:active`), `.btn-quiet`, and `:focus-visible` (the focus ring).

- [ ] **Step 1: Write the failing tests** in `brand.test.ts`:
  - `tokens match the spec`: parse `brand.css` and compare every hex in Global Constraints.
  - `text pairs meet contrast`: compute WCAG ratios. Ink on Cloud ≥ 7, Muted on White ≥ 4.5, White on Action Teal ≥ 4.5, Mist on Graphite ≥ 4.5.
  - `no gradients`: no `gradient(` in any `ui/**/*.css`.
  - `small logo has no notch`: `speedB(16)` has one path, `speedB(48)` has the notch path.
- [ ] **Step 2: Run** `npm test -- brand`. Expected: FAIL.
- [ ] **Step 3: Implement** brand.css and logo.ts, and restyle the three pages:
  - Top bar: Cloud background, White fields, active tab = Teal Tint with a 2 px Brisk Teal underline, the Speed-B mark at the left of the tab row.
  - New-tab page: calm Cloud page, the lockup above the search box, tiles on White cards.
  - Block screen: White card, Ink heading, one Action Teal button.
- [ ] **Step 4: Run** `npm test`, `npm run build` and `cargo test --workspace`. Expected: PASS. Check visually in light and dark (Windows setting); add a "Brand" section to `docs/manual-checklist.md`.
- [ ] **Step 5: Commit** `git commit -m "Apply the Brisk brand to top bar, new tab and block screen"`.

---

### Task 3: Age groups, category lists and social switches (core)

**Files:**
- Create: `crates/brisk-core/src/family/ages.rs`, `crates/brisk/assets/lists/{social,strangers-chat,dating}.txt`
- Modify: `family/mod.rs`, `family/config.rs`, `family/matcher.rs`, `protocol.rs`, `crates/brisk/src/handlers/resource.rs` and `request.rs` (follow the new `Verdict`), `ui/shared/protocol.ts`

**Interfaces:**
- Produces, in `ages.rs`:
  - `#[serde(rename_all = "camelCase")] pub enum AgeGroup { Child, Teen, Adult }`.
  - `pub struct SocialSite { pub id: String, pub label: String, pub domains: Vec<String> }`, where `id` is the first domain.
  - `pub fn parse_social_list(text: &str) -> Vec<SocialSite>`. Format: one site per line, `Label: domain domain ...`; `#` comments and blank lines ignored; domains normalized with `normalize_domain`; lines with no valid domain skipped.
  - `pub struct CategoryLists { pub social: Vec<SocialSite>, pub strangers: DomainSet, pub dating: DomainSet }`, with `parse(social: &str, strangers: &str, dating: &str) -> CategoryLists` and `Default`.
  - `pub fn social_default_on(age: AgeGroup) -> bool`: `Child` false, `Teen` and `Adult` true.
- Produces, in `config.rs` (new fields; serde default):
  - `pub age_group: Option<AgeGroup>`
  - `pub social_choices: Vec<(String, bool)>`: a parent's explicit choices, by site id.
  - `pub fn needs_setup(&self) -> bool`: `pin.is_none() || age_group.is_none()`.
  - `pub fn set_age_group(&mut self, age: AgeGroup)`: sets it and clears `social_choices`.
  - `pub fn set_social(&mut self, site_id: &str, on: bool)`
  - `pub fn social_on(&self, site: &SocialSite) -> bool`: the choice if there is one, else `social_default_on(age_group.unwrap_or(Child))`.
  - `to_filter(&self, blocklist: DomainSet, cats: &CategoryLists) -> Filter` replaces the old signature. The age group used is `age_group.unwrap_or(Child)`:
    - `social_blocked` = the domains of every site with `social_on == false`;
    - `category_blocked` = strangers ∪ dating, for `Child` and `Teen`; empty for `Adult`.
- Produces, in `matcher.rs`:
  - `pub enum BlockReason { Parent, Social, Category, Adult, Address }`
  - `Verdict::Block { domain: String, reason: BlockReason }`
  - `Filter` gains `pub social_blocked: DomainSet` and `pub category_blocked: DomainSet`.
  - The check order becomes:
    1. allowed or temporarily allowed → Allow;
    2. `extra_blocked` → Parent;
    3. `social_blocked` → Social;
    4. `category_blocked` → Category;
    5. `local_blocking` and blocklist → Adult;
    6. public IP in the main frame → Address.

    The category sets apply whatever `local_blocking` is set to.
  - `BlockReason::as_str()` → `"parent" | "social" | "category" | "adult" | "address"`.
- Produces, in `protocol.rs`:
  - `UiMessage::SetPin { pin, age_group: AgeGroup }`, which replaces `SetPin { pin }`.
  - `FamilyChange::SetAgeGroup { age_group }` and `FamilyChange::SetSocial { site_id, on }`.
  - `FamilyView` gains `age_group: Option<AgeGroup>` and `social: Vec<SocialView { id, label, on }>`. `FamilyView` is now built by `FamilyView::new(cfg: &FamilyConfig, cats: &CategoryLists)`, which replaces `From<&FamilyConfig>`.
- Lists:
  - `social.txt` holds at least TikTok, Instagram, Snapchat, Facebook (with messenger.com and fbcdn.net), X/Twitter (x.com, twitter.com, twimg.com), Threads, Discord, Reddit, Tumblr, BeReal, Pinterest and WhatsApp Web (web.whatsapp.com), each with its main CDN domains.
  - `strangers-chat.txt` and `dating.txt` each hold the well-known services (at least 15 entries each).

- [ ] **Step 1: Write the failing tests.**
  - `ages`: `parses_social_lines` (`TikTok: tiktok.com tiktokv.com` gives id `tiktok.com`, label `TikTok`, 2 domains; comments and invalid lines are skipped); `shipped_lists_parse` (`include_str!` of the three asset files: social has ≥ 12 sites, the others ≥ 15 domains each).
  - `config`: `old_file_needs_setup` (JSON with a PIN but no `ageGroup` → `needs_setup()`); `child_defaults_block_social` (child, no choices → every social domain blocked with reason Social; a `cdn` subdomain of a listed domain is blocked too); `teen_allows_social_blocks_dating`; `adult_blocks_only_adult_list` (adult: dating allowed, the pornography list still blocks); `switch_on_one_site_for_child` (choice `instagram.com` on → instagram allowed, tiktok still blocked); `age_change_clears_choices`; `categories_ignore_local_blocking` (`local_blocking: false`, teen → dating still blocked).
  - `matcher`: `reason_order` (a domain in both `extra_blocked` and social → Parent; parent allow beats social and adult); `reason_strings`.
  - `protocol`: `parse_set_pin_with_age` (`{"type":"setPin","pin":"1234","ageGroup":"teen"}`); `parse_family_changes` (`setAgeGroup`, `setSocial` with `siteId`); `family_view_lists_social` (camelCase keys, no PIN hash).
- [ ] **Step 2: Run** `cargo test -p brisk-core family protocol`. Expected: FAIL.
- [ ] **Step 3: Implement.** Update `resource.rs` and `request.rs` to pass `reason` through to `show_block_page`; its signature becomes `show_block_page(tab, domain, reason: BlockReason)` and the URL becomes `brisk://blocked/?domain=<enc>&reason=<as_str>`.
- [ ] **Step 4: Run** `cargo test --workspace` and `npm test`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add age groups, category lists and social switches"`.

---

### Task 4: Family runtime and controller: setup gating, PIN messages, Ask a parent

**Files:**
- Modify: `crates/brisk/src/family_runtime.rs`, `crates/brisk/src/controller.rs`, `crates/brisk/src/app.rs`, `crates/brisk-core/src/settings.rs`, `scripts/bundle.ps1` (copy `assets/lists/*.txt` next to brisk.exe)

**Interfaces:**
- Consumes: Task 3's `CategoryLists`, `to_filter`, `needs_setup`, `set_age_group`, `set_social`, `FamilyView::new`.
- Produces, in `family_runtime.rs`:
  - `FamilyRuntime` holds `categories: CategoryLists`, loaded from `exe_dir/lists/` (debug: `CARGO_MANIFEST_DIR/assets/lists/`). Missing files mean empty lists, plus a log line.
  - `pub fn needs_setup(&self) -> bool`
  - `pub fn complete_setup(&mut self, pin: &str, age: AgeGroup, now_ms: u64) -> Result<(), SetupError>`, where `SetupError` is `AlreadySet` or `InvalidPin`. It is refused once a PIN exists.
  - `pub fn view(&self) -> FamilyView`
  - `pub fn allow_with_pin(&mut self, pin: &str, domain: &str, duration: AllowFor, now_ms: u64) -> Result<(), Option<u64>>`, using the same guard as `unlock`.
  - `pub fn change_pin(&mut self, token: &str, browser_id: i32, new_pin: &str, now_ms: u64) -> bool`
  - `apply_change` handles `SetAgeGroup` and `SetSocial`. Every change rebuilds the filter and saves.
- Produces, in `settings.rs`: `tools_hint_shown: bool` (serde default false).
- Controller behaviour:
  - At start, if `needs_setup()`: skip session restore and open one tab with `brisk://setup/`. Until setup completes:
    - `Navigate`, `NewTab`, `OpenTool` and `TogglePanel` are ignored;
    - content navigation to anything but `brisk://setup/` is cancelled.
  - `SetPin` (setup page only) → `complete_setup`.
    - On success: `PinSet` to that page, then navigate that tab to `brisk://newtab/`.
    - On failure: `PinRejected { retry_at_ms: None }`.
  - `UnlockFamily` → `FamilyUnlocked { token, view }` or `PinRejected`.
  - `UpdateFamily` with an invalid or expired token → `PinRejected { retry_at_ms: None }`, and the page goes back to the PIN pad. Otherwise apply the change and send `FamilyUnlocked` with the new view (same token).
  - `ChangePin` → `PinSet` or `PinRejected`.
  - `AllowDomain` (block page) → on success `DomainAllowed`, and the tab reloads the URL that was blocked. The controller remembers the blocked URL per tab in `show_block_page`.
  - `UiMessage::OpenFamily` (top bar) → new tab with `brisk://family/`. Also a new `Shortcut::Family` on Ctrl+Shift+F.

- [ ] **Step 1: Write the failing tests** in `family_runtime.rs`:
  - `fresh_runtime_needs_setup`
  - `setup_then_refused_twice`
  - `setup_rejects_bad_pin`
  - `allow_with_pin_hour_then_expires`
  - `allow_with_wrong_pin_counts_toward_lockout` (5 wrong → `Err(Some(t))` from both `unlock` and `allow_with_pin`)
  - `age_change_rebuilds_filter` (child → teen unblocks `tiktok.com` without a restart)
  - `social_switch_rebuilds_filter`
  - `expired_token_cannot_change`
  - `missing_lists_mean_empty_categories`
- [ ] **Step 2: Run** `cargo test -p brisk family_runtime`. Expected: FAIL.
- [ ] **Step 3: Implement** the runtime methods and the controller handling above, and add `OpenFamily` to the protocol (allowed only from the top bar).
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Wire setup, PIN, Ask a parent and family changes"`.

---

### Task 5: Setup, block screen and family pages

**Files:**
- Create: `ui/shared/pinpad.ts`, `ui/setup/{index.html,main.ts,setup.ts,style.css}`, `ui/family/{index.html,main.ts,family.ts,style.css}`, `ui/tests/{pinpad,setup,family,blocked}.test.ts`
- Modify: `ui/blocked/*` (rebuild), `ui/topbar/*` (menu button with "Family settings"), `ui/newtab/newtab.ts` (one-time tools hint), `ui/vite.config.ts` (inputs `setup` and `family`)

**Interfaces:**
- Consumes: the messages from Tasks 3 and 4.
- Produces:
  - `createPinPad(onSubmit: (pin: string) => void): HTMLElement`. Digits only (keyboard and on-screen), masked, submit enabled at 4–6 digits, `autocomplete="off"`.
  - `setupSetup(root, send)`: step 1 offers three age cards (copy below), step 2 asks for the PIN twice; on `pinSet` it shows nothing more (Rust navigates away).
  - `setupFamily(root, send) -> { receive(msg) }`
  - `setupBlocked(root, send, search: string)`
- Copy:
  - Setup age cards:
    - "A child under 13: blocks adult sites, social media, chat with strangers and dating sites."
    - "A teenager: blocks adult sites, chat with strangers and dating sites."
    - "Adults: blocks adult sites."
  - Block screen headings, by reason:
    - `social`: "Social media is turned off on this computer"
    - `category`: "This kind of site is turned off on this computer"
    - all others: "This page isn't available in Brisk"
  - Under the heading: the domain, then the **Ask a parent** button.
- Family page sections, after unlock:
  - age group (three radio buttons; changing it asks "This resets the social site switches. Continue?");
  - social sites (one switch each, with labels from the view);
  - DNS choice, with one line each;
  - local blocking toggle;
  - allowed and blocked sites, with add and remove;
  - change PIN;
  - blocked pages per day (7 bars, counts only);
  - "Last reset" and "List updated" dates;
  - the "what it can't do" text from the v1 spec;
  - the note "Deleting Brisk's data folder resets these settings and deletes notes, reminders and drawings."

  Every change sends `updateFamily` with the token. `pinRejected` → back to the PIN pad, with "Wrong PIN" or "Try again in N minutes".
- New-tab hint: shown once, under the search box: "Notes, Reminders, Draw and PDF are up in the top bar." A close button sends `UiMessage::HideToolsHint` (Rust sets `tools_hint_shown`). `MostVisited` gains `show_tools_hint: bool`.

- [ ] **Step 1: Write the failing tests.**
  - pinpad: `ignores non digits`, `submit disabled under 4 digits`, `caps at 6 digits`, `submits entered pin`.
  - setup: `age then pin sends setPin with ageGroup`, `mismatched pins show error and send nothing`.
  - family: `renders social switches from view`, `switch sends setSocial with token`, `age change asks before sending`, `pinRejected with retryAtMs shows wait message`, `reset date shown when present`.
  - blocked: `heading follows reason`, `ask a parent sends allowDomain with duration`, `domainAllowed shows nothing more`.
  - newtab: `hint shown once and close sends hideToolsHint`.
- [ ] **Step 2: Run** `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement** the pages in the brand, and add `Page::Setup|Family|Blocked` message rules for `HideToolsHint` (new tab only) and `OpenFamily` (top bar only) in `pages.rs`, with tests in `pages.rs`.
- [ ] **Step 4: Run** `npm test`, `npm run build` and `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: Verify manually** in a "Family: parents" checklist section:
  - fresh data folder → setup only, and the address bar does nothing;
  - each age group blocks what its card says;
  - Ask a parent: wrong PIN 5× locks; the right PIN with "1 hour" loads the site;
  - switching Instagram on for a child works without a restart;
  - deleting `family.json` → setup again, with the reset date on the family page.
- [ ] **Step 6: Commit** `git commit -m "Add setup, block screen and family pages"`.

---

### Task 6: Side panel and tool buttons

**Files:**
- Create: `crates/brisk/src/panel.rs`, `ui/panel/{index.html,main.ts,panel.ts,style.css}`, `ui/tests/panel.test.ts`
- Modify: `crates/brisk/src/window.rs` (content area becomes a horizontal box), `crates/brisk/src/handlers/{mod,request,keyboard}.rs` (`Role::Panel`), `crates/brisk-core/src/pages.rs`, `protocol.rs`, `ui/topbar/*` (four tool buttons), `ui/vite.config.ts`

**Interfaces:**
- Produces, in `pages.rs`:
  - `Page::Panel` (host `panel`), `Page::Draw` (host `draw`), `Page::Pdf` (host `pdf`). All three are app-initiated only in `content_navigation_allowed`; `brisk://panel/` is never allowed in a tab.
  - `asset_path` never serves paths under `/api/` (Task 9 routes those).
- Produces, in `protocol.rs`:
  - `#[serde(rename_all = "camelCase")] pub enum PanelTool { Notes, Reminders }` and `pub enum Tool { Draw, Pdf }`
  - `UiMessage::TogglePanel { tool: PanelTool }` (top bar), `UiMessage::OpenTool { tool: Tool }` (top bar), `UiMessage::PanelReady` (panel), `UiMessage::OpenUrl { url: String }` (panel; opens a new tab after the active one; http, https and file only)
  - `RustMessage::PanelState { open: Option<PanelTool> }`, sent to the top bar and the panel
  - `RustMessage::ActivePage { url: Option<String>, title: String }`, sent to the panel on `PanelReady`, tab activation and main-frame load end in the active tab
- Produces, in `panel.rs`: `pub struct SidePanel` with `toggle(tool)`, `close()`, `is_open() -> Option<PanelTool>` and `browser() -> Option<Browser>`. The panel's `BrowserView` is created on first open and hidden when closed (kept alive). Its view delegate returns preferred width 360 DIP.
- Window layout: below the spacer, a `body` panel (flex 1) with a horizontal `BoxLayout` holds the tab content views (flex 1) and the panel view (flex 0). `add_content` adds tab views to `body`.
- `Role::Panel`: navigation limited to `brisk://panel/`; keyboard shortcuts behave as in the top bar (Ctrl+T, Ctrl+W and so on still work).
- Top bar: buttons Notes, Reminders, Draw and PDF (icons with labels as tooltips), to the right of the address bar. The open panel tool's button shows the Teal Tint selected state.

- [ ] **Step 1: Write the failing tests.**
  - `pages`: `panel_never_in_tab` (`content_navigation_allowed("brisk://panel/", true, false) == false`); `draw_and_pdf_app_initiated_only`; `panel_messages_only_from_panel` (`OpenUrl` refused from NewTab; `TogglePanel` refused from Panel); `asset_path_never_serves_api` (`brisk://draw/api/scene?id=1` → `None`).
  - `protocol`: `parse_toggle_panel`, `parse_open_url`.
  - `panel.test.ts`: `shows notes or reminders per PanelState`, `ActivePage updates header`.
  - `topbar`: `tool buttons send TogglePanel and OpenTool`, `selected state follows PanelState`.
- [ ] **Step 2: Run** `cargo test -p brisk-core pages protocol` and `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.** `OpenUrl` with a non-web scheme is ignored. Clicking the open tool's button closes the panel; the panel stays open across tab switches.
- [ ] **Step 4: Run** `cargo test --workspace`, `npm test` and `npm run build`. Expected: PASS. Manually: the panel opens beside the page and the page reflows; it survives tab switches; dark mode works; F12 is still swallowed in the panel.
- [ ] **Step 5: Commit** `git commit -m "Add side panel and tool buttons"`.

---

### Task 7: Notes

**Files:**
- Create: `crates/brisk-core/src/tools/{mod,notes}.rs`, `crates/brisk-core/src/migrate.rs`, `crates/brisk-core/src/files.rs`, `ui/panel/notes.ts`, `ui/tests/notes.test.ts`
- Modify: `crates/brisk-core/src/storage.rs` (`conn` becomes `pub(crate)`; `init` calls `migrate`), `lib.rs`, `protocol.rs`, `pages.rs`, `crates/brisk/src/controller.rs`

**Interfaces:**
- Produces, in `migrate.rs`: `pub(crate) fn migrate(conn: &Connection) -> rusqlite::Result<()>`. It runs numbered steps above `PRAGMA user_version`, each in one transaction. Version 1 = notes. Existing history and session tables are untouched.
- Produces, in `tools/mod.rs`:
  - `pub struct PageRef { pub url: String, pub title: String, pub host: String }`
  - `pub fn page_key(url: &str) -> Option<PageRef>`: http, https and file only; drops the `#fragment`; keeps the query; title empty; host empty for file. Anything else → `None`.
- Produces, in `tools/notes.rs`:
  - `pub const MAX_NOTE_CHARS: usize = 20_000;`
  - `pub struct Note { id: i64, page_url: Option<String>, page_title: String, host: String, text: String, created_ms: u64, updated_ms: u64 }` (serde camelCase)
  - `impl Store`:
    - `save_note(&self, id: Option<i64>, page: Option<&PageRef>, text: &str, now_ms: u64) -> rusqlite::Result<Option<Note>>`: `None` if the text is over `MAX_NOTE_CHARS`; an empty text on an existing note deletes it.
    - `notes_for_page(&self, url: &str) -> Vec<Note>`
    - `notes_for_host(&self, host: &str, except_url: &str) -> Vec<Note>`
    - `unattached_notes(&self) -> Vec<Note>`
    - `search_notes(&self, text: &str, limit: usize) -> Vec<Note>`: trigram FTS over text and title for 3+ characters, else `LIKE`; empty text gives all notes, newest first.
    - `delete_note(&self, id, now_ms)` (soft), `undelete_note(&self, id)`, `purge_deleted(&self, before_ms)` (called at start with `now - 86_400_000`), `all_notes(&self) -> Vec<Note>`
- Produces, in `files.rs`: `pub fn unique_path(dir: &Path, file_name: &str) -> PathBuf`, which adds ` (2)`, ` (3)` and so on before the extension.
- Produces, in `protocol.rs`:
  - UiMessage:
    - `SaveNote { key: String, id: Option<i64>, attach: bool, text: String }`: `attach` ties the note to the active page;
    - `DeleteNote { id }`, `UndeleteNote { id }`;
    - `SearchNotes { text }`;
    - `ExportNotes { format: ExportFormat }`, where `ExportFormat` is `Txt` or `Md`.
  - RustMessage:
    - `PageNotes { page: Option<PageRef>, this_page: Vec<Note>, this_site: Vec<Note>, unattached: Vec<Note> }`;
    - `NoteSaved { key, note: Option<Note> }` (`None` = too long);
    - `NoteResults { text, items: Vec<Note> }`;
    - `Exported { file_name: String }`.

  All are panel-only in `pages.rs`.
- Panel UI:
  - "This page", then "This site", then "Not tied to a page" when there's no page;
  - a new-note box that autosaves 600 ms after typing stops, using a client `key` until the first `NoteSaved` gives the id;
  - links in note text made clickable (they send `OpenUrl`);
  - an "All notes" view with search;
  - delete with an "Undo" bar for 8 s;
  - export as `.md` or `.txt` (written to Downloads as `Brisk notes YYYY-MM-DD.md`, via `unique_path`).
- `PageNotes` is sent on `PanelReady`, on `ActivePage` changes and after every save or delete.

- [ ] **Step 1: Write the failing tests.**
  - `tools`: `page_key_drops_fragment` (`https://a.test/x?q=1#top` and `#end` → same key); `page_key_refuses_internal` (`brisk://newtab/`, `about:blank`, `data:` → `None`); `file_page_has_no_host`.
  - `notes`:
    - `save_update_and_list_by_page`
    - `site_list_excludes_this_page`
    - `too_long_is_refused` (20,001 chars → `None`, nothing stored)
    - `empty_text_deletes`
    - `search_finds_substring_in_text_and_title`
    - `soft_delete_undo_and_purge`
    - `migration_keeps_history` (open a v0 database with history rows → still there, and `user_version` = 1)
    - `migration_is_idempotent`
  - `files`: `unique_path_adds_counter` (`a.md` exists → `a (2).md`; both exist → `a (3).md`).
  - `notes.test.ts`: `typing autosaves once after pause`, `noteSaved maps key to id`, `too long shows message`, `undo restores`, `links send openUrl`.
- [ ] **Step 2: Run** `cargo test -p brisk-core` and `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`, `npm test` and `npm run build`. Expected: PASS. Manually: a note written on a page reappears on revisit (also with a different `#fragment`), "All notes" search works, export lands in Downloads.
- [ ] **Step 5: Commit** `git commit -m "Add notes in the side panel"`.

---

### Task 8: Reminders, Windows notifications and relaunch

**Files:**
- Create: `crates/brisk-core/src/tools/reminders.rs`, `crates/brisk-core/src/activation.rs`, `crates/brisk/src/notify.rs`, `crates/brisk/src/identity.rs`, `ui/panel/reminders.ts`, `ui/tests/reminders.test.ts`
- Modify: `migrate.rs` (version 2), `protocol.rs`, `pages.rs`, `crates/brisk/src/{app,controller,lib}.rs`, `crates/brisk/Cargo.toml` (`windows` crate with the features Task 1 found), `ui/topbar/*` (badge on Reminders)

**Interfaces:**
- Produces, in `reminders.rs`:
  - `pub struct Reminder { id: i64, title: String, due_ms: u64, page_url: Option<String>, page_title: String, done: bool, created_ms: u64 }` (serde camelCase)
  - `impl Store`:
    - `add_reminder(&self, title: &str, due_ms: u64, page: Option<&PageRef>, now_ms: u64) -> Result<Reminder, ReminderError>`, where `ReminderError` is `InPast` (`due_ms <= now_ms`), `EmptyTitle`, `TooLong` (> 200 chars) or `Db`;
    - `update_reminder(&self, id, title, due_ms, now_ms) -> Result<Reminder, ReminderError>`;
    - `set_done(&self, id, done: bool)`, `delete_reminder(&self, id)`;
    - `upcoming(&self, now_ms) -> Vec<Reminder>` (not done, due after now, soonest first);
    - `due_unfinished(&self, now_ms) -> Vec<Reminder>` (not done, due at or before now; this list is "missed or due" and drives the badge);
    - `done_reminders(&self, limit) -> Vec<Reminder>`;
    - `reminder(&self, id) -> Option<Reminder>`.
- Produces, in `activation.rs`:
  - `pub enum Activation { Reminder(i64) }`
  - `pub fn parse_activation(arg: &str) -> Option<Activation>`: exactly `brisk-app:reminder/<positive i64>`, case-insensitive scheme, nothing else.
- Produces, in `notify.rs`:
  - `pub fn schedule(r: &Reminder) -> Result<(), String>`: a `ScheduledToastNotification` with tag `r<id>`, title "Reminder", body = title and page title, `launch="brisk-app:reminder/<id>"` with `activationType="protocol"`.
  - `pub fn unschedule(id: i64)`: removes any scheduled toast with that tag.
  - `pub fn resync(store: &Store, now_ms: u64)`: at start, unschedule everything that's ours and schedule every upcoming reminder (keeps Windows in step after a crash or a moved bundle).
- Produces, in `identity.rs`:
  - `pub const APP_ID: &str = "Brisk.Browser";`
  - `pub fn ensure_identity(exe: &Path)`: set the process AppUserModelID; create or rewrite `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Brisk.lnk` with `APP_ID` when it's missing or points elsewhere; register `HKCU\Software\Classes\brisk-app` (URL Protocol, `shell\open\command` = `"<exe>" "%1"`) when missing or different. Called from `on_context_initialized`.
- Relaunch:
  - `BrowserProcessHandler::on_already_running_app_relaunch` parses each command-line argument with `parse_activation`, posts a task that opens the Reminders panel focused on that reminder, and returns 1.
  - At first start, the same parse runs on Brisk's own arguments.
  - Unknown arguments are ignored.
- `brisk-app:` links inside web pages must do nothing: Brisk doesn't implement `on_protocol_execution` to allow it, and `request.rs` cancels navigations to `brisk-app:`.
- Produces, in `protocol.rs`:
  - UiMessage:
    - `AddReminder { title, due_ms: u64, attach: bool }`;
    - `UpdateReminder { id, title, due_ms }`;
    - `SetReminderDone { id, done }`, `DeleteReminder { id }`;
    - `RemindersReady`.
  - RustMessage:
    - `Reminders { due: Vec<Reminder>, upcoming: Vec<Reminder>, done: Vec<Reminder>, focus: Option<i64> }`;
    - `ReminderRefused { reason: String }`;
    - `ReminderBadge { count: u32 }` (top bar).
- Panel UI:
  - a form with title, date and time (the browser's local `datetime-local`, converted to UTC ms in TypeScript) and "Link this page";
  - lists: "Missed or due" (top, Warning accent), "Upcoming", "Done";
  - mark done, edit, delete;
  - `focus` scrolls to and highlights that reminder.

  Every add, edit or delete schedules or unschedules in Rust.

- [ ] **Step 1: Write the failing tests.**
  - `reminders`:
    - `past_time_refused`
    - `empty_and_long_titles_refused`
    - `upcoming_sorted_soonest_first`
    - `due_unfinished_drives_badge` (due 1 min ago, not done → in the list; marked done → gone)
    - `update_moves_between_lists`
    - `migration_v2_keeps_notes`
  - `activation`: `parses_reminder_link`; `rejects_other_forms` (`brisk-app:reminder/0`, `/-1`, `/1/x`, `brisk-app:evil`, `https://x`, `brisk-app:reminder/99999999999999999999`).
  - `request`: `brisk_app_links_cancelled` (a pure helper `blocked_external_scheme(url) -> bool` in `pages.rs`, tested there).
  - `reminders.test.ts`: `local time converts to utc ms` (fixed TZ via `process.env.TZ` in the test), `refused shows reason`, `focus highlights reminder`, `lists render in three groups`.
- [ ] **Step 2: Run** `cargo test -p brisk-core` and `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.** If Task 1 found that scheduled toasts don't work for the bundle, implement the recorded fallback instead (a timer in the controller shows an immediate toast while Brisk runs), and keep the missed list.
- [ ] **Step 4: Run** `cargo test --workspace`, `npm test` and `npm run build`. Expected: PASS. Manually ("Reminders" checklist section):
  - a reminder 2 minutes ahead fires with Brisk closed, and clicking it opens Brisk on the reminders panel with it highlighted;
  - the same with Brisk open (no second window);
  - deleting a reminder before it's due → no toast;
  - moving the bundle folder and starting it → the shortcut and protocol are rewritten, and toasts still open Brisk;
  - a page with `<a href="brisk-app:reminder/1">` → clicking does nothing.
- [ ] **Step 5: Commit** `git commit -m "Add reminders with Windows notifications"`.

---

### Task 9: API requests in the scheme handler

**Files:**
- Create: `crates/brisk/src/api.rs`
- Modify: `crates/brisk/src/scheme.rs`, `crates/brisk-core/src/pages.rs`

**Interfaces:**
- Produces, in `pages.rs`:
  - `pub enum ApiRoute`:
    - `DrawScene { id: i64 }` (GET), `DrawSave { id: i64 }` (POST), `DrawThumb { id: i64 }` (GET), `DrawThumbSave { id: i64 }` (POST);
    - `PdfRender { doc: u32, page: u32, width: u32, rev: u32 }` (GET);
    - `PdfUpload { doc: u32, kind: UploadKind }` (POST), where `UploadKind` is `Image` or `Signature`.
  - `api_route(url, method) -> Option<ApiRoute>`: query parameters must be present and parse; `width` is clamped to 64–4096.
  - `pub fn api_page(route: &ApiRoute) -> Page`: `Draw` for the draw routes, `Pdf` for the PDF ones.
- Produces, in `api.rs`:
  - `pub trait ApiBackend { fn get(&self, route: &ApiRoute) -> Result<(Vec<u8>, &'static str), u16>; fn post(&self, route: &ApiRoute, body: Vec<u8>) -> Result<Vec<u8>, u16>; }`, with backends registered by Tasks 10 and 11.
  - A `ResourceHandler` that:
    1. checks the requesting frame's URL with `bridge_page(frame_url) == Some(api_page(route))` (else 403);
    2. reads the whole POST body (`request.post_data()` elements, bytes and files refused) up to 64 MB (else 413);
    3. calls the backend off the IO thread. It answers through the handler's callback when the work finishes, so the IO thread never blocks on SQLite or PDFium.

  The scheme factory sends `/api/` URLs here and everything else to the existing static path. Responses carry the same CSP and `Cache-Control: no-store` headers.

- [ ] **Step 1: Write the failing tests** in `pages.rs`:
  - `api_routes_parse` (each variant, with GET or POST as listed)
  - `api_wrong_method_refused`
  - `api_bad_params_refused` (missing id, `id=abc`, `id=-1`)
  - `api_width_clamped`
  - `api_page_mapping`

  In `api.rs` (pure helper): `frame_check(frame_url, route)`. `https://evil.test/` → false, `brisk://pdf/` for a draw route → false, `brisk://draw/` for a draw route → true.
- [ ] **Step 2: Run** `cargo test -p brisk-core pages` and `cargo test -p brisk api`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: PASS. Manually: a local test page that runs `fetch("brisk://draw/api/scene?id=1")` and `navigator.sendBeacon("brisk://draw/api/save?id=1", "x")` → both 403 and nothing stored. Add this to the checklist.
- [ ] **Step 5: Commit** `git commit -m "Serve internal API requests with a frame check"`.

---

### Task 10: Drawing board

**Files:**
- Create: `crates/brisk-core/src/tools/drawings.rs`, `ui/draw/{index.html,main.tsx,list.ts,style.css}`, `ui/tests/draw-list.test.ts`
- Modify: `migrate.rs` (version 3), `protocol.rs`, `pages.rs` (CSP and served file types per Task 1, for `draw` only), `crates/brisk/src/scheme.rs`, `crates/brisk/src/controller.rs` (`OpenTool { Draw }` → new tab `brisk://draw/`), `ui/package.json` (`@excalidraw/excalidraw`, `react`, `react-dom`, `@vitejs/plugin-react`), `ui/vite.config.ts`, `ui/tsconfig.json` (JSX)

**Interfaces:**
- Produces, in `drawings.rs`:
  - `pub struct DrawingInfo { id: i64, name: String, updated_ms: u64 }` (serde camelCase)
  - `impl Store`:
    - `create_drawing(&self, name, now_ms) -> DrawingInfo` (default name "Drawing YYYY-MM-DD HH:MM", local time passed in by the caller);
    - `list_drawings(&self) -> Vec<DrawingInfo>` (newest first);
    - `rename_drawing(&self, id, name)`, `delete_drawing(&self, id)`;
    - `drawing_scene(&self, id) -> Option<Vec<u8>>`;
    - `save_drawing_scene(&self, id, scene: &[u8], now_ms) -> bool`: one transaction; false and unchanged if the id is unknown or the body isn't valid JSON;
    - `drawing_thumb(&self, id) -> Option<Vec<u8>>`, `save_drawing_thumb(&self, id, png: &[u8])`.
  - The scene is stored as a BLOB in its own table; thumbnails in another.
- Produces, in `protocol.rs` (draw page only):
  - UiMessage: `DrawReady`, `CreateDrawing`, `RenameDrawing { id, name }`, `DeleteDrawing { id }`.
  - Export is done in the page: Excalidraw makes the PNG or SVG, and the page POSTs it to a new route, `ApiRoute::DrawExport { id: i64, format: ImageFormat }` (POST; `ImageFormat` is `Png` or `Svg`). Its backend writes `<name>.png|svg` to Downloads via `unique_path` and returns the file name.
  - RustMessage: `Drawings { items: Vec<DrawingInfo> }`, `DrawingCreated { info }`.
- The `ApiBackend` for draw routes uses the `Store`. `Store` lives in the controller on the UI thread, so the backend opens its own connection to `brisk.db` (WAL allows it) on a worker thread.
- Page:
  - a list view (cards with thumbnail, name, last edited; new, rename, delete);
  - an editor view: Excalidraw full-page with collaboration, the share link and the online library hidden (`UIOptions`, no `onLinkOpen` to the network);
  - autosave: POST to `DrawSave` 1.5 s after the last change, and on `visibilitychange`; a thumbnail POST after each save, at 320 px wide.

  `EXCALIDRAW_ASSET_PATH` and the CSP follow Task 1's notes.

- [ ] **Step 1: Write the failing tests.**
  - `drawings`:
    - `create_list_rename_delete`
    - `save_and_load_scene`
    - `invalid_json_keeps_previous`
    - `unknown_id_refused`
    - `large_scene_round_trip` (30 MB scene)
    - `migration_v3_keeps_notes_and_reminders`
  - `pages`: `draw_csp_only_on_draw` (the CSP helper returns the relaxed policy for `brisk://draw/` and the strict one for every other page); `draw_export_route_parses`.
  - `draw-list.test.ts`: `renders drawings newest first`, `rename sends renameDrawing`, `delete asks first`.
- [ ] **Step 2: Run** `cargo test -p brisk-core` and `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`, `npm test` and `npm run build`. Expected: PASS. Manually ("Drawing board" section): with the network unplugged, draw, paste an image, close the tab and reopen → it's all there; export PNG and SVG to Downloads; startup time unchanged (the draw bundle loads only on the draw page).
- [ ] **Step 5: Commit** `git commit -m "Add the Excalidraw drawing board"`.

---

### Task 11: PDF engine: documents, page operations, conversions

**Files:**
- Create: `crates/brisk-pdf/{Cargo.toml,src/lib.rs,src/worker.rs,src/ops.rs,src/convert.rs}`, `crates/brisk-pdf/tests/fixtures/` (small PDFs made by a test helper, plus hostile samples: broken xref, zero pages, with JavaScript, encrypted with "secret", an image renamed `.pdf`), `crates/brisk-pdf/tests/engine.rs`
- Modify: workspace `Cargo.toml`, `scripts/dev-env.ps1` (fetch the prebuilt `pdfium.dll` once into `C:/brisk-build/pdfium/`), `.cargo/config.toml` or the test setup (`PDFIUM_DYNAMIC_LIB_PATH`)

**Interfaces:**
- Produces, in `lib.rs`:
  - `pub struct PdfEngine`: owns one worker thread holding `Pdfium` and every open document. `PdfEngine::start(dll_path: &Path) -> Result<PdfEngine, PdfError>`.
  - `pub type DocId = u32;`
  - `pub struct DocInfo { pub id: DocId, pub name: String, pub pages: Vec<(f32, f32)>, pub rev: u32, pub encrypted_input: bool }`: page sizes in points.
  - `pub enum PdfError { TooLarge, TooManyPages, Password, NotPdf, Damaged(String), NotFound, Io(String) }`, with `message(&self) -> &'static str` giving plain text for the page.
  - Blocking calls (each sends a job to the worker and waits; callers are never on the CEF UI thread):
    - `open(path: &Path, password: Option<&str>) -> Result<DocInfo, PdfError>`: refuses > 500 MB before reading and > 2,000 pages after opening;
    - `open_bytes(name, bytes, password)`;
    - `close(id)`;
    - `render(id, page_index, width_px) -> Result<Vec<u8>, PdfError>` (PNG);
    - `apply(id, cmd: PdfCommand) -> Result<DocInfo, PdfError>` (bumps `rev`);
    - `undo(id) -> Result<DocInfo, PdfError>`: snapshots before each command, at most 20 and at most 500 MB in total, oldest dropped first;
    - `save(id, path: &Path) -> Result<(), PdfError>`: writes `<path>.part` and then renames.
- Produces, in `ops.rs`:
  - `#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")] pub enum PdfCommand`:
    - `Rotate { pages: Vec<u32>, quarter_turns: i32 }`
    - `Delete { pages: Vec<u32> }`: refuses deleting every page
    - `Move { from: Vec<u32>, to: u32 }`
    - `Merge { other: DocId }`: appends

    Indexes are 0-based; any out of range → `PdfError::NotFound`.
  - `PdfEngine::extract(id, pages: &[u32]) -> Result<DocInfo, PdfError>`: a new document from those pages (used by split).
  - `pub fn split_ranges(spec: &str, page_count: u32) -> Result<Vec<Vec<u32>>, String>`: parses `"1-3, 5, 8-"` (1-based, as typed) into groups; empty → one group per page.
- Produces, in `convert.rs`:
  - `images_to_pdf(images: &[PathBuf]) -> Result<DocId, PdfError>`: one A4 page per image, portrait or landscape following the image, the image fitted inside 1 cm margins; PNG, JPEG and WebP accepted.
  - `pdf_to_images(id, dir: &Path, dpi: u32) -> Result<Vec<PathBuf>, PdfError>`: `page-001.png` and so on, at 150 dpi by default.
- PDFium is bound without V8 (the prebuilt non-V8 build), so PDF JavaScript can't run. Forms are handled in Task 12.

- [ ] **Step 1: Write the failing tests** in `tests/engine.rs` (skipped with a clear message if `PDFIUM_DYNAMIC_LIB_PATH` is unset):
  - `open_reports_pages_and_sizes`
  - `refuses_too_large` (a sparse 600 MB file → `TooLarge` without reading it)
  - `refuses_2001_pages`
  - `password_needed_then_ok`
  - `not_pdf_and_damaged` (a renamed PNG → `NotPdf`; broken xref → opens repaired or `Damaged`, never a panic; zero pages → `Damaged`)
  - `javascript_pdf_opens_without_running`
  - `rotate_delete_move` (check page sizes and order after saving and reopening)
  - `delete_all_refused`
  - `merge_appends`
  - `extract_makes_new_doc`
  - `split_ranges_parse` (`"1-3, 5, 8-"` with 10 pages → `[[0,1,2],[4],[7,8,9]]`; `"0"`, `"5-3"`, `"11"` → `Err`)
  - `undo_restores_previous`
  - `undo_keeps_20`
  - `images_to_pdf_orientation`
  - `pdf_to_images_count`
  - `render_png_width`
  - `save_is_atomic` (no `.part` left; an existing target untouched when the save fails)
- [ ] **Step 2: Run** `cargo test -p brisk-pdf`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p brisk-pdf` and `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add the PDF engine: page operations and conversions"`.

---

### Task 12: PDF engine: editing, forms, signing, page numbers, watermark, protect, compress

**Files:**
- Create: `crates/brisk-pdf/src/edit.rs`, `crates/brisk-pdf/src/secure.rs`, `crates/brisk-pdf/assets/` (the handwriting font for typed signatures, OFL, with its licence)
- Modify: `ops.rs` (more `PdfCommand` variants), `crates/brisk-pdf/tests/engine.rs`

**Interfaces:**
- New `PdfCommand` variants. Coordinates are PDF points with the origin at the page's bottom-left; colors are `#RRGGBB`.
  - `AddText { page, x, y, text, size_pt, color }`: uses Segoe UI from `C:\Windows\Fonts\segoeui.ttf`, embedded, so non-Latin text works.
  - `AddImage { page, x, y, w, h, upload: u32 }`: `upload` is the id the upload route returned.
  - `Highlight { page, rects: Vec<[f32; 4]> }`: filled `#FFE45C` at 40% opacity, as page objects.
  - `Ink { page, strokes: Vec<Vec<[f32; 2]>>, width_pt, color }`
  - `FillField { name, value }`: text, checkbox (`"on"`/`"off"`) and choice fields; fields stay editable.
  - `Sign { page, x, y, w, h, upload }`: a drawn or picked image. Typed signatures are rendered to an image in the page with the bundled font, then uploaded.
  - `PageNumbers { start_at: u32, skip_first: bool, position: NumberPosition }`, where `NumberPosition` is `BottomCenter`, `BottomRight` or `TopRight`; 10 pt, Muted gray.
  - `Watermark { text, opacity: f32 }`: diagonal at 45°, centered, 50% gray, on every page.
- Produces:
  - `PdfEngine::fields(id) -> Result<Vec<FormField { name, kind, value, options }>, PdfError>`
  - `PdfEngine::upload(id, bytes: Vec<u8>) -> Result<u32, PdfError>`: PNG, JPEG or WebP only, at most 20 MB; ids are per document.
  - `secure.rs`:
    - `protect(id, password: &str, path: &Path) -> Result<(), PdfError>`, using the library and cipher Task 1 picked (absent if Task 1 found none);
    - `unlock`: opening with the password and saving writes an unencrypted file;
    - `compress(id, path) -> Result<(u64, u64), PdfError>` (before and after bytes): re-encodes images above 150 dpi to JPEG quality 70 at 150 dpi, compresses streams, and keeps the original (returning equal sizes) if the result isn't smaller.

- [ ] **Step 1: Write the failing tests:**
  - `text_is_extractable_after_save` (including `"ñandú 東京"`)
  - `image_placed_at_rect`
  - `highlight_and_ink_add_objects`
  - `fill_text_and_checkbox_fields`
  - `fields_listed`
  - `sign_places_image`
  - `upload_rejects_non_image_and_oversize`
  - `page_numbers_skip_first`
  - `watermark_on_every_page`
  - `protect_requires_password` (if available: reopen without a password → `Password`, with it → ok)
  - `unlock_writes_plain`
  - `compress_reduces_image_heavy_file` (a fixture with a 300 dpi photo → smaller)
  - `compress_keeps_original_when_not_smaller`
- [ ] **Step 2: Run** `cargo test -p brisk-pdf`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test -p brisk-pdf` and `cargo test --workspace`. Expected: PASS.
- [ ] **Step 5: Commit** `git commit -m "Add PDF editing, forms, signing, numbering, protect and compress"`.

---

### Task 13: PDF tools page and Edit PDF

**Files:**
- Create: `crates/brisk/src/pdf_bridge.rs`, `ui/pdf/{index.html,main.ts,grid.ts,editor.ts,tools.ts,style.css}`, `ui/tests/pdf.test.ts`
- Modify: `crates/brisk/Cargo.toml` (`brisk-pdf`), `protocol.rs`, `pages.rs`, `crates/brisk-core/src/tabs.rs` (`Tab.is_pdf: bool`), `crates/brisk/src/handlers/{resource,download}.rs`, `crates/brisk/src/controller.rs`, `ui/topbar/*` (Edit PDF button), `ui/vite.config.ts`, `scripts/bundle.ps1` (copy `pdfium.dll`)

**Interfaces:**
- Consumes: `PdfEngine` (Tasks 11 and 12), `ApiRoute::PdfRender` and `PdfUpload` (Task 9).
- Produces, in `protocol.rs` (PDF page only):
  - UiMessage:
    - `PdfReady`;
    - `PdfOpen { password: Option<String> }`: Rust shows the Windows open dialog, filtered to PDF, multi-select for merge;
    - `PdfOpenImages`;
    - `PdfApply { doc, cmd: PdfCommand }`, `PdfUndo { doc }`, `PdfFields { doc }`;
    - `PdfSave { doc, save_as: bool }`;
    - `PdfSplit { doc, ranges: String }`, `PdfToImages { doc }`;
    - `PdfProtect { doc, password }`, `PdfCompress { doc }`, `PdfClose { doc }`.
  - RustMessage:
    - `PdfOpened { info: DocInfo }`, `PdfChanged { info: DocInfo }`;
    - `PdfFieldsList { doc, fields }`;
    - `PdfPasswordNeeded { name }`;
    - `PdfError { message }`;
    - `PdfSaved { file_names: Vec<String> }`;
    - `PdfCompressed { before, after }`;
    - `PdfBusy { label: Option<String> }`.
  - UiMessage `EditPdf` (top bar) → see below.
- `pdf_bridge.rs`:
  - starts `PdfEngine` lazily on the first PDF page, with the dll next to `brisk.exe` (debug: `C:/brisk-build/pdfium/`);
  - runs every engine call on a worker thread, and posts results back to the UI thread for `send_to_ui`;
  - sends `PdfBusy` while a call takes longer than 300 ms.

  Saving writes `<name> (edited).pdf` to Downloads via `unique_path`; "Save as" uses the Windows save dialog. Split writes `<name> (pages 1-3).pdf` and so on. PDF to images writes into a new folder `<name> (images)` in Downloads.
- Edit PDF:
  - `resource.rs` marks a tab `is_pdf` when its main-frame response has mime `application/pdf`; it's cleared on the next main-frame navigation.
  - The top bar shows **Edit PDF** while the active tab `is_pdf`.
  - `EditPdf` → `browser.host().start_download(url)`. The download handler recognises the URL as a pending PDF edit and saves it without a dialog to `<data_dir>/tmp/<random>.pdf`. On completion, it opens a new tab `brisk://pdf/` and hands it that file (as if opened). `tmp/` is emptied at start.
- Page:
  - a start view with buttons Open PDF, Merge PDFs, Images to PDF;
  - then a thumbnail grid: render route at 200 px; select, drag to reorder, rotate, delete;
  - a toolbar: Split, To images, Page numbers, Watermark, Protect, Compress, Undo, Save;
  - an editor view for one page at a time: tools Text, Image, Highlight, Draw, Sign (draw, type or pick), Form fields (list with inputs). Clicks are mapped from CSS pixels to PDF points with the page size from `DocInfo`.

  Thumbnails reload when `rev` changes. Errors show `PdfError.message` in a bar.

- [ ] **Step 1: Write the failing tests.**
  - `tabs`: `is_pdf_serialized_and_cleared`.
  - `pages`: `pdf_messages_only_on_pdf_page`, `edit_pdf_only_from_topbar`.
  - `pdf.test.ts`:
    - `css click maps to pdf points` (a 612×792 pt page shown 306 px wide: a click at (153, 0) → (306, 792))
    - `rotate sends PdfApply with selected pages`
    - `drag reorder sends move`
    - `rev change reloads thumbnails`
    - `password needed shows prompt`
    - `typed signature uploads png then sends sign`
    - `error message shown`
- [ ] **Step 2: Run** `cargo test --workspace` and `npm test`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo test --workspace`, `npm test` and `npm run build`. Expected: PASS. Manually ("PDF tools" section), on real files:
  - a 300-page textbook;
  - a scanned form;
  - a government form with fields;
  - a protected file;
  - Edit PDF from a PDF opened on a site that needs a login (cookies carry over);
  - every first-cut tool once, with the result opened in Edge;
  - the UI stays responsive during compress;
  - nothing is uploaded (network unplugged after opening).
- [ ] **Step 5: Commit** `git commit -m "Add the PDF tools page and Edit PDF"`.

---

### Task 14: Performance, notices, bundle and the full checklist

**Files:**
- Create: `THIRD-PARTY-NOTICES.txt` (Chromium/CEF, HaGeZi list (GPL-3.0, separate file), Excalidraw (MIT), its fonts (OFL), React (MIT), PDFium (BSD-3-Clause/Apache-2.0), pdfium-render, lopdf if used, the signature font (OFL), the Rust crates via `cargo about` or a hand-made list)
- Modify: `scripts/bundle.ps1` (copy `THIRD-PARTY-NOTICES.txt`, `pdfium.dll`, `lists/`), `README.md` (Lite features, the PDFium download step), `docs/manual-checklist.md`

- [ ] **Step 1: Bundle** with `scripts/bundle.ps1`. Expected: `C:/brisk-build/bundle/Brisk/` contains `brisk.exe`, `pdfium.dll`, `lists/*.txt`, `blocklist-snapshot.txt`, `blocklist-NOTICE.txt` and `THIRD-PARTY-NOTICES.txt`.
- [ ] **Step 2: Measure** in the release bundle and record the numbers:
  - warm start to the UI's `ready` (target < 1 s, as before);
  - panel open time (target < 150 ms after the first open);
  - draw page first paint;
  - PDF thumbnail grid for a 300-page file (first screen < 2 s).

  If startup is now ≥ 1 s, find what moved (likely list loading or identity work) and push it off the UI thread before continuing.
- [ ] **Step 3: Run** `cargo test --workspace`, `cargo test -p brisk-core --release -- --ignored` and `npm test`. Expected: PASS.
- [ ] **Step 4: Run the whole manual checklist** on the bundle, old and new sections, and record pass or fail per line.
- [ ] **Step 5: Commit** `git commit -m "Bundle Lite with notices, measurements and checklist results"`.
