# Fast, simple desktop browser on CEF: design

Date: 2026-12-22
Working name: **Brisk** (a placeholder, easy to rename later; it avoids implying any link to Anthropic's Rattle language)

## Intent

A desktop web browser for Windows that feels fast and gets out of the way: a thin bar on top, instant tab switching, an address bar that also searches, and the keyboard shortcuts people already know.

**It's a family browser: it blocks pornography by default.** That's what makes it original. The filter is on from the first launch, there's no setup step that skips it, and only a parent with the PIN can loosen it. It's for families with children, with the owner's family as the first users, and it's also a project worth showing.

Chromium renders the pages, so sites behave as they do in Chrome. The browser's own interface (tabs, address bar, buttons, new-tab page) is written in HTML/CSS/TypeScript, so the look and feel can be iterated on quickly. Rust holds all the state and logic.

The owner chose Chromium over Firefox because Gecko can't be embedded on desktop. They chose CEF over Tauri/WebView2 to keep full control of the engine, which leaves room for request filtering (ad blocking) and similar features later.

## Goals (v1)

- One window. A top bar with tabs on the left, an address bar in the middle, and back, forward and reload on the right.
- The address bar takes both URLs and searches. While typing, it suggests matches from history and open tabs. Enter navigates. Text that isn't a URL searches with DuckDuckGo; the search engine is a setting.
- Shortcuts: Ctrl+L / Ctrl+K / F6 focus the address bar; Ctrl+T new tab; Ctrl+W close tab; Ctrl+Tab / Ctrl+Shift+Tab next / previous tab; Ctrl+1..8 go to tab N and Ctrl+9 to the last tab; Ctrl+Shift+T reopen the last closed tab; Alt+Left / Alt+Right back / forward; F5 / Ctrl+R reload; Esc stop loading or close the suggestions; Ctrl+F find in page; Ctrl+Plus / Minus / 0 zoom.
- The new-tab page shows only a search box and the 8 most-visited sites.
- Tabs that haven't been viewed for 30 minutes go to sleep: their Chromium page is destroyed, but the title, URL and favicon are kept, and the page reloads when the tab is selected again. A tab playing audio never sleeps.
- History and the open tabs are saved locally, so closing and reopening the browser restores the tabs.
- Links that open a new window (`target=_blank`, `window.open`) open as a new tab in the same window.
- Downloads use Chromium's default Save As dialog, defaulting to the user's Downloads folder.
- Cookies and site data persist between runs, so you stay signed in to sites. Saving and autofilling passwords is not part of v1.
- Session restore reopens each tab at its current page. Each tab's back/forward history is not restored, and the same applies to tabs that wake from sleep or are reopened with Ctrl+Shift+T.
- Web pages use Chromium's standard built-in prompts and pages: permission prompts (camera, mic, location, notifications), JavaScript alert/confirm/prompt, HTTP login boxes, certificate-error pages, the file picker, right-click menus, printing and the PDF viewer. The preferred way is CEF's Chrome style for the page views only, with our own interface view on top. Step 1 checks that the two can be combined in one window. If they can't, use CEF's defaults for these and list any missing ones as gaps. The find bar is part of our interface.
- Chromium's sandbox is turned on.

## Family filter (v1)

Several layers, so that one failing doesn't open the door:

1. **Family DNS over HTTPS, forced.** Chromium resolves every hostname through a family DNS service over DoH in "secure" mode, with no fallback to the system DNS. The default is CleanBrowsing Family (`https://doh.cleanbrowsing.org/doh/family-filter/`), which blocks adult domains and, by its own documentation, enforces SafeSearch on Google, Bing and YouTube. The alternative is Cloudflare 1.1.1.1 for Families (`https://family.cloudflare-dns.com/dns-query`), which blocks adult domains but doesn't enforce SafeSearch. A parent can choose between them, or turn DNS filtering off. If the DNS service can't be reached, pages fail to load: they never fall back to unfiltered DNS.
2. **Local blocklist.** Every request the browser makes (pages, frames, images, scripts, media, redirects, pop-ups) is checked in Rust against an adult-domain list. A domain is blocked if it or any parent domain is on the list. The default source is the HaGeZi NSFW list (actively maintained). A snapshot is built into the app, so filtering works on first launch and offline. The app downloads the latest version weekly from the list's published URL, checks that it parses and isn't drastically smaller than the current one, and keeps the previous one on failure. The Block List Project's porn list was considered, but its repository was archived in October 2026.
3. **Forced SafeSearch.** The browser itself enforces strict mode, whatever the DNS layer does: it rewrites search URLs on Google (`safe=active`), Bing (`adlt=strict`) and DuckDuckGo (`kp=1`), and adds the header `YouTube-Restrict: Strict` to requests to YouTube's hosts. The default search engine becomes DuckDuckGo with `kp=1`.
4. **Pop-ups.** Pop-ups not triggered by a user click are blocked. Pop-ups and redirects to blocked domains are stopped either way.
5. **Block screen.** A blocked page in the main frame shows `brisk://blocked/` instead: a calm "This page isn't available in Brisk" message showing the domain, with an "Ask a parent" button. Blocked subresources (images, frames) simply fail to load, with no screen.
6. **Parent PIN.**
   - On first launch, before anything else, a parent sets a PIN of 4–6 digits. It's stored as a salted Argon2 hash.
   - Five wrong attempts lock PIN entry for 5 minutes, then for longer with each further failure.
   - "Ask a parent" opens a PIN prompt. With the right PIN, the parent can allow the domain permanently or for 1 hour.
7. **Family settings page (`brisk://family/`, behind the PIN).** It lets a parent:
   - choose the DNS service (CleanBrowsing Family, Cloudflare for Families, or off)
   - manage allowed domains (which override the blocklist and SafeSearch rewriting stays on) and extra blocked domains
   - turn local blocking off entirely
   - change the PIN
   - see how many pages were blocked each day over the past week. Counts only: no list of sites, so it isn't a tool for spying on children's browsing.
8. **Tamper resistance, within reason.**
   - DevTools are disabled, along with `chrome://` pages that could change network settings. `chrome://sandbox` stays available in debug builds only.
   - The family settings (DNS choice, allowed and blocked domains, local blocking on or off, PIN hash) live in a separate `family.json` protected with Windows DPAPI and an integrity check. If it's missing or tampered with, the browser reverts to the strictest defaults and asks for a new PIN.
   - Command-line switches that would change DNS, proxy or the filter are ignored.

**What it can't do, stated to parents in the family settings page:** it only protects browsing inside Brisk. A child who uses another browser bypasses it, and pairing it with Microsoft Family Safety (which can restrict a child's Windows account to approved apps) closes that gap. Some adult content on social media, image hosts and brand-new sites can get past domain filtering. A child who deletes Brisk's data folder resets the family settings: the filter comes back at its strictest, but the next person to open Brisk sets the PIN. The family page shows the date settings were last reset, so a parent notices.

