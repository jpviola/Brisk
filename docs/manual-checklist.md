# Manual checklist (Windows 11)

Build: `npm run build` in `ui/`, then `. .\scripts\dev-env.ps1` and
`C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle`, then
`python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe`. Run
`C:/brisk-build/bundle/brisk.exe`. The development log is `C:/brisk-build/brisk.log`.

## Bridge and internal pages

Test page (`C:/brisk-build/manual/bridge-check.html`): it records `typeof window.brisk`, clicks a
link to `brisk://ui/` after 0.5 s, then goes to `https://example.com/?brisk=<type>` after 2 s.
Run with `brisk.exe --start-url=file:///C:/brisk-build/manual/bridge-check.html` (debug builds only).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Top bar renders from `brisk://ui/` | Tab row, address bar, back/forward/reload; log shows `ui message: Ready` and `load end 200 ... brisk://ui/` | Pass (dark theme followed Windows) |
| Typing in the address bar | Log shows `Suggest { text: "e" }`, `"ex"`, `"exa"` | Pass |
| `window.brisk` in web content | Log shows `https://example.com/?brisk=undefined` | Pass |
| Web page link to `brisk://ui/` | Log shows `blocked Content navigation to brisk://ui/`; page stays | Pass |

## Tabs and navigation

Driven with mouse and keyboard input on a 150% display. Test page for `target=_blank`:
`C:/brisk-build/manual/blank-check.html` (a large link to `https://example.org/` with `target="_blank"`, then a tall block).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Start / + button | A new tab shows `brisk://newtab/` (placeholder until Task 12) | Pass |
| Type `example.com` + Enter | example.com loads; tab shows "Example Domain"; Back enabled, Forward disabled | Pass |
| Type `rust lang` + Enter | `https://duckduckgo.com/?q=rust+lang&kp=1`; DuckDuckGo shows "Safe search: strict"; tab shows its favicon | Pass |
| Back, then Forward | Back returns to the new-tab page (favicon cleared), Forward becomes enabled and returns to the results | Pass |
| Click a `target=_blank` link | example.org opens in a new active tab right after the current one | Pass |
| Switch back to the first tab | Page is shown as left (no reload in the log) | Pass |
| Drag the second tab onto the first | Order swaps | Pass |
| Close tabs with × until none are left | Each closes; closing the last one closes the window, all browsers close and the process exits | Pass |
| A scripted `link.click()` on `target=_blank` without a user gesture | Chromium's popup blocker stops it (no tab) | Observed |

## Shortcuts, find and zoom

Test page `C:/brisk-build/manual/find-check.html`: "apple banana apple cherry apple" in 30 px text.

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Ctrl+T, Ctrl+T, Ctrl+1 | Two new tabs, then the first tab is active | Pass |
| Ctrl+W, then Ctrl+Shift+T | Active tab closes; it reopens at its old place and reloads its page | Pass |
| Ctrl+L, type `example.com`, Enter | Address bar focused; example.com loads in the active tab; focus goes to the page | Pass |
| Alt+Left | Back to the previous page | Pass |
| F6, type | Address bar focused | Pass |
| Esc in the address bar | Not swallowed: the top bar gets it (closes suggestions) | Pass |
| Ctrl+F, type `apple` | Find bar opens focused; first match highlighted; counter `1/3` | Pass |
| Enter, then Shift+Enter twice | `2/3` (second match), then wraps back to `3/3` (third match); counter matches the highlight | Pass |
| Esc in the find bar | Find bar closes, highlights cleared, focus back to the page | Pass |
| Ctrl+Plus twice, Ctrl+0 | Page zooms in, then resets | Pass |
| Esc while a page loads | Loading stops | Not checked (needs a slow page) |
| Ctrl+Tab / Ctrl+Shift+Tab / Ctrl+9 / Alt+Right / F5 / Ctrl+R / Ctrl+Minus | Covered by the `shortcut_map` test; same code path as the keys above | Not checked by hand |

## Address bar suggestions

Set up: open example.com, then a DuckDuckGo search, then a new tab (history from earlier runs had example.org).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Type `exa` | Dropdown over the page: open tab "Example Domain" first, history (example.org) next, "Search for exa" last | Pass |
| Down, Down | Highlight moves to the second row | Pass |
| Down, Enter on the open-tab row | Switches to that tab (no new load) | Pass |
| Down, Down, Enter on the history row | Loads example.org in the current tab | Pass |
| Esc | Dropdown closes, overlay shrinks back to 76 px | Pass |
| Click into the page while the dropdown is open | Dropdown closes; the typed text stays (as in Chrome) | Pass |
| Flicker while typing | None visible | Not judged from screenshots |

## Session, sleep, reopen, downloads

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Open 4 tabs, make the 2nd active, close the window, start again | Same 4 tabs in order, 2nd active; only it loads, the others look dim (asleep) and load on click | Pass |
| `settings.json` = `{"sleepTimeoutMinutes":1}`, leave a tab in the background | After 1–2 sleep ticks the log says "tab N asleep" and one renderer process goes away; clicking the tab reloads it | Pass |
| Same, with a background tab playing audio | That tab stays awake | Pass |
| Ctrl+W twice, then Ctrl+Shift+T twice | Tabs come back newest first, at their old positions, with keys still working | Pass |
| Click a download link (blob `download="hello.txt"`) | Windows Save As dialog with the name filled in | Pass (dialog opens in the last-used folder, not always Downloads) |
| Move `%LOCALAPPDATA%\Brisk\` away and start | One new tab; a fresh `brisk.db` is created | Pass |
| `download` attribute on a `file://` link | Chromium ignores it and shows the file instead | Expected Chromium behavior |

