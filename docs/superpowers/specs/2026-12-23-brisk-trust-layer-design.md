# Brisk Trust Layer: design

Date: 2026-12-23. Builds on Brisk Lite ([2026-12-22-brisk-lite-design.md](2026-12-22-brisk-lite-design.md), the "Lite spec"), whose code is on branch `2026-12-22-brisk-lite` (pull request #1). Everything in the Lite spec still holds unless this document says otherwise.

## Intent

Today Brisk protects by **blocking**: adult sites, and social, dating and chat-with-strangers sites by age group. The owner wants Brisk to also **curate**: point families, students and teachers toward good pages, and say plainly what a page is. No other browser does that at the browser level, and it is the reason to choose Brisk over Chrome with a filter.

The way to do it is **one shared rating system** (the Trust Layer) that every feature reads:

- **Brisk Lens:** a badge in the address bar that says what Brisk knows about the page you're on.
- **Brisk Search:** results from an outside search service, reordered by the ratings, with a switch that shows only rated sites and a "Why this result?" explanation on each one.
- **Positive Feed, Spaces and personal weights:** later phases, using the same ratings.

If each feature had its own idea of what is good, they would disagree: a search result marked good that shows a warning badge once opened. That would destroy trust, so all three read one lookup.

## What this document covers

| Phase | What | Detail here |
|---|---|---|
| 1 | Trust Layer (ratings list and lookup) + Brisk Lens | Full design |
| 2 | Brisk Search | Full design |
| 3 | Positive Feed (new-tab page) | Direction only |
| 4 | Spaces (Study, Family, News, Faith) | Direction only |
| 5 | Personal weights (on the computer, capped) | Direction only |

Phase 1 is planned from this document now. Phase 2 is planned from it once the owner decides how the Brave API key is held (see Open decision). Phases 3–5 each get their own short design, building on this one, before their plan.

## Goals

1. **One rating per site, the same everywhere.** A site's ratings come from one list and one lookup; Lens, Search, and later the Feed, show the same thing for the same site.
2. **Lens works with no network.** The badge comes from the list on the computer; opening a page never sends anything anywhere because of Lens.
3. **Search is opt-in and sends only the query.** When the user searches with Brisk Search, the outside services receive the search words and fixed settings, nothing about the user.
4. **Bias is visible.** Every reordering in Search can be explained in plain words ("Moved up: rated Educational"). The user can turn off the reordering and see the service's own order.
5. **Ratings never loosen the filter.** A rated site that the family filter blocks stays blocked; a rating can never unblock, allow or hide the block screen.

## Non-goals (for this spec)

- Crawling the web or building a search index of our own, including a local index of curated sites (a possible later step, not here).
- Reading other engines' result pages (scraping): it breaks their terms of service.
- Rating individual pages or videos. Ratings are per site (domain and its subdomains).
- Judging a page by its text with a classifier, on the computer or anywhere else. Possible later as a hint for unrated sites, never as a reason to show a site as rated.
- VPN, a paid tier, an AI assistant, ad blocking (Shield), Smart Tabs, Mindful mode: each is its own later design if the owner wants it.
- Accounts or sync.
- Filtering links inside pages.

## Anti-goals (failure even if it works)

- A rating unblocks something, or turns the filter off in any way.
- Lens or the ratings send the pages a user visits, or anything about them, to any server.
- Brisk Search sends anything beyond the query and fixed settings: no history, no IDs, no cookies, no location, no age group.
- A badge on a children's browser promises "safe". The badge reports ratings ("Educational", "Family-friendly"); it never says a page is safe.
- Hidden bias: a result reordered with no explanation, or a reordering the user can't switch off.
- A wrong green badge on a site that turns harmful. Curation is conservative, sites whose content varies are never shown as rated, and the list updates weekly.
- Search buries the result the user asked for: reordering is bounded (see Ranking).
- Brisk gets slower: the badge never delays a page, startup stays under 1 s.

## Constraints

- All Lite constraints (Windows 11 x64, CEF `=158.1.1`, sandbox on, no telemetry, strict CSP on internal pages, the 64 KB bridge limit, notices for shipped third-party code).
- **Network rule, replacing the Lite one for these features.** Brisk's own code may make only these requests:
  1. the blocklist download (as today);
  2. the ratings list download (Phase 1; sends nothing about the user, like the blocklist);
  3. when the user searches with Brisk Search: the query to the search services (Phase 2).
  Every request is HTTPS, carries no cookies and no identifier, and sends a fixed User-Agent, `Brisk/<version> (+https://github.com/jpviola/Brisk)`, the same for every user (Wikimedia's API policy asks for a project link). The blocklist download switches to this User-Agent too. Phase 3 will add feed downloads under the same rule, decided in its own design.
- No scraping: only documented APIs, used within their terms.
- The ratings list is Brisk's own work, licensed **CC BY 4.0** (owner's decision): others may reuse it with credit. Only sources under CC0, MIT, CC BY or similarly permissive terms may be merged into it; share-alike (CC BY-SA, GPL) and non-commercial sources may not. Each merged source is credited in the notices.

## Approaches considered

How to rate sites:

- **A. A shared list-based Trust Layer in `brisk-core`, read by every feature (chosen).** One curated list of rated sites, built into Brisk and updated weekly, and one lookup. Fast, works offline, consistent, easy to explain, and it extends the category lists the family filter already has.
- **B. A search re-ranker first, Lens later.** Gets Search sooner, but the ranking rules would live in Search and be copied for Lens and the Feed, and the copies would drift. Rejected for that reason.
- **C. Classify each page as it loads (meta tags, page text, a model).** Rates pages no list knows, but wrong labels on a children's browser are worse than no label, it costs time on every page, and it needs careful tuning. Rejected as the main source; kept as a possible later hint for unrated sites only.

Where Search results come from:

- **Brave Search API plus Wikipedia's API (chosen).** Documented, allowed, Brave has a strict safe-search setting. Brave needs an API key, which has a cost (see Risks).
- **Scraping DuckDuckGo, Google or Startpage results.** Rejected: against their terms, and they block it.
- **Running a SearXNG-style metasearch server.** Rejected: it works by scraping, the same terms problem, plus a server to run.
- **Our own crawler and index.** Rejected: years of work at web scale.

## Phase 1: the Trust Layer

### Tags

A rated site has one or more tags:

| Tag | Meaning | Kind |
|---|---|---|
| `educational` | Teaches: reference, courses, museums, science, libraries | Good |
| `positive` | Uplifting or constructive news and stories | Good |
| `family-friendly` | Fine for all ages, no ads aimed at children | Good |
| `faith:<tradition>` | A religious organisation or faith content. Traditions: `faith:christian`, `faith:catholic`, `faith:jewish`, `faith:muslim`, `faith:hindu`, `faith:buddhist`, `faith:sikh`, `faith:bahai`, `faith:shinto`, `faith:taoist`, `faith:confucian`, `faith:jain` | Neutral: boosted only if the user chooses that tradition |
| `ad-heavy` | Pages dominated by ads or pop-ups | Caution |
| `untrusted` | Known for scams, misinformation or malware | Caution |
| `mixed` | Content varies too much to rate (big video, blog or forum hosts) | Never shown as rated |

Rules:

- Any caution tag (`untrusted` or `ad-heavy`) wins over every good tag: the site shows as Caution. An `educational ad-heavy` site is Caution, and the popover names both ("Educational, but lots of ads").
- A site with only a faith tag shows as Rated, with neutral words ("Rated by Brisk · Faith: Christian"), never "good". Brisk-only keeps a faith-only site only when the user chose that tradition in Search settings.
- `mixed` cannot be combined with other tags, and the site shows as Not rated, with the words "Content varies on this site".
- Faith traditions are a fixed list in code, approved by the owner (2026-12-23): Christian, Catholic, Jewish, Muslim, Hindu, Buddhist, Sikh, Bahá'í, Shinto, Taoist, Confucian, Jain. A Catholic site carries both `faith:christian` and `faith:catholic`, so choosing Christian includes Catholic sites and choosing Catholic narrows to them. No tradition is boosted by default. Faith is never a "good" or "bad" rating.

### The list

- A plain text file, one site per line: a domain, then its tags. Lines starting with `#` are comments. The first line names the format: `# brisk-ratings 1`.

  ```
  # brisk-ratings 1
  khanacademy.org      educational family-friendly
  nasa.gov             educational
  youtube.com          mixed
  ```

- A domain covers its subdomains. The most specific listed domain wins (`kids.example.com` over `example.com`).
- **Built into Brisk** (compiled into `brisk.dll`, like the category lists), so deleting a file can't remove it.
- **Updated weekly** from a fixed HTTPS address that the owner controls: by default `https://raw.githubusercontent.com/jpviola/Brisk/main/data/ratings.txt` (the repository is public; the owner updates that file), with the blocklist updater's rules:
  - the download is refused if it doesn't start with the format line, has unknown tags on more than 1% of its lines, or has fewer than half as many sites as the built-in list;
  - an accepted download is saved in `%LOCALAPPDATA%\Brisk\ratings.txt` and used instead of the built-in list;
  - a missing or broken downloaded file means the built-in list is used.
- **Seed list (owner's decision):** the builder drafts it from open sources and well-known sites, recording each site's source in a comment, and the owner (or someone the owner trusts) reviews and approves it. Phase 1 ships with at least **300 approved sites** covering every tag; the target grows to 1,000 in later list updates. Faith starts with the major organisations of each tradition on the approved list. Unapproved drafts never ship.

### The lookup

In `brisk-core` (no CEF), one module `trust`:

- `Ratings::parse(text) -> Ratings`, with a count of skipped lines.
- `Ratings::lookup(host) -> Rating`: normalises the host the same way the family filter does (lowercase, punycode, no trailing dot), walks up the parent domains, returns the most specific entry.
- `Rating` is one of `Rated(tags)`, `Caution(tags)`, `Mixed`, `Unknown`, plus the list's date. IP addresses and non-web URLs are `Unknown`.
- Pure and fast: a hash lookup per parent domain, shared read-only across threads.

## Phase 1: Brisk Lens

### What the user sees

A small badge at the left of the address bar text, on `http` and `https` pages:

| State | Badge | Popover heading |
|---|---|---|
| Rated | Success green (`#2E7D5B`) check mark | "Rated by Brisk" and the tags in words ("Educational · Family-friendly") |
| Caution | Warning amber (`#B7791F`) mark | "Be careful on this site" and why ("Lots of ads", "Known for scams or false information") |
| Not rated | Muted grey (`#5A6676`) outline | "Not rated by Brisk yet", or "Content varies on this site" for `mixed` |

- Clicking the badge opens a small popover: the heading, one line on what the ratings mean, "Brisk's list, updated <date>", and a link **Suggest a change**. That link opens, in a new tab, a simple web form that needs no account (owner's decision; the owner supplies its address, e.g. a Google Form or Tally form), with the site's domain filled in where the form allows it. Nothing is sent unless the user submits the form. Until the owner supplies the address, the link is hidden.
- No badge on `brisk://` pages, `file://` pages, or while the address bar is being edited.
- Blocked sites never show a badge; they show the block screen as today.
- The badge appears when the page's address is committed, from the lookup; it never waits for the page to load and never delays it.
- Keyboard: the badge is a button reachable by Tab, with an accessible name ("Rated by Brisk: Educational, Family-friendly").

### How it fits the code today

- The top bar's tab model gains the active tab's rating, set by Rust when a main-frame navigation commits (where the tab's URL is already updated), and sent to the top bar with the tab state.
- The lookup runs in Rust; the top bar only shows what it receives.
- The family filter and the ratings stay separate code paths: the filter decides blocking first; ratings only describe.

## Phase 2: Brisk Search

### Turning it on

- Off by default; the address bar keeps searching DuckDuckGo with strict safe search, as today.
- The top bar's ⋯ menu gains **Search with: DuckDuckGo / Brisk Search**. The first time Brisk Search is chosen, a short note says what is sent: "Your search words go to Brave Search and Wikipedia. Nothing else about you is sent." with **Turn on** and **Cancel**.
- When it is on, typing a search in the address bar opens `brisk://search/?q=<words>`. Address bar suggestions stay local, as today.
- Changing the search engine is not a filter setting, so it needs no PIN. Brisk Search is never less strict than the DuckDuckGo default (see Safety).

### What is sent

- **Brave Search API** (web results): the query, `safesearch=strict`, a fixed result count, and the API key. No country, language, location, user ID or cookies.
- **Wikipedia REST API** (`en.wikipedia.org`, page search): the query and a result limit.
- Both requests are made by Rust, in the background, never by the page, with no cookies and the fixed User-Agent.
- Nothing about searches is stored except what the browser already keeps: the visit to `brisk://search/?q=...` goes into the local history like any page, so it can be suggested again. No search log, no sending of history.

### The results page (`brisk://search/`)

- An internal page in the brand's style: a search box with the query at the top, then:
  1. a **Wikipedia card** when Wikipedia has a matching article (title, first sentence, link), and
  2. the **web results**: title, domain, snippet, and the site's Lens badge.
- A **Brisk-only** switch at the top: when on, only Rated results are shown (Caution, Not rated and `mixed` are hidden), with a count ("12 results hidden"). Its position is remembered.
- A **Why this result?** button on each result opens a short explanation: Brave's original position, the ratings found, and each adjustment made ("Moved up 3 places: rated Educational").
- An **Original order** toggle shows Brave's order with no adjustments (badges stay).
- Clicking a result opens it in the same tab, as a normal web page (the family filter applies as on any page).
- When the search services can't be reached, the key is refused or the quota is used up, the page says "Brisk Search isn't available right now" and offers **Search with DuckDuckGo instead**, which runs the same query on DuckDuckGo's strict search.
- Results arrive through the page's own `brisk://search/api/...` route (the Lite API pattern), not over the bridge.

### Ranking

Bounded, so the bias reorders and never buries:

- Start from Brave's order.
- Remove every result the family filter would block for this computer's age group, and every result whose domain is `untrusted`.
- Each result gets an adjustment from its ratings:
  - each good tag: +1;
  - a faith tag of a tradition the user chose: +1;
  - `ad-heavy`: −2;
  - Not rated and `mixed`: 0.
- A result moves up or down by its adjustment times 2 places, capped at **5 places either way**. Ties keep Brave's order.
- With Brisk-only on, the same order with everything but Rated results hidden (faith-only sites kept only for the chosen traditions).

The numbers live in one place in `brisk-core` so Phases 4–5 can change the weights without touching the rule.

### Safety

- Brave's `safesearch=strict` on every request.
- Every result URL goes through the family filter (the same check as a navigation) before it is shown; blocked results are dropped silently.
- Result titles and snippets are shown as text, never as HTML.
- Wikipedia's result is shown only if its article title doesn't contain a blocked domain or a word from a small built-in list of adult terms (the builder writes the list and its test).

### Search settings

On the results page, a small **Search settings** section:

- Brisk-only on/off (also the switch at the top).
- **Faith sites to move up:** none (default), or one or more traditions from the approved list.
- **Turn off Brisk Search** (back to DuckDuckGo).

They are saved in `settings.json`, in a new `search` object: `{ "engine": "duckduckgo" | "brisk", "briskOnly": bool, "faith": [traditions] }`. Unknown values fall back to the defaults, as the current settings do.

## Phases 3–5: direction

- **Positive Feed (Phase 3).** A section of the new-tab page with recent articles from rated `positive` and `educational` sources, from the sources' own RSS or Atom feeds listed in Brisk. It's a download that sends nothing about the user, off by default, with no ads and no endless scroll (a fixed number of items). Its own design decides the sources, how often feeds are refreshed, and what children see.
- **Spaces (Phase 4).** Study, Family, News and Faith: presets that change the Search weights, the Feed's sources and the new-tab layout. Which Spaces each age group may use follows the age group (for example, a child's computer offers Study and Family). Switching is one click in the top bar.
- **Personal weights (Phase 5).** On the computer only. "More like this" and "Less like this" on results and Feed items adjust the user's weights within a fixed cap. One result slot per page is reserved for a site outside the user's usual tags, so the results don't narrow into a bubble. A page lists the weights in words, with a reset button.

## Architecture changes

- `brisk-core`: new `trust` module (tags, list parsing, lookup, update acceptance rule, ranking rule); `settings` gains `search`; `protocol` gains the tab's rating and the search page's messages; `pages` gains `Page::Search` with its API routes and allowed messages.
- `brisk`: the ratings list built in plus a downloaded copy, updated by the existing updater thread on the same weekly schedule; the rating sent with tab state; a search backend (Brave and Wikipedia clients on the API worker, with a timeout of a few seconds and a response size cap); `brisk://search/` allowed as a navigation the user starts from the address bar.
- `ui`: the Lens badge and popover in the top bar; a new `ui/search/` page; the ⋯ menu entry.
- Docs: README (Lens, Search, what is sent), the manual checklist, the notices (sources of the seed list).

## Testing

- **Rust core (TDD):**
  - list parsing (format line, comments, unknown tags, `mixed` alone, subdomains, most specific wins);
  - lookup normalisation (uppercase, punycode, trailing dot, IPs);
  - update acceptance (shrunk, broken, unknown tags);
  - the ranking rule (cap of 5 places, ties, untrusted removed, blocked removed, Brisk-only, original order);
  - settings fallback.
- **Search clients:** tests against recorded API responses saved as fixtures (no network in tests), including empty, malformed and over-size responses, and an assertion that each request contains only the allowed parameters.
- **Interface (Vitest):** badge states and accessible names, popover text, results page (Wikipedia card, badges, Brisk-only count, Why this result?, Original order, the unavailable state and its DuckDuckGo button), the turn-on note.
- **Manual checklist:**
  - badges on a rated, a caution, a `mixed`, an unknown and a blocked site;
  - startup still under 1 s;
  - Brisk Search with the network unplugged;
  - a search for a blocked site shows no result for it;
  - watching the outgoing request (a local proxy log) shows only the query and fixed settings.

## Order of work

1. Trust Layer core: tags, list format, lookup, built-in seed list (Phase 1).
2. List updates (weekly download, acceptance rule).
3. Lens in the top bar.
4. Search core: ranking rule and settings (Phase 2).
5. Brave and Wikipedia clients with recorded fixtures.
6. The results page, the ⋯ menu entry and the turn-on note.
7. Checklist, notices, README.

## Risks to check early

- **Brave Search API key, cost and terms.** The API needs a subscription key, and plans and prices change. Before Phase 2 is planned, check that the chosen plan's terms allow reordering and filtering results, showing badges on them, and showing them in a desktop app, and what attribution they require (see Open decision).
- **Curation effort.** 1,000 hand-checked sites is real work, and the list must be maintained. Check early how much open lists can seed it under compatible licences.
- **Mislabelled big sites.** Domain-level ratings fit poorly for hosts with everything on them; the `mixed` tag is the answer, and the seed list must apply it.
- **`brisk://search/` from the address bar.** Internal pages are opened today only through Brisk's own loads; the address-bar path for this one page must not let web pages navigate to it (Lite Review Focus 1 still applies).

## Left to the builder

- The badge and popover design within the brand rules, and the results page layout.
- The exact Brave and Wikipedia endpoints and response parsing, timeouts and size caps.
- How the rating reaches the top bar (a field on the tab or its own message).
- The seed list's sources and contents, within the rules above.
- The adult-terms list for the Wikipedia card.

## Calls I made that the owner hasn't confirmed

- The badge never says "safe": "Rated by Brisk" plus the tags (your notes said "Brisk Safe").
- Seven tags, including `mixed`; faith is neutral and boosted only for the traditions the user picks, none by default.
- Lens is list-only in Phases 1–2; page-text classification is out.
- The ratings list is built in and updated weekly from `data/ratings.txt` on the repository's `main` branch, with the blocklist's acceptance rules.
- Any caution tag makes a site Caution, even with good tags; a faith-only site shows as Rated with neutral words, and Brisk-only keeps it only for the chosen traditions.
- The User-Agent names the project (`Brisk/<version> (+https://github.com/jpviola/Brisk)`), the same for everyone; the blocklist download uses it too.
- Search sends no country or language, so results may be less local.
- Wikipedia in English only, matching Brisk's English interface.
- Reordering moves a result at most 5 places; `untrusted` results are removed rather than moved down.
- Switching to Brisk Search needs no PIN.
- Search visits go into the local history like other pages.

## Decided by the owner (2026-12-23)

- The ratings list is licensed CC BY 4.0.
- The builder drafts the seed list; the owner approves it; Phase 1 ships with at least 300 approved sites, growing toward 1,000.
- "Suggest a change" goes to a no-account web form the owner sets up; hidden until its address is supplied.
- Search may send only the query (and fixed settings) to the search services (2026-12-22).
- Faith traditions: Christian, Catholic, Jewish, Muslim, Hindu, Buddhist, Sikh, Bahá'í, Shinto, Taoist, Confucian, Jain (Catholic sites also carry `faith:christian`).

## Open decision (before Phase 2 is planned)

**How the Brave Search API key is held.** The options considered:

- built into Brisk: simplest, but the key can be copied out and its quota used up by others;
- each user adds their own key: no cost to the owner, but few families would do it;
- an owner-run relay server holding the key: protects the key and allows limits, but it's a server to build and run, and the query would also go to that server, which changes the network rule above.

The same decision covers which Brave plan is used and whether its terms allow what Phase 2 does with results (reordering, filtering, badges, display in a desktop app, attribution). Phase 1 doesn't depend on it.