**Addresses typed as raw public IP addresses** (for example `http://203.0.113.5/`) are blocked in the main frame, because neither the DNS filter nor the list can judge them. Private network addresses (routers, printers, `localhost`) stay allowed.

## Known gaps in v1 (accepted by the owner)

- No H.264/AAC video: the prebuilt CEF downloads leave out these formats, so videos on many news and social sites won't play. YouTube mostly still works. Fixing this means building Chromium from source, which is out of scope for v1.
- No paid streaming (Netflix, Spotify, Disney+ and similar): there's no Widevine support.
- Google sign-in may be blocked ("This browser may not be secure").

The owner keeps another browser for these.

## Success looks like

- From launching the app to typing in the address bar takes under 1 second on the owner's machine once the app is warm (it has been run before since boot).
- Switching tabs feels instant: the selected page appears within one frame (about 16 ms) for awake tabs.
- The owner uses it as their daily browser for a week without going back to their old one for anything v1 is meant to cover (the known gaps below aside).
- With default settings, a test set of known adult domains (including subdomains, redirects to them and pop-ups to them) is blocked 100% of the time. Google, Bing and DuckDuckGo image searches come back in strict mode, and YouTube is in Restricted Mode.
- The filter adds no noticeable delay: checking a URL against the list takes under 50 microseconds, and startup stays under 1 second with the list loaded.

## Non-goals (v1)

