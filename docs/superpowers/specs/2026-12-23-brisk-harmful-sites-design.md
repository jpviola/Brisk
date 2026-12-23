# Brisk: harmful sites (design)

Date: 2026-12-23. Status: draft for the owner's review.

## Intent

Brisk blocks pornography for everyone and, by age group, social media, chat with strangers and
dating sites. Everything is worded as "adult sites", which reads wrongly once adults use Brisk
too: the block protects against *harm*, not against being an adult. The owner wants:

1. the word "adult" (meaning pornography) replaced by **harmful sites**, and the meaning widened
   to sites that offer harmful things: pornography (including child sexual abuse material),
   drug sales, weapons sales, terrorism, and sites promoting hate, xenophobia or antisemitism;
2. new kinds of sites that a parent can switch off: cults and fanatical religious groups;
   esoterism, spiritualism, new age (including Osho's sites), astrology; pseudo-science, UFO
   scams and the paranormal.

Who it is for: families and schools, where an adult may also use the computer. Success: a child
can't reach any of these kinds of site; an adult is never told they are blocked from an "adult
site"; each block screen says plainly what kind of site it was.

## Goals

- One plain-words name, "harmful sites", everywhere the product said "adult sites".
- Always blocked, for every age group: pornography and child abuse, drug sales, weapons sales,
  terrorism, hate (including xenophobic and antisemitic sites).
- Parent switches per kind of site, with defaults by age group: dating, chat with strangers
  (both exist today), cults and extremist religious groups, esoterism and new age, pseudo-science
  and the paranormal. On (blocked) by default for children and teenagers, off for adults.
- The block screen names the kind of site ("This site sells drugs").
- Coverage from day one through open lists, plus a hand-picked Brisk list for the kinds no open
  list covers.

## Non-goals (for this spec)

- Malware and phishing blocking, and showing the large open fraud list as "Be careful" in Lens:
  a later phase (see "Later").
- Page-level or content (text, image) analysis. Blocking stays domain-based.
- Gambling, violence in games, or other kinds the owner didn't ask for.
- Changing Lens's tags. Ratings still never loosen the filter, and the filter doesn't read them.

## Anti-goals (failure even if it works)

- A legitimate faith organisation (any site carrying a `faith:` tag in the ratings list) blocked
  as a cult or as esoteric. Faith is never "harmful" in itself.
- An adult locked out of an ordinary site by a wrong list entry with no way through.
- Wording that shames the user ("you tried to visit a harmful site") or names a religion.
- A third-party list with terms Brisk can't meet shipped anyway.
- Startup over 1 s (warm, release) because of the new lists.

## Constraints

- Everything in the Lite and Trust Layer constraints still holds: Windows 11 x64, CEF 158, no
  telemetry, domain checks in Rust (`brisk_core::family`), strict CSP on internal pages.
- Brisk is GPL-3.0-or-later (owner, 2026-12-23).
- New network requests: weekly list downloads only, under the blocklist updater's rules (HTTPS,
  no cookies, no identifier, User-Agent `Brisk/<version> (+https://github.com/jpviola/Brisk)`,
  size caps, acceptance rule). Nothing about the user is sent.
- Domain checks stay O(1) per request; warm start stays under 1 s on a release build.

## Approaches considered

- **A. Open lists plus a Brisk list for the gaps (chosen by the owner).** Ship the open lists
  that exist, with their credits; add a hand-picked, owner-approved Brisk list for the kinds no
  open list covers. Broad coverage now; open lists bring some wrong entries, so a parent can let
  a site through.
- **B. Brisk-curated lists only.** Precise and explainable, but hundreds of sites instead of
  tens of thousands; most drug sites would get through.
- **C. The DNS provider's categories.** Nothing to maintain, but CleanBrowsing and Cloudflare
  don't offer cults, esoterism or hate: it can't meet the brief.

## Kinds of site

Each kind has an id (used in code, settings and `?reason=`), a source, and a rule.

