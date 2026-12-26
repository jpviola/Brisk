# Brisk languages, Batch 2 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Brisk gains Arabic, Hebrew, Simplified Chinese, Japanese and Korean as draft languages. Arabic and Hebrew read right to left, and each script gets a Windows font that has its letters. As in Batch 1, a release ships a language only after a native reviewer signs it off.

**Architecture:**
- **Drafts and the release gate.** The five catalogues are drafted first, under the Batch 1 catalogue tests. The language lists (`scripts/l10n_review.py`, Rust `Lang`, TS `LangCode`) then gain all five in one task, because the status-file agreement tests from Batch 1 make the three lists change together. The fail-closed release gate from Batch 1 hides them until they are marked.
- **Right to left.**
  - Pages get `dir` from the language: `scheme.rs` when served, `setLang` on a live switch.
  - Fluent isolation marks are turned on for `ar` and `he`. A `t_name` / `tPlain` variant keeps those marks out of file names.
  - Every element that shows data (addresses, names, user text) gets an explicit `dir`.
- **Fonts.** `ui/shared/brand.css` gets one `:lang()` font block per script.

**Tech Stack:** Rust (fluent-bundle 0.16), TypeScript + Vite + Vitest (jsdom), Python 3 (stdlib only), PowerShell, Inno Setup 6.

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-more-languages-design.md` (sections 1, 5, 6, 7 and 8 are this batch; sections 2–4 were Batch 1 and are already built).

## Global Constraints

- **Branch** `2026-12-24-languages-batch2`, created from `2026-12-23-languages-batch1`. Never commit to `main`; the owner merges.
- **The owner approves each task**, step by step.
- **Commit messages** end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Rust tests** run only through PowerShell, with `. ./scripts/dev-env.ps1` first; never run cargo from Git Bash.
- **Clippy warnings stay at 9.**
- **Test commands:**
  - UI: `cd ui && npm test && npm run build`.
  - Python: `python -I scripts/test_l10n_review.py`.
- **Line endings:** keep each file's line endings. Catalogues are LF. Installer `.isl` files are UTF-8 with BOM and LF.
- **Codes, chains and names** exactly as in the table below (from spec §1).
- **English and Spanish stay required.** A release offers English plus only the languages marked shipped; an unlisted or unmarked language stays hidden (Batch 1's fail-closed gate).
- **The Lens badge never says "safe" in any language.** New never-words:
  - ar `آمن`
  - he `בטוח`
  - zh-Hans `安全`
  - ja `安全`
  - ko `안전`
- **A reviewer's name in a mark** is a short handle or initials, never an email.
- **Brisk sends nothing new to outside services.** Only Accept-Language and the search region change with language.
- **Arabic numerals:** Arabic dates and numbers use Latin digits (`ar-u-nu-latn`), a Claude call the Arabic reviewer may overrule.
- **Traditional Chinese** (TW, HK, MO, or script Hant) stays English until `zh-Hant` exists.

| Code | Selector name | Chain | Chromium | Excalidraw | `Intl` | Accept-Language default | Inno `Name` | Inno messages | README |
|---|---|---|---|---|---|---|---|---|---|
| ar | العربية | ar, en | ar | ar-SA | ar-u-nu-latn | ar-SA | arabic | `compiler:Languages\Arabic.isl,brisk-ar.isl` | README-portable-ar.txt |
| he | עברית | he, en | he | he-IL | he-IL | he-IL | hebrew | `compiler:Languages\Hebrew.isl,brisk-he.isl` | README-portable-he.txt |
| zh-Hans | 中文（简体） | zh-Hans, en | zh-CN | zh-CN | zh-CN | zh-CN (always) | chinesesimplified | `ChineseSimplified.isl,brisk-zh-Hans.isl` (vendored, in `installer/`) | README-portable-zh-Hans.txt |
| ja | 日本語 | ja, en | ja | ja-JP | ja-JP | ja-JP | japanese | `compiler:Languages\Japanese.isl,brisk-ja.isl` | README-portable-ja.txt |
| ko | 한국어 | ko, en | ko | ko-KR | ko-KR | ko-KR | korean | `compiler:Languages\Korean.isl,brisk-ko.isl` | README-portable-ko.txt |

**Selector order:** English, the three Spanish, the Batch 1 languages (pt-BR, pt-PT, fr, de, it), then this table's order.

**Accept-Language:**
- zh-Hans always gives `zh-CN,zh,en`.
- ar, he, ja and ko follow the Batch 1 rule for languages without variants:
  - Windows' region when Windows is in the same language, for example `ar-EG,ar,en`;
  - otherwise the default above, for example `ar-SA,ar,en`.

**Drafting register** (Claude's calls; each reviewer may overrule them):

| Language | Register | "Parent" (the adult in charge) |
|---|---|---|
| ar | Modern Standard Arabic, polite plural address avoided; plain imperative singular | ولي الأمر |
| he | Plural or infinitive forms that avoid gender where Hebrew allows (for example "יש להזין…") | מבוגר אחראי |
| zh-Hans | 您 only in the few direct-address lines; otherwise no pronoun | 家长或监护人 (short form 家长 in labels) |
| ja | です/ます | 保護者 |
| ko | 합니다 style; 해요 in short hints | 보호자 |

Brisk, Lens, Shield and PIN stay in Latin letters.

## Review Focus

1. **A web address or a PIN typed on an Arabic or Hebrew page reads backwards** (the spec's anti-goal). Expected: the address bar, PIN fields, page-number fields and every element showing a domain, address or file name stay left to right. Test: Task 4, `rtl_pages_keep_addresses_and_pins_ltr`, plus the `expectLocalized` check that every data element has a `dir`.
2. **A file Brisk names in Arabic or Hebrew carries invisible isolation marks** (U+2066–U+2069) once isolation is on. Examples: exported notes, "pages 1-3", "edited", and a drawing's default name. Expected: file names never contain them. Test: Task 4, `names_have_no_isolation_marks` (Rust) and `tPlain strips isolation marks` (TS).
3. **A Windows locale written with a script or an old code** (`zh-Hans` with no region, `zh-Hant-SG`, `zh-HK`, `iw-IL`). Expected:
   - zh-Hans and zh-CN/SG give Simplified Chinese.
   - Hant, TW, HK and MO give English.
   - iw gives Hebrew.

   Test: Task 3, `windows_locale_eastern_languages`.
4. **A live switch from Hebrew back to a left-to-right language leaves the page mirrored.** Expected: `setLang` sets `dir` both ways. Test: Task 4, `setLang sets the page direction both ways`.
5. **Chinese, Japanese or Korean text falling into Allo's Latin-only font,** which shows wrong glyphs or blank boxes. Expected: the five eastern font blocks name only Windows fonts that have the script, never Allo. Test: Task 5, `fonts_are_chosen_by_language_in_one_place`.

---

### Task 1: Arabic and Hebrew drafts

**Files:**
- Create: `ui/shared/l10n/ar.ftl`, `ui/shared/l10n/he.ftl` (complete; same ids, order, `## ` comments and variables as `en.ftl`).
- Create: `installer/brisk-ar.isl`, `installer/brisk-he.isl` (UTF-8 with BOM, LF, two-line comment header, `[CustomMessages]` DesktopIcon and StartBrisk).
- Create: `installer/README-portable-ar.txt`, `installer/README-portable-he.txt` (LF).
- Modify: `crates/brisk-core/src/l10n.rs` (catalog_tests `PENDING`), `ui/tests/catalogues.test.ts` (`NEVER` gains ar, he, zh, ja, ko).

