# Brisk Lite: design

Date: 2026-12-22. Builds on the browser in [2026-12-22-cef-browser-design.md](2026-12-22-cef-browser-design.md) (the "v1 spec") and its plan, where Tasks 1–15 and 17 are done and Task 16 (PIN setup, block screen, family page) was put on hold for this design.

## Intent

Brisk is becoming a family of editions for homes, schools and universities, all blocking pornography by default. **Lite is the free edition and the base the others build on.** It's for families and anyone who wants a safe, calm browser. What makes it worth choosing over Chrome with a filter:

- it blocks adult content out of the box and adapts to who uses the computer (a child, a teenager, adults)
- it has study tools built in, one click away: notes and reminders beside the page, and a drawing board and PDF tools in their own tabs
- it looks like its own product: the Speed-B mark and the Teal / Lime / Ink palette

The owner wants the tools to be "lighter and faster", which is why the heavy work behind them is in Rust.

### The editions (context; only Lite is designed here)

| Edition | For | In short |
|---|---|---|
| Lite (free) | Families, anyone | This document |
| Plus, schools and universities | IT staff | IT's allow-only list, setup through Windows management tools, library proxy, campus resources from home, the same tools |
| Plus, families | Parents | Parents' allow-only list with simple setup; manage rules and see blocked pages from their phone (an online service) |

Order agreed with the owner: Lite → Plus for schools → campus connection (university VPN) → Plus for families. Each gets its own design and plan.

## Goals (Lite)

1. **Brand.** The approved look everywhere: top bar, new-tab page, block screen, setup, family page and tools (see Brand).
2. **First run.** Before the first page: who uses this computer (child under 13, teenager, adults), then a parent PIN.
3. **Age groups.** Each age group turns on a set of category block lists on top of the always-on pornography filter.
4. **Parent controls.** "Ask a parent" on the block screen; the family page behind the PIN. This finishes the v1 spec's family filter items 5–8, plus the age group.
5. **Notes**, in a side panel beside the page, tied to the page they were written on, with an "All notes" list and search.
6. **Reminders**, in the same side panel, delivered as Windows notifications even when Brisk is closed.
7. **Drawing board**: Excalidraw, in its own tab, offline, drawings saved on the computer.
8. **PDF tools**, in their own tab, entirely on the computer: merge, split, reorder, rotate and delete pages; images to PDF and PDF to images; add text, images, highlights and freehand drawing; fill in forms and sign; page numbers and watermarks; password-protect and unlock; compress.

## Non-goals (Lite)

- Any online service, account or sync (notes, drawings and settings stay on the computer). Phone management is Plus for families.
- Allow-only mode, Windows-policy setup, library proxy, VPN (Plus).
- Office conversions (Word/Excel/PowerPoint ↔ PDF) and OCR: later, if families ask.
- Editing the existing text of a PDF.
- A drawing board written in Rust (later option; Excalidraw first).
- Excalidraw's online features (live collaboration, shareable links, its cloud library).
- Repeating reminders, reminders on a phone.
- Filtering content inside social media pages (hiding posts). Sites are blocked or allowed as a whole, plus YouTube's restricted mode.
- macOS or Linux.

## Anti-goals (failure even if it works)

- A tool sends a child's notes, drawings or documents anywhere.
- The tools make Brisk slower to start or to browse: startup stays under 1 s, tools load only when opened.
- A cluttered "toolbox" look. Neutrals dominate; four calm tool buttons, not a ribbon.
- The look drifts to a Rust demo (orange, crab, gears).
- The filter can be loosened without the PIN.

## Constraints

Everything in the v1 spec's Constraints still holds (Windows 11 x64, CEF `=158.1.1`, sandbox on, no telemetry). The blocklist download stays the only network request Brisk's own code makes; Lite adds none. Plus:

- Every tool works offline. No tool loads code, fonts or data from the internet.
- Internal pages keep the strict CSP (`default-src 'self'`); a tool that needs more must be justified (see Risks).
- The JS bridge's 64 KB message limit stays. Anything that can be larger (drawings, images, signatures, PDF pages) goes through `brisk://` requests that the scheme handler answers: GET to read, POST to save. It never goes over the bridge.
- Third-party code that ships in Brisk must have a licence that allows it (Excalidraw: MIT; PDFium: BSD-3-Clause/Apache-2.0) and is listed in a notices file next to `brisk.exe`.
- **"Brisk" needs trademark clearance before any public launch** (it is a well-known iced-tea brand and is used by other software). If it fails, keep the Speed-B mark with another b-name.