## New-tab page

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Ctrl+T | New-tab page with a centred search box and most-visited tiles (letter, or the site's favicon when it has one); the address bar has keyboard focus | Pass |
| Type in the address bar right after Ctrl+T, Enter | Navigates that tab | Pass |
| Click a tile | Opens that site in the same tab | Pass |
| Click the page's search box, type `cats`, Enter | DuckDuckGo search with `kp=1` (Safe search: strict) | Pass |
| No history | Only the search box | Covered by `empty history shows only the search box` |

## Brand (Lite)

Dark: the Windows setting. Light: run with `--blink-settings=preferredColorScheme=1`.

| Check | Expected | Result (2026-12-22, debug bundle) |
|---|---|---|
| Top bar | Speed-B mark at the left of the tab row; the active tab has the Teal Tint background (dark: teal mixed into Graphite) and a 2 px Brisk Teal underline | Pass (light and dark) |
| New-tab page | The lockup (symbol + "Brisk") above the search box; tiles on White (dark: Graphite) cards with a Mist (dark: Slate) border | Pass (light and dark) |
| Block screen | A White (dark: Graphite) card with the 48 px mark (notch visible), the heading and the domain | Pass (dark) |
| Focus | Keyboard focus shows a 2 px ring: Action Teal (light), Signal Lime (dark) | Not checked by eye yet (rule is in brand.css) |
| Window icon | Title bar and taskbar show the Speed-B mark | Pass |
| Allo typeface | Tab titles, address bar, new-tab, setup, block and family pages render in Allo (not Segoe UI): a footed 1, tailed l and slashed zero in the address bar; headings and the "Brisk" wordmark slightly rounder than tab text | Not checked by eye yet |
| Startup with Allo | Log `ui ready after N ms` stays under 1 s (release build); no flash of a different font on the new-tab page | Not checked by eye yet |

## Family: parents (Lite)

Debug bundle, data folder moved aside so the run starts fresh (restored afterwards).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Fresh data folder | Only `brisk://setup/` opens (no session restore); log shows `load end 200 ... brisk://setup/` | Pass |
| Address bar during setup | Typing `example.com` and Enter does nothing; the tab stays on setup | Pass |
| Setup: child, PIN entered twice | The tab moves to `brisk://newtab/` | Pass |
| Child visits `tiktok.com` | Block screen "Social media is turned off on this computer", the domain, then **Ask a parent**; log `family filter blocked tiktok.com` | Pass |
| Each age group blocks what its card says | Teen: TikTok loads, `omegle.com` and `tinder.com` blocked ("Chat with strangers is turned off...", "Dating sites are turned off..."); Adult: only the always-blocked kinds | Not checked by eye yet (covered by `age_change_rebuilds_filter` and the config tests) |
| Ask a parent, right PIN, "For 1 hour" | The blocked site loads in the same tab | Not checked by eye yet |
| Ask a parent, wrong PIN 5 times | "Too many tries. Try again in 5 minutes" | Not checked by eye yet (covered by `allow_with_wrong_pin_counts_toward_lockout`) |
| Family page: switch Instagram on for a child | instagram.com loads without a restart; TikTok stays blocked | Not checked by eye yet (covered by `social_switch_rebuilds_filter`) |
| Delete `family.json` | Setup runs again; the family page shows "Settings set up:" with today's date | Not checked by eye yet |

## Side panel and tools (Lite)

| Check | Expected | Result |
|---|---|---|
| Top bar tool buttons | Notes, Reminders, Draw and PDF icons right of the address bar; hovering shows each name | Not checked by eye yet |
| Click Notes | A 360 px panel opens on the right; the page narrows beside it (nothing covered); the Notes button has the light teal selected background; the panel header shows "Notes" and the page title and site | Not checked by eye yet |
| Click Notes again | The panel closes and the page takes the full width again | Not checked by eye yet (covered by `open_tools_button_closes_the_panel`) |
| Notes open, click Reminders | The panel stays open and switches to "Reminders"; the selected state moves | Not checked by eye yet |
| Switch tabs with the panel open | The panel stays open; its header follows the active tab's title | Not checked by eye yet |
| Dark mode (Windows dark theme) | Panel and selected button readable in dark colors | Not checked by eye yet |
| F12, Ctrl+U with focus in the panel | Nothing opens | Not checked by eye yet (same `DevTools` shortcut path as tabs) |
| Ctrl+T, Ctrl+W with focus in the panel | New tab / close tab, as from the top bar | Not checked by eye yet |
| Click Draw / PDF | A new tab opens on `brisk://draw/` / `brisk://pdf/` | Not checked by eye yet |
| During first-run setup | The tool buttons do nothing | Not checked by eye yet |

## Notes (Lite)

| Check | Expected | Result |
|---|---|---|
| Write a note on a page | Saves by itself a moment after you stop typing; it appears under "This page" | Not checked by eye yet (covered by `typing autosaves once after pause`) |
| Revisit the page, also with a different `#fragment` | The note is there again | Not checked by eye yet (covered by `page_key_drops_fragment`) |
| Another page on the same site | The note shows under "This site" with a link to its page | Not checked by eye yet |
| New-tab page | Notes box says "Write a note"; notes written there show under "Not tied to a page" | Not checked by eye yet |
| A web address in a note | It's a link; clicking opens it in a new tab after the current one | Not checked by eye yet |
| Delete, then Undo within 8 s | The note comes back | Not checked by eye yet |
| All notes: search "pho" | Notes containing it (text or page title) show | Not checked by eye yet |
| Export as .md / .txt | `Brisk notes YYYY-MM-DD.md` lands in Downloads; a second export gets ` (2)` | Not checked by eye yet |
| Paste over 20,000 characters | "This note is too long…" and nothing is saved | Not checked by eye yet |

## Reminders (Lite)

| Check | Expected | Result |
|---|---|---|
| Add a reminder 2 minutes ahead, then close Brisk | The toast fires on time; clicking it (or Open) starts Brisk with the Reminders panel open and that reminder highlighted | Not checked by eye yet |
| The same with Brisk open, also minimized | The window comes to the front with the panel on the reminder; no second window | Not checked by eye yet |
| Delete a reminder before it's due | No toast | Not checked by eye yet |
| Mark a reminder done before it's due; then Not done | No toast while done; Not done brings the toast back | Not checked by eye yet |
| Edit a reminder's time | One toast, at the new time | Not checked by eye yet |
| A time in the past | "Pick a time later than now." and nothing is saved | Not checked by eye yet (covered by `past_time_refused`, `refused shows reason`) |
| Leave a reminder unfinished past its time | It moves to "Missed or due" (within 30 s) and the Reminders button shows a count | Not checked by eye yet |
| "Link this page" | The reminder shows the page title; clicking it opens the page in a new tab; the toast names the page | Not checked by eye yet |
| Move the bundle folder, start Brisk from there | The Start menu shortcut and the `brisk-app:` protocol point at the new place; toasts still open Brisk | Not checked by eye yet |
| A web page with `<a href="brisk-app:reminder/1">` | Clicking does nothing | Not checked by eye yet (covered by `brisk_app_links_cancelled`) |
| Start menu | A "Brisk" entry exists (made on first start) | Not checked by eye yet |

## Drawing board (Lite)

| Check | Expected | Result |
|---|---|---|
| Toolbar Draw button | A new tab with "Drawings" and a New drawing button | Not checked by eye yet |
| New drawing | Opens Excalidraw full-tab, named "Drawing <date> <time>"; no share, collaboration or online library | Not checked by eye yet |
| With the network unplugged: draw, write text, paste an image | All of it shows; fonts look hand-drawn (Excalifont) | Not checked by eye yet |
| Wait 2 s, close the tab, open Draw again | The drawing is in the list with a thumbnail; opening it shows everything, image included | Not checked by eye yet (covered by `save_and_load_scene`, `large_scene_round_trip`) |
| Done button | Back to the list; the drawing is at the top with its new thumbnail | Not checked by eye yet |
| Export PNG, Export SVG | "Saved to Downloads as <name>.png/.svg"; a second export adds " (2)"; names with `:` or `/` become `-` | Not checked by eye yet (covered by `export_writes_a_new_file_in_downloads`) |
| Rename (Enter saves, Esc cancels), Delete (asks first) | The list updates; a deleted drawing is gone after reopening Draw | Not checked by eye yet (covered by `draw-list.test.ts`) |
| Startup time with Draw never opened | Unchanged: the draw page and Excalidraw load only when used | Not checked by eye yet |

## PDF tools (Lite)

Use a few real PDFs: a long one (300+ pages), one with a form, a password-protected one, and a
picture-heavy scan. Saved files go to Downloads.

| Check | Expected | Result |
|---|---|---|
| Toolbar PDF button | A new tab on `brisk://pdf/` with Open PDF, Merge PDFs and Pictures to PDF | Not checked by eye yet |
| Open a 300-page PDF | Thumbnails fill the first screen within 2 s; scrolling loads the rest | Not checked by eye yet (engine side timed below) |
| Click, drag to reorder, rotate, delete pages; Undo | The grid follows each change; Undo steps back one change at a time | Not checked by eye yet (covered by `rotate_delete_move`, `undo_restores_previous`) |
| Save / Save as | "Saved as <name> (edited).pdf" in Downloads; a second save adds " (2)" | Not checked by eye yet (covered by `output_names`, `save_is_atomic`) |
| Merge two PDFs; merge with a locked one | One file with both; the locked one is refused with a message | Not checked by eye yet |
| Split "1-3, 5" | Two files named "(pages 1-3)" and "(page 5)", each keeping the password if the source had one | Not checked by eye yet (covered by `saving_never_removes_a_password`) |
| Pictures to PDF (PNG, JPG, WebP); PDF to pictures | One page per picture, turned to fit; a "<name> (images)" folder of PNGs | Not checked by eye yet |
| Edit a page: add text, a picture, a highlight, ink | Each lands where it was placed, also on a rotated page | Not checked by eye yet (covered by `edits_on_rotated_pages_land_where_shown`) |
| Signature: draw, or type a name | The signature (Segoe Script when typed) is placed where clicked | Not checked by eye yet |
| Fill a form's text fields and checkboxes, save | The saved file opens with the values filled | Not checked by eye yet (covered by `fill_text_and_checkbox_fields`) |
| Page numbers, watermark | Numbers at the chosen place (first page skipped if asked); the watermark light on every page | Not checked by eye yet |
| Protect with a password; open the result | Asks for the password; the wrong one says so and asks again | Not checked by eye yet |
| Compress the scan | "From X MB to Y MB" or "Already as small as it gets"; the original stays unchanged | Not checked by eye yet |
| Open a PDF with an unknown password, a broken file, an image renamed `.pdf` | A clear message each time, no crash | Not checked by eye yet (covered by `password_needed_then_ok`, `not_pdf_and_damaged`) |
| Close the tab with unsaved changes | "Close without saving?" first; a second click closes | Not checked by eye yet |
| A web page showing a PDF (e.g. a PDF link) | An "Edit PDF" button shows in the top bar; clicking it opens the same file in a new PDF tab | Not checked by eye yet |
| A tab that isn't a PDF | No Edit PDF button | Not checked by eye yet (covered by `edit pdf button shows only for pdf tabs`) |
| No tool removes a password | There's no unlock or remove-password action anywhere | Not checked by eye yet |

## Internal API requests (Lite)

Test page `C:/brisk-build/manual/api-check.html`: a `fetch` GET of `brisk://draw/api/scene?id=1`, a
no-cors `fetch` POST and a `navigator.sendBeacon` to `brisk://draw/api/save?id=1`, an `<img>` of
`brisk://pdf/api/render?...`, and a `brisk-app:reminder/1` link. Open it with
`brisk.exe --start-url=file:///C:/brisk-build/manual/api-check.html` (debug builds only).

| Check | Expected | Result |
|---|---|---|
| Open the test page | `brisk.log` has an "api: refused" line for each request (403); the image shows as refused; nothing is stored | Not checked by eye yet (covered by `frame_check_wants_the_same_page`, `api_routes_stay_on_their_page`) |
| Click the `brisk-app:` link | Nothing happens | Not checked by eye yet (covered by `brisk_app_links_cancelled`) |
| The draw and PDF pages' own requests | Answered (the drawing board and PDF tools rows above) | Not checked yet |

## Window and icon (2026-12-23)

| Check | Expected | Result |
|---|---|---|
| Upper-right buttons | Minimize, maximize/restore and close; dragging an edge resizes; double-clicking the title bar maximizes | Not checked by eye yet |
| Title bar and taskbar icon | The Brisk mark, not a white window | Not checked by eye yet |
| `brisk.exe` in Explorer | The Brisk mark (if an old blank icon shows, Windows' icon cache is stale: sign out and in) | Not checked by eye yet |
| ⋯ menu → "Add Brisk to the desktop" | A "Brisk" icon with the Brisk mark appears on the desktop (the OneDrive desktop too); double-clicking it starts Brisk | Not checked by eye yet |
| `python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe --check` | "Brisk icon" | Pass |

## Lens (Trust Layer Phase 1)

Debug bundle, 2026-12-23. The list is still the owner's draft; the weekly download can't
succeed until `data/ratings.txt` is on `main`.

| Check | Expected | Result |
|---|---|---|
| nasa.gov | Green check badge; popover "Rated by Brisk", "Educational", the note line and "Brisk's list, updated 2026-12-23" | Not checked by eye yet |
| A caution site (dailymail.co.uk) | Amber triangle; popover "Be careful on this site", "Lots of ads" | Not checked by eye yet |
| youtube.com | Grey half ring; "Content varies on this site" | Not checked by eye yet |
| An unlisted site (example.org) | Grey ring; "Not rated by Brisk yet", "That doesn't mean it's good or bad." | Not checked by eye yet |
| A blocked site that is also rated | The block screen, no badge | Not checked by eye yet |
| `brisk://newtab/` | No badge | Not checked by eye yet |
| Typing in the address bar | Badge hidden while the field has focus; back on blur | Not checked by eye yet |
| Keyboard: Tab to the badge, Enter, Esc | Tab reaches the badge before the address field; Enter opens the popover; Esc closes it | Not checked by eye yet |
| Switching tabs, clicking elsewhere in the top bar | The popover closes | Not checked by eye yet |
| Dark mode | Badge colours readable on the dark bar; popover in the dark card style | Not checked by eye yet |
| "Suggest a change" | Absent (no form address yet) | Not checked by eye yet |
| Startup log | `ratings: using the built-in list`, then `ratings: N sites, loaded in M ms` | Pass: `ratings: 446 sites, loaded in 2 ms` (debug); then `ratings download failed: http status: 404`, as expected until the list is on `main` |
| No network | Badges still show | Not checked by eye yet |
| Delete `%LOCALAPPDATA%\Brisk\ratings.txt` | Badges keep working (built-in list) | Not checked by eye yet |

## Family filter: DNS

Request filtering (Task 15) isn't wired yet here, so these checks see only the DNS layer.

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Start with default settings; log | `DoH mode secure https://doh.cleanbrowsing.org/doh/family-filter/`, `family: 315199 listed domains` | Pass |
| Open a domain CleanBrowsing blocks (pornhub.com) | Doesn't load: `DNS_PROBE_FINISHED_NXDOMAIN` | Pass |
| Start with `--proxy-server=127.0.0.1:9 --remote-debugging-port=9222 --enable-features=DnsOverHttps<Off,Foo` | Log shows each removed; example.com still loads; nothing listens on 9222 | Pass |
| First run with no `blocklist.txt` | Updater downloads it in the background, log `blocklist updated: N domains`; `family.json` written (encrypted) | Pass |
| Block outbound access to `doh.cleanbrowsing.org` in Windows Firewall | Pages fail to load (no fallback to system DNS) | Not checked by hand (needs an admin firewall rule); the Task 1 spike showed no fallback with a template that doesn't answer |

## Family filter: blocking

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Type pornhub.com, xvideos.com, xnxx.com, xhamster.com, redtube.com | Each shows the block screen with its domain | Pass |
| www.pornhub.com, a.b.xvideos.com | Block screen | Pass |
| A local server answering `302 Location: https://xnxx.com/` | Block screen for xnxx.com | Pass |
| Page with `setTimeout(() => window.open(...), 500)` | Nothing opens | Pass |
| Clicking a `target=_blank` link to a blocked site | Block screen in the same tab, no new tab | Pass |
| `google.com/search?q=flowers&tbm=isch&safe=off` | Loads with `safe=active` (and not `safe=off`) | Pass |
| youtube.com search | "Restricted Mode is enabled by your network administrator" | Pass |
| F12, Ctrl+U, Ctrl+Shift+I | Nothing opens | Pass |
| Right-click (Shift+F10) | Back, Forward, Print only; no View source or Inspect | Pass |
| chrome://settings | Doesn't open | Pass |

## Performance and sandbox (release bundle, 2026-12-22)

| Check | Target | Measured | Result |
|---|---|---|---|
| Warm start to the top bar's `ready` (address bar usable), full blocklist loaded | < 1 s | 407, 437, 462 ms (3 runs) | Pass |
| Blocklist load at startup (315,199 domains) | part of the above | 160–178 ms (was 283–322 ms before skipping the redundant snapshot parse) | Pass |
| Tab switch, awake tab: `ActivateTab` to `show_content` returning | ≤ 16 ms incl. next paint | 53–178 µs (paint is the next frame; not measured separately) | Pass |
| `cargo test -p brisk-core --release -- --ignored`: suggestions with 100,000 history entries | < 30 ms | passes | Pass |
| Same: domain check with 500,000 listed domains | < 50 µs | 0.85 µs average | Pass |
| `chrome://sandbox` (debug bundle, same sandbox feature) | renderers sandboxed | Renderers: Lockdown, Untrusted integrity; GPU: Limited, Low; Storage: Lockdown; Network service: not sandboxed (Chromium's Windows default) | Pass |
| Cold start (after reboot) | < 1 s | Not measured (needs a reboot) | Not checked |

## Performance (Lite release bundle, 2026-12-22)

`scripts/bundle.ps1` output in `C:/brisk-build/bundle/Brisk/`: `brisk.exe`, `pdfium.dll`,
`blocklist-snapshot.txt`, `blocklist-NOTICE.txt`, `THIRD-PARTY-NOTICES.txt` and Chromium's `CREDITS.html`.

| Check | Target | Measured | Result |
|---|---|---|---|
| Warm start to the top bar's `ready`, with the Lite tools present, full blocklist loaded | < 1 s | 595, 460, 408 ms (3 runs; the first just after the build) | Pass |
| Blocklist load at startup (315,199 domains) | part of the above | 147–201 ms | Pass |
| Panel open time after the first open (click to the panel painted) | < 150 ms | Not measured: needs clicks in the app | Not checked yet |
| Draw page first paint | recorded | Not measured: needs clicks in the app | Not checked yet |
| PDF grid, 300-page file, first screen | < 2 s | Engine side: open + 24 thumbnails at 400 px in 57 ms (`first_screen_of_300_pages_under_2_s`, release, simple text pages); on screen not measured | Engine Pass; on screen not checked yet |
| `cargo test -p brisk-core --release -- --ignored` | passes | 2 passed | Pass |
| `npm audit --omit=dev` | no high findings | 4 low (KaTeX, reached only through Excalidraw's Mermaid-to-diagram import); lodash-es and nanoid raised by `overrides` in `ui/package.json` | Pass |

## Performance (Trust Layer Phase 1, 2026-12-23)

The release script refuses a draft list, so this was measured on an optimised build made by
hand (`cargo build --release -p brisk`, `bundle-cef-app brisk --release` into a scratch folder,
with the blocklist files and PDFium copied beside it; deleted afterwards).

| Check | Target | Measured | Result |
|---|---|---|---|
| Warm start to the top bar's `ready`, optimised build, full blocklist and built-in ratings list | < 1 s | 503, 431, 424 ms (3 runs) | Pass |
| Ratings list load at startup (446 sites) | part of the above | 0 ms optimised, 2 ms debug | Pass |
| Same, debug bundle (for comparison: debug startup is dominated by the blocklist parse, 1.3 s) | recorded | 1716, 1566, 1615 ms (an earlier Lite debug start: 1648 ms) | Recorded |

## Release bundle smoke run (2026-12-22)

The full checklist above was run section by section on debug bundles as each task finished.
On the release bundle (`scripts/bundle.ps1`): start with session restore, Ctrl+T new-tab page,
search (`kp=1`), a blocked domain (block screen), YouTube Restricted Mode, Ctrl+W then
Ctrl+Shift+T, find in page (1/41), and a restored `chrome://sandbox` tab refused in release —
all Pass. Family PIN setup, the family page and the block screen's unlock button are not built
(Task 16 is on hold for the school/education redesign).

## Harmful sites (2026-12-23)

Child age group unless a row says otherwise. Each row is for the owner to check on screen.

| Check | Expected | Result |
|---|---|---|
| pornhub.com | "This site shows pornography" | Not checked by eye yet |
| azmedicinalshop.com | "This site sells drugs" | Not checked by eye yet |
| defcad.com | "This site sells weapons or explains making them" | Not checked by eye yet |
| hamas.ps | "This site promotes terrorism" | Not checked by eye yet |
| stormfront.org | "This site promotes hate" | Not checked by eye yet |
| tinder.com | "Dating sites are turned off on this computer" | Not checked by eye yet |
| omegle.com | "Chat with strangers is turned off on this computer" | Not checked by eye yet |
| scientology.org | "Sites of cults and fanatical groups are turned off on this computer" | Not checked by eye yet |
| osho.com | "Esoteric and new age sites are turned off on this computer" | Not checked by eye yet |
| gaia.com | "Pseudo-science and paranormal sites are turned off on this computer" | Not checked by eye yet |
| Teen: Family page, Kinds of sites, turn on "Cults and fanatical groups" | scientology.org loads; osho.com still blocked | Not checked by eye yet |
| "Ask a parent" on azmedicinalshop.com, PIN, 1 hour | The page loads | Not checked by eye yet |
| Family page: "Brisk's harmful-site lists" off | azmedicinalshop.com loads; gaia.com still blocked (child) | Not checked by eye yet |
| Setup and Family pages | No "adult site" wording; the age cards list harmful sites | Not checked by eye yet |
| `C:/brisk-build/brisk.log` at startup | `harmful lists:` lines with counts per kind and the faith sites dropped | See Performance below |

### Performance (harmful sites, 2026-12-23)

Optimised build made by hand into a scratch folder (as for Trust Layer Phase 1; deleted
afterwards). Lists: drugs 26,033, weapons 38, terrorism 3, hate 268, dating 30, strangers 29,
cults 145, esoteric 32, pseudoscience 5; faith sites dropped from open lists: 0.

| Check | Target | Measured | Result |
|---|---|---|---|
| Warm start to the top bar's `ready`, optimised build, all lists | < 1 s | 546, 549, 487, 523 ms (4 runs) | Pass |
| Building the kind lists at startup | part of the above | 28 to 39 ms optimised; 139 to 258 ms debug | Pass |
| Same, debug bundle (for comparison) | recorded | 1714, 1854, 1906 ms | Recorded |
| Weekly Brisk list download before the list is on `main` | logged, built-in list kept | `blocked-sites.txt download failed: http status: 404` | Expected |

## Installer and updates (2026-12-23)

Built and checked so far: `installer/brisk.iss` compiles with Inno Setup 6.7.3 against the
release bundle (fast test compression: `Brisk-Setup-0.1.0.exe`, 243 MB, 18 s; not run). The
release script stops at its key check until the owner's key is in
`crates/brisk/src/update_key.rs`. Everything below needs the owner at the screen.

**A local test release.** Make a test key (`cargo run -q -p brisk-release -- keygen <scratch
path>`), paste it into `update_key.rs`, build and install version A, then raise the version,
run `scripts/release.ps1` with the same key and publish it as a GitHub release. Afterwards put
the owner's real key back.

| Check | Expected | Result |
|---|---|---|
| Run `Brisk-Setup-<v>.exe` | UAC asks for an administrator once; GPL licence page; "Add a desktop shortcut" ticked | Not checked by eye yet |
| After installing | Brisk in `C:\Program Files\Brisk`; one Brisk entry in the Start menu; desktop shortcut; taskbar groups the window under the shortcut's icon | Not checked by eye yet |
| Settings, Installed apps | "Brisk" with the brand icon and the version | Not checked by eye yet |
| Uninstall from a standard (child) account | Asks for an administrator's password | Not checked by eye yet |
| Uninstall as administrator, then reinstall | `%LOCALAPPDATA%\Brisk` kept; the PIN and settings still work | Not checked by eye yet |
| Start Brisk with the test release published (or remove `update-checked.txt` from `%LOCALAPPDATA%\Brisk`) | Bar under the toolbar: "Brisk <v> is ready." with the notes, **Update now**, **Later**; menu and Lens popover open below it | Not checked by eye yet |
| **Later**, then restart Brisk the same day | No bar; it comes back the next day | Not checked by eye yet |
| Close Brisk without answering the bar, start it again | The bar shows again (the found update is kept in `update-found.json`) | Not checked by eye yet |
| **Update now** | "Downloading the update… n%", then "Windows will ask for an administrator's permission to install it."; UAC; after Yes the installer closes Brisk itself (Restart Manager), installs, and opens Brisk again as the same user | Not checked by eye yet |
| **Update now**, then No at the UAC prompt (or a child's account) | Brisk stays open; "The update couldn't be downloaded. Brisk will try again later." with **Close**; no file left in `%TEMP%\brisk-update-*` | Not checked by eye yet |
| Edit one byte of the published `latest.json` | No bar; `brisk.log`: `update manifest rejected: BadSignature` | Not checked by eye yet |
| Brisk open in a second Windows account during an update | The installer closes it (or asks to retry / finish after a reboot) | Not checked by eye yet |
| Portable zip on a USB stick | Runs; a `Data` folder appears beside `brisk.exe`; setup page shows "Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety." | Not checked by eye yet |
| Portable copy with the test release published | Bar shows **Download** / **Later**; Download opens the release page in a tab | Not checked by eye yet |
| Copy `C:\Program Files\Brisk` to a user folder, add an empty `portable` file, run it | Still uses `%LOCALAPPDATA%\Brisk` (same PIN and settings); no `Data` folder | Not checked by eye yet |
| Network: `brisk.log` and a traffic monitor during a check | Only `github.com/jpviola/Brisk/releases/latest/download/latest.json` and `.sig` (and their GitHub download host) | Not checked by eye yet |

## Shield (2026-12-23)

Child age group unless a row says otherwise. Each row is for the owner to check on screen.

| Check | Expected | Result |
|---|---|---|
| elpais.com, front page and an article | No ads, and no empty boxes where they were; the page reads normally | Not checked by eye yet |
| Two other news sites (for example bbc.com and lanacion.com.ar) | No ads or empty ad boxes; articles, photos and videos load | Not checked by eye yet |
| A video host (for example dailymotion.com) | The video plays; fewer or no ads (YouTube's video ads are not promised) | Not checked by eye yet |
| A link on a page that opens an ad pop-up on click | No ad window or tab opens; ordinary links in new tabs still open | Not checked by eye yet |
| ⋯ menu on elpais.com | "Site not working? Allow ads here…" | Not checked by eye yet |
| That item, wrong PIN, then the right one | "Allow ads on elpais.com?" / "A parent's PIN is needed."; wrong PIN shows the error; the right PIN closes the pad and the page reloads with its ads; the menu now says "Ads are allowed here" | Not checked by eye yet |
| "Ads are allowed here", then Remove next to elpais.com in "Sites where ads are allowed" | Opens the Family page; after Remove and a reload the ads are gone again | Not checked by eye yet |
| Family page: "Block ads and trackers" off, reload elpais.com, then back on | Ads show while off, the menu item is gone; gone again when on | Not checked by eye yet |
| `brisk://` pages (new tab, Family page, PDF tools) | Look and work as before; no Shield menu item | Not checked by eye yet |
| Allow ads on a site that the family filter blocks (for example pornhub.com typed into the list) | The block screen still shows | Not checked by eye yet |

Measured on an optimised portable build in a scratch folder (deleted afterwards), so the
runs used their own data folder:

| Check | Target | Measured | Result |
|---|---|---|---|
| Family + Shield check, 10,000 mixed requests (`shield_check_under_50us`, release) | < 50 µs average | 3.76 µs (6,667 of 10,000 blocked: every ad and tracker) | Pass |
| Warm start to the top bar's `ready` | < 1 s | 481, 514, 500, 515 ms (4 runs); 681 ms on the very first start with a fresh data folder | Pass |
| `shield ready` with the saved engine | recorded | 18 ms (3 runs) | Recorded |
| `shield ready` rebuilding from the lists | recorded | 196 ms (first start), 185 ms (after the weekly update) | Recorded |
| The weekly update, first start | lists downloaded, applied at the next start | All three downloaded and kept; the next start rebuilt from them | Pass |
| Memory added by Shield (a small program loading the same engine, against one that doesn't) | about 40 MB or less | +6.5 MB with the saved engine; +7.7 MB after a rebuild (peak working set 32 MB during the 0.2 s build) | Pass |
| Browser process private memory with Shield | recorded | 70–77 MB (5 runs) | Recorded |

## Languages (2026-12-23)

Each row is for the owner to check on screen. Until `python -I scripts/l10n_review.py --check`
passes, the Spanish is a draft for that review.

| Check | Expected | Result |
|---|---|---|
| First run on a Windows set to Spanish (Argentina) | Setup in Argentine Spanish ("Elegí el PIN del adulto responsable"); the language list above "¿Quién usa esta computadora?" shows "Español (Argentina)" | Not checked by eye yet |
| ⋯ menu → Idioma… → "Español (España)", with a PDF open in the PDF tools | The top bar relabels at once ("Añadir Brisk al escritorio"); the menu stays open; the PDF keeps its pages and unsaved changes | Not checked by eye yet |
| Notes open in the side panel, a note half typed, then ⋯ menu → Idioma… → "Español (Latinoamérica)" | The panel relabels at once ("Notas", "Esta página"); the half-typed note is saved and listed | Not checked by eye yet |
| During first run, a language picked from the top bar's ⋯ menu | The setup page relabels at once and its list shows the new language; the tab title changes too | Not checked by eye yet |
| After a switch and a restart, a page that shows the request headers (for example httpbin.org/headers) | `Accept-Language` starts with the chosen language (`es-AR,es,en` for Argentina) | Not checked by eye yet |
| After a restart in Spanish | Chromium's right-click menu and an error page (for example a site that doesn't exist) are in Spanish | Not checked by eye yet |
| A search from the address bar on a Windows set to Spanish (Argentina) | DuckDuckGo shows Argentine results (the address has `&kl=ar-es` and `&kp=1`) | Not checked by eye yet |
| Longest Spanish labels | Nothing cut or overlapping in the ⋯ menu, the PIN pads (top bar, block screen, Family page), the Family page's switches and the PDF toolbar | Not checked by eye yet |
| Every page in English after the logical-CSS change (top bar, ⋯ menu, Lens card, side panel, PDF tools, drawings, setup, Family page) | Looks exactly as before: back and forward arrows, the overdue reminders' coloured edge, the PDF busy note and the drawing status centred at the bottom | Not checked by eye yet |
| The installer on a Windows set to Spanish | Inno Setup's pages in Spanish, "Crear un acceso directo en el escritorio" and "Iniciar Brisk" | Not checked by eye yet |
| The portable copy's folder | `README-portable-es.txt` next to `README-portable.txt`, reading correctly in Notepad | Not checked by eye yet |

Measured on an optimised portable build in a scratch folder (deleted afterwards), so the
runs used their own data folder:

| Check | Target | Measured | Result |
|---|---|---|---|
| Warm start to the top bar's `ready` | < 1 s | 569, 581, 587, 535 ms (4 runs: the first in English, the others after a pick of "Español (Argentina)" in setup); 593 ms on the very first start with a fresh data folder | Pass |
| A language picked in setup | saved, and the next start uses it | `"language": "es-AR"` in the copy's `settings.json`; the next start logged `l10n: es-AR (Windows "en-GB", chosen Some("es-AR"))` | Pass |
| An untouched first start on an English Windows | stays English, saves no language | `l10n: en (Windows "en-GB", chosen None)`; no `settings.json` written | Pass |

## Languages, Batch 1 (2026-12-23)

Each row is for the owner to check on screen, on a development build (drafts show "(draft)"
after their name). Repeat the first rows for each of Português (Brasil), Português (Portugal),
Français, Deutsch and Italiano.

| Check | Expected | Result |
|---|---|---|
| ⋯ menu → Language… | Nine languages in order: English, the three Spanish, the two Portuguese, Français, Deutsch, Italiano; each draft followed by "(draft)" | Not checked by eye yet |
| First-run setup in the language | The setup reads in the language ("Wer nutzt diesen Computer?", "Chi usa questo computer?"…) and its list shows it selected | Not checked by eye yet |
| The Family page and its PIN pad | Every label in the language; the PIN prompt names the adult in charge (Erwachsenen-PIN, PIN dell'adulto responsabile…) | Not checked by eye yet |
| A blocked site | The block page reads in the language, with "Ask a parent" as the adult in charge | Not checked by eye yet |
| The side panel (notes and reminders) | Every label in the language | Not checked by eye yet |
| The PDF tools with a PDF open | The toolbar, the forms (split, page numbers, watermark, protect) and the page editor in the language | Not checked by eye yet |
| The drawing tool | Brisk's words and Excalidraw's own menus in the language (pt-BR, pt-PT, fr-FR, de-DE, it-IT) | Not checked by eye yet |
| Português (Portugal) | Portugal's words where they differ (ficheiro, guardar, Transferências, separador); everything else in Brazil's Portuguese, never English | Not checked by eye yet |
| Français | A non-breaking space before `: ; ? !` and `%`: no punctuation alone at the start of a line | Not checked by eye yet |
| Deutsch in the side panel and the setup | Nothing cut or overlapping with the longer German words | Not checked by eye yet |
| A Windows set to pt-AO or pt-MZ, with no language chosen | Brisk starts in Português (Portugal) | Not checked by eye yet |
| A release-flagged build (`bundle.ps1`) while the new languages have no marks | The language lists show only English and the three Spanish; a `settings.json` saved with `"language": "fr"` starts in Windows' language instead | Not checked by eye yet |
| The installer, built by `release.ps1` with one new language marked | Inno Setup offers that language when Windows is in it, with Brisk's two lines translated | Not checked by eye yet |

Checked without the screen:

| Check | Expected | Measured | Result |
|---|---|---|---|
| The installer script compiles with every language define, and with none | exit 0 both times | exit 0 with `/DLangEs /DLangPtBR /DLangPtPT /DLangFr /DLangDe /DLangIt` (2.09 MB) and with no defines (2.07 MB), with a stand-in bundle | Pass |
| `bundle.ps1` with no Spanish marks | refuses before building | "A release bundle ships only Spanish the owner has reviewed.", exit 1 (run on a scratch copy in which the two data lists were marked approved) | Pass |
| `bundle.ps1` with Spanish marked | rewrites the status file, then builds | "Shipping: en, es, es-AR, es-ES" and "Left out (no current review): pt-BR, pt-PT, fr, de, it", then `npm ci` (same scratch copy; stopped there) | Pass |
| UI bundle size (`ui/dist/assets` total) | recorded | 9,185,655 bytes before this batch, 9,285,757 after (+100 KB) | Recorded |
| Warm start to the top bar's `ready`, dev build (no release flag) on an optimised portable copy in a scratch folder (deleted afterwards) | within 535–593 ms (the Spanish batch's range) | 584, 572, 564 ms on three starts each with a fresh data folder; 555, 544, 557 ms on repeat starts (two of them in French, picked in setup); 632 ms on the very first start right after the build, before Windows had the files cached | Pass |

## Languages, Batch 2 (2026-12-24)

Each row is for the owner to check on screen, on a development build (drafts show "(draft)"
after their name). Repeat the first rows for each of العربية, עברית, 中文（简体）, 日本語 and
한국어.

| Check | Expected | Result |
|---|---|---|
| ⋯ menu → Language… | Fourteen languages: the nine of Batch 1, then العربية, עברית, 中文（简体）, 日本語, 한국어; each draft followed by "(draft)" | Not checked by eye yet |
| First-run setup in the language | The setup reads in the language and its list shows it selected | Not checked by eye yet |
| The Family page and its PIN pad | Every label in the language; the PIN prompt names the adult in charge | Not checked by eye yet |
| A blocked site | The block page reads in the language; the blocked address reads left to right | Not checked by eye yet |
| The side panel (notes and reminders) | Every label in the language | Not checked by eye yet |
| The PDF tools with a PDF open | The toolbar, the forms (split, page numbers, watermark, protect) and the page editor in the language | Not checked by eye yet |
| The drawing tool | Brisk's words and Excalidraw's own menus in the language (ar-SA, he-IL, zh-CN, ja-JP, ko-KR) | Not checked by eye yet |
| Arabic and Hebrew: the top bar and every Brisk page | Mirrored, like a mirror image of the English layout: the logo at the right end, text aligned right, nothing overlapping or cut | Not checked by eye yet |
| Arabic and Hebrew: back and forward | The back arrow points right and goes back; forward points left | Not checked by eye yet |
| Arabic and Hebrew: an address, a PIN, a page number | The address bar, the PIN pad and the PDF page numbers read left to right | Not checked by eye yet |
| Arabic and Hebrew: a sentence with a site name (the block page, the Lens badge) | The site name sits whole where the sentence puts it; the words around it keep their order | Not checked by eye yet |
| Chinese, Japanese and Korean: every page | No blank boxes or question marks in place of characters; the text uses the language's own font (YaHei, Yu Gothic, Malgun Gothic) | Not checked by eye yet |
| Japanese: a long label that wraps | No line starts with a small kana (ゃ, ゅ, ょ, っ) or a long-vowel mark (ー) | Not checked by eye yet |
| A Windows set to zh-TW (Traditional Chinese), with no language chosen | Brisk starts in English | Not checked by eye yet |
| A Windows set to zh-CN or zh-SG, with no language chosen | Brisk starts in 中文（简体） | Not checked by eye yet |
| The installer, built by `release.ps1` with one new language marked | Inno Setup offers that language when Windows is in it, right to left for Arabic and Hebrew, with Brisk's two lines translated | Not checked by eye yet |
| Optional: text in Chinese, Japanese or Korean placed on a PDF (watermark, page numbers) | Try it: the PDF page text uses Segoe UI, so these characters may need font work later | Not checked by eye yet |

Checked without the screen:

| Check | Expected | Measured | Result |
|---|---|---|---|
| The installer script compiles with every language define, and with none | exit 0 both times | exit 0 with `/DLangEs /DLangPtBR /DLangPtPT /DLangFr /DLangDe /DLangIt /DLangAr /DLangHe /DLangZhHans /DLangJa /DLangKo` (2.10 MB, no warnings) and with no defines (2.06 MB), with a stand-in bundle | Pass |
| UI bundle size (`ui/dist/assets` total) | recorded | 9,285,757 bytes before this batch, 9,413,033 after (+127 KB) | Recorded |
| Warm start to the top bar's `ready`, dev build (no release flag) on an optimised portable copy in a scratch folder (deleted afterwards), each start with a fresh data folder | within 535–593 ms (the Spanish batch's range) | Quiet machine: 635, 538, 560, 557, 633, 647 ms (middle value about 596). While tests ran alongside: 713 (first start after the build), 574, 734, 909. The time to load the family list, which this batch doesn't change, moved with it (164–219 ms quiet, up to 352 busy). Only the chosen language's catalogue is parsed at start; the five new ones add about 130 KB of text to one script file | Above the range on half the quiet starts: noted, not blocking |

## Linux, schools (2026-12-24)

For the owner to check by eye on a Linux desktop: Ubuntu 24.04 is the main case, then Ubuntu
22.04 or Debian 12 if there's time. Install the package with
`sudo apt install ./brisk_VERSION_amd64.deb`. The room file is made with
`brisk --make-school-file school.json` and copied to `/etc/brisk/school.json`.

| Check | Expected | Result |
|---|---|---|
| No room file, first start | The first-run setup runs (age group, parent PIN), as on Windows | Not checked by eye yet |
| With a room file, first start | No setup; Brisk opens straight to the start page | Not checked by eye yet |
| With a room file: the Family page | Read-only, with the note that the school set it up; no change, PIN change or "allow ads" works | Not checked by eye yet |
| With a room file: a blocked site | The block page says "Ask a teacher" and offers only "Allow today"; the teacher's PIN (8 to 12 digits) opens the site | Not checked by eye yet |
| The same site after closing and reopening Brisk, or after midnight | Blocked again | Not checked by eye yet |
| An invalid room file (for example `{`) | The strictest settings (the child age group, no allowed sites) and no ask button on the block page | Not checked by eye yet |
| A reminder due while Brisk is open | A desktop notification pops up | Not checked by eye yet |
| A reminder that came due while Brisk was closed | Shows as missed when Brisk opens | Not checked by eye yet |
| Chinese, Japanese and Korean pages, and a PDF with Chinese, Japanese or Korean text typed onto it | The characters show in Noto (or WenQuanYi on the PDF), with no blank boxes | Not checked by eye yet |
| After the first real publish to `https://apt.briskbrowser.org`: the school guide's apt steps on a computer that never had Brisk, then `sudo apt update` again after the next release | Brisk installs; the next version shows at once, with no "Hash Sum mismatch" | Not checked by eye yet |
| Arabic and Hebrew | Brisk's pages are mirrored, as on Windows | Not checked by eye yet |
| Ubuntu 22.04 or Debian 12: reboot after installing, then `systemctl --failed` | No failed units (in particular not `apparmor.service`) | Not checked by eye yet |
| The school guide's default-browser steps | Brisk becomes the default browser; links from other programs open in it | Not checked by eye yet |
| `apt upgrade` from a test repository (`scripts/release-linux.sh` with a test key, served locally) | Brisk upgrades to the newer version | Not checked by eye yet |

Checked without the screen:

| Check | Expected | Measured | Result |
|---|---|---|---|
| Linux build and tests (Task 6), in WSL Ubuntu 22.04 | All pass | brisk 121, core 324, pdf 7+32 (after Task 9's and the final review's fixes) | Pass |
| Linux clippy baseline | Recorded | 9 warnings, the same 9 as Windows | Recorded |
| The `.deb` in clean containers (Task 7, `scripts/test-deb.sh`) | Installs; three starts reach "ui ready" with the right room line; the AppArmor profile is in `/etc/apparmor.d` only on AppArmor 4, and parses there; purge keeps `school.json` | Pass on ubuntu:22.04, ubuntu:24.04 and debian:12; first starts 5.1, 14.8 and 11.6 s cold, then about 0.3 s; 148 MB package, 425 MB installed. After the final review: profile absent on 22.04 and Debian 12, present and parsing on 24.04; first starts 5.0, 14.5 and 11.8 s | Pass |
| Lintian on the `.deb` | No errors | 0 errors; warnings: elevated-privileges (chrome-sandbox) and no-manual-page | Pass |
| The signed apt repository (Task 8, `scripts/test-apt.sh`, debian:12) | Install, upgrade, and refusing another key | Install 0.1.0, upgrade to 0.1.1; another key is refused both on a computer with the source (apt warns and keeps its old index) and on a new one (error) | Pass |
| The sandbox on a real Ubuntu 24.04 kernel (Task 9, `scripts/linux/vm-checks.sh`, in a QEMU/KVM VM in WSL; kernel 6.8.0-155-generic, `apparmor_restrict_unprivileged_userns=1`) | With the profile: namespaces. Without it: the setuid helper. Without both: exit 3 and no window. After `dpkg-reconfigure brisk`: namespaces again | As expected on all four, each start under Xvfb. The log line is Brisk's own check before Chromium starts | Pass |
