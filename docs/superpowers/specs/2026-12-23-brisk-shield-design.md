# Brisk Shield: ad and tracker blocking (design)

Date: 2026-12-23. Status: draft for the owner's review.

## Intent

The owner opened a news site in Brisk (elpais.com) and saw ads. Brisk has never blocked ads: the family filter
blocks harmful sites, not advertising. The owner asked for ad blocking "like DuckDuckGo", right
after the installer and before the language versions.

Why (the builder's reading, not contradicted by the owner): a calmer, faster browser in which
children don't meet ads that may not suit them, and pages track them less.

Success: on everyday news and video-hosting sites, ads and trackers don't load, the space they
leave is hidden, pages load at least as fast as before, and a parent can let one misbehaving
site show its ads again with the PIN.

## Goals

- Block ad and tracker requests on every web page, using EasyList, EasyPrivacy and EasyList
  Spanish.
- Hide the empty ad boxes left behind (cosmetic hiding).
- On for every age group from the first run, adults included, with no setup.
- A parent, with the PIN, can switch Shield off entirely or allow ads on single sites.
- Lists refresh weekly, like Brisk's other lists, sending nothing about the user.

## Non-goals

- Cookie-consent banners, newsletter pop-ups and other "annoyances" (owner agreed 2026-12-23:
  hiding a banner doesn't answer it, and some sites stay locked until it is answered).
- A promise to remove YouTube's video ads. List-based blocking catches some of them; YouTube
  changes its delivery often. Brisk says so plainly (README) rather than promising it.
- Script injection ("scriptlets") that rewrites site code to defeat anti-blocker walls.
- "Acceptable ads" or any paid allow-listing.
- A counter of blocked items in the interface (could come later, e.g. in the Lens popover).
- DuckDuckGo's Tracker Radar (its licence forbids commercial use).

## Anti-goals (failure even if it works)

- Shield loosening the family filter in any way. The family filter always runs first; a site
  where ads are allowed keeps every family block.
- A child able to turn Shield off or allow ads, alone (owner, 2026-12-23: only a parent with
  the PIN). That includes editing a settings file: Shield's settings live in the encrypted
  family settings, next to the PIN.
- Breaking Brisk's own pages (`brisk://…`) or its own downloads.
- Sending page addresses or anything about the user anywhere. Only the list downloads are new
  network requests.
- Making browsing visibly slower: warm start, page loads or typing.

## Constraints

- Windows 11 x64, CEF 158, the existing request check on CEF's IO thread
  (`crates/brisk/src/handlers/resource.rs`, `decide`), the existing renderer hook
  (`bridge_renderer.rs`), the encrypted family settings (`FamilyConfig`, sealed with DPAPI).
- Engine: Brave's `adblock` crate (0.14.x, MPL-2.0), compatible with Brisk's GPL-3.0-or-later.
- Lists: EasyList and EasyPrivacy (`https://easylist.to/easylist/easylist.txt`,
  `https://easylist.to/easylist/easyprivacy.txt`), dual-licensed GPL-3.0 / CC BY-SA 3.0, and
  EasyList Spanish (owner, 2026-12-23; the download address linked from easylist.to). The
  builder confirms each list's licence from its header when taking the snapshot and records it.
  A snapshot of each ships inside Brisk; credited in THIRD-PARTY-NOTICES (via
  `scripts/notices.py`).
- **Regional lists follow the language versions:** each later language version adds its
  region's EasyList companion list (French with French, and so on). Not part of this project.
- Network rule: the three list downloads are plain HTTPS GETs with Brisk's fixed User-Agent and
  no cookies, at most weekly, like the other lists.
- Performance budgets:
  - the request check stays under 50 µs average, family check included (measured with an
    ignored release test, as the family matcher does);
  - optimised warm start stays under 1 s;
  - memory grows by no more than about 40 MB.

## Approaches considered

- **A. Brave's engine inside Brisk's existing page check (chosen by the owner, 2026-12-23).**
  Full EasyList syntax (ad servers, ad paths on the site itself, third-party rules, per-site
  rules), plus cosmetic hiding through a style sheet added to each page. Close to what Brave and
  uBlock achieve on news sites; costs some memory and a short list build at start.
- **B. Ad-domain lists in Brisk's own matcher.** Tiny and simple, but blocks only whole ad
  domains: misses ads served from the site's own address and leaves the empty boxes, which is
  the problem the owner hit.
- **C. uBlock Origin built in as an extension.** Strongest blocker, but Chromium dropped the
  extension format full uBlock needs, the cut-down version has hard limits, and CEF's extension
  support is patchy. Dropped.

## Design

### Where Shield runs

- **Network blocking.** In the request check, after the family filter and SafeSearch handling:
  if the family filter didn't block the request, Shield asks the engine about it, with the
  request's URL, the address of the page it belongs to (the tab's top-level page) and its type
  (script, image, frame, XHR, …). A match cancels the request (a sub-frame gets the same
  dead-end treatment as today's cancelled subresources).
- **Main-frame navigations are never blocked by Shield.** Typing an address or following a link
  in the same tab always goes through only the family filter.
- **Ad pop-ups (builder's call).** Pop-ups without a click are already blocked
  (`life_span.rs`). For pop-ups a page opens on a click (the "click anywhere opens an ad tab"
  trick), Shield applies EasyList's `$popup` rules in the same place: a match means the tab
  never opens. The family filter's handling there stays first.
- **While the engine is loading at start** (builder's call), Shield lets requests through; the
  family filter is unaffected and still fails closed.
- **Brisk's own pages and requests** (`brisk:` URLs, the top bar, panel, tool pages, Brisk's
  list and update downloads) are never checked by Shield.
- **Exceptions.** Shield is skipped for a request when Shield is off, or when the tab's
  top-level page is on a site where a parent allowed ads (matched by registrable domain, so
  `www.elpais.com` and `elpais.com` are the same site). An allowed site gets its own ads back;
  the same ad and tracker hosts stay blocked on every other site. EasyList's own exception rules
  (`@@`) apply as written.

### Hiding the empty boxes

- When a page (and each sub-frame) starts loading, Brisk adds a style sheet that hides the
  elements EasyList's hiding rules name for that site (`example.com##.ad-slot`), plus the generic
  rules (`##.ad-banner`) that match classes and ids actually present on the page, as Brave does.
  It honours `#@#` exceptions and `$generichide` / `$elemhide`.
- Hiding is `display: none !important` only. No scriptlets, no page script changes.
- The mechanism that carries selectors from the engine (browser process) to the page (renderer
  process) is the builder's, under two rules:
  - a web page must never reach Brisk's internal bridge (`window.brisk` stays limited to
    `brisk://` pages);
  - whatever channel pages use for class and id lookups may at most make Brisk hide elements on
    that same page, with size and rate caps.
- Shield off, or an allowed site: no hiding style sheet.

### Lists and updates

- A snapshot of EasyList and EasyPrivacy ships inside Brisk. To keep start fast, the built
  engine is cached in the data folder in the engine's serialized form, keyed to the list
  versions and the engine version, and rebuilt when either changes or the cache doesn't load.
- The family updater thread downloads each list weekly (`update_if_due` pattern). A download
  is accepted only if it parses and has at least half as many rules as the list it replaces
  (the blocklist's `accept_update` rule), checked per list; otherwise the current list stays
  and the failure is logged. Accepted lists apply at the next start (builder may swap live if
  simple).
- **Downloaded vs built-in (builder's call).** A downloaded list is used only if it is newer
  than the built-in snapshot (by its `Last modified` / `Version` header). At load, a stored list
  with fewer than half the rules of its built-in snapshot is ignored in favour of the snapshot,
  so emptying the file in the data folder doesn't switch Shield off.

### What the parent sees

- **Family settings**, behind the PIN, gets an "Ads and trackers" section:
  - a switch "Block ads and trackers", on by default;
  - "Sites where ads are allowed", a list with a **Remove** button per site, and a field to add
    a site, like the existing allowed and blocked site lists.
- **The top bar's ⋯ menu** gets "Site not working? Allow ads here…" when the active tab shows a
  web page. It opens a PIN pad (the shared `pinpad` component) titled "Allow ads on
  <site>?" with "A parent's PIN is needed." The right PIN adds the site and reloads the tab.
  The allowance is permanent until a parent removes it (builder's call; no one-hour option).
  A wrong PIN counts toward the same lockout as the other PIN pads (`PinGuard`). The menu item
  doesn't appear on `brisk://` pages, or when Shield is off; on a site already allowed it reads
  "Ads are allowed here" and opens Family settings.
- No change for children's view of pages beyond fewer ads.

```
⋯ menu                                  PIN pad
┌──────────────────────────────┐        ┌───────────────────────────┐
│ Family settings              │        │ Allow ads on              │
│ Add Brisk to the desktop     │  ───►  │ elpais.com?               │
│ Site not working?            │        │ A parent's PIN is needed. │
│   Allow ads here…            │        │   [ ● ● ● ○ ]             │
└──────────────────────────────┘        └───────────────────────────┘
```

### Settings storage

- `FamilyConfig` gains Shield's switch (default on) and the allowed-ads site list, both with
  `serde(default)` so existing family settings load unchanged and Shield starts on.
- Changes go through `FamilyChange` (e.g. `SetShield { on }`, `AllowAds { domain }`,
  `RemoveAds { domain }`) and the PIN-pad route through a top-bar-only message, mirroring
  `AllowDomain`.

## Testing

- **Matching** (pure, with a small fixed rule set and with the snapshot):
  - a third-party ad script, an ad path on the site itself and a tracker pixel are blocked;
  - an `@@` exception and a `$domain=` rule behave as written;
  - main-frame navigations are never blocked; `brisk:` URLs are never checked.
- **Ordering:** a family-blocked request still gets the family result (block page or cancel)
  with Shield on, off, or the site allowed; Shield never turns a family block into a continue.
- **Exceptions:** Shield off → nothing blocked or hidden; an allowed site → its requests pass
  while the same ad host on another site is blocked; `www.` and the bare domain are one site.
- **Cosmetic:** the selectors for a site include its site rules and exclude `#@#` exceptions;
  generic selectors are returned only for classes and ids present; `$generichide` turns them off.
- **Lists:** a short or unparsable download is rejected; the serialized cache is used when
  fresh and rebuilt when the lists or engine change; a corrupt cache falls back to building.
- **Settings:** old `family.json` without Shield fields loads with Shield on and no sites; the
  PIN route adds a site only with the right PIN and counts wrong PINs toward the lockout.
- **UI:** the menu item's three states; the PIN pad wording; the family section's switch,
  list, add and remove.
- **Performance:** the 50 µs average check with family + Shield (ignored release test); warm
  start and memory measured on an optimised bundle, recorded in the checklist.
- **Manual (owner):** elpais.com first (where the owner saw ads), then a handful of other news
  sites, a video host, an ad pop-up on click, and a site broken by Shield fixed with "Allow ads
  here".

## Order of work

1. The engine wrapper in brisk-core: build from lists, check a request, cosmetic selectors,
   serialized cache; tests with fixed rules.
2. Network blocking in the request check, with ordering and exceptions; settings fields and
   `FamilyChange`s.
3. Cosmetic hiding in pages.
4. Family page section, the menu item and PIN pad.
5. Weekly list updates, notices, README, checklist, performance measurements.

## Left to the builder

- The exact carrying mechanism for cosmetic selectors, within the two rules above.
- Whether engine checks happen on the IO thread directly or through a shared engine, and the
  engine's feature flags.
- Whether accepted list updates apply live or at the next start.
- The cache file names and format version key.
- Exact wording beyond what is quoted above.

## Decided by the owner (2026-12-23)

- Ad blocking right after the installer, before the language versions.
- Only a parent with the PIN can turn Shield off for a site.
- Approach A: Brave's engine inside the existing page check.
- The playback above (Family settings section, menu item with PIN pad, rules) "looks right".
- Include EasyList Spanish; the site where ads showed was elpais.com.