## Approaches considered

How to build the tools:

- **A. Tool pages with a Rust core (chosen).** Each tool is an internal `brisk://` page in the brand's style; Rust does storage, search, scheduling and PDF work. Reuses the scheme handler, the bridge, the database and the tests that exist. Screens are web code; Rust is where the speed matters.
- **B. Separate native Rust windows (egui/iced).** Rust end to end, but tools live outside the browser window, a side panel beside the page isn't possible, Excalidraw can't be used, and the interface is split across two toolkits. Rejected: rules out the side panel.
- **C. Tool screens in Rust compiled to WebAssembly.** Rust everywhere, but a second way of building screens beside the TypeScript top bar, a heavier build and slower feature work, while Excalidraw stays JavaScript. Rejected: high cost, little visible gain.

## Brand

Approved by the owner on 2026-12-22.

- **Logo: "Speed-B" monogram.** A lowercase b cut out of a rounded-square viewport, with a single 45° notch through the bowl's upper right. Reads as Brisk + browser window + forward motion. At 16 px (favicon, tab icon): no notch, solid rounded square with a clean white b. At 32 px and up: the full mark.
- **Lockup:** symbol left, "Brisk" wordmark right; geometric sans, semibold, title case, tracking about −1%, no italic, no tagline.
- **Do not use:** Rust crab or logo, gears, browser chrome with three dots, lightning bolts, running shoes, tea or lemon imagery, gradients, an all-orange palette.

| Token | Hex | Use |
|---|---|---|
| Brisk Teal | #0FA38A | Logo, active tab underline, progress, brand moments. Not for small text on white (3.2:1) |
| Action Teal | #0B7F6C | Primary buttons, with white text (4.9:1) |
| Pressed Teal | #086657 | Pressed primary |
| Teal Tint | #E6F7F3 | Selected / soft brand background, active tab |
| Signal Lime | #C6F36A | Dark-mode accent, "new" badges, progress highlights. Never text on white |
| Ink | #0B1220 | Text on light; dark chrome |
| Graphite | #151D2B | Dark surfaces |
| Slate | #2A3545 | Dark borders and dividers |
| Mist | #DDE5EE | Secondary text on dark; light borders |
| Cloud | #F6F8FA | Light app background |
| White | #FFFFFF | Cards, content surfaces |
| Muted | #5A6676 | Secondary text on light |
| Danger / Warning / Success | #C0392B / #B7791F / #2E7D5B | States |
| Focus | #0B7F6C light, #C6F36A dark | 2 px ring with offset |

Rules: neutrals dominate (Cloud/White chrome in light mode, Ink/Graphite in dark); teal for the logo, active tab, progress, selected states and one primary action per screen; lime is a spice on dark surfaces only. Active tab = Teal Tint background + teal underline. Focus = a clear ring, not a glow. Light/dark follows Windows. The reference mockup is `.superpowers/brainstorm/1177-1797955366/content/lite-brand-teal.html` (git-ignored; the table above is authoritative).

