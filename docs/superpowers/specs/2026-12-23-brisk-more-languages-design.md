# Brisk: the next nine languages

Date: 2026-12-23. Follows the Spanish work (PR #8, spec `2026-12-23-brisk-languages-design.md`).

## Intent

Brisk is a family and school browser. A parent or teacher who does not read English must be able to
set it up and trust every word it says: the block page, the PIN screen, the Family page, the Lens
badge. Spanish proved the machinery (Fluent catalogues, logical CSS, a review gate). This work adds
nine more languages on that machinery:

- Batch 1 (western): Portuguese (Brazil, plus a Portugal file of differences), French, German, Italian.
- Batch 2 (eastern): Arabic, Hebrew (right to left), Simplified Chinese, Japanese, Korean.
- Later, not in this work: Traditional Chinese (needs its own reviewer: every character differs).

## Decisions the owner made

- **A reviewer per language (option A).** Claude writes the drafts. A native speaker signs each one
  off. A language reaches a release only with a current review. The owner does not read these
  languages, so the owner's own mark is no longer the only kind.
- **Variants:** Portuguese is Brazilian, with a Portugal file of differences (the es / es-ES
  pattern). French means France, German means Germany, Arabic means Modern Standard Arabic, Chinese
  means Simplified. Nine languages in all, Traditional Chinese later.
- **English and Spanish are required.** A release without a current mark on every Spanish file
  (`es`, `es-AR`, `es-ES`, the Spanish installer file and README) is still refused, as today. Only
  the nine new languages are left out when unreviewed.
- **Two batches.** Batch 1 also changes the release gate (below). Batch 2 brings right to left, the
  CJK fonts and the eastern installer files. Each batch gets its own plan and its own PR, stacked
  like the earlier ones: Batch 1 on `2026-12-23-languages`, Batch 2 on Batch 1.

## Goals

1. Ten new catalogues: `pt-BR`, `pt-PT` (differences only), `fr`, `de`, `it`, `ar`, `he`,
   `zh-Hans`, `ja`, `ko`. Every interface word Brisk writes is in each of them, as in Spanish.
2. **A release ships only reviewed languages, and leaves the rest out instead of refusing.** A
   language ships when every catalogue in its fallback chain has a current mark. For example,
   `pt-PT` needs both `pt-PT.ftl` and `pt-BR.ftl` marked. Its installer messages and its portable
   README need marks too. The bundle script prints the languages it shipped and the ones it left out.
3. Test builds (dev, not release) show every language, including drafts, so a reviewer can read a
   draft in context. Drafts carry a visible "(draft)" after their name in the language menu. Release
   builds never show a draft.
4. Each mark records who reviewed it.
5. Right to left for Arabic and Hebrew: every Brisk page reads right to left and mirrors correctly.
6. Each script gets a Windows font that has its letters.
7. Everything outside the catalogue follows the language: the installer, the portable README,
   Chromium's own menus, the drawing tool, the languages websites are asked for, and the default
   search region.

## Non-goals

- Traditional Chinese, Canadian French, Swiss German, regional Arabic. They can follow later as
  variant files.
- Ad-blocking lists for French, German, Chinese and other sites (Shield has only EasyList Spanish
  beyond the global lists). That is a separate piece of work.
- Translating websites, or the content of PDFs and drawings.
- Mac, Linux, iOS.

## Anti-goals (failure even if it works)

- Text no reviewer has read reaching a family's release build.
- English or Spanish getting worse: a missing string, a Spanish mark going stale for no real change,
  or a slower start.
- The Lens badge saying "safe" in any language (safe / seguro / sûr / sicher / sicuro / آمن / בטוח /
  安全 / 安全 / 안전). The rule already holds for English and Spanish.
- A page in Arabic or Hebrew where a web address, a number or a PIN reads backwards.
- Brisk sending anything new to an outside service. Language changes only the Accept-Language header
  and the search region, as today.

## Constraints (from the project)

- The catalogues live in `ui/shared/l10n/<code>.ftl`. They are read by `ui/shared/l10n.ts` (Vite
  `?raw` imports) and by `brisk_core::l10n` (Rust `Lang`, `Catalog`). The language lists (`Lang::ALL`,
  `LangCode`, `LANG_NAMES`, `CHAINS`, `INTL_LOCALE`) exist in both and must agree.
- `brisk://` pages get their language from `scheme.rs` `localize_html`, which today writes
  `lang="<code>" dir="ltr"`.
- The review gate is `scripts/l10n_review.py`, with marks in `data/l10n-reviewed.txt`, run by
  `scripts/bundle.ps1`. The marks are also built into the browser (`l10n_runtime.rs` `MARKS`).
- CEF 158. Chromium ships the `.pak` locales: ar, de, fr, he, it, ja, ko, pt-BR, pt-PT, zh-CN.
- The drawing tool (Excalidraw) ships pt-BR, pt-PT, fr-FR, de-DE, it-IT, ar-SA, he-IL, zh-CN, ja-JP
  and ko-KR.
- Inno Setup 6 ships official BrazilianPortuguese, Portuguese, French, German, Italian, Arabic,
  Hebrew, Japanese and Korean files. For Simplified Chinese it has only the community file
  (`ChineseSimplified.isl` from Inno Setup's unofficial translations page).
- The Allo font is Latin only.
- Tests: the Rust tests through PowerShell with `dev-env.ps1`; `cd ui && npm test && npm run build`;
  `python -I scripts/test_l10n_review.py`. The clippy warning count stays at 9.
- The owner approves each task, step by step.

## Approaches considered

- **A. All nine in one delivery.** One review, but a very large one, and no reviewer can start until
  all of it is done. Rejected.
- **B. Two batches: the gate change and the western languages, then right to left, CJK and the
  eastern languages. Chosen.** It follows the owner's order. The Batch 1 reviewers work while Batch 2
  is built, and a problem in the right-to-left work cannot hold back the western languages.
- **C. Three steps (the gate change alone first).** Tidier, but the first step gives a family
  nothing. Rejected.

## Design

### 1. Languages and codes (both batches)

| Code | Selector name (never translated) | Chain | Chromium | Excalidraw | `Intl` locale | Inno file |
|---|---|---|---|---|---|---|
| pt-BR | Português (Brasil) | pt-BR, en | pt-BR | pt-BR | pt-BR | BrazilianPortuguese.isl |
| pt-PT | Português (Portugal) | pt-PT, pt-BR, en | pt-PT | pt-PT | pt-PT | Portuguese.isl |
| fr | Français | fr, en | fr | fr-FR | fr-FR | French.isl |
| de | Deutsch | de, en | de | de-DE | de-DE | German.isl |
| it | Italiano | it, en | it | it-IT | it-IT | Italian.isl |
| ar | العربية | ar, en | ar | ar-SA | ar (Latin digits: `ar-u-nu-latn`, builder's call below) | Arabic.isl |
| he | עברית | he, en | he | he-IL | he-IL | Hebrew.isl |
| zh-Hans | 中文（简体） | zh-Hans, en | zh-CN | zh-CN | zh-CN | ChineseSimplified.isl (vendored) |
| ja | 日本語 | ja, en | ja | ja-JP | ja-JP | Japanese.isl |
| ko | 한국어 | ko, en | ko | ko-KR | ko-KR | Korean.isl |

The selector lists English, the Spanish ones, then the rest in the table's order. All catalogues
except `pt-PT` are complete translations. `pt-PT` holds only the lines Portugal says differently, as
`es-ES` does.

**Following Windows** (`lang_for_windows`), when the user has not chosen a language:

- `pt-PT` for Portugal and the African and Asian countries that follow its norm (PT, AO, MZ, CV, GW,
  ST, TL). Other `pt` locales get `pt-BR`.
- Any `fr`, `de` or `it` locale gets `fr`, `de` or `it`.
- `ar` gets `ar`; `he` and the old code `iw` get `he`.
- `zh` with region CN or SG, or script Hans, gets `zh-Hans`.
- `ja` gets `ja`; `ko` gets `ko`.
- Traditional Chinese locales (TW, HK, MO, or script Hant) stay on English until `zh-Hant` exists.
  This is Claude's call (see Calls made below).
- A language not shipped in this build counts as unknown, so it gets English.

**Accept-Language:** for a language with variants (Spanish, Portuguese, Chinese) the chosen
variant's own region always wins (`pt-BR` on a `pt-PT` Windows gives `pt-BR,pt,en`). For a language
without variants, the Windows region when the Windows locale is the same language (fr on fr-CA gives
`fr-CA,fr,en`), otherwise the language's default region (`fr-FR,fr,en`).
Simplified Chinese gives `zh-CN,zh,en`. This extends today's Spanish rule.

**Search region:** `search_region` gains the DuckDuckGo regions for the new locales: at least
`xa-ar`, `il-he`, `cn-zh`, `jp-jp`, `kr-kr`, `ca-fr`, `be-fr`, `ch-fr`, `at-de`, `ch-de`. The builder
takes the rest from DuckDuckGo's published region list. No new network traffic.

### 2. Draft or shipped (Batch 1)

A language is **shipped** in a build when every catalogue in its chain, its installer file and its
portable README have a current mark. English is always shipped. (Spanish has no marks yet: the
owner's review of PR #8 is still to come.)

Installer and README files per language (answered from the builder check, Claude's call):
- A language uses its own `installer/brisk-<code>.isl` and `installer/README-portable-<code>.txt`
  when they exist, otherwise those of the next language in its chain. `es-AR` and `es-ES` use the
  `es` files, as today (one "spanish" installer entry). `pt-PT` gets its own `[Languages]` entry
  (`Portuguese.isl` plus a complete two-message `brisk-pt-PT.isl`, since Inno's Portugal file
  differs anyway) and shares the `pt-BR` README.
- So the files that gate a language are: the catalogues in its chain, plus the installer file and
  README it resolves to.

- `l10n_review.py --shipped` prints the shipped language codes, one per line.
  `l10n_review.py --check` keeps its meaning for the files it is given.
- `bundle.ps1` still exits 1, as today, when any Spanish file lacks a current mark ("A release
  bundle ships only Spanish the owner has reviewed."). For the new languages it no longer exits; it
  computes the shipped list, prints "Shipping:
  …" and "Left out (no current review): …", and passes the list to both builds:
  - to Vite as `VITE_BRISK_LANGS`; `l10n.ts` drops the others from `LANG_NAMES` and the selector, and
    `toCode` treats them as unknown;
  - to cargo as `BRISK_LANGS` (`option_env!`); `Lang::ALL`, or the runtime view of it, drops the
    others, and `Lang::from_code` and `lang_for_windows` treat them as unknown.

  A saved setting naming a language that is not shipped falls back to following Windows. Whether
  the catalogue text of a left-out language is also dropped from the release, or only hidden, is
  the builder's call. Hidden is enough for the anti-goal, since no code path can select it.
- Without the variables (any dev build or test run), every language is available, and drafts show
  "(draft)" after their name. A language counts as a draft when it lacks a current mark. How a dev build
  learns that (a build script hashing as `l10n_review.py` does, or a generated file the review script
  writes) is the builder's call; Rust and TS must read the same list.
- `release.ps1` passes the shipped list to ISCC (`/D` defines). The `[Languages]` entries and the
  portable README copies are included only for shipped languages.

### 3. Reviewers and marks (Batch 1)

- The mark line gains an optional reviewer: `<path> <date> sha256:<hex> <reviewer>`. A line without
  one is the owner's, so today's Spanish lines stay valid. The reviewer is a short handle or initials
  the reviewer agrees to. It goes into a public repository, so no full name or email unless the
  reviewer asks for it.
- `l10n_review.py <path> --reviewer <handle>` marks a file. The owner (or Claude, on the owner's
  word) runs it once the reviewer's corrections are in. The review flow: the reviewer reads the draft
  in a test build and in the file, then sends corrections; they are applied; then the mark.
- `REVIEWED` in `l10n_review.py` grows to every new catalogue, installer file and README. Each one
  hashes against its English source, as today. `pt-PT` hashes like `es-ES`: its own messages plus
  the English messages with the same ids.
- New `docs/l10n/reviewer-guide.md` (English): what Brisk is, who reads it (parents, teachers,
  children), the register to use (warm and plain, the polite form used by each language's schools
  and public services), how to read a draft build, and a glossary of the fixed terms: adult in
  charge (the "parent" rule from Spanish), PIN, Family page, Lens, Shield, blocked page, and the
  never-word for "safe" in each language.

### 4. The western catalogues (Batch 1)

- Claude drafts `pt-BR`, `pt-PT`, `fr`, `de`, `it`, plus `installer/brisk-<code>.isl` and
  `installer/README-portable-<code>.txt` for each.
- Tests, extending the Spanish ones:
  - every complete catalogue has every `en.ftl` id, and no id that `en.ftl` lacks;
  - every message uses exactly the variables its English message uses;
  - `pt-PT` holds only ids that `pt-BR` has;
  - no Lens message contains its language's never-word.
- German runs about 30% longer than English. The pseudo-locale gains about 40% expansion (padding
  inside the ⟦⟧), so the page tests catch clipping before a reviewer does. The exact padding is the
  builder's call.
- `draw/lang.ts` `excalidrawLangCode` maps every new code (table above).

### 5. Right to left (Batch 2)

- `localize_html` writes `dir="rtl"` for `ar` and `he`, and `dir="ltr"` otherwise. `setLang` also
  sets `document.documentElement.dir` (and `lang`) on a live switch. Today it sets only the words.
- The topbar address field, PIN fields, web addresses, domains, file names, numbers in tables and
  code-like text stay left to right. They use `dir="ltr"` or `<bdi>`/`dir="auto"` inside a sentence.
  The elements that carry `data-l10n-data` are the list to check.
- Fluent isolation marks (`useIsolating`) are turned on for `ar` and `he` only, in both TS and Rust,
  so a site name inside a sentence cannot flip the word order. English and Spanish stay as they are.
- The PDF viewer: the page canvas and the document itself are not mirrored. Only the tools around
  them follow the page direction. The drawing tool is set to `ar-SA` or `he-IL` and handles its own
  direction.
- Tests: every `brisk://` page served in `ar` or `he` has `dir="rtl"`; `setLang("he")` sets `dir`;
  a sentence holding a domain keeps the domain intact. The logical-CSS test from Spanish already
  guards new CSS.
- The installer: Inno's Arabic and Hebrew files carry `RightToLeft=yes` already. The README files
  are plain text.

### 6. Fonts and CJK text (Batch 2)

In `ui/shared/brand.css`, next to the existing `:root:lang(...)` font block, for both the UI and
the display font:

| Language | Font stack |
|---|---|
| ar, he | "Segoe UI", Tahoma, sans-serif |
| zh-Hans | "Microsoft YaHei UI", "Microsoft YaHei", sans-serif |
| ja | "Yu Gothic UI", "Meiryo UI", sans-serif |
| ko | "Malgun Gothic", sans-serif |

Allo is dropped entirely for these five, not left first in the stack: mixing Allo's Latin with
another script's letters looks broken. CJK pages get `line-break: strict` for Japanese and no
italic for emphasis (bold instead). Line height and letter spacing are tuned by eye on the
checklist. The existing test `fonts_are_chosen_by_language_in_one_place` grows to cover these.

### 7. The eastern catalogues (Batch 2)

- Claude drafts `ar`, `he`, `zh-Hans`, `ja`, `ko`, plus their installer files and READMEs. The same
  tests as Batch 1 apply.
- Arabic plurals use all six CLDR forms where a count appears. Fluent selects them through
  `Intl.PluralRules` in TS and `intl_pluralrules` in Rust. One test per side checks that Arabic
  picks distinct forms for 0, 1, 2, 3, 11 and 100.
- The community `ChineseSimplified.isl` is copied into `installer/` with its notice. It is listed
  under the `zh-Hans` reviewer's files, because it ships to families too.

### 8. Measurements and checks (both batches)

- Warm start stays within the Spanish measurements (about 535–593 ms). The added catalogues grow the
  UI bundle. The bundle size before and after goes in `docs/manual-checklist.md`.
- `docs/manual-checklist.md` gains a section per batch, for the owner's on-screen checks:
  - per language: the setup, the Family page, the block page, the PIN, the panel, the PDF tools and
    the drawing tool;
  - for `ar` and `he`: mirroring, and addresses not reversed;
  - for CJK: fonts rendering, with no blank boxes.
- The README "Languages" section lists the languages and explains draft versus shipped.

## Left to the builder

- How the shipped list reaches the Rust and TS lists (generated module, `option_env!`, Vite
  `define`), as long as one list feeds both and a test checks they agree.
- Whether left-out catalogues are dropped from the release bundle or only made unreachable.
- The pseudo-locale expansion amount.
- The full DuckDuckGo region table, beyond the regions named above.
- Task order and boundaries inside each batch.

## Calls made (Claude's, for the owner to check)

- Traditional Chinese Windows locales follow English, not Simplified Chinese, until `zh-Hant`
  exists.
- African and Asian Portuguese locales follow `pt-PT`.
- Arabic dates and numbers use Latin digits (`ar-u-nu-latn`), the common choice for interface text
  in schools and apps. The Arabic reviewer may overrule it.
- Test builds show drafts with "(draft)"; release builds never do.
- Each mark records a reviewer handle, not a full name, because the repository is public.
- Allo is dropped entirely for Arabic, Hebrew and the CJK languages.