**Interfaces:**
- Consumes: the Batch 1 catalogue tests (Rust `catalog_tests`, TS `catalogues.test.ts`).
- Produces: `PENDING = &["ar", "he", "zh-Hans", "ja", "ko"]`, which Task 3 empties. The TS `NEVER` map is keyed by the code's language part:

  ```ts
  ar: /آمن|safe/, he: /בטוח|safe/, zh: /安全|safe/, ja: /安全|safe/, ko: /안전|safe/
  ```

- [ ] **Step 1: Extend the tests.**
  - Add the five codes to `PENDING`.
  - Add the five entries to `NEVER`.
  - Run `t.ps1 -p brisk-core l10n` and `cd ui && npx vitest run tests/catalogues.test.ts`.
  - Expected: both pass. No new file exists yet; this proves the additions alone break nothing.
- [ ] **Step 2: Draft `ar.ftl`.**
  - Header: "العربية الفصحى: كل رسائل en.ftl بالمتغيرات نفسها. مسودة بانتظار المراجعة."
  - Every message with a count uses the six CLDR plural forms (`[zero]`, `[one]`, `[two]`, `[few]`, `[many]`, `*[other]`), where English has a selector or a count. That covers `rust-pdf-range-no-such-page`, `pin-locked`, `tools-reminders-due`, `pdf-selected` and `pdf-saved-files`.
  - Words in Latin script inside Arabic sentences (Brisk, PIN, PDF, file types) stay Latin.