Typeface (owner's choice, 2026-12-22): **Allo** (Josh Puckett, SIL OFL 1.1, derived from Inter with every glyph redrawn), one bundled variable file with weight 100–900, roundness (`ROND` 0–100) and optical size (14–32). Optical size follows the font size (`font-optical-sizing: auto`). Roundness is a brand dial: about 10 in the browser's chrome (tabs, address bar, menus), about 40 for brand moments (wordmark, page headings). SS02 is on so I, l, 1 and O, 0 are told apart in addresses and tab titles. Weights stay at 450–600 in the chrome; 700 and up only for headings and the wordmark. Domains and URLs shown on their own (block screen, site lists) keep Windows' Cascadia Mono; no monospace is bundled. Inter, Cal Sans, Google Sans Flex and Mona Sans are ruled out as too tied to other brands.

## First run and parent controls

### First run (`brisk://setup/`)

Shown instead of the session when no complete family settings exist: on first launch, after the data folder was deleted, when `family.json` fails to unseal, or when it has no PIN or no age group (settings written by earlier development builds).

1. **Who uses this computer?** Three large choices: *A child under 13*, *A teenager*, *Adults*. One line under each says what it does (below).
2. **Set a parent PIN** (4–6 digits, typed twice). Rules as in the v1 spec: Argon2id with a random salt, lockout after 5 consecutive failures (5 min, doubling, capped at 24 h, persisted).
3. **Done.** Opens the new-tab page, with a one-time hint pointing at the four tool buttons.

Until setup finishes, the filter runs at its strictest (under 13) and no other page can be opened. Closing Brisk mid-setup shows setup again next time.

### Age groups

Always on, for every group: forced family DNS, the pornography blocklist, forced SafeSearch, YouTube restricted mode, pop-ups only on a click, public-IP blocking (all built).

| Age group | Also blocked |
|---|---|
| Child under 13 | Social media (each site can be switched on); chat-with-strangers sites; dating sites |
| Teenager | Chat-with-strangers sites; dating sites (social media on, each site can be switched off) |
| Adults | Nothing more |

- Category lists live in the repo as plain domain lists (`crates/brisk/assets/lists/social.txt`, `strangers-chat.txt`, `dating.txt`), curated by us, shipped next to `brisk.exe` and loaded like the snapshot. They change only with a new Brisk release; they're not downloaded. A domain listed there also blocks its subdomains, the same as the pornography list. Social media at minimum: TikTok, Instagram, Snapchat, Facebook, X/Twitter, Threads, Discord, Reddit, Tumblr, BeReal, Pinterest. (These sites' own terms require users to be 13+.)
- **Social site switches** (owner's choice, 2026-12-22). The family page lists each site in `social.txt` with an on/off switch, so a parent can turn TikTok off and leave WhatsApp Web on.
  - Defaults: all off for *child under 13*, all on for *teenager* and *adults*.
  - Changing the age group resets the switches to that group's defaults, after a confirmation that says so.
  - Sites are filtered only as a whole, plus YouTube's restricted mode. Hiding posts or feeds inside a site is out of Lite and may be considered for Plus.
- The block screen says which kind of block it is ("Social media is turned off on this computer" vs "This page isn't available in Brisk").
- A parent's per-site *allow* overrides category lists and the pornography list, as in the v1 spec; a per-site *block* always applies.

### Block screen (`brisk://blocked/`)

Replaces the minimal page from Task 15. Shows the domain and the reason, and an **Ask a parent** button: PIN pad → "Allow for 1 hour" or "Always allow" → the page reloads. Wrong PINs and lockouts as in the v1 spec.

### Family page (`brisk://family/`, behind the PIN)

As in the v1 spec item 7 (DNS choice, allowed and blocked sites, local blocking on/off, change PIN, blocked pages per day for the past week (counts only), last reset date, the "what it can't do" text), plus **change the age group** and the **social site switches**. Reached from a "Family settings" item in a small menu on the top bar. The unlock token rules from Task 14 apply (10 minutes, bound to the page's browser).

## Tools

### Where they live

- The top bar gets four tool buttons to the right of the address bar: **Notes**, **Reminders**, **Draw**, **PDF** (as in the mockup).
- **Notes** and **Reminders** toggle a **side panel** on the right of the window: a separate CEF browser view showing `brisk://panel/`, 360 DIP wide, beside the tab content (the content area shrinks; it isn't covered). The panel shows one tool at a time; clicking the open tool's button again closes it. The panel stays open across tab switches and follows the active tab.
- **Draw** opens `brisk://draw/` in a new tab; **PDF** opens `brisk://pdf/` in a new tab.
- When the active tab shows a PDF (main frame, `application/pdf`), the top bar shows an **Edit PDF** button that opens it in the PDF tools.
- The side panel and tool pages are internal pages: bridge only on them, each may send only its own message types (same rule as today).

### Notes

- A note is plain text (line breaks kept, links clickable), saved as you type (debounced), tied to the page it was written on: its URL without the `#fragment`, its title and host.
- The panel shows **This page** (notes for the current URL), then **This site** (other notes on the same host), and an **All notes** view with search (full-text, same approach as history search). Clicking a note's page link opens it.
- Delete with undo. Export all notes as a `.txt` or `.md` file to Downloads.
- Notes on internal pages (new tab, tools) go under "Not tied to a page".
- The panel learns the active page from Rust: a message with the active tab's URL and title whenever the tab or its page changes.

### Reminders

- A reminder has a title, a date and time, and optionally the page it was created on.
- Delivered as a **scheduled Windows toast notification**, so it fires even when Brisk is closed. Clicking it opens Brisk with the reminders panel showing that reminder (and its page, if any). Editing or deleting a reminder updates or removes the scheduled notification.
- The panel lists upcoming and past reminders; mark done; delete.
- Requires Brisk to have an app identity for notifications: Brisk creates a Start menu shortcut with an AppUserModelID, and registers a per-user URL protocol (`brisk-app:`) used by the notification's click. Both are per-user (HKCU / the user's Start menu): no admin rights. Both are checked at every start and rewritten if they point elsewhere, because the bundle is portable and may be moved.
- Scheduling uses the Windows notification API (`ToastNotifier.AddToSchedule`, via the `windows` crate).
- A reminder whose time passed while the computer was off may never show as a notification. At start, Brisk marks such reminders as missed, shows them at the top of the reminders panel, and puts a badge on the Reminders button.
- If Brisk is already running when a notification is clicked, the running instance shows the reminder: use CEF's `on_already_running_app_relaunch` (the second launch with the same cache directory is handed to the first).

### Drawing board

- Excalidraw (`@excalidraw/excalidraw`, MIT) bundled into `brisk://draw/`, with all assets and fonts served locally; its collaboration, share-link and online library features removed or disabled.
- A list of drawings (thumbnails, names, last edited); new, open, rename, delete. Drawings are saved in Brisk's database as Excalidraw scene JSON, autosaved by POSTing to `brisk://draw/` (scenes easily pass 64 KB). Pasted images are stored inside the scene.
- Excalidraw's fonts (OFL) are bundled and listed in the notices file.
- Allo (OFL 1.1, with its copyright lines for Josh Puckett and the Inter Project Authors) is listed in the notices file.
- Export PNG or SVG to Downloads.

### PDF tools

- Files never travel over the bridge. **Rust owns the documents:** the page asks Rust to open a file (Rust shows the Windows file dialog, or takes the PDF from the current tab or a download), and Rust keeps an in-memory working document and returns a document id, page count and page sizes. The page shows pages as images served by the scheme handler (`brisk://pdf/render/<doc>/<page>?scale=…`), rendered by Rust on demand.
- "Edit PDF" on a page fetches that PDF through CEF's own download, which goes through the filter and carries the site's cookies, into a temporary folder in the data folder, then opens it. Brisk's code never fetches it separately.
- Edits are small commands over the bridge (rotate page 3, delete pages 4–6, add text at x,y, …); Rust applies them and the page re-requests changed renders. Images and drawn signatures go to Rust as a POST to `brisk://pdf/`.
- Saving writes a new file to Downloads (`name (edited).pdf`, never overwriting); "Save as" opens the Windows save dialog.
- Engine: **PDFium** through the `pdfium-render` crate, with a prebuilt `pdfium.dll` (e.g. from the pdfium-binaries project) shipped next to `brisk.exe` (CEF embeds its own PDFium but doesn't expose it). A pure-Rust library (e.g. `lopdf`) may be used for page-level operations and encryption where PDFium lacks them.
- First-version features as listed in Goals. Signing: draw with the mouse/pen, type a name in a handwriting-style font, or pick an image; placed as an image (not a cryptographic signature).
- Large files: the UI stays responsive; long operations run off the UI thread with a progress bar; a document over 500 MB or 2,000 pages is refused with a clear message.

### Data

New tables in `brisk.db` (notes with an FTS index, reminders, drawings), added by a schema migration that keeps existing history and sessions. Drawings may be large; keep them in their own table. Deleting the data folder deletes all tools' data (stated on the family page alongside the reset note).

## Architecture changes

- **Window:** the content area becomes a horizontal box: tab content (flex 1) + side panel view (fixed width, hidden when closed). The top bar overlay is unchanged and still spans the full width.
- **New internal pages:** `setup`, `family`, `blocked` (rebuilt), `panel`, `draw`, `pdf`. Each gets its message types in `protocol.rs`/`protocol.ts` and its allow-list in `pages.rs`.
- **brisk-core gains:** age groups and category lists in the family config and filter; notes, reminders and drawings storage and search; PDF command types and validation (pure, testable).
- **brisk gains:** the side panel view; the scheme handler's render route for PDF pages; the PDF engine wrapper; Windows notification scheduling; the Start menu shortcut and `brisk-app:` protocol registration; single-instance relaunch handling.
- **Bundle:** `pdfium.dll`, the category lists and a `THIRD-PARTY-NOTICES.txt` join `blocklist-snapshot.txt` next to `brisk.exe`.

## Testing

- **Rust core (TDD, unit tests):** age-group lists in the filter (each group blocks exactly its categories; allows override); notes storage, page keys and search; reminders storage and due-time logic; drawing storage; PDF command validation; schema migration from the current database.
- **PDF engine (integration tests with fixture PDFs):** merge, split, reorder, rotate, delete, images↔PDF, text/image/highlight placement, form fill, page numbers, watermark, protect/unlock, compress; output opens and has the expected page count and content.
- **Interface (Vitest):** setup flow, PIN pad, block screen reasons, family page, panel (notes list, search, reminders form), PDF page grid and command sending.
- **Manual checklist sections:** first run per age group; block screen and Ask a parent; family page; notes and reminders (including a notification with Brisk closed and while open); drawing board offline (network unplugged); PDF tools on real-world files; dark mode; startup time still under 1 s with the tools present.

## Order of work

1. Brand: tokens, logo assets, restyle top bar, new-tab page and block screen.
2. First run, age groups and category lists, PIN, Ask a parent, family page (the finished Task 16).
3. Side panel + notes.
4. Reminders + Windows notifications + single-instance relaunch.
5. Drawing board.
6. PDF tools.
7. Performance check, notices file, bundle, full checklist.

## Risks to check early

- **Excalidraw under the strict CSP and offline:** it may need `'unsafe-eval'` or inline styles, and it fetches fonts by default. Verify in a spike; if a relaxation is needed, limit it to `brisk://draw/` only.
- **Scheduled toasts for an unpackaged app:** confirm that a Start menu shortcut with an AppUserModelID plus protocol activation works with the portable bundle on Windows 11; if not, fall back to notifications only while Brisk runs and record it.
- **PDF encryption (protect/unlock) with the chosen libraries:** confirm writing password-protected PDFs is possible; if not, ship the rest and leave protect for later.

## Left to the builder

- Exact components, spacing and icon set within the brand rules; the PIN pad and setup screens' layout.
- Keyboard shortcuts for the tools (must not clash with the existing ones or with pages' common shortcuts).
- The handwriting-style font for typed signatures (must have an open licence).
- Notes autosave interval, search ranking, export format details.
- How Rust renders and caches PDF page images.
- The full curated domains in each category list, beyond the minimum named above.

## Calls I made that the owner hasn't confirmed

- Teenager and adults differ by blocking chat-with-strangers and dating sites for teenagers (the conversation only fixed "social media allowed, filtered where possible" for teenagers).
- Social switch defaults per age group, and changing the age group resets them (with a confirmation).
- Changing anything on an "Adults" computer still needs the PIN.
- Deleting the data folder resets to the strictest group (under 13) and runs setup again, and deletes tools' data too.
- Side panel 360 DIP, one tool at a time, stays open across tabs.
- Notes are plain text with clickable links; export to Downloads.
- No repeating reminders in Lite.
- PDF tools save new files to Downloads and never overwrite the original.
- Signatures are images, not cryptographic signatures.
- Size limits for PDFs (500 MB / 2,000 pages).
- Category lists ship with releases and aren't downloaded.
- Missed reminders (computer was off) show in the panel with a badge rather than as a late notification.
- Large data (drawings, images, signatures) goes through `brisk://` POST requests, not the bridge.
- "Edit PDF" appears in the top bar when a PDF is open (adding a button inside Chromium's own PDF viewer isn't practical).
