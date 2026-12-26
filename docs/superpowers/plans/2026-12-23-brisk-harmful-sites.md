# Brisk Harmful Sites Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace "adult sites" with "harmful sites": ten kinds of site, five always blocked and five parent switches, fed by HaGeZi, open lists and an owner-approved Brisk list, each named on the block screen.

**Architecture:** A `Kind` enum in `brisk_core::family::kinds` names every kind; `CategoryLists` carries one `DomainSet` per kind; `Filter` checks switched kinds, then (with `local_blocking`) HaGeZi as `porn` and the other always-blocked kinds, returning `BlockReason::Harmful(kind)` or `BlockReason::Switched(kind)`. A new `crates/brisk/src/kind_lists.rs` builds the kind lists at startup from built-in data (Brisk list, Block List Project drugs, four UT1 lists), drops faith sites taken from the **built-in** ratings list, and downloads the Brisk list and the drugs list weekly (applied at the next start).

**Tech Stack:** Rust (brisk-core, brisk on CEF 158), TypeScript + Vite (ui/), Python 3 (snapshot script), PowerShell (bundle).

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-harmful-sites-design.md`

## Global Constraints

- Branch `2026-12-23-harmful-sites`. Never commit to `main`.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Line endings: keep each file's own. CRLF: crates/brisk* sources except brisk-core `tabs.rs` and `family/config.rs` (LF); `ui/topbar/main.ts`, `style.css`, `index.html`, `shared/protocol.ts`, `vite.config.ts`. LF: other ui files, `data/*.txt`, `scripts/*.py`.
- Tests: `export CEF_PATH="$USERPROFILE/.local/share/cef"; cargo test --workspace -q` (bash); `cd ui && npm test && npm run build`; clippy from PowerShell `. .\scripts\dev-env.ps1 *> $null; cargo clippy --workspace --all-targets -q` — no new warnings beyond the known pre-existing ones.
- Network at run time: HTTPS only, no cookies, no identifier, `crate::net::agent`, size caps; nothing about the user is sent.
- The filter never reads the ratings list at run time. Only the built-in ratings text (`trust_runtime::BUILT_IN`) feeds the faith exemption.
- Ratings never loosen the filter except through that fixed, build-time faith exemption on open lists.
- No page says "adult site", "adult-site", "adult content" or "adult list". `AgeGroup::Adult` and the label "Adults" stay.
- Block headings, age texts and Family labels: exactly the copy in this plan (from the spec).
- Warm start under 1 s on a release build.
- Don't drive the GUI; the owner does on-screen checks. Stop only processes you started, by PID.

## Review Focus

1. Settings saved before this change (no `kindChoices`) load with today's behaviour: Child/Teen block dating and strangers, Adult blocks neither → test `old_settings_keep_todays_blocks` (Task 2).
2. A parent's "Always allowed" or a one-hour unlock beats every kind, including always-blocked ones → test `allow_beats_every_kind` (Task 1).
3. `local_blocking` off turns off every always-blocked kind but leaves the parent switches working → test `local_blocking_covers_only_always_kinds` (Task 1).
4. A downloaded Brisk list or drugs list that is truncated, unapproved, or an HTML error page never replaces the built-in copy → tests `blocks_download_rules` (Task 4) and `open_download_rules` (Task 5).
5. A faith site that sits under, or above, an open-list entry is still reachable (`church.example.org` with `example.org` in the cult list) → test `exemption_drops_parents_and_children` (Task 5).

---

### Task 1: Kinds and block reasons in the filter

**Files:**
- Create: `crates/brisk-core/src/family/kinds.rs`
- Modify: `crates/brisk-core/src/family/mod.rs` (add `pub mod kinds;`), `crates/brisk-core/src/family/matcher.rs`, `crates/brisk-core/src/family/ages.rs`, `crates/brisk/src/controller.rs` (test), `crates/brisk/src/handlers/resource.rs` (test)

**Interfaces:**
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)] #[serde(rename_all = "lowercase")] pub enum Kind { Porn, Drugs, Weapons, Terrorism, Hate, Dating, Strangers, Cults, Esoteric, Pseudoscience }`
  - `impl Kind { pub const ALWAYS: [Kind; 5] /* Porn, Drugs, Weapons, Terrorism, Hate */; pub const SWITCHES: [Kind; 5] /* Dating, Strangers, Cults, Esoteric, Pseudoscience */; pub fn id(self) -> &'static str; pub fn from_id(s: &str) -> Option<Kind>; pub fn is_switch(self) -> bool; pub fn label(self) -> &'static str; pub fn default_on(self, age: AgeGroup) -> bool }`
  - Labels (switch kinds only matter in the UI): Dating "Dating", Strangers "Chat with strangers", Cults "Cults and fanatical groups", Esoteric "Esoteric and new age", Pseudoscience "Pseudo-science and paranormal"; always kinds: "Pornography", "Drug sales", "Weapons sales", "Terrorism", "Hate".
  - `default_on(age)` (on = allowed): always kinds → `false`; switch kinds → `age == AgeGroup::Adult`.
  - `#[derive(Debug, Clone, Default)] pub struct KindLists { sets: HashMap<Kind, DomainSet> }` with `pub fn get(&self, k: Kind) -> &DomainSet` (empty set when missing; keep a `static EMPTY` via `LazyLock`) and `pub fn add(&mut self, k: Kind, set: &DomainSet)`.
  - `CategoryLists { pub social: Vec<SocialSite>, pub kinds: KindLists }`; `CategoryLists::parse(social, strangers, dating)` keeps its signature and fills `kinds` with Strangers and Dating. Fields `strangers`/`dating` are removed.
  - `BlockReason { Parent, Social, Switched(Kind), Harmful(Kind), Address }`; `as_str()` → `"parent"`, `"social"`, `k.id()` for both kind variants, `"address"`.
  - `Filter { blocklist /* HaGeZi = porn */, harmful: Vec<(Kind, DomainSet)> /* always kinds except Porn */, switched: Vec<(Kind, DomainSet)> /* switch kinds now blocked */, extra_blocked, social_blocked, allowed, temp_allowed, local_blocking }` — `category_blocked` removed.
  - Check order: temp/allowed → extra_blocked (Parent) → social (Social) → each `switched` (Switched(k)) → if `local_blocking`: `blocklist` (Harmful(Porn)), then each `harmful` (Harmful(k)).
  - `DomainSet::remove_exempt(&mut self, exempt: &DomainSet) -> usize` (used by Task 5; put it here with matcher's other set methods): removes every entry `e` with `exempt.contains_host(e)` and every entry that is a parent candidate of an exempt domain; returns how many were removed.

- [ ] **Step 1: Write failing tests** in `kinds.rs` and `matcher.rs`:

```rust
#[test] fn ids_round_trip() {
    for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) { assert_eq!(Kind::from_id(k.id()), Some(k)); }
    assert_eq!(Kind::Pseudoscience.id(), "pseudoscience");
    assert_eq!(serde_json::to_string(&Kind::Esoteric).unwrap(), "\"esoteric\"");
    assert_eq!(Kind::from_id("adult"), None);
}
#[test] fn defaults_per_age() {
    for k in Kind::SWITCHES { assert!(!k.default_on(AgeGroup::Child)); assert!(!k.default_on(AgeGroup::Teen)); assert!(k.default_on(AgeGroup::Adult)); }
    for k in Kind::ALWAYS { assert!(!k.default_on(AgeGroup::Adult)); assert!(!k.is_switch()); }
}
// matcher.rs (replace reason_order / reason_strings)
#[test] fn reason_order() { /* extra_blocked → Parent; social → Social; switched cults → Switched(Cults);
   blocklist → Harmful(Porn); harmful drugs → Harmful(Drugs); IP → Address; a domain on both switched and harmful → Switched */ }
#[test] fn reason_strings() {
    assert_eq!(BlockReason::Harmful(Kind::Porn).as_str(), "porn");
    assert_eq!(BlockReason::Switched(Kind::Dating).as_str(), "dating");
    assert_eq!(BlockReason::Parent.as_str(), "parent");
}
#[test] fn allow_beats_every_kind() { /* allowed and temp_allowed (until > now) let through porn, drugs, cults */ }
#[test] fn local_blocking_covers_only_always_kinds() { /* local_blocking false: porn and drugs allowed, cults still Switched(Cults) */ }
#[test] fn exemption_drops_parents_and_children() {
    let mut s = DomainSet::parse("example.org\nsect.church.test\nother.test");
    let n = s.remove_exempt(&DomainSet::parse("church.example.org\nchurch.test"));
    assert_eq!(n, 2);
    assert!(!s.contains_host("church.example.org") && !s.contains_host("sect.church.test") && s.contains_host("other.test"));
}
```

`check_under_50us` stays, now with five `harmful` and five `switched` sets of 1,000 domains each.

- [ ] **Step 2: Run** `cargo test -p brisk-core -q family` — Expected: compile errors (no `Kind`, no `harmful`).
- [ ] **Step 3: Implement** `kinds.rs`, the `ages.rs` change, and the matcher changes. Update `config.rs::to_filter` minimally so it compiles (Task 2 finishes it): `switched` gets Strangers and Dating when the age isn't Adult; `harmful` gets `cats.kinds.get(k)` for Drugs, Weapons, Terrorism, Hate. Update the `controller.rs` test to `BlockReason::Harmful(Kind::Porn)` and `reason=porn`, and the `resource.rs` test to `BlockReason::Harmful(Kind::Porn)`.
- [ ] **Step 4: Run** `cargo test --workspace -q` — Expected: all pass. `ages.rs::shipped_lists_parse` reads `cats.kinds.get(Kind::Strangers).len() >= 15` and `cats.kinds.get(Kind::Dating).len() >= 15`.
- [ ] **Step 5: Commit** `git commit -m "Family filter: kinds of harmful site and their block reasons"`.

### Task 2: Parent switches per kind (settings, protocol, runtime)

**Files:**
- Modify: `crates/brisk-core/src/family/config.rs`, `crates/brisk-core/src/protocol.rs`, `crates/brisk/src/family_runtime.rs`, `ui/shared/protocol.ts`

**Interfaces:**
- Consumes: `Kind`, `KindLists`, `CategoryLists.kinds` (Task 1).
- Produces:
  - `FamilyConfig.kind_choices: Vec<(Kind, bool)>` (`serde(default)` via the struct's `#[serde(default)]`; JSON key `kindChoices`; bool = on/allowed).
  - `FamilyConfig::set_kind(&mut self, kind: Kind, on: bool)` — ignores non-switch kinds. `FamilyConfig::kind_on(&self, kind: Kind) -> bool` — the parent's choice, else `kind.default_on(effective_age())`; always `false` for always kinds.
  - `set_age_group` clears `kind_choices` as well as `social_choices`.
  - `to_filter`: `switched` = every switch kind with `!kind_on(k)`, paired with `cats.kinds.get(k).clone()`.
  - `FamilyChange::SetKind { kind: Kind, on: bool }` (serde camelCase, like the other changes); TS `| { type: "setKind"; kind: KindId; on: boolean }` with `export type KindId = "dating" | "strangers" | "cults" | "esoteric" | "pseudoscience"`.
  - `#[derive(Serialize)] #[serde(rename_all = "camelCase")] pub struct KindView { pub id: Kind, pub label: String, pub on: bool }`; `FamilyView.kinds: Vec<KindView>` in `Kind::SWITCHES` order; TS `export interface KindView { id: KindId; label: string; on: boolean }` and `kinds: KindView[]` on `FamilyView`.
  - `FamilyRuntime::apply_change` handles `SetKind` with `cfg.set_kind(kind, on)`.

- [ ] **Step 1: Write failing tests** in `config.rs`:

```rust
#[test] fn old_settings_keep_todays_blocks() {
    // JSON without kindChoices, ageGroup "teen": dating and strangers blocked, cults blocked; "adult": none of them.
}
#[test] fn switch_unblocks_one_kind_for_child() { /* set_kind(Cults, true): cults allowed, esoteric still Switched(Esoteric) */ }
#[test] fn adult_can_switch_a_kind_off() { /* Adult + set_kind(Pseudoscience, false) → Switched(Pseudoscience) */ }
#[test] fn always_kinds_ignore_switches() { /* set_kind(Drugs, true) changes nothing; kind_on(Drugs) == false */ }
#[test] fn age_change_clears_kind_choices() {}
```

Replace `teen_allows_social_blocks_dating`, `adult_blocks_only_adult_list` and `categories_ignore_local_blocking` with the same checks under the new reasons (`Switched(Kind::Dating)`, `Harmful(Kind::Porn)`). In `protocol.rs`: `parse_set_kind` (`{"type":"updateFamily","token":"t","change":{"type":"setKind","kind":"cults","on":true}}`) and `family_view_lists_five_kinds` (ids in SWITCHES order, child → all `on: false`). In `family_runtime.rs`: `set_kind_rebuilds_filter` using `rt_with` and `cats()` with `cults.example` under `Kind::Cults`.

- [ ] **Step 2: Run** `cargo test --workspace -q` — Expected: FAIL (no `set_kind`, no `SetKind`).
- [ ] **Step 3: Implement** the interfaces above.
- [ ] **Step 4: Run** `cargo test --workspace -q` and `cd ui && npx tsc --noEmit` — Expected: pass.
- [ ] **Step 5: Commit** `git commit -m "Family: parent switches for dating, strangers, cults, esoteric and pseudo-science"`.

### Task 3: Wording, block headings and the Kinds of sites section

**Files:**
- Modify: `ui/blocked/blocked.ts`, `ui/family/family.ts`, `ui/setup/setup.ts`, `ui/family/style.css` (only if the switches need a class already used by social), `ui/tests/blocked.test.ts`, `ui/tests/family.test.ts`, `ui/tests/setup.test.ts`
- Create: `ui/tests/wording.test.ts`

**Interfaces:**
- Consumes: `KindView`, `setKind` (Task 2), `?reason=<kind id>` (Task 1).

Exact copy:

| `headingFor(reason)` | Heading |
|---|---|
| porn | This site shows pornography |
| drugs | This site sells drugs |
| weapons | This site sells weapons or explains making them |
| terrorism | This site promotes terrorism |
| hate | This site promotes hate |
| dating | Dating sites are turned off on this computer |
| strangers | Chat with strangers is turned off on this computer |
| cults | Sites of cults and fanatical groups are turned off on this computer |
| esoteric | Esoteric and new age sites are turned off on this computer |
| pseudoscience | Pseudo-science and paranormal sites are turned off on this computer |
| social | Social media is turned off on this computer (unchanged) |
| anything else | This page isn't available in Brisk (unchanged) |

Age texts (setup `text`; Family `rest` is the same after the bold label):
- child: "A child under 13: blocks harmful sites, social media, chat with strangers, dating, cults, esoteric and pseudo-science sites."
- teen: "A teenager: blocks harmful sites, chat with strangers, dating, cults, esoteric and pseudo-science sites."
- adult: "Adults: blocks harmful sites: pornography, drug and weapons sales, terrorism and hate."

Family page:
- DNS lines: CleanBrowsing "Blocks pornography, and makes searches safe, at the network level. Recommended."; Cloudflare "Blocks pornography and known malware at the network level."
- LIMITS: "Some adult content on social media…" becomes "Some harmful content on social media…". Append: "Lists of child sexual abuse sites are given only to vetted organisations, so Brisk can't include one; its pornography list and the family network filter cover these sites."
- Age-change confirm: "This resets the social site and kinds of site switches. Continue?"
- New section after "Social sites": heading "Kinds of sites", lead "Turn on only the kinds of site this computer may use.", one switch per `v.kinds` entry (input class `kind`, `data-id`, checked = `on`, change → `{ type: "setKind", kind, on }`).
- Local section heading "Brisk's harmful-site lists", label "Block sites on Brisk's lists of harmful sites".

- [ ] **Step 1: Write failing tests:**
  - `blocked.test.ts` "heading follows reason": every row of the table, including `category` → default.
  - `family.test.ts`: "renders kinds switches from view" (five inputs `.kind`, checked follows `on`), and "kind switch sends setKind with token".
  - `setup.test.ts` "age cards carry the spec copy": the three new texts.
  - `wording.test.ts` "no page says adult site": reads every `.ts` under `ui/` except `ui/tests/` and `node_modules` (use `node:fs` like the other tests that read files, or `import.meta.glob` with `?raw`) and expects none to match `/adult[ -](site|content|list)/i`.
- [ ] **Step 2: Run** `cd ui && npm test` — Expected: those tests FAIL.
- [ ] **Step 3: Implement** the copy and the section.
- [ ] **Step 4: Run** `cd ui && npm test && npm run build` — Expected: pass.
- [ ] **Step 5: Commit** `git commit -m "Harmful sites wording, block headings per kind, Kinds of sites switches"`.

### Task 4: The Brisk list

**Files:**
- Create: `crates/brisk-core/src/family/sitelist.rs`, `data/blocked-sites.txt`
- Modify: `crates/brisk-core/src/family/mod.rs`, `scripts/bundle.ps1`

**Interfaces:**
- Consumes: `Kind` (Task 1); `ListStatus`, `ListError`, `Rejected` from `crate::trust` (reuse, don't copy).
- Produces:
  - `pub const BLOCKS_FORMAT_LINE: &str = "# brisk-blocks 1";`
  - `pub struct BriskBlocks { pub updated: Option<String>, pub status: ListStatus, pub skipped: usize, pub lines: usize, pub kinds: KindLists }` with `pub fn len(&self) -> usize` (domains across all kinds).
  - `pub fn parse_blocks(text: &str) -> Result<BriskBlocks, ListError>`: same header rules as `Ratings::parse`; an entry is `domain kind` with exactly one kind from Drugs, Weapons, Terrorism, Hate, Cults, Esoteric, Pseudoscience. Anything else (porn, dating, strangers, two kinds, a bad domain) counts in `skipped`.
  - `pub fn accept_blocks_download(text: &str, built_in_len: usize) -> Result<BriskBlocks, Rejected>`: the ratings rules: approved status, at most 1% bad lines, at least half the built-in count.

`data/blocked-sites.txt` header (LF):

```
# brisk-blocks 1
# updated 2026-12-23
# status: draft
# Brisk blocked-sites list. License: CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/), Brisk.
# One site per line: domain, then one kind: drugs weapons terrorism hate cults esoteric pseudoscience
# A domain also covers its subdomains. Faith organisations are never listed here.
```

Seed rules: sections per kind, each line `# source: <public source: name and URL>`; only domains a cited public source documents (government terrorism listings and reports, watchdog reports on hate sites, consumer-protection or science-fact-checking sources for pseudo-science, UFO scams and the paranormal, reporting on cults). The new age/Osho section includes the official Osho sites. Every kind has at least 3 entries. No domain that is already in `crates/brisk/assets/blocklist-snapshot.txt`, the social/dating/strangers lists, or `data/ratings.txt` with any tag.

- [ ] **Step 1: Write failing tests** in `sitelist.rs`:

```rust
#[test] fn parses_kinds_and_counts_bad_lines() { /* "a.test drugs\nb.test cults\nc.test porn\nd.test drugs hate\n" → len 2, skipped 2 */ }
#[test] fn blocks_download_rules() {
    // "<html>404" → Rejected::NoFormatLine; draft → NotApproved; 2 bad of 100 → TooManyBadLines; 49 sites vs built-in 100 → TooSmall; good → Ok
}
#[test] fn the_shipped_list_is_well_formed() {
    let b = parse_blocks(include_str!("../../../../data/blocked-sites.txt")).unwrap();
    assert_eq!(b.skipped, 0);
    for k in [Kind::Drugs, Kind::Weapons, Kind::Terrorism, Kind::Hate, Kind::Cults, Kind::Esoteric, Kind::Pseudoscience] { assert!(b.kinds.get(k).len() >= 3, "{k:?}"); }
}
#[test] fn no_rated_or_already_blocked_site_is_listed() { /* against data/ratings.txt (any tag), blocklist-snapshot.txt, and the three category lists */ }
```

- [ ] **Step 2: Run** `cargo test -p brisk-core -q sitelist` — Expected: FAIL.
- [ ] **Step 3: Implement** `sitelist.rs`; write the seed list from public sources per the rules.
- [ ] **Step 4: Release gate:** in `scripts/bundle.ps1`, next to the ratings gate, refuse unless `data/blocked-sites.txt` has `^# status: approved \d{4}-\d{2}-\d{2}\s*$`, with the message `data/blocked-sites.txt is not approved: the owner must review it and set the line "# status: approved YYYY-MM-DD" before a release bundle.` Run `pwsh -NoProfile -File scripts/bundle.ps1` — Expected: it stops with that message (or the ratings one first, which is also correct while ratings is a draft; then check the order by reading the script).
- [ ] **Step 5: Run** `cargo test --workspace -q` — Expected: pass.
- [ ] **Step 6: Commit** `git commit -m "Brisk blocked-sites list: format, acceptance rules, seed draft, release gate"`.

### Task 5: Open lists, faith exemption and weekly updates

**Files:**
- Create: `scripts/ut1_snapshot.py`, `crates/brisk/assets/lists/open/` (`drugs.txt`, `ut1-sect.txt`, `ut1-agressif.txt`, `ut1-dangerous_material.txt`, `ut1-astrology.txt`, `NOTICE.txt`), `crates/brisk/src/kind_lists.rs`
- Modify: `crates/brisk-core/src/trust/list.rs`, `crates/brisk/src/lib.rs`, `crates/brisk/src/family_runtime.rs`, `THIRD-PARTY-NOTICES.txt`, `scripts/bundle.ps1` (comment only: the lists are built in)

**Interfaces:**
- Consumes: `parse_blocks`, `accept_blocks_download` (Task 4); `DomainSet::remove_exempt` (Task 1); `trust_runtime::BUILT_IN`.
- Produces:
  - `Ratings::faith_domains(&self) -> DomainSet` — the domains whose tags include any `Tag::Faith(_)`.
  - In `kind_lists.rs`:
    - `pub const BLOCKS_URL: &str = "https://raw.githubusercontent.com/jpviola/Brisk/main/data/blocked-sites.txt";`
    - `pub const DRUGS_URL: &str = "https://raw.githubusercontent.com/blocklistproject/Lists/master/alt-version/drugs-nl.txt";`
    - built-ins via `include_str!`: `BUILT_IN_BLOCKS` (`../../../data/blocked-sites.txt`), `DRUGS`, `UT1_SECT`, `UT1_AGRESSIF`, `UT1_DANGEROUS`, `UT1_ASTROLOGY` (`../assets/lists/open/...`).
    - `pub fn open_lists(data_dir: &Path) -> Vec<(Kind, DomainSet)>`: Drugs ← downloaded `drugs.txt` if `accept_open_update(built_in_len, &set)`, else built-in; Cults ← ut1-sect; Hate ← ut1-agressif; Weapons ← ut1-dangerous_material; Esoteric ← ut1-astrology.
    - `pub fn accept_open_update(built_in_len: usize, new: &DomainSet) -> bool` — `!new.is_empty() && new.len() * 2 >= built_in_len`.
    - `pub fn faith_exemption() -> DomainSet` — `Ratings::parse(trust_runtime::BUILT_IN)` → `faith_domains()`; empty on a parse error.
    - `pub fn build(data_dir: &Path, social: &str, strangers: &str, dating: &str) -> CategoryLists`: social/strangers/dating as today; open lists each `remove_exempt(&faith_exemption())`, the total dropped logged once as `harmful lists: dropped {n} faith sites from open lists`; then the Brisk list (downloaded `blocked-sites.txt` if `accept_blocks_download` accepts it, else built-in) added per kind, **without** the exemption. Logs counts per kind and load time.
    - `pub fn update_if_due(data_dir: &Path, now_ms: u64)`: for the Brisk list and the drugs list, the ratings pattern (file mtime + `update_due`, download with a 5 MiB cap and 30 s timeout, accept, `write_atomic`). Logs `harmful lists: {name} updated; applies at the next start` or the rejection.
  - `family_runtime::built_in_categories()` returns `kind_lists::build(...)`; `FamilyRuntime::load` passes `data_dir` in. The updater thread calls `crate::kind_lists::update_if_due` after the ratings update.
  - Ruling carried from planning: downloaded kind lists take effect at the next start (no live swap of `CategoryLists`); the HaGeZi list keeps its live swap.

`scripts/ut1_snapshot.py` (LF, Python 3, standard library only): `python -I scripts/ut1_snapshot.py`. For each of `sect agressif dangerous_material astrology`, it downloads `http://dsi.ut-capitole.fr/blacklists/download/<cat>.tar.gz` into a new temporary directory. It extracts only the member `<cat>/domains` with `tarfile` `filter="data"` and writes `crates/brisk/assets/lists/open/ut1-<cat>.txt` (LF). The first lines are `# UT1 blacklists, category <cat>, Université Toulouse Capitole, CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/)` and `# fetched YYYY-MM-DD from <url>`. It then rewrites the UT1 dates in `NOTICE.txt`. It refuses to write a file whose domain count is under 50% of the current one. Plain HTTP is acceptable here because this is a build-time step run by the builder, not a request Brisk makes. Fetch `drugs.txt` once by hand from `DRUGS_URL` with a header comment naming Block List Project, the Unlicense and the date.

`NOTICE.txt` and a new section "7. Open blocklists" in `THIRD-PARTY-NOTICES.txt` (update the Contents line): Block List Project drugs list (Unlicense, URL); UT1 blacklists, Université Toulouse Capitole, Fabrice Prigent (CC BY-SA 4.0; https://dsi.ut-capitole.fr/blacklists/; the four categories and the fetch date; "Brisk removes sites of faith organisations listed in its ratings list from these lists"). Also add the Brisk blocked-sites list (CC BY 4.0).

- [ ] **Step 1: Write failing tests:**
  - `trust/list.rs`: `faith_domains_are_only_faith_tagged` (from the test `LIST`: contains `church.test`, not `nasa.gov`).
  - `kind_lists.rs`:

```rust
#[test] fn builds_every_kind_from_built_ins() { /* temp dir with no files: Terrorism and Pseudoscience >= 3 (Brisk list only); Drugs > 10_000; Cults, Hate, Weapons, Esoteric > 3 (UT1 plus Brisk list) */ }
#[test] fn open_download_rules() { /* accept_open_update(26_000, 12_000 domains) false; (26_000, 13_000) true; empty false */ }
#[test] fn a_good_drugs_download_is_used() { /* write drugs.txt with built_in_len domains + "fresh.example": Drugs contains fresh.example */ }
#[test] fn faith_sites_never_come_from_open_lists() {
    let cats = build(&temp_dir("faith"), "", "", "");
    for d in ratings_faith_domains() /* from BUILT_IN */ { for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) { assert!(!cats.kinds.get(k).contains_host(&d), "{d} in {k:?}"); } }
}
#[test] fn exemption_hollows_no_list() { /* for each built-in open list: removed by remove_exempt <= 1% of its size */ }
```

- [ ] **Step 2: Run** `cargo test --workspace -q` — Expected: FAIL (no module).
- [ ] **Step 3: Run** `python -I scripts/ut1_snapshot.py` — Expected: four files written, each count printed (about sect 145, agressif 396). Fetch `drugs.txt` (about 26,000 domains).
- [ ] **Step 4: Implement** `faith_domains`, `kind_lists.rs`, and the runtime wiring.
- [ ] **Step 5: Run** `cargo test --workspace -q` and clippy — Expected: pass, no new warnings.
- [ ] **Step 6: Commit** `git commit -m "Open blocklists (Block List Project drugs, UT1) with faith exemption and weekly updates"`.

### Task 6: Docs, checklist and performance

**Files:**
- Modify: `README.md`, `docs/manual-checklist.md`, `crates/brisk-core/src/family/blocklist.rs` (comment "adult list" → "pornography list")

- [ ] **Step 1:** README: a "Harmful sites" section (the kinds table from the spec, sources, the Brisk list and its approval gate, the UT1 refresh command `python -I scripts/ut1_snapshot.py`, "downloaded kind lists apply at the next start"). Replace "adult" wording where it means pornography.
- [ ] **Step 2:** Checklist: a "Harmful sites (2026-12-23)" section, with one row per block heading. Use a domain from each list; the owner checks on screen. Also: a Teen Kinds switch turned on lets a cults site through; "Ask a parent" works on a drugs site; with "Brisk's harmful-site lists" off, drugs load but a switched kind stays blocked. Update row 117's wording.
- [ ] **Step 3: Performance:** build the debug bundle (only if Brisk isn't running) with `. .\scripts\dev-env.ps1; & C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle`, then `python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe`. Start it, read `C:/brisk-build/brisk.log` for the `harmful lists:` lines and `ui ready after N ms`, then stop it by its PID. Measure an optimised build the same way as in Phase 1, in a scratch folder deleted afterwards. Expected: warm start under 1 s optimised. Record the numbers in the checklist.
- [ ] **Step 4: Run** the full suites (Rust, UI test and build, clippy) — Expected: all pass.
- [ ] **Step 5: Commit** `git commit -m "Harmful sites: README, manual checklist, performance"`.