- [ ] **Step 3: Draft `he.ftl`.**
  - Header: "עברית: כל ההודעות של en.ftl עם אותם משתנים. טיוטה הממתינה לבדיקה."
  - Use `[one]`, `[two]` and `*[other]` where a count appears.
- [ ] **Step 4: Draft the two isl files and READMEs.**
  - Do not add `RightToLeft` to `brisk-*.isl`: Inno's own Arabic.isl and Hebrew.isl set it.
- [ ] **Step 5: Run the catalogue tests.**
  - Run `t.ps1 -p brisk-core l10n` and `cd ui && npx vitest run tests/catalogues.test.ts`.
  - Expected: pass. A failure names the file and id: fix the draft, not the test.
- [ ] **Step 6: Commit** "Arabic and Hebrew drafts".

### Task 2: Chinese, Japanese and Korean drafts

**Files:**
- Create: `ui/shared/l10n/zh-Hans.ftl`, `ja.ftl`, `ko.ftl` (complete).
- Create: `installer/brisk-zh-Hans.isl`, `brisk-ja.isl`, `brisk-ko.isl`.
- Create: `installer/README-portable-zh-Hans.txt`, `-ja.txt`, `-ko.txt`.
- Create: `installer/ChineseSimplified.isl`, vendored from `https://raw.githubusercontent.com/jrsoftware/issrc/main/Files/Languages/Unofficial/ChineseSimplified.isl`. Keep its bytes, BOM and line endings as downloaded; never edit them.
- Modify: `THIRD-PARTY-NOTICES.txt`. Add a section for the file: its source URL, its maintainer line as written in the file's header, and the Inno Setup licence it is distributed under.

**Interfaces:**
- Consumes: Task 1's `PENDING` and `NEVER`.

- [ ] **Step 1: Draft `zh-Hans.ftl`, `ja.ftl` and `ko.ftl`.**
  - Same rules as Task 1.
  - Plurals: zh, ja and ko have only `other`. Write a message with a count as a plain sentence with `{ $count }`, with no selector, because the variables test needs only the same variables.
  - Use full-width punctuation (，。：？) in zh-Hans and ja. Korean uses spaces and Latin punctuation.
  - Headers:
    - zh-Hans: "简体中文：en.ftl 的全部消息，变量相同。草稿，等待审校。"
    - ja: "日本語：en.ftl のすべてのメッセージ（同じ変数）。下書き、レビュー待ち。"
    - ko: "한국어: en.ftl의 모든 메시지, 같은 변수. 검토 대기 중인 초안."
- [ ] **Step 2: Draft the three isl files and the three READMEs.**
- [ ] **Step 3: Vendor `ChineseSimplified.isl`.**
  - Download it with `curl -fsSL -o` to a scratch folder.
  - Read its header: a translation file only, with no `[Code]` section and nothing but `[LangOptions]`, `[Messages]` and `[CustomMessages]`.
  - Copy it to `installer/`.
  - Add the notice.
  - Expected: `grep -c "^\[Code\]" installer/ChineseSimplified.isl` prints 0.
- [ ] **Step 4: Run the catalogue tests** as in Task 1, Step 5. Expected: pass.
- [ ] **Step 5: Commit** "Chinese, Japanese and Korean drafts".

### Task 3: The five languages in every language list

**Files:**
- Modify: `scripts/l10n_review.py`, `scripts/test_l10n_review.py`, `ui/shared/l10n/status.txt` (regenerated).
- Modify: `crates/brisk-core/src/l10n.rs`.
- Modify: `ui/shared/l10n.ts`, `ui/draw/lang.ts`.
- Modify: `ui/tests/l10n.test.ts`, `ui/tests/lens.test.ts`, `ui/tests/pages-l10n.test.ts`, `ui/tests/topbar-page.test.ts`.