- Chrome Web Store extensions
- Ad and tracker blocking (planned for v2, built with CEF's request-filtering hooks)
- Bookmarks management (beyond most-visited on the new-tab page), sync, accounts, profiles
- Multiple windows (Ctrl+N), private windows
- macOS and Linux builds, an installer, auto-update
- A Rattle component (possible later, as a separate process the browser talks to). The domain matcher would be a good candidate.
- Separate profiles, or unfiltered browsing for parents. Parents use another browser for that.
- On-device AI scanning of images or text for adult content
- Activity reports beyond daily block counts; remote management from another device
- General ad blocking (still v2; the blocklist machinery makes it easier)

## Anti-goals (count as failure even if the browser works)

- Startup or tab switching that's noticeably slower than Chrome on the same machine
- A janky interface: the bar stutters, flickers or blocks while pages load
- Any telemetry or phoning home added by us. The only network requests our code makes are the weekly blocklist download (no data about the user is sent).
- Shipping for daily use with the sandbox off
- Any path that loads an adult page with default settings because something failed: a DNS service that's down, a list that failed to download, a corrupt settings file. Failures fail closed.
- A child turning the filter off without the PIN through anything the browser offers (settings files, DevTools, internal pages, keyboard shortcuts)
- A filter so aggressive it blocks ordinary sites (news, health, school) often enough that parents turn it off

## Constraints

- Windows 11 x64. The dev machine has Rust 1.100, Node 26 and an internet connection.
- The `cef` crate (tauri-apps/cef-rs), currently 158.1.1+158.0.7, targets Chromium 158. Its build script downloads the CEF binaries, or they can be exported once with `export-cef-dir` and found through `CEF_PATH`. Its `bundle-cef-app` tool produces a runnable folder (`cefsimple.exe` in its example). The crate's `sandbox` feature builds a DLL plus a renamed `bootstrap.exe` on Windows.
- The crate is young (around 500 GitHub stars). Upgrading to a new Chromium means bumping the crate and re-bundling. The project should do this at least every few weeks to pick up security fixes.
- The project folder lives under OneDrive. Large build output (`target/`, the CEF binaries, `node_modules/`) must not sync. Either keep `CARGO_TARGET_DIR` and `CEF_PATH` outside OneDrive, or exclude those folders.

## Approaches considered

How the browser's own interface is drawn:

| Approach | Trade-off |
|---|---|
| A. Native CEF widgets (Views text fields and buttons) | All Rust and very light, but plain and hard to style. A polished look is a struggle. |
| **B. Interface written in HTML/CSS inside its own small CEF view (chosen)** | Full design freedom and instant iteration. Costs a message bridge between the interface page and Rust. |
| C. Chrome's own interface via CEF's Chrome style | Works almost immediately, but it's just Chrome and can't be made our own. |

The owner chose **B**, because the interface is what makes a browser feel intuitive.

Earlier choices of engine: WebView2 through Tauri was the first recommendation; the owner chose CEF for control over the engine. A Firefox fork or Servo were ruled out (no desktop Gecko embedding, constant rebasing, poor site compatibility in Servo).

## Architecture

### Processes

A single executable plays every role. CEF launches it again as its renderer, GPU and utility helper processes, and the entry point first hands control to `cef::execute_process`. With the sandbox feature, the layout is whatever cef-rs's bundler produces (`bootstrap.exe` plus the app DLL).

### Window layout

- One top-level CEF Views window.
- **UI view**: a CEF browser view that loads the interface page from `brisk://ui/`. It's normally the height of the top bar (tab strip plus toolbar, about 76 px at 100% scaling).
- **Content area**: below it, one browser view per awake tab. Only the active tab's view is visible; switching tabs shows one view and hides the other, with no reload.
- **Suggestions dropdown**: it has to draw over the page. The UI view is hosted so that it can temporarily grow taller over the content area while the dropdown is open (for example as a CEF overlay view), with a transparent background below the bar. It shrinks back when the dropdown closes.
- DPI scaling follows Windows settings.

**Fallback.** If CEF Views doesn't work on Windows through the `cef` crate (step 1 checks this), use a plain Win32 window, with each CEF browser created as a child window (`WindowInfo` set as child) and positioned by our own code. The interface design doesn't change.

### Internal pages

A custom scheme `brisk://`, registered as standard and secure, serves files embedded in the executable:

- `brisk://ui/`: the top bar
- `brisk://newtab/`: the new-tab page
- `brisk://blocked/?domain=...`: the block screen
- `brisk://family/`: family settings (it shows a PIN prompt first)
- `brisk://setup/`: first-run PIN setup

The interface's built assets are compiled into the binary, so there are no loose files to tamper with or lose.

### Bridge between the interface and Rust

- Only frames whose origin is `brisk://ui` or `brisk://newtab` get the bridge. Web pages never see it.
- Interface → Rust: in the renderer process, when a JavaScript context is created for those origins, we inject `window.brisk.send(message)`. It forwards the JSON message to the browser process as a CEF process message.
- Rust → interface: the browser process calls `window.brisk.onMessage(message)` in the UI frame by executing JavaScript.
- Every message is JSON with a `type` field. Rust validates each one and ignores anything unknown or malformed.

Starting message set (the builder may extend it):

- Interface → Rust: `navigate {tabId, input}`, `newTab`, `closeTab {tabId}`, `activateTab {tabId}`, `moveTab {tabId, toIndex}`, `back`, `forward`, `reload`, `stop`, `suggest {text}`, `setUiHeight {px}`, `ready`
- Rust → interface: `state {tabs:[{id, title, url, faviconUrl, loading, canGoBack, canGoForward, asleep, audible}], activeTabId}`, `tabUpdated {...}`, `suggestions {items:[{kind: "history"|"tab"|"search", title, url}]}`, `focusAddressBar`

### Rust side (browser process)

- **Tab manager**: owns the ordered tab list, the active tab, sleeping and waking, and a stack of the last 25 closed tabs for Ctrl+Shift+T.
- **Address bar input**: decides whether input is a URL or a search. It's a URL if it has a scheme, if it looks like `host.tld` or `host.tld/path`, or if it's `localhost` or an IP address with an optional port. Anything else is a search. A bare host gets `https://` prepended.
- **Suggestions**: up to 8 items. Open tabs come first, then history matches ranked by visit count and recency, then a "Search for …" entry. They must return within 30 ms on a history of 100,000 entries.
- **Storage**: SQLite (`rusqlite` with its bundled SQLite) in `%LOCALAPPDATA%\Brisk\`. It holds history (url, title, visit_count, last_visit) and the session (open tabs in order, active tab). The session is written on every tab change, debounced to at most once per second, and when the app exits. CEF's cache and cookie folder lives under the same directory.
- **Settings**: a small JSON file there too. It holds the search engine and the sleep timeout.
- **Family filter**: a domain matcher (a hash set of blocked domains, checked for the host and each parent domain), the SafeSearch rewriter, the allow and block lists, the PIN check with lockout, and the blocklist updater. All pure logic, except the download. CEF's resource request handler calls it for every request. Its DoH settings are applied through Chromium's preferences at startup, and again whenever a parent changes them.
- **CEF handlers**: keyboard (global shortcuts are handled before pages see them), life span (new-window requests become tabs), load and display (title, URL, favicon and loading state go to the interface), download (default dialog), find (Ctrl+F; the find bar is part of the interface).

### Interface (TypeScript)

- Plain TypeScript and CSS built with Vite. No framework unless it clearly earns its place. The goal is a tiny bundle that paints immediately.
- The top bar shows tabs with favicon, title, a close button and a loading indicator. Tabs can be dragged to reorder them. The address bar shows the URL in the normal state and selects everything on focus.
- The new-tab page is a search box plus a grid of most-visited sites.
- Light and dark themes follow the Windows setting.

## Project layout (proposed)

```
Cargo.toml            workspace
crates/brisk/         the app: main, CEF setup, handlers, scheme, bridge
crates/brisk-core/    pure logic, no CEF: tab model, input classification, suggestions, storage
ui/                   Vite project: topbar/, newtab/, shared/
docs/
```

`brisk-core` has no CEF dependency, so its tests run fast and need no Chromium.

## Testing

- **Unit tests in `brisk-core`**: input classification (URLs vs searches, edge cases), the tab model (open, close, reopen, move, sleep and wake), suggestion ranking and its speed, storage round-trips and session restore.
- **Interface**: component tests in the TypeScript project for the address bar's keyboard behavior and the tab strip.
- **Manual checklist** run on Windows each milestone: every shortcut, popups opening as tabs, a download, session restore after closing, sleep and wake, sandbox on (checked in Task Manager or `chrome://sandbox`), plus timing of startup and tab switching against the success targets.

## Order of work

1. **Check the foundation**: build and run cef-rs's `cefsimple` on this machine with the sandbox feature on, and confirm that CEF Views (a window holding two browser views) works on Windows. Also check whether a Chrome-style page view and our interface view can share one window. This decides between the main layout and the Win32 fallback.
2. Window with the UI view and one content view; the `brisk://` scheme; the bridge with `navigate` and `state`.
3. Tabs, shortcuts, the address bar and suggestions, history.
4. Session restore, sleeping tabs, popups as tabs, downloads, find in page.
5. The family filter: PIN setup, blocklist, SafeSearch, forced DoH, block screen, family settings, tamper resistance.
6. Polish, themes, timing against the targets, the portable bundle.

## Left to the builder

- Exact visual design: spacing, colors, icons, animations, within the layout above
- Module structure inside the crates, error-handling style, logging
- Exact SQL schema and migrations
- Whether to use an overlay view or another technique for the dropdown, as long as it draws over the page without stutter
- Which history matches count as a "match" (prefix vs substring vs fuzzy), within the 30 ms budget

## Calls I made that the owner hasn't confirmed

- The working name "Brisk"
- DuckDuckGo (strict) as the default search engine
- 30-minute tab sleep
- CleanBrowsing Family as the default DNS service, and HaGeZi NSFW as the blocklist
- PIN of 4–6 digits; allowed sites for 1 hour or permanently; 5-attempt lockout
- Weekly blocklist updates (the one network request our code makes)
- No bookmarks, ad blocking or multiple windows in v1
- Chromium's sandbox must be on before v1 counts as done
- Windows only for v1
- Chromium's standard prompts and pages inside web pages (rather than building our own)
- Staying signed in through cookies only, with no password saving
- Session restore without back/forward history
