# Brisk Trust Layer, Phase 1 (ratings + Lens) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One shared ratings list and lookup in `brisk-core`, built into Brisk and updated weekly, and the Lens badge in the address bar that shows a page's rating with no network.

**Architecture:** A new pure module `brisk_core::trust` (tags, list parsing, lookup, update acceptance, the `Lens` value sent to the top bar). The `brisk` crate embeds `data/ratings.txt`, prefers an accepted downloaded copy, refreshes it from the family updater thread, and sets each tab's `lens` when its main-frame address changes. The top bar shows a badge button and a popover from that value.

**Tech Stack:** Rust stable, `cef` `=158.1.1`, `url`, `serde`, `ureq` 3; TypeScript + Vite 7 + Vitest 4 (jsdom).

**Spec:** [docs/superpowers/specs/2026-12-23-brisk-trust-layer-design.md](../specs/2026-12-23-brisk-trust-layer-design.md) (Phase 1 sections, "Decided by the owner"). Builds on the Lite code: create branch `2026-12-23-trust-layer-phase1` from `2026-12-22-brisk-lite` (pull request #1 is still open; never commit to `main`).

## Global Constraints

- Everything in the Lite plan's Global Constraints still holds (Windows 11 x64, `cef = "=158.1.1"`, build output in `C:/brisk-build/target`, sandbox on, no telemetry, strict CSP on internal pages, the 64 KB bridge limit, commit trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`).
- Network: this plan adds exactly one request, the ratings download from `https://raw.githubusercontent.com/jpviola/Brisk/main/data/ratings.txt`. HTTPS, no cookies, no identifier, User-Agent `Brisk/<version> (+https://github.com/jpviola/Brisk)`; the blocklist download switches to the same User-Agent. Lens itself never makes a request.
- **Ratings never loosen the filter.** No code in this plan reads ratings when deciding to block or allow.
- The badge never says "safe". Words for tags: `educational` "Educational", `positive` "Positive", `family-friendly` "Family-friendly", `faith:<t>` "Faith: <T>", `ad-heavy` "Lots of ads", `untrusted` "Known for scams or false information".
- Badge colours: Rated Success `#2E7D5B`, Caution Warning `#B7791F`, Not rated Muted `#5A6676`.
- The list is CC BY 4.0, hand-picked, and ships only after the owner approves it (`# status: approved YYYY-MM-DD`).
- Line endings: `crates/brisk*` sources are CRLF except `crates/brisk-core/src/tabs.rs` (LF); `ui/` files are LF except `shared/protocol.ts`, `topbar/main.ts`, `topbar/style.css`, `vite.config.ts` (CRLF). Keep each file's style.
- Commands: Rust tests from bash with `export CEF_PATH="$USERPROFILE/.local/share/cef"`; clippy from PowerShell after `. .\scripts\dev-env.ps1`; UI with `cd ui && npm test && npm run build`.

## Review Focus

1. **The same site written differently** (`KhanAcademy.org`, `khanacademy.org.`, `www.khanacademy.org`, `https://user:pw@khanacademy.org:8443/x`, an IDN in Unicode vs punycode): the same rating every time. Tests in Tasks 1 and 2.
2. **A bad download** (an HTML error page, a truncated file, a list with half its lines garbled, a 50 MB response, a 404): rejected; the built-in or previously accepted list stays in use. Tests in Tasks 2 and 4.
3. **A deleted, emptied or edited `ratings.txt` in the data folder:** the built-in list is used when the file fails the acceptance rule. Test in Task 4.
4. **Pages that must show no badge** (`brisk://blocked/...` for a rated domain, `brisk://newtab/`, `file:///`, `about:blank`, a `data:` URL, a PDF tab's URL is still a web URL and keeps its badge): state `none`. Tests in Tasks 2 and 5.
5. **Tag combinations in the popover** (`educational ad-heavy`, faith only, `mixed`, `untrusted` with good tags): the wording rules of the spec, and no label containing "safe". Tests in Task 5.

---

## File Structure

```
data/ratings.txt                       the list (built in and downloaded); CC BY 4.0
crates/brisk-core/src/trust/mod.rs     re-exports
crates/brisk-core/src/trust/tags.rs    Tag, Tradition
crates/brisk-core/src/trust/list.rs    Ratings, Rating, parsing, lookup
crates/brisk-core/src/trust/update.rs  accept_download
crates/brisk-core/src/trust/lens.rs    Lens, LensState, lens_for_url
crates/brisk-core/src/tabs.rs          Tab.lens
crates/brisk-core/src/protocol.rs      UiMessage::SuggestRating
crates/brisk/src/net.rs                USER_AGENT, agent()
crates/brisk/src/trust_runtime.rs      built-in list, loading, updates, suggest URL
ui/topbar/lens.ts                      badge + popover
```

---

### Task 1: Tags, list parsing and lookup

**Files:**
- Create: `crates/brisk-core/src/trust/mod.rs`, `trust/tags.rs`, `trust/list.rs`
- Modify: `crates/brisk-core/src/lib.rs` (`pub mod trust;`)
- Test: unit tests in `tags.rs` and `list.rs`

**Interfaces:**
- Consumes: `brisk_core::family::matcher::normalize_domain(&str) -> Option<String>`.
- Produces:
  - `pub enum Tradition { Catholic, Christian, Jewish, Muslim, Hindu, Buddhist, Sikh, Bahai, Shinto, Taoist, Confucian, Jain }` with `pub const TRADITIONS: [Tradition; 12]` in that order, `fn as_str(&self) -> &'static str` (`"catholic"`, `"christian"`, `"jewish"`, `"muslim"`, `"hindu"`, `"buddhist"`, `"sikh"`, `"bahai"`, `"shinto"`, `"taoist"`, `"confucian"`, `"jain"`), `fn label(&self) -> &'static str` (`"Catholic"`, `"Christian"`, `"Jewish"`, `"Muslim"`, `"Hindu"`, `"Buddhist"`, `"Sikh"`, `"Bahá'í"`, `"Shinto"`, `"Taoist"`, `"Confucian"`, `"Jain"`).
  - `pub enum Tag { Educational, Positive, FamilyFriendly, Faith(Tradition), AdHeavy, Untrusted, Mixed }` with `Tag::parse(&str) -> Option<Tag>`, `fn as_str(&self) -> String` (`"educational"`, `"positive"`, `"family-friendly"`, `"faith:christian"`, `"ad-heavy"`, `"untrusted"`, `"mixed"`), `fn is_caution(&self) -> bool` (AdHeavy, Untrusted); serde serializes a `Tag` as its `as_str()` string.
  - `pub const FORMAT_LINE: &str = "# brisk-ratings 1";`
  - `pub enum Rating { Rated(Vec<Tag>), Caution(Vec<Tag>), Mixed, Unknown }` (`Debug, Clone, PartialEq`).
  - `pub struct Ratings { pub updated: Option<String>, pub status: ListStatus, pub skipped: usize, pub lines: usize, /* private map */ }`; `pub enum ListStatus { Draft, Approved(String), Unmarked }`.
  - `Ratings::parse(text: &str) -> Result<Ratings, ListError>`; `pub enum ListError { NoFormatLine }`; `fn len(&self) -> usize`; `fn lookup(&self, host: &str) -> Rating`.

- [ ] **Step 1: Write the failing tests**

```rust
// tags.rs
#[test]
fn tags_round_trip() {
    for s in ["educational", "positive", "family-friendly", "faith:christian", "faith:catholic", "faith:bahai", "faith:shinto", "faith:taoist", "faith:confucian", "faith:jain", "ad-heavy", "untrusted", "mixed"] {
        assert_eq!(Tag::parse(s).unwrap().as_str(), s);
    }
    assert_eq!(Tag::parse("faith:pastafarian"), None);
    assert_eq!(Tag::parse("faith"), None);
    assert_eq!(Tag::parse("Educational"), None, "tags are lowercase");
    assert_eq!(serde_json::to_string(&Tag::Faith(Tradition::Jewish)).unwrap(), "\"faith:jewish\"");
}

// list.rs
const LIST: &str = "# brisk-ratings 1\n# updated 2026-12-23\n# status: draft\n\
khanacademy.org educational family-friendly\nnasa.gov educational\nkids.example.com family-friendly\n\
example.com ad-heavy\nyoutube.com mixed\nscam.test untrusted educational\nchurch.test faith:christian\n";

#[test]
fn needs_the_format_line_first() {
    assert_eq!(Ratings::parse("nasa.gov educational\n").unwrap_err(), ListError::NoFormatLine);
    assert_eq!(Ratings::parse("# brisk-ratings 2\nnasa.gov educational\n").unwrap_err(), ListError::NoFormatLine);
}

#[test]
fn reads_header_lines() {
    let r = Ratings::parse(LIST).unwrap();
    assert_eq!(r.updated.as_deref(), Some("2026-12-23"));
    assert_eq!(r.status, ListStatus::Draft);
    assert_eq!(r.len(), 7);
    assert_eq!(Ratings::parse("# brisk-ratings 1\n# status: approved 2027-01-05\n").unwrap().status, ListStatus::Approved("2027-01-05".into()));
}

#[test]
fn ratings_by_kind() {
    let r = Ratings::parse(LIST).unwrap();
    assert_eq!(r.lookup("khanacademy.org"), Rating::Rated(vec![Tag::Educational, Tag::FamilyFriendly]));
    assert_eq!(r.lookup("example.com"), Rating::Caution(vec![Tag::AdHeavy]));
    assert_eq!(r.lookup("scam.test"), Rating::Caution(vec![Tag::Untrusted, Tag::Educational]), "untrusted wins");
    assert_eq!(r.lookup("youtube.com"), Rating::Mixed);
    assert_eq!(r.lookup("church.test"), Rating::Rated(vec![Tag::Faith(Tradition::Christian)]));
    assert_eq!(r.lookup("unlisted.org"), Rating::Unknown);
}

#[test]
fn subdomains_and_most_specific_wins() {
    let r = Ratings::parse(LIST).unwrap();
    assert_eq!(r.lookup("www.nasa.gov"), Rating::Rated(vec![Tag::Educational]));
    assert_eq!(r.lookup("a.b.nasa.gov"), Rating::Rated(vec![Tag::Educational]));
    assert_eq!(r.lookup("kids.example.com"), Rating::Rated(vec![Tag::FamilyFriendly]));
    assert_eq!(r.lookup("shop.example.com"), Rating::Caution(vec![Tag::AdHeavy]));
    assert_eq!(r.lookup("gov"), Rating::Unknown);
}

#[test]
fn lookup_normalises_the_host() {
    let r = Ratings::parse(LIST).unwrap();
    for host in ["KhanAcademy.org", "khanacademy.org.", "WWW.KHANACADEMY.ORG"] {
        assert!(matches!(r.lookup(host), Rating::Rated(_)), "{host}");
    }
    let idn = Ratings::parse("# brisk-ratings 1\nmünchen.de educational\n").unwrap();
    assert!(matches!(idn.lookup("xn--mnchen-3ya.de"), Rating::Rated(_)));
    assert!(matches!(idn.lookup("münchen.de"), Rating::Rated(_)));
    assert_eq!(r.lookup("192.168.1.1"), Rating::Unknown);
}

#[test]
fn bad_lines_are_skipped_and_counted() {
    let text = "# brisk-ratings 1\nnasa.gov educational\nbad..domain educational\nok.org unknown-tag\n\
both.org mixed educational\nnotags.org\nnasa.gov positive\n";
    let r = Ratings::parse(text).unwrap();
    assert_eq!(r.skipped, 4);
    assert_eq!(r.lines, 6, "non-comment, non-blank lines");
    assert_eq!(r.lookup("nasa.gov"), Rating::Rated(vec![Tag::Positive]), "a later line replaces an earlier one");
    assert_eq!(r.lookup("both.org"), Rating::Unknown);
}
```

- [ ] **Step 2: Run the tests to see them fail**

Run: `export CEF_PATH="$USERPROFILE/.local/share/cef"; cargo test -p brisk-core trust`
Expected: compile errors (module `trust` doesn't exist).

- [ ] **Step 3: Implement `tags.rs` and `list.rs`**

Header lines are `#` comments: `# updated <date>` and `# status: draft` / `# status: approved <date>` set `updated` / `status`; other comments are ignored. The format line must be the first non-blank line. Entries: domain then tags, split on whitespace; the domain goes through `normalize_domain`; a line with no tags, an invalid domain, an unknown tag, or `mixed` with another tag is skipped and counted. `lookup` normalises the host the same way and walks it and its parents with at least two labels (as `DomainSet::contains_host` does); the first hit wins. An entry whose tags contain a caution tag is `Caution(tags)`; `[Mixed]` is `Mixed`; otherwise `Rated(tags)`; tags keep the file's order.

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test -p brisk-core trust`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/brisk-core/src/trust crates/brisk-core/src/lib.rs
git commit -m "Add the ratings list and lookup"
```

### Task 2: Update acceptance, the Lens value and the tab field

**Files:**
- Create: `crates/brisk-core/src/trust/update.rs`, `crates/brisk-core/src/trust/lens.rs`
- Modify: `crates/brisk-core/src/tabs.rs` (`Tab.lens`), `crates/brisk-core/src/protocol.rs` (`UiMessage::SuggestRating`, test), `ui/shared/protocol.ts`, `ui/tests/helpers.ts`

**Interfaces:**
- Consumes: Task 1's `Ratings`, `Rating`, `Tag`.
- Produces:
  - `pub fn accept_download(text: &str, built_in_len: usize) -> Result<Ratings, Rejected>`; `pub enum Rejected { NoFormatLine, TooManyBadLines { skipped: usize, lines: usize }, TooSmall { got: usize, need: usize } }`.
  - `#[serde(rename_all = "camelCase")] pub enum LensState { None, Rated, Caution, Mixed, Unknown }`, `Default` = `None`.
  - `#[serde(rename_all = "camelCase")] pub struct Lens { pub state: LensState, pub tags: Vec<Tag>, pub list_date: Option<String>, pub can_suggest: bool }`, deriving `Debug, Clone, PartialEq, Default, Serialize, Deserialize` (`LensState` and `Tag` derive `Debug, Clone, Copy`/`Clone, PartialEq, Eq`).
  - `pub fn lens_for_url(ratings: &Ratings, url: &str, can_suggest: bool) -> Lens`.
  - `Tab { …, pub lens: Lens }` (serde default), sent with every `RustMessage::State`.
  - `UiMessage::SuggestRating { domain: String }` (JSON `{"type":"suggestRating","domain":"…"}`), allowed from the top bar only.
  - TS: `export interface Lens { state: "none" | "rated" | "caution" | "mixed" | "unknown"; tags: string[]; listDate: string | null; canSuggest: boolean }`; `Tab.lens: Lens`; the `suggestRating` message.

- [ ] **Step 1: Write the failing tests**

```rust
// update.rs
fn list(n: usize, bad: usize) -> String {
    let mut s = String::from("# brisk-ratings 1\n");
    for i in 0..n { s += &format!("site{i}.org educational\n"); }
    for i in 0..bad { s += &format!("bad{i}.org nonsense\n"); }
    s
}

#[test]
fn accepts_a_good_list() {
    assert_eq!(accept_download(&list(400, 0), 600).unwrap().len(), 400);
    assert_eq!(accept_download(&list(1000, 10), 600).unwrap().len(), 1000, "1% bad lines is allowed");
}

#[test]
fn rejects_bad_downloads() {
    assert_eq!(accept_download("<html><body>404</body></html>", 300).unwrap_err(), Rejected::NoFormatLine);
    assert_eq!(accept_download(&list(1000, 11), 300).unwrap_err(), Rejected::TooManyBadLines { skipped: 11, lines: 1011 });
    assert_eq!(accept_download(&list(149, 0), 300).unwrap_err(), Rejected::TooSmall { got: 149, need: 150 });
    assert!(accept_download("", 300).is_err());
}

// lens.rs
fn ratings() -> Ratings {
    Ratings::parse("# brisk-ratings 1\n# updated 2026-12-23\nnasa.gov educational\nexample.com educational ad-heavy\nyoutube.com mixed\n").unwrap()
}

#[test]
fn lens_states_for_web_pages() {
    let r = ratings();
    let l = lens_for_url(&r, "https://www.nasa.gov/missions", true);
    assert_eq!((l.state, l.tags.clone(), l.list_date.as_deref(), l.can_suggest), (LensState::Rated, vec![Tag::Educational], Some("2026-12-23"), true));
    let c = lens_for_url(&r, "http://example.com/", false);
    assert_eq!((c.state, c.tags), (LensState::Caution, vec![Tag::Educational, Tag::AdHeavy]));
    assert_eq!(lens_for_url(&r, "https://youtube.com/watch?v=1", false).state, LensState::Mixed);
    assert_eq!(lens_for_url(&r, "https://other.org/", false).state, LensState::Unknown);
    assert_eq!(lens_for_url(&r, "https://user:pw@NASA.gov:8443/x", false).state, LensState::Rated);
    assert_eq!(lens_for_url(&r, "http://93.184.216.34/", false).state, LensState::Unknown);
}

#[test]
fn no_lens_off_the_web() {
    let r = ratings();
    for url in ["brisk://blocked/?domain=nasa.gov&reason=parent", "brisk://newtab/", "file:///C:/a.pdf", "about:blank", "data:text/html,hi", "", "not a url"] {
        let l = lens_for_url(&r, url, true);
        assert_eq!(l, Lens::default(), "{url}");
    }
}

#[test]
fn lens_json_shape() {
    let l = lens_for_url(&ratings(), "https://nasa.gov/", true);
    assert_eq!(serde_json::to_value(&l).unwrap(), serde_json::json!({"state":"rated","tags":["educational"],"listDate":"2026-12-23","canSuggest":true}));
}
```

Add to `tabs.rs` tests: `lens_defaults_to_none_and_serializes` (a new tab's `lens == Lens::default()`; its JSON has `"lens":{"state":"none","tags":[],"listDate":null,"canSuggest":false}`). Add to `protocol.rs` tests: `parse_suggest_rating` (`{"type":"suggestRating","domain":"nasa.gov"}` parses). Add to `pages.rs` tests: `suggest_rating_only_from_topbar` (allowed for `Page::TopBar`, refused for `Page::Panel`, `Page::NewTab`, `Page::Pdf`).

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test -p brisk-core`
Expected: compile errors (`accept_download`, `lens_for_url`, `Tab.lens`, `SuggestRating` missing).

- [ ] **Step 3: Implement**

`accept_download`: `Ratings::parse` (a missing format line is `NoFormatLine`), then refuse when `skipped * 100 > lines` (more than 1%), then when `len() < built_in_len.div_ceil(2)`. `lens_for_url`: parse with `url::Url`; only `http`/`https` with a host go further; a domain host is looked up, an IP host is `Unknown`; `list_date` is `ratings.updated`; `can_suggest` is copied only when the state isn't `None`. `SuggestRating` stays out of every page's list but the top bar's (the top bar already allows everything not excluded; add it to the "only the top bar" guard alongside `OpenFamily`). Update the TS types and `tests/helpers.ts` (`lens: { state: "none", tags: [], listDate: null, canSuggest: false }`).

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test -p brisk-core && cd ui && npm test`
Expected: all pass (TS still compiles: `npm run build`).

- [ ] **Step 5: Commit**

```bash
git add crates/brisk-core ui/shared/protocol.ts ui/tests/helpers.ts
git commit -m "Add the ratings update rule and the Lens value on each tab"
```

### Task 3: The seed list

**Files:**
- Create: `data/ratings.txt`
- Modify: `scripts/bundle.ps1` (refuse a draft list), `crates/brisk-core/src/trust/list.rs` (a test that reads the real file)

**Interfaces:**
- Consumes: Task 1's `Ratings::parse`, `ListStatus`.
- Produces: `data/ratings.txt`, the file both built in (Task 4) and served for downloads.

- [ ] **Step 1: Write the failing test**

```rust
#[test]
fn the_shipped_list_is_well_formed() {
    let text = include_str!("../../../../data/ratings.txt");
    let r = Ratings::parse(text).unwrap();
    assert_eq!(r.skipped, 0, "no bad lines");
    assert!(r.len() >= 300, "at least 300 sites");
    assert!(r.updated.is_some());
    assert!(text.contains("CC BY 4.0"));
    for tag in ["educational", "positive", "family-friendly", "ad-heavy", "untrusted", "mixed"] {
        assert!(text.lines().any(|l| !l.starts_with('#') && l.split_whitespace().skip(1).any(|t| t == tag)), "{tag} used");
    }
    for t in TRADITIONS {
        assert!(text.contains(&format!("faith:{}", t.as_str())), "{} has sites", t.label());
    }
    for l in text.lines().filter(|l| !l.starts_with('#') && l.contains("faith:catholic")) {
        assert!(l.split_whitespace().any(|t| t == "faith:christian"), "catholic also christian: {l}");
    }
    for host in ["youtube.com", "reddit.com", "medium.com", "tumblr.com", "x.com", "facebook.com", "wordpress.com", "blogspot.com"] {
        assert_eq!(r.lookup(host), Rating::Mixed, "{host} is mixed");
    }
}
```

- [ ] **Step 2: Run it to see it fail**

Run: `cargo test -p brisk-core the_shipped_list`
Expected: compile error (file missing).

- [ ] **Step 3: Write `data/ratings.txt`**

LF line endings, UTF-8. Header, in this order:

```
# brisk-ratings 1
# updated <today>
# status: draft
# Brisk ratings list. License: CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/), Brisk.
# One site per line: domain, then tags. Tags: educational positive family-friendly
# faith:<christian|catholic|jewish|muslim|hindu|buddhist|sikh|bahai|shinto|taoist|confucian|jain> ad-heavy untrusted mixed
```

Then sections with a `# source: ...` comment each. Every site is hand-picked (`# source: hand-picked by Brisk`); no outside list is merged in this plan. At least 300 sites: encyclopedias, museums, libraries, space and science agencies, course sites, children's educational publishers, constructive-news outlets, major faith organisations (at least three per tradition; every `faith:catholic` line also carries `faith:christian`), the big hosts above as `mixed`, and well-known ad-heavy or scam domains. Conservative: when unsure, leave a site out. Never rate a domain that the shipped category lists or blocklist snapshot contain.

- [ ] **Step 4: Add the release gate to `scripts/bundle.ps1`**

Before `npm ci`: if `data/ratings.txt` contains a line `# status: draft`, stop with `data/ratings.txt is a draft: the owner must review it and change the line to "# status: approved YYYY-MM-DD" before a release bundle.` and exit 1. Debug bundles are unaffected.

- [ ] **Step 5: Verify**

Run: `cargo test -p brisk-core the_shipped_list` → PASS.
Run (PowerShell): `pwsh -NoProfile -File scripts/bundle.ps1` → Expected: exits 1 at once with the draft message, before any build.

- [ ] **Step 6: Commit**

```bash
git add data/ratings.txt scripts/bundle.ps1 crates/brisk-core/src/trust/list.rs
git commit -m "Add the draft seed ratings list and the release gate"
```

### Task 4: Ratings at runtime: built in, downloaded, on each tab

**Files:**
- Create: `crates/brisk/src/net.rs`, `crates/brisk/src/trust_runtime.rs`
- Modify: `crates/brisk/src/lib.rs` (modules), `crates/brisk/src/family_runtime.rs` (`download_list` uses `net::agent`; the updater loop calls `trust_runtime::update_if_due`; `start` calls `trust_runtime::start`), `crates/brisk/src/handlers/display.rs` (set `t.lens`), `crates/brisk/src/controller.rs` (`SuggestRating`)

**Interfaces:**
- Consumes: Task 2's `accept_download`, `lens_for_url`, `Lens`; Task 3's `data/ratings.txt`; `brisk_core::family::blocklist::update_due(Option<u64>, u64) -> bool`; `family_runtime::write_atomic`.
- Produces:
  - `net::USER_AGENT: &str = concat!("Brisk/", env!("CARGO_PKG_VERSION"), " (+https://github.com/jpviola/Brisk)")`; `net::agent(timeout: Duration) -> ureq::Agent` (sets that User-Agent).
  - `trust_runtime::RATINGS_URL = "https://raw.githubusercontent.com/jpviola/Brisk/main/data/ratings.txt"`, `DOWNLOAD_CAP = 5 MiB`, `BUILT_IN = include_str!("../../../data/ratings.txt")`.
  - `pub const SUGGEST_URL_TEMPLATE: &str = "";` (the owner's form address with `{domain}`; empty hides the link).
  - `pub fn load_from(data_dir: &Path, built_in: &str) -> Ratings`; `pub fn start(data_dir: &Path)` (loads into a process-wide `RwLock<Arc<Ratings>>`); `pub fn current() -> Arc<Ratings>`; `pub fn lens_for(url: &str) -> Lens`; `pub fn update_if_due(data_dir: &Path, now_ms: u64)`; `pub fn suggest_url(domain: &str) -> Option<String>`.

- [ ] **Step 1: Write the failing tests** (in `trust_runtime.rs` and `net.rs`)

```rust
const BUILT: &str = "# brisk-ratings 1\na.org educational\nb.org educational\nc.org educational\nd.org educational\n";

#[test]
fn built_in_list_without_a_download() {
    let dir = temp_dir("rt-none");
    assert_eq!(load_from(&dir, BUILT).len(), 4);
}

#[test]
fn an_accepted_download_replaces_the_built_in_list() {
    let dir = temp_dir("rt-ok");
    std::fs::write(dir.join("ratings.txt"), "# brisk-ratings 1\na.org positive\nb.org positive\nc.org positive\n").unwrap();
    let r = load_from(&dir, BUILT);
    assert_eq!(r.lookup("a.org"), Rating::Rated(vec![Tag::Positive]));
}

#[test]
fn a_bad_file_in_the_data_folder_is_ignored() {
    let dir = temp_dir("rt-bad");
    for bad in ["", "<html>error</html>", "# brisk-ratings 1\na.org positive\n"] {
        std::fs::write(dir.join("ratings.txt"), bad).unwrap();
        assert_eq!(load_from(&dir, BUILT).lookup("b.org"), Rating::Rated(vec![Tag::Educational]), "{bad:?}");
    }
}

#[test]
fn the_built_in_list_parses() {
    assert!(Ratings::parse(BUILT_IN).unwrap().len() >= 300);
}

#[test]
fn suggest_url_needs_a_template_and_a_domain() {
    assert_eq!(suggest_url_with("", "nasa.gov"), None);
    assert_eq!(suggest_url_with("https://form.test/?d={domain}", "nasa.gov").as_deref(), Some("https://form.test/?d=nasa.gov"));
    assert_eq!(suggest_url_with("https://form.test/?d={domain}", "javascript:alert(1)"), None);
    assert_eq!(suggest_url_with("https://form.test/?d={domain}", "NASA.gov.").as_deref(), Some("https://form.test/?d=nasa.gov"));
}

// net.rs
#[test]
fn user_agent_names_the_project_only() {
    assert!(USER_AGENT.starts_with("Brisk/"));
    assert!(USER_AGENT.ends_with(" (+https://github.com/jpviola/Brisk)"));
}
```

`suggest_url(domain)` is `suggest_url_with(SUGGEST_URL_TEMPLATE, domain)`; `temp_dir` follows `family_runtime`'s test helper.

- [ ] **Step 2: Run the tests to see them fail**

Run: `cargo test -p brisk trust_runtime net`
Expected: compile errors.

- [ ] **Step 3: Implement**

- `load_from`: parse `built_in` first; read `data_dir/ratings.txt`; if it passes `accept_download(text, built_in_ratings.len())` (the built-in list's number of sites, not its text length) use it, else use the built-in list (log which). `update_if_due` compares against the same built-in count. `start` logs `ratings: N sites (built-in|downloaded), loaded in M ms`.
- `update_if_due`: due when `ratings.txt` is missing or its modified time is 7+ days old (`update_due`); download `RATINGS_URL` with `net::agent(30 s)` and a 5 MiB body cap; on acceptance `write_atomic` it and swap `current()`; log the result either way. Called from the family updater loop after the blocklist step, so it shares the every-6-hours check.
- `download_list` switches to `net::agent(DOWNLOAD_TIMEOUT)`.
- `display.rs` `on_address_change` (main frame): `t.lens = trust_runtime::lens_for(&url)`, where `lens_for` passes `can_suggest = !SUGGEST_URL_TEMPLATE.is_empty()`.
- `controller.rs`: `UiMessage::SuggestRating { domain }` → `if let Some(url) = trust_runtime::suggest_url(&domain) { self.new_tab(Some(&url)) }`; refused while setup is pending (the same gate as other top-bar actions).

- [ ] **Step 4: Run the tests to see them pass**

Run: `cargo test --workspace -q`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/brisk
git commit -m "Load, update and apply the ratings list at runtime"
```

### Task 5: The Lens badge in the top bar

**Files:**
- Create: `ui/topbar/lens.ts`, `ui/tests/lens.test.ts`
- Modify: `ui/topbar/index.html` (a `<button id="lens">` before `#address` inside `#omnibox`, and a `<div id="lenspop" role="dialog" hidden>`), `ui/topbar/main.ts`, `ui/topbar/style.css`

**Interfaces:**
- Consumes: Task 2's TS `Lens`, `Tab.lens`, `suggestRating`.
- Produces:
  - `export function tagWords(tag: string): string`.
  - `export function lensText(lens: Lens): { name: string; heading: string; detail: string } | null` (null for `none`).
  - `export function setupLens(button: HTMLButtonElement, pop: HTMLElement, send: (m: UiMessage) => void, onToggle: () => void): { show(lens: Lens | undefined, url: string, editing: boolean): void }`.

Exact copy:

| State | `name` (accessible name) | `heading` | `detail` |
|---|---|---|---|
| rated | `Rated by Brisk: <words joined ", ">` | `Rated by Brisk` | `<words joined " · ">` |
| caution, good tags present | `Be careful on this site: <caution words>` | `Be careful on this site` | `<good words joined ", ">, but <caution words lowercased-first, joined " and ">` |
| caution, only caution tags | same | same | `<caution words joined " and ">` |
| mixed | `Content varies on this site` | `Content varies on this site` | `Brisk doesn't rate sites where pages differ this much.` |
| unknown | `Not rated by Brisk yet` | `Not rated by Brisk yet` | `That doesn't mean it's good or bad.` |

Below the detail: `Ratings describe the site, not every page on it.` and `Brisk's list, updated <listDate>` (omitted when null). A **Suggest a change** button when `canSuggest`, sending `{ type: "suggestRating", domain: <url's hostname> }`.

- [ ] **Step 1: Write the failing tests** (`lens.test.ts`)

```ts
const lens = (o: Partial<Lens>): Lens => ({ state: "none", tags: [], listDate: null, canSuggest: false, ...o });

test("tag words", () => {
  expect(tagWords("educational")).toBe("Educational");
  expect(tagWords("family-friendly")).toBe("Family-friendly");
  expect(tagWords("faith:christian")).toBe("Faith: Christian");
  expect(tagWords("faith:bahai")).toBe("Faith: Bahá'í");
  expect(tagWords("ad-heavy")).toBe("Lots of ads");
  expect(tagWords("untrusted")).toBe("Known for scams or false information");
});

test("rated, caution, mixed, unknown and none", () => {
  expect(lensText(lens({ state: "rated", tags: ["educational", "family-friendly"] }))).toEqual({
    name: "Rated by Brisk: Educational, Family-friendly", heading: "Rated by Brisk", detail: "Educational · Family-friendly" });
  expect(lensText(lens({ state: "caution", tags: ["educational", "ad-heavy"] }))!.detail).toBe("Educational, but lots of ads");
  expect(lensText(lens({ state: "caution", tags: ["untrusted"] }))!.detail).toBe("Known for scams or false information");
  expect(lensText(lens({ state: "rated", tags: ["faith:jewish"] }))!.detail).toBe("Faith: Jewish");
  expect(lensText(lens({ state: "mixed" }))!.heading).toBe("Content varies on this site");
  expect(lensText(lens({ state: "unknown" }))!.heading).toBe("Not rated by Brisk yet");
  expect(lensText(lens({ state: "none" }))).toBeNull();
});

test("no wording ever says safe", () => {
  const all = [["educational"], ["positive"], ["family-friendly"], ["faith:muslim"], ["ad-heavy"], ["untrusted", "educational"]];
  for (const state of ["rated", "caution", "mixed", "unknown"] as const)
    for (const tags of all) expect(JSON.stringify(lensText(lens({ state, tags }))).toLowerCase()).not.toContain("safe");
});

test("badge hidden for none and while editing; popover and suggest", () => {
  const sent: UiMessage[] = [];
  const button = document.createElement("button"); const pop = document.createElement("div");
  const l = setupLens(button, pop, (m) => sent.push(m), () => {});
  l.show(lens({ state: "none" }), "brisk://newtab/", false);
  expect(button.hidden).toBe(true);
  l.show(lens({ state: "rated", tags: ["educational"], listDate: "2026-12-23", canSuggest: true }), "https://www.nasa.gov/x", false);
  expect(button.hidden).toBe(false);
  expect(button.getAttribute("aria-label")).toBe("Rated by Brisk: Educational");
  expect(button.dataset.state).toBe("rated");
  button.click();
  expect(pop.hidden).toBe(false);
  expect(pop.textContent).toContain("Brisk's list, updated 2026-12-23");
  [...pop.querySelectorAll("button")].find((b) => b.textContent === "Suggest a change")!.click();
  expect(sent).toEqual([{ type: "suggestRating", domain: "www.nasa.gov" }]);
  l.show(lens({ state: "rated", tags: ["educational"] }), "https://nasa.gov/", true);
  expect(button.hidden).toBe(true);
  expect(pop.hidden).toBe(true);
});

test("no suggest button without canSuggest", () => {
  const button = document.createElement("button"); const pop = document.createElement("div");
  const l = setupLens(button, pop, () => {}, () => {});
  l.show(lens({ state: "unknown" }), "https://a.org/", false);
  button.click();
  expect(pop.querySelector("button")).toBeNull();
});
```

- [ ] **Step 2: Run them to see them fail**

Run: `cd ui && npx vitest run tests/lens.test.ts`
Expected: FAIL (module missing).

- [ ] **Step 3: Implement `lens.ts`, then wire it**

In `main.ts`, `render()` calls `lens.show(t?.lens, t?.url ?? "", ab.open)`, and the address field's focus and blur re-render the badge (hidden while the field has focus). The popover closes on Escape, on a click outside, and on a tab switch, and calls `updateHeight` like the menu. In `style.css`: a 16 px icon button inside the omnibox's left edge, colours from Global Constraints via `data-state`, the popover as a card below the badge in the brand's style (light and dark). The badge is reachable by Tab before the address field.

- [ ] **Step 4: Run the UI suite and build**

Run: `cd ui && npm test && npm run build`
Expected: all pass, build OK.

- [ ] **Step 5: Commit**

```bash
git add ui
git commit -m "Show the Lens badge in the address bar"
```

### Task 6: Docs, checklist and the full run

**Files:**
- Modify: `README.md` (Lens; the ratings list, its licence, where it updates from, what is sent), `docs/manual-checklist.md` (new section "Lens (Trust Layer Phase 1)"), `docs/cef-notes.md` (the rating set on address change; the updater's second download)

- [ ] **Step 1: Add the checklist section**

Rows (all "Not checked by eye yet" until the owner runs them): badge on a rated site (nasa.gov: green, popover with tags and date); a caution site; a `mixed` site (youtube.com); an unlisted site (grey); a blocked rated domain shows the block screen and no badge; `brisk://newtab/` no badge; badge hidden while typing in the address bar; Tab reaches the badge, Enter opens the popover, Esc closes it; dark mode; startup log `ratings: N sites` and warm start still under 1 s; with no network, badges still show; deleting `%LOCALAPPDATA%\Brisk\ratings.txt` keeps badges working (built-in list).

- [ ] **Step 2: Run everything**

Run: `export CEF_PATH="$USERPROFILE/.local/share/cef"; cargo test --workspace -q && cd ui && npm test && npm run build`
Expected: all pass. Clippy (PowerShell): no new warnings.

- [ ] **Step 3: Rebuild the debug bundle** (only if Brisk isn't running) and measure warm start from `C:/brisk-build/brisk.log` (`ui ready after N ms`, three runs, the processes you started stopped by their PID). Expected: under 1 s; record the numbers in the checklist.

- [ ] **Step 4: Commit**

```bash
git add README.md docs
git commit -m "Document Lens and the ratings list"
```

## Owner steps outside this plan

- Review `data/ratings.txt` and change its status line to `# status: approved YYYY-MM-DD`; until then the release bundle refuses to build.
- Publish `data/ratings.txt` on `main` (the weekly download reads it there).
- Supply the "Suggest a change" form address, then set `SUGGEST_URL_TEMPLATE`.