**Interfaces:**
- Consumes: the Task 1–2 catalogues; Batch 1's `shipped_in` / `selectable_in` / `from_code_in` / `lang_for_windows_in` (Rust) and `shippedIn` / `selectableIn` / `labelIn` (TS).
- Produces:
  - `Language` (Python) gains `extra: tuple[str, ...] = ()`: files the language also needs, reviewed against themselves (their "English source" is the file itself, so a mark goes stale only when the file changes).
  - The `zh-Hans` entry is `_lang(["zh-Hans"], "zh-Hans", "zh-Hans", "chinesesimplified")` with `extra=("installer/ChineseSimplified.isl",)`. `files_for` appends `extra`.
  - Rust `Lang` gains `Ar, He, ZhHans, Ja, Ko`. `Lang::ALL: [Lang; 14]` in selector order.
  - TS `LangCode` gains `"ar" | "he" | "zh-Hans" | "ja" | "ko"`. `LANG_NAMES`, `TEXTS`, `CHAINS` and `INTL_LOCALE` follow the table.
  - `excalidrawLangCode` returns `"ar-SA" | "he-IL" | "zh-CN" | "ja-JP" | "ko-KR"` for them.
  - `lang_for_windows` rules:
    - `ar` → `Ar`;
    - `he` or `iw` → `He`;
    - `zh`: script `Hant`, or region TW, HK or MO → `En`; script `Hans`, or region CN or SG → `ZhHans`; any other `zh` → `En`;
    - `ja` → `Ja`; `ko` → `Ko`.

    The script is the subtag of four letters. Add a private `fn script(locale: &str) -> String` beside `parts()`.
  - `search_region` adds:
    - `("ar", _) → "xa-ar"`
    - `("he", "IL") → "il-he"`
    - `("zh", "CN") → "cn-zh"`
    - `("zh", "TW") → "tw-tzh"`
    - `("zh", "HK") → "hk-tzh"`
    - `("ja", "JP") → "jp-jp"`
    - `("ko", "KR") → "kr-kr"`

- [ ] **Step 1: Write the failing tests.**
  - **Python** (`test_l10n_review.py`):
    - `files_for("zh-Hans")` ends with `"installer/ChineseSimplified.isl"`.
    - A mark on it goes stale when its bytes change and stays current when only `en.ftl` changes.
    - `--inno-defines` with every eastern file marked prints `/DLangAr /DLangHe /DLangZhHans /DLangJa /DLangKo`.
  - **Rust** (`l10n.rs` tests):

  ```rust
  #[test] fn windows_locale_eastern_languages() {
      let all = Lang::ALL;
      for (loc, want) in [("ar-EG", Lang::Ar), ("ar", Lang::Ar), ("he-IL", Lang::He), ("iw-IL", Lang::He),
                          ("zh-CN", Lang::ZhHans), ("zh-SG", Lang::ZhHans), ("zh-Hans", Lang::ZhHans),
                          ("zh-Hans-HK", Lang::ZhHans), ("zh-TW", Lang::En), ("zh-HK", Lang::En), ("zh-MO", Lang::En),
                          ("zh-Hant-SG", Lang::En), ("ja-JP", Lang::Ja), ("ko-KR", Lang::Ko)] {
          assert_eq!(lang_for_windows_in(loc, &all), want, "{loc}");
      }
  }
  #[test] fn eastern_chains_and_locales() {
      assert_eq!(chromium_locale(Lang::ZhHans), "zh-CN");
      assert_eq!(accept_languages(Lang::ZhHans, "zh-SG"), "zh-CN,zh,en");
      assert_eq!(accept_languages(Lang::Ar, "ar-EG"), "ar-EG,ar,en");
      assert_eq!(accept_languages(Lang::Ar, "en-US"), "ar-SA,ar,en");
      assert_eq!(accept_languages(Lang::Ja, "ja"), "ja-JP,ja,en");
      assert_eq!(search_region("ar-EG"), "xa-ar");
      assert_eq!(search_region("zh-TW"), "tw-tzh");
  }
  #[test] fn arabic_plurals_pick_six_forms() {
      let c = Catalog::new(Lang::Ar);
      let forms: std::collections::BTreeSet<String> = [0.0, 1.0, 2.0, 3.0, 11.0, 100.0].iter()
          .map(|n| c.t("pin-locked", &[("minutes", Arg::Num(*n))])).collect();
      assert_eq!(forms.len(), 6, "{forms:?}");
  }
  ```

  - Also in Rust:
    - Extend `codes_round_trip` (names list) and `fallback_chains` to fourteen languages.
    - Change `windows_locale_variants`' `"zh-Hans-CN"` case to expect `Lang::ZhHans`.
    - Empty `PENDING`.
  - **TS:**
    - `l10n.test.ts`:
      - `selectableIn(new Set(), false)` has fourteen codes in selector order;
      - Arabic `pin-locked` gives six distinct texts for 0, 1, 2, 3, 11 and 100;
      - `formatDate` in `ar` uses Latin digits (`/[0-9]/` matches and `/[٠-٩]/` does not).
    - `lens.test.ts`: the never map gains the five entries.
    - `pages-l10n.test.ts`: `excalidrawLangCode("zh-Hans") === "zh-CN"`, `("he") === "he-IL"`.
    - The setup and menu list tests expect fourteen codes.