| Id | Kind | Rule | Sources |
|---|---|---|---|
| `porn` | Pornography and child sexual abuse | Always | HaGeZi NSFW (today's list); CleanBrowsing DNS |
| `drugs` | Sells drugs | Always | Block List Project "drugs"; Brisk list |
| `weapons` | Sells weapons, or explains making bombs | Always | UT1 "dangerous_material"; Brisk list |
| `terrorism` | Terrorism | Always | Brisk list |
| `hate` | Promotes hate, xenophobia or antisemitism | Always | UT1 "agressif"; Brisk list |
| `dating` | Dating | Switch | Brisk's dating list (today) |
| `strangers` | Chat with strangers | Switch | Brisk's list (today) |
| `cults` | Cults and fanatical religious groups | Switch | UT1 "sect"; Brisk list |
| `esoteric` | Esoterism, spiritualism, new age, astrology (incl. Osho) | Switch | UT1 "astrology"; Brisk list |
| `pseudoscience` | Pseudo-science, UFO scams, the paranormal | Switch | Brisk list |

Social sites keep their per-site switches as today.

Child sexual abuse lists are restricted to vetted members (e.g. the IWF) and can't be shipped;
the pornography list and the family DNS cover these sites. The design says so plainly in the
Family settings help text rather than claiming a list Brisk doesn't have.

### Switch defaults

| Kind | Child | Teen | Adult |
|---|---|---|---|
| dating, strangers | blocked | blocked | allowed |
| cults, esoteric, pseudoscience | blocked | blocked | allowed |

Today chat-with-strangers and dating follow the age group with no switch; they become switches
with the same defaults, so nothing changes for existing users until a parent changes one.

## Sources

| Source | Lists | Licence | Notes |
|---|---|---|---|
| HaGeZi NSFW | porn | GPL-3.0 | As today. |
| Block List Project (github.com/blocklistproject/Lists) | drugs (~26,000) | Unlicense | Domains-only variant. |
| UT1 blacklists, Université Toulouse Capitole | sect (~145), agressif (~396), dangerous_material, astrology | CC BY-SA 4.0 (confirmed on the university's page, heimdall2.ut-capitole.fr/blacklists, 2026-12-23) | French-leaning. Built in only, not downloaded weekly (see below). |
| Brisk list `data/blocked-sites.txt` | all kinds | CC BY 4.0, like the ratings list | Hand-picked; owner-approved. |

**UT1 is built in, not updated weekly** (builder's call). The official downloads are plain HTTP,
FTP or rsync, which the HTTPS-only rule forbids; the third-party GitHub mirror is not used; and
the maintainer says only the "adult" category is updated regularly, so a weekly download of these
four would add little. The builder fetches the four category archives from the official site
when building the snapshot, and refreshes them at each release with a script
(`scripts/ut1_snapshot.py`) that records the date in the NOTICE file. The Block List Project
drugs list (HTTPS, GitHub) is downloaded weekly.

CC BY-SA 4.0 data may be combined with a GPL-3.0 program (one-way compatible); the credit and
licence go in `THIRD-PARTY-NOTICES.txt` and a NOTICE file beside the lists, as HaGeZi's does.

### The Brisk list

`data/blocked-sites.txt`, same shape and rules as `data/ratings.txt`:

```
# brisk-blocks 1
# updated 2026-12-30
# status: draft
# Brisk blocked-sites list. License: CC BY 4.0. One site per line: domain, then one kind.
example-drug-shop.test   drugs
```

- One kind per line, from the table's ids except `porn`, `dating`, `strangers`.
- Built into Brisk and updated weekly from the repository's `main` branch, accepted only if
  `# status: approved`, at most 1% bad lines, and at least half the built-in list's sites (the
  ratings list's rule). The release bundle refuses a list that isn't approved.
- Seeded by the builder from public sources (news, government terrorism listings, watchdog
  reports), each section citing its source in a comment; the owner approves before release.
- **Never lists a domain that carries a `faith:` tag in the ratings list** (a test enforces it).

### Faith sites are never blocked by an open list (builder's call)

The filter never reads the ratings list while Brisk runs ("ratings never loosen the filter"
stands; a weekly ratings update can't unblock anything). Instead:

- At build time, the `faith:` domains of the **built-in** ratings list form a fixed exemption
  set compiled into Brisk. Open-list entries matching it (the domain or a parent) are dropped
  when the open lists load, built-in or downloaded, and the count is written to the log once
  ("dropped N faith sites from open lists").
- It applies to every open list (drugs, the four UT1 lists), not only cults and esoteric: a
  wrong entry in the hate list would be just as bad. It never applies to the Brisk list, HaGeZi,
  or the parent's own blocked list.
- Rated sites without a `faith:` tag are not exempted; the existing test that no rated domain is
  on a blocklist already flags those for the owner.
- A test fails if any built-in open-list snapshot loses more than 1% of its entries to the
  exemption, so a bad exemption can't quietly hollow a list out.

## How it fits the code today

- `brisk_core::family::matcher::Filter` holds one `blocklist`, `social_blocked`,
  `category_blocked` and `BlockReason::{Parent, Social, Category, Adult, Address}`.
- It becomes one set per kind (or one `HashMap<String, Kind>` from domain to kind, built at
  load), and `BlockReason::Harmful(Kind)` / `BlockReason::Switched(Kind)` replace `Adult` and
  `Category`; the block URL carries `?reason=<kind id>`.
- Order of checks stays: parent allow list and temporary unlocks first, then the parent's own
  blocked list, social switches, switched kinds, always-blocked kinds.
- `FamilyConfig` gains `kind_choices: Vec<(String, bool)>` (like `social_choices`; missing
  entries follow the age group). `serde(default)` keeps old settings readable.
- `local_blocking` today turns the pornography list off (for families relying on DNS only).
  It becomes "Brisk's harmful-site lists" and covers every always-blocked kind.
- The family updater downloads each open list and the Brisk list weekly, each with its own
  size cap and minimum size, and keeps the built-in copy when a download is rejected.
- The open lists are small except HaGeZi; they are built into `brisk.dll` (tamper-resistant,
  as the category lists are). HaGeZi stays a separate file as today.

## What the user sees

- **First run and Family settings:** "Adults: blocks adult sites" becomes "Adults: blocks
  harmful sites: pornography, drug and weapons sales, terrorism and hate." Children and
  teenagers add the kinds switched off for them. The Family page's "Brisk's adult-site list"
  becomes "Brisk's harmful-site lists", and a new "Kinds of sites" section lists the five
  switches with their current state.
- **Block screen headings:**

| Reason | Heading |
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

  Each keeps "Ask a parent" (PIN, an hour or always) for mistakes.

## Testing

- Core: each kind blocks its domains and subdomains; switch defaults per age group; a parent's
  choice overrides the default; allow list and temporary unlock win; old settings load with
  today's behaviour; `?reason=` ids; list parsing and acceptance for the Brisk list.
- Data: the Brisk list is well-formed, every kind used, no domain with a `faith:` tag, no overlap
  with the ratings list's Rated sites; the overlap filter drops faith sites from open lists.
- UI: every block heading, the new first-run and Family wording, no remaining "adult site"
  wording in any page; the Kinds of sites switches send the right change.
- Performance: warm start under 1 s with all lists (release).

## Order of work

1. Wording and the kind framework (`Kind`, reasons, block headings, Family and setup text),
   with the existing porn, dating and strangers lists only.
2. Switches for dating and strangers, and the new switch kinds with empty lists.
3. The Brisk list (format, built-in, update, release gate, seed draft).
4. The open lists (drugs, UT1 four), credits, overlap filter, weekly updates.
5. Docs, notices, checklist, performance.

## Risks to check early

- The UT1 "sect" list's entries against the ratings list's faith sites (expected small, but it
  decides how much the overlap filter matters).
- Startup time and memory with the extra lists.

## Later (not this spec)

- Malware and phishing blocking (Block List Project lists, or the DNS provider's).
- The Block List Project fraud list (~285,000) as "Be careful" in Lens rather than a block.

## Left to the builder

- Built-in UT1 (no weekly download) and the faith exemption, as described above.
- "Ask a parent" works on every kind, as it does for pornography today, so a wrong entry never
  locks anyone out; the parent's PIN is the safeguard.
- Data structures for the per-kind sets; list file names; the exact download URLs and caps.
- The seed entries of the Brisk list, within the rules above.
- Layout of the Kinds of sites section, in the Family page's existing style.

## Decided by the owner (2026-12-23)

- "Harmful sites" replaces "adult sites"; widened as in the table.
- Approach A: open lists plus a Brisk list for the gaps.
- Always blocked for everyone: pornography and child abuse, drugs, weapons, terrorism, hate.
- Parent switches, on for children and teenagers, off for adults: dating, chat with strangers,
  cults, esoteric and new age, pseudo-science and paranormal.