- [ ] **Step 2: Run them to see them fail.**
  - Python: `python -I scripts/test_l10n_review.py`.
  - Rust: `t.ps1 -p brisk-core l10n`.
  - TS: `cd ui && npx vitest run tests/l10n.test.ts tests/lens.test.ts tests/pages-l10n.test.ts tests/topbar-page.test.ts`.
  - Expected: failures on the missing languages.
- [ ] **Step 3: Implement the Interfaces.**
  - Then run `python -I scripts/l10n_review.py --write-status`. Expected: all five appear as `draft`.
  - Rust `built_in` gains the five catalogues via `include_str!`.
- [ ] **Step 4: Run every suite.**
  - Python; `t.ps1 -p brisk-core`; `t.ps1 -p brisk`; `cd ui && npm test && npm run build`; the clippy count.
  - Expected: all pass, clippy 9. The Batch 1 agreement tests (`status_file_lists_every_language`, both sides) pass with fourteen.
- [ ] **Step 5: Commit** "Arabic, Hebrew, Chinese, Japanese, Korean in the language lists".

### Task 4: Right to left

**Files:**
- Modify: `crates/brisk-core/src/l10n.rs`, `crates/brisk/src/scheme.rs`, `crates/brisk/src/l10n_runtime.rs`, `crates/brisk/src/pdf_bridge.rs`, `crates/brisk-core/src/tools/notes.rs`.
- Modify: `ui/shared/l10n.ts`, `ui/tests/l10n-helpers.ts`, every UI file that sets `data-l10n-data` (listed in Step 3), `ui/topbar/index.html`, `ui/shared/pinpad.ts`, `ui/pdf/tools.ts`, `ui/pdf/editor.ts`, `ui/draw/list.ts`.
- Test: `ui/tests/l10n.test.ts`, `ui/tests/pages-l10n.test.ts`, the `scheme.rs` tests, the `l10n.rs` tests.

**Interfaces:**
- **Rust:**
  - `impl Lang { pub fn is_rtl(self) -> bool }`: true for `Ar` and `He`.
  - `Catalog` sets `set_use_isolating(lang.is_rtl())` on every bundle in the chain.
  - `Catalog::t_name(&self, id, args) -> String`: `t` with U+2066–U+2069 removed.
  - `l10n_runtime::t_name` wraps it.
  - `localize_html` writes `dir="rtl"` when `lang.is_rtl()`.
- **TS:**
  - `export function dirOf(code: LangCode): "rtl" | "ltr"`.
  - `FluentBundle(code, { useIsolating: dirOf(lang) === "rtl" })`.
  - `setLang` sets `document.documentElement.dir = dirOf(lang)`; pseudo mode leaves `dir` alone, as it does `lang`.
  - `export function tPlain(id, args?): string`: `t` with U+2066–U+2069 removed.
  - `export function markData<T extends Element>(el: T, dir: "ltr" | "auto"): T`: sets `data-l10n-data` and `dir`, and replaces each direct `setAttribute("data-l10n-data", "")`.

- [ ] **Step 1: Write the failing tests.**
  - **Rust `scheme.rs`:** `localize_html(html, Lang::He)` gives `<html lang="he" dir="rtl">`; `Lang::ZhHans` gives `dir="ltr"`. Also `served_pages_carry_the_language` for `Lang::Ar`.
  - **Rust `l10n.rs`:**
    - `isolation_only_in_rtl`: `Catalog::new(Lang::He).t("rust-search-for", query="example.com")` contains `"\u{2068}example.com\u{2069}"`; `Lang::Es` has no U+2068.
    - `names_have_no_isolation_marks`: `t_name` for `rust-notes-export-file` and `rust-pdf-name-pages` in `Ar` contains no char in U+2066–U+2069.
  - **TS `l10n.test.ts`:**
    - "setLang sets the page direction both ways": `setLang("he")` → `dir === "rtl"`; `setLang("en")` → `"ltr"`; `setLang("ar")` → `"rtl"`.
    - "a sentence holding a domain keeps it whole": `initL10n("he")`; `t("adspin-heading", { site: "example.com" })` contains `"\u2068example.com\u2069"`; in `es` it contains no `\u2068`.
    - "tPlain strips isolation marks": `initL10n("ar")`; `tPlain("draw-default-name", { date: "2026-12-24 10:00" })` has none of U+2066–U+2069.
  - **TS `pages-l10n.test.ts`**, `rtl_pages_keep_addresses_and_pins_ltr`:
    - Render setup, the block page, the Family page and the PDF tools in `he`.
    - Every `input.pin`, the block page's `.domain`, the PDF document name and the `split-ranges` / `numbers-start` inputs have `dir="ltr"`.
    - `topbar/index.html`'s `#address` has `dir="ltr"` in the file itself.
    - The PDF page editor's `.page-view` has `dir="ltr"`. It holds the page image and the overlay where text, pictures and signatures are placed, so the page itself is never mirrored (spec §5).
  - **`l10n-helpers.ts` `expectLocalized`** also asserts that every `[data-l10n-data]` element has `dir` equal to `"ltr"` or `"auto"`. Every existing page test then checks it.
- [ ] **Step 2: Run them to see them fail.**
  - Rust: `t.ps1 -p brisk-core l10n`, `t.ps1 -p brisk scheme`.
  - TS: `cd ui && npx vitest run`.
  - Expected: the new tests fail, and the existing page tests fail on the `dir` assertion.
- [ ] **Step 3: Implement.**
  - **Data elements use `markData(el, "ltr")`** for: the block page's `.domain`, the Family page's site entries, `pageSite` in the panel, the links in notes and reminders, the PDF document name, and the logo (svg and word).
  - **Every other data element uses `markData(el, "auto")`:** page titles, note and reminder text, times, drawing names, tab titles, suggestions, update notes, form values, the signature preview, and the language names in the setup list and the ⋯ menu.
  - **`dir="ltr"` is set on** `#address` (in `topbar/index.html`), the pin pad's `input.pin`, the `split-ranges` input, the `numbers-start` input, and `.page-view` in `pdf/editor.ts`. The editor bar, tools and fields panel around it follow the page direction.
  - **File names use the plain variants:**
    - Rust `t` → `t_name` at `pdf_bridge.rs`'s name calls (`rust-pdf-name-*`, lines 79, 92–94, 484, 492, 503, 509, 517, 706) and `notes.rs` (`rust-notes-export-file`, `rust-notes-export-title`).
    - TS `draw/list.ts`'s default name uses `tPlain`.
- [ ] **Step 4: Run every suite.**
  - `t.ps1 -p brisk-core`, `t.ps1 -p brisk`, `cd ui && npm test && npm run build`, the clippy count.
  - Expected: all pass, clippy 9. The existing `no_physical_directions_in_css` and `pointing_icons_flip_in_rtl` still pass.
- [ ] **Step 5: Commit** "Right to left for Arabic and Hebrew; data stays left to right".

### Task 5: Fonts for Arabic, Hebrew and CJK

**Files:**
- Modify: `ui/shared/brand.css`, `ui/tests/brand.test.ts`.

**Interfaces:**
- Produces: in `brand.css`, after the existing default block, one block per row. Each sets both `--font-ui` and `--font-display` to the same stack:

  | Selector | Stack |
  |---|---|
  | `:root:lang(ar), :root:lang(he)` | `"Segoe UI", Tahoma, sans-serif` |
  | `:root:lang(zh-Hans)` | `"Microsoft YaHei UI", "Microsoft YaHei", sans-serif` |
  | `:root:lang(ja)` | `"Yu Gothic UI", "Meiryo UI", sans-serif`, plus `line-break: strict` on `:root:lang(ja) body` |
  | `:root:lang(ko)` | `"Malgun Gothic", sans-serif` |

  Plus `:root:lang(zh-Hans) :is(em, i), :root:lang(ja) :is(em, i), :root:lang(ko) :is(em, i) { font-style: normal; font-weight: 700; }`.

  Update the comment above the blocks.

- [ ] **Step 1: Write the failing test.** Rewrite `fonts_are_chosen_by_language_in_one_place`:
  - The `--font-ui` blocks are exactly five.
  - The first holds `:lang(en)` and `:lang(es)`.
  - The other four selectors are as in the table.
  - None of those four mentions `Allo`.
  - Each sets `--font-display` too.
  - `brandCss` matches `/:root:lang\(ja\) body\s*{[^}]*line-break: strict/` and the em rule.
- [ ] **Step 2: Run it to see it fail.** `cd ui && npx vitest run tests/brand.test.ts`. Expected: FAIL (one block).
- [ ] **Step 3: Implement** the blocks.
- [ ] **Step 4: Run** `cd ui && npm test && npm run build`. Expected: pass.
- [ ] **Step 5: Commit** "Fonts for Arabic, Hebrew, Chinese, Japanese and Korean".

### Task 6: Installer, docs and the full check

**Files:**
- Modify: `installer/brisk.iss`, `README.md` (Languages), `docs/manual-checklist.md`.

**Interfaces:**
- Consumes: Task 3's `--inno-defines` ids (`LangAr`, `LangHe`, `LangZhHans`, `LangJa`, `LangKo`) and `--readmes`.
- No script changes. `release.ps1` already copies whatever `--readmes` prints, and ISCC finds `ChineseSimplified.isl` next to `brisk.iss`.

- [ ] **Step 1: Edit `brisk.iss` `[Languages]`.**
  - Add the five rows from the table, each in `#ifdef Lang<Id>`.
  - While editing the block, fix the two Batch 1 deferred items there:
    - The comment: with `ShowLanguageDialog=auto` the dialog appears only when Windows' language matches none of the included languages.
    - Put the `portuguese` row before `brazilianportuguese`, so a pt-AO or pt-MZ Windows gets Portugal's installer like the app. pt-BR still matches its own entry exactly.
- [ ] **Step 2: Compile the installer** with every `Lang*` define (Batch 1's six plus these five), and again with none.
  - Use a scratch folder with a stand-in `brisk.exe` and `scripts/exe_icon.py --ico`, as in Batch 1's Task 8.
  - Expected: exit 0 both times. Delete the outputs.
- [ ] **Step 3: Update the docs.**
  - **README "Languages":**
    - list the fourteen languages;
    - add the Windows rules for ar, he/iw and zh (Simplified vs Traditional), ja and ko;
    - say that Arabic and Hebrew read right to left with addresses and PINs left to right;
    - name the fonts;
    - add the vendored `ChineseSimplified.isl` to the zh-Hans reviewer's files.
  - **`docs/manual-checklist.md`: a section "Languages, Batch 2 (2026-12-24)".**
    - Per language: the setup, the Family page, the block page, the PIN, the panel, the PDF tools and the drawing tool read in the language, with "(draft)" in a test build.
    - For ar and he:
      - the whole top bar and every page mirror;
      - back and forward point the right way;
      - an address, a PIN and a page number read left to right;
      - a sentence with a site name keeps its word order.
    - For zh-Hans, ja and ko: the fonts render with no blank boxes, and Japanese lines don't break before small kana.
    - A Windows set to zh-TW stays English.
    - The UI bundle size before and after (`ui/dist/assets` total).
- [ ] **Step 4: Run every suite.**
  - Python, `t.ps1 -p brisk-core`, `t.ps1 -p brisk`, `cd ui && npm test && npm run build`, the clippy count.
  - Expected: all green, clippy 9.
- [ ] **Step 5: Commit** "Installer and docs for the eastern languages".

## After the last task

- **Warm start.** Measure it on a dev build in a fresh data folder, as in Batch 1, with three fresh-folder starts. It stays within 535–593 ms. Note the numbers in `docs/manual-checklist.md`.
- **Final review and PR.** Run a whole-branch review, then open a PR from `2026-12-24-languages-batch2` to `2026-12-23-languages-batch1`. The PR body lists the reviewer steps per language, including `ChineseSimplified.isl` for zh-Hans, and the drafting calls.
