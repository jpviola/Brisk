# Brisk languages, Batch 1 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Brisk gains Brazilian Portuguese (plus a Portugal file of differences), French, German and Italian, and a release ships only the new languages a native reviewer has signed off, while English and Spanish stay required.

**Architecture:** `scripts/l10n_review.py` becomes the single source of truth. It holds one language table, accepts marks that name a reviewer, and writes `ui/shared/l10n/status.txt` (each language marked shipped or draft). Rust (`brisk_core::l10n`) and TS (`ui/shared/l10n.ts`) both read that file. A release build, flagged by `BRISK_RELEASE` / `VITE_BRISK_RELEASE`, hides draft languages; a dev build shows them with "(draft)". The installer and portable README include only shipped languages, using defines the same script prints.

**Tech Stack:** Rust (fluent-bundle), TypeScript + Vite + Vitest (jsdom), Python 3 (stdlib only), PowerShell, Inno Setup 6.

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-more-languages-design.md` (sections 1–4 and 8 are this batch).

## Global Constraints

- Branch `2026-12-23-languages-batch1`, created from `2026-12-23-languages`. Never commit to `main`; the owner merges.
- The owner approves each task, step by step.
- Commit messages end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Rust tests only through PowerShell: `. ./scripts/dev-env.ps1` first, never cargo from Git Bash. The target dir is `C:/brisk-build/target`.
- Clippy warnings stay at 9: `pwsh -NoProfile -Command '. ./scripts/dev-env.ps1 *> $null; cargo clippy --workspace --all-targets -q 2>&1 | Select-String "^warning" | Measure-Object | % Count'`.
- UI: `cd ui && npm test && npm run build`. Python: `python -I scripts/test_l10n_review.py`.
- Keep each file's line endings (check CRLF vs LF before and after an edit).
- Codes, chains and selector names exactly as in the table below (from spec §1).
- **English and Spanish are required:** a release with any Spanish file lacking a current mark is refused, as today. Only the new languages are left out.
- The Lens badge never says "safe" in any language. Never-words: pt `segur`, fr `sûr|sans danger`, de `sicher`, it `sicur`, es `segur`, en `safe`.
- A reviewer's name in a mark is a short handle or initials, never an email.
- Brisk sends nothing new to outside services: only Accept-Language and the search region change with language.

| Code | Selector name | Chain | Chromium | Excalidraw | `Intl` | Inno `Name` | Inno messages | README |
|---|---|---|---|---|---|---|---|---|
| pt-BR | Português (Brasil) | pt-BR, en | pt-BR | pt-BR | pt-BR | brazilianportuguese | `compiler:Languages\BrazilianPortuguese.isl,brisk-pt-BR.isl` | README-portable-pt-BR.txt |
| pt-PT | Português (Portugal) | pt-PT, pt-BR, en | pt-PT | pt-PT | pt-PT | portuguese | `compiler:Languages\Portuguese.isl,brisk-pt-PT.isl` | README-portable-pt-BR.txt (shared) |
| fr | Français | fr, en | fr | fr-FR | fr-FR | french | `compiler:Languages\French.isl,brisk-fr.isl` | README-portable-fr.txt |
| de | Deutsch | de, en | de | de-DE | de-DE | german | `compiler:Languages\German.isl,brisk-de.isl` | README-portable-de.txt |
| it | Italiano | it, en | it | it-IT | it-IT | italian | `compiler:Languages\Italian.isl,brisk-it.isl` | README-portable-it.txt |

Selector order: English, the three Spanish, then the table's order.

**Drafting register** (Claude's calls; the reviewer guide says each reviewer may overrule them): pt-BR uses *você*. pt-PT avoids pronouns and uses Portugal's words (ecrã, ficheiro, transferir, palavra-passe only if needed). fr uses *vous*. de uses *du* (consumer apps and schools). it uses *tu*. "parent" is always the adult in charge: pt "adulto responsável", fr "adulte responsable", de "verantwortliche erwachsene Person", it "adulto responsabile". Brisk, Lens, Shield and PIN stay as they are.

## Review Focus

1. **A saved setting naming a draft language, read by a release build** (for example, a dev build saved `"language":"fr"` and then a release is installed). Expected: Brisk follows Windows and does not crash or show untranslated ids. Test: Task 6, `release_ignores_a_draft_language_in_settings`.
2. **The status file going stale after an English edit**, so a language looks shipped although its mark no longer matches. Expected: the repo test fails until `--write-status` runs, and `bundle.ps1` always rewrites the file before building. Test: Task 1, `test_repo_status_is_current`.
3. **Old three-field mark lines** (`<path> <date> sha256:<hex>`, no reviewer). Expected: they still count, and marking again keeps the owner as reviewer. Test: Task 1, `test_old_marks_without_reviewer_still_count`.
4. **A Windows locale of a Portuguese-speaking country other than Brazil or Portugal** (pt-AO, pt-MZ). Expected: `pt-PT`. Test: Task 6, `windows_locale_new_languages`.
5. **German and French strings running much longer than English** and clipping in the side panel or setup. Expected: the pseudo-locale expands text by about 40%, so the page tests show clipping risks as overlong text before a reviewer sees them. Test: Task 2, `pseudo mode wraps and lengthens the English text`.

---

### Task 1: Review script: language table, reviewer marks, status file, reviewer guide

**Files:**
- Modify: `scripts/l10n_review.py`
- Modify: `scripts/test_l10n_review.py`
- Create: `ui/shared/l10n/status.txt` (generated by the script)
- Create: `docs/l10n/reviewer-guide.md`

**Interfaces:**
- Produces:
  - `LANGUAGES: dict[str, Language]` in the table's order, where `Language` is a NamedTuple `(chain: list[str], isl: str, readme: str, inno: str | None)`. `chain` lists the catalogue codes without `en`. `isl` and `readme` are repo paths. `inno` is the `[Languages]` `Name` (`None` for es-AR and es-ES, which ride on `spanish`). Spanish entries: es → (["es"], installer/brisk-es.isl, installer/README-portable-es.txt, "spanish"); es-AR → (["es-AR","es"], same isl, same readme, None); es-ES likewise.
  - `REQUIRED = ("es", "es-AR", "es-ES")`.
  - `REVIEWED: dict[str, str]` (reviewed file → English source) is built from `LANGUAGES`. Every catalogue maps to `en.ftl`, every isl to `installer/brisk-en.isl`, every readme to `installer/README-portable.txt`.
  - `files_for(code: str) -> list[str]`: the catalogues of its chain plus its isl and readme, without duplicates.
  - `status(root: Path) -> dict[str, bool]`: code → shipped (every file in `files_for(code)` has a current mark).
  - `status_text(root: Path) -> str`: the status file's exact contents (below).
  - `marks(root) -> dict[str, tuple[str, str, str]]`: path → (date, hex, reviewer). The reviewer is `"owner"` when a line has three fields.
  - `mark(root, rel, date, reviewer: str = "owner")` writes `<path> <date> sha256:<hex>` for the owner and adds ` <reviewer>` for anyone else, then rewrites `ui/shared/l10n/status.txt`.
  - CLI:
    - `--check` checks only the files of `REQUIRED` languages (message unchanged: "the Spanish isn't reviewed").
    - `--write-status` rewrites status.txt and prints `Shipping: en, …` and `Left out (no current review): …`.
    - `--inno-defines` prints one `/DLang<Id>` per shipped language with an `inno` name. `<Id>` is the code without the hyphen, first letters capitalised: `LangEs`, `LangPtBR`, `LangPtPT`, `LangFr`, `LangDe`, `LangIt`.
    - `--readmes` prints the distinct README paths of shipped languages.
    - `<path> --reviewer <handle>` marks with a reviewer. A handle must match `^[A-Za-z0-9._-]{1,32}$`; anything else, an `@` for example, is an argparse error.
- Status file format (LF, UTF-8, no BOM):
  ```
  # Generated by scripts/l10n_review.py from data/l10n-reviewed.txt. Do not edit.
  # <code> shipped|draft: shipped means every file the language uses has a current review.
  es draft
  es-AR draft
  ...
  ```
  One line per code in `LANGUAGES` order. English is never listed.

- [ ] **Step 1: Create the branch.** `git switch -c 2026-12-23-languages-batch1` from `2026-12-23-languages`.
- [ ] **Step 2: Write the failing tests** in `scripts/test_l10n_review.py`, using its existing temp-repo fixture:
  ```python
  def test_reviewer_is_recorded(self):
      l10n_review.mark(self.root, "ui/shared/l10n/es.ftl", "2027-01-02", reviewer="mb")
      self.assertTrue(self.marks_text().splitlines()[-1].endswith(" mb"))
      self.assertEqual(l10n_review.marks(self.root)["ui/shared/l10n/es.ftl"][2], "mb")

  def test_old_marks_without_reviewer_still_count(self):
      self.write_marks("ui/shared/l10n/es.ftl 2026-12-30 sha256:" + l10n_review.digest(self.root, "ui/shared/l10n/es.ftl"))
      self.assertEqual(l10n_review.marks(self.root)["ui/shared/l10n/es.ftl"][2], "owner")

  def test_variant_ships_only_with_its_base(self):
      # mark pt-PT's catalogue, isl and the shared readme, but not pt-BR.ftl
      ...
      self.assertFalse(l10n_review.status(self.root)["pt-PT"])
      # then mark pt-BR.ftl
      self.assertTrue(l10n_review.status(self.root)["pt-PT"])

  def test_check_covers_only_required_languages(self):
      # all Spanish files marked, no fr files at all
      self.assertEqual(l10n_review.check(self.root), [])

  def test_status_file_lists_every_language_in_order(self):
      lines = [l for l in l10n_review.status_text(self.root).splitlines() if not l.startswith("#")]
      self.assertEqual([l.split()[0] for l in lines], list(l10n_review.LANGUAGES))

  def test_inno_defines_only_for_shipped(self):
      # only Spanish marked
      self.assertEqual(self.run_cli("--inno-defines").split(), ["/DLangEs"])

  def test_bad_reviewer_handle_is_refused(self):
      with self.assertRaises(SystemExit):
          l10n_review.main(["ui/shared/l10n/es.ftl", "--reviewer", "a@b.example", "--root", str(self.root)])

  def test_repo_status_is_current(self):
      repo = Path(__file__).resolve().parent.parent
      self.assertEqual((repo / "ui/shared/l10n/status.txt").read_text(encoding="utf-8"), l10n_review.status_text(repo),
                       "run python -I scripts/l10n_review.py --write-status")
  ```
  Add any fixture helpers the tests need (`write_marks`, `marks_text`, `run_cli`). The fixture must create the pt-BR/pt-PT/fr/de/it files that the language table names (small stand-ins). The existing ten tests keep passing.
- [ ] **Step 3: Run the tests to see them fail.** `python -I scripts/test_l10n_review.py`. Expected: the new tests fail (AttributeError on `status`, `LANGUAGES`, and so on); the old ten pass.
- [ ] **Step 4: Implement** the Interfaces above in `scripts/l10n_review.py`. Update the module docstring, which today says "Brisk's Spanish", to describe every language and the reviewer field. Update the comment header in `data/l10n-reviewed.txt` to show the optional reviewer.
- [ ] **Step 5: Generate the status file.** `python -I scripts/l10n_review.py --write-status`. Expected: every code `draft`, since nothing is marked yet. The new-language files don't exist yet; `status()` treats a missing file as unmarked.
- [ ] **Step 6: Write `docs/l10n/reviewer-guide.md`** (English, about one page):
  - what Brisk is and who reads it (parents, teachers, children 6–14);
  - the register per language, with the drafting calls from Global Constraints marked as "yours to change";
  - the glossary (adult in charge, PIN, Family page, Lens, Shield, blocked page) and the never-word for "safe";
  - how to read a draft (a test build shows the language with "(draft)"; the files `ui/shared/l10n/<code>.ftl`, `installer/brisk-<code>.isl`, `installer/README-portable-<code>.txt`);
  - how to send corrections, and that the owner then runs `python -I scripts/l10n_review.py <path> --reviewer <handle>` for each file;
  - that the handle is public.
- [ ] **Step 7: Run the tests to see them pass.** `python -I scripts/test_l10n_review.py`. Expected: OK, 18 tests.
- [ ] **Step 8: Commit** `scripts/l10n_review.py scripts/test_l10n_review.py ui/shared/l10n/status.txt data/l10n-reviewed.txt docs/l10n/reviewer-guide.md` with the message "l10n review: language table, reviewer marks, status file".

### Task 2: Catalogue tests cover every file; longer pseudo text

**Files:**
- Modify: `crates/brisk-core/src/l10n.rs` (tests module only)
- Create: `ui/tests/catalogues.test.ts`
- Modify: `ui/shared/l10n.ts` (pseudo only), `ui/tests/l10n.test.ts`

**Interfaces:**
- Produces:
  - The Rust test helper `catalogue_files() -> Vec<(String, String)>` reads every `*.ftl` in `ui/shared/l10n/` at test time (`env!("CARGO_MANIFEST_DIR")/../../ui/shared/l10n`).
  - `const VARIANT_BASE: [(&str, &str); 3] = [("es-AR","es"), ("es-ES","es"), ("pt-PT","pt-BR")]`.
  - A file not in `VARIANT_BASE` is complete. Later tasks add catalogues without touching these tests.

- [ ] **Step 1: Write the failing tests.**
  - Rust: replace `files()`, `base_spanish_has_every_english_message` and `variants_only_override_base_messages` with:
    - `every_complete_catalogue_has_every_english_message`;
    - `complete_catalogues_have_no_extra_messages`;
    - `variants_only_override_their_base`;
    - `translations_use_the_english_variables`, `every_file_parses` and `no_parenthesised_plurals`, all over `catalogue_files()`;
    - `every_catalogue_file_is_a_known_language`, which asserts each file stem is `en` or a `Lang` code, or is listed in a `const PENDING: &[&str] = &["pt-BR","pt-PT","fr","de","it"]` that Task 6 empties.
  - TS `ui/tests/catalogues.test.ts`: load `import.meta.glob("../shared/l10n/*.ftl", { query: "?raw", import: "default", eager: true })`. For every catalogue, take each message whose id starts with `lens-`, lowercased; it must not match the never-word of its language (`NEVER: Record<string, RegExp>` with en `/safe/`, es `/segur|safe/`, pt `/segur|safe/`, fr `/sûr|sans danger|safe/`, de `/sicher|safe/`, it `/sicur|safe/`, keyed by the code's language part). The test fails if a catalogue's language has no `NEVER` entry.
  - TS `ui/tests/l10n.test.ts`: change the pseudo test to `test("pseudo mode wraps and lengthens the English text", () => { initL10n("x-pseudo"); expect(t("lang-menu")).toBe("⟦Language…~~~~⟧"); })`.
- [ ] **Step 2: Run them to see the right failures.** The Rust tests (`t.ps1 -p brisk-core l10n`) pass, because they are a refactor over existing files: confirm the count went up and none was lost. To check that the new checks really catch errors, temporarily add `zz-test = x` to `es.ftl`, see `complete_catalogues_have_no_extra_messages` fail, then remove it. Vitest `npx vitest run tests/l10n.test.ts tests/catalogues.test.ts`: the pseudo test fails ("⟦Language…⟧"); the catalogue test passes.
- [ ] **Step 3: Implement the pseudo padding** in `ui/shared/l10n.ts` `t()`: `⟦${text}${"~".repeat(Math.ceil(text.length * 0.4))}⟧`.
- [ ] **Step 4: Run the full UI suite and the core tests.** `cd ui && npm test`, and `t.ps1 -p brisk-core`. Expected: all pass. If a page test compared exact pseudo strings, update its expected value to the padded form. `expectLocalized` only checks for ⟦⟧.
- [ ] **Step 5: Commit** with the message "l10n tests: every catalogue file, longer pseudo text".

### Task 3: Brazilian and European Portuguese drafts

**Files:**
- Create: `ui/shared/l10n/pt-BR.ftl` (complete), `ui/shared/l10n/pt-PT.ftl` (differences only)
- Create: `installer/brisk-pt-BR.isl`, `installer/brisk-pt-PT.isl` (UTF-8 with BOM, `[CustomMessages]` DesktopIcon and StartBrisk, a two-line comment header like `brisk-es.isl`)
- Create: `installer/README-portable-pt-BR.txt` (translation of `installer/README-portable.txt`, same line endings)
- Modify: `ui/shared/l10n/status.txt` (regenerated)

**Interfaces:**
- Consumes: the Task 2 catalogue tests and the Task 1 status file.

- [ ] **Step 1: Draft `pt-BR.ftl`.** Translate every message of `en.ftl` in the same order, with the same ids, the same `## ` section comments, the same variables, and Fluent selectors for plurals (never "(s)"). Use a header comment like `es.ftl`'s: "Português do Brasil (você): a base do português de Portugal". Follow the register and glossary in Global Constraints.
- [ ] **Step 2: Draft `pt-PT.ftl`.** Only the messages Portugal words differently (vocabulary: ecrã, ficheiro, transferir, separador, telemóvel; pronoun-free imperatives where pt-BR uses *você*). Header: "Português de Portugal: só o que difere de pt-BR.ftl".
- [ ] **Step 3: Draft the two isl files and the pt-BR README.**
- [ ] **Step 4: Run the catalogue tests.** `t.ps1 -p brisk-core l10n` and `cd ui && npx vitest run tests/catalogues.test.ts`. Expected: pass. A failure names the file and id: fix the draft, not the test.
- [ ] **Step 5: Regenerate the status file.** `python -I scripts/l10n_review.py --write-status` (both still draft), then `python -I scripts/test_l10n_review.py` → OK.
- [ ] **Step 6: Commit** with the message "Portuguese drafts (Brazil, Portugal)".

### Task 4: French draft

As Task 3, for `fr`: `ui/shared/l10n/fr.ftl` (complete, *vous*), `installer/brisk-fr.isl`, `installer/README-portable-fr.txt`. Use French typography: a non-breaking space (U+00A0) before `: ; ? !` and inside « ». Same steps 4–6. Commit message "French draft".

### Task 5: German and Italian drafts

As Task 3, for `de` (*du*; nouns capitalised; compound words allowed, but keep button labels short) and `it` (*tu*): `ui/shared/l10n/{de,it}.ftl`, `installer/brisk-{de,it}.isl`, `installer/README-portable-{de,it}.txt`. Same steps 4–6. Commit message "German and Italian drafts".

### Task 6: Rust: the new languages, draft or shipped

**Files:**
- Modify: `crates/brisk-core/src/l10n.rs`, `crates/brisk-core/src/settings.rs` (tests), `crates/brisk/src/l10n_runtime.rs`

**Interfaces:**
- Consumes: `ui/shared/l10n/status.txt` (Task 1 format) and the five catalogues (Tasks 3–5).
- Produces (in `brisk_core::l10n`):
  - `Lang` gains `PtBr, PtPt, Fr, De, It`. `Lang::ALL: [Lang; 9]` is in selector order. `code()`, `chain()` and `native_name()` follow the table; `built_in` adds the five catalogues via `include_str!`.
  - `pub const RELEASE: bool = option_env!("BRISK_RELEASE").is_some();`
  - `pub fn drafts_in(status: &str) -> Vec<&str>`: the codes on `<code> draft` lines (comments and blank lines ignored).
  - `impl Lang { pub fn is_draft(self) -> bool }`: true when `drafts_in(STATUS)` holds its code (`STATUS = include_str!` of status.txt; English is never a draft).
  - `pub fn selectable_in(status: &str, release: bool) -> Vec<Lang>`: `ALL`, minus drafts when `release`.
  - `pub fn selectable() -> Vec<Lang>`: `selectable_in(STATUS, RELEASE)`.
  - `Lang::from_code(s)` returns `None` for a language not in `selectable()`. `lang_for_windows(locale)` returns `Lang::En` when its pick is not selectable. Both are built on testable `from_code_in(s, &[Lang])` and `lang_for_windows_in(locale, &[Lang])`.
  - `lang_for_windows` rules: `pt` with region PT, AO, MZ, CV, GW, ST or TL → `PtPt`, any other `pt` → `PtBr`; any `fr` / `de` / `it` → `Fr` / `De` / `It`; Traditional Chinese and every other language → `En`.
  - `chromium_locale` follows the table.
  - `accept_languages`: pt-BR → `"pt-BR,pt,en"`, pt-PT → `"pt-PT,pt,en"`. For fr, de and it: `"<l>-<R>,<l>,en"`, where R is the Windows region when the Windows language is the same, else FR / DE / IT.
  - `search_region` adds `("fr","CA") → "ca-fr"`, `("fr","BE") → "be-fr"`, `("fr","CH") → "ch-fr"`, `("de","AT") → "at-de"`, `("de","CH") → "ch-de"`.

- [ ] **Step 1: Write the failing tests** in `l10n.rs` tests:
  ```rust
  #[test] fn windows_locale_new_languages() {
      let all = Lang::ALL;
      for (loc, want) in [("pt-BR", Lang::PtBr), ("pt-PT", Lang::PtPt), ("pt-AO", Lang::PtPt), ("pt-MZ", Lang::PtPt),
                          ("pt-CV", Lang::PtPt), ("pt", Lang::PtBr), ("fr-CA", Lang::Fr), ("fr-FR", Lang::Fr),
                          ("de-AT", Lang::De), ("it-CH", Lang::It), ("zh-TW", Lang::En)] {
          assert_eq!(lang_for_windows_in(loc, &all), want, "{loc}");
      }
      assert_eq!(lang_for_windows_in("fr-FR", &[Lang::En, Lang::Es]), Lang::En, "a hidden language counts as unknown");
  }
  #[test] fn release_hides_drafts() {
      let status = "# x\nes shipped\nes-AR shipped\nes-ES shipped\npt-BR draft\npt-PT draft\nfr shipped\nde draft\nit draft\n";
      assert_eq!(selectable_in(status, true), vec![Lang::En, Lang::Es, Lang::EsAr, Lang::EsEs, Lang::Fr]);
      assert_eq!(selectable_in(status, false), Lang::ALL.to_vec());
  }
  #[test] fn release_ignores_a_draft_language_in_settings() {
      let shown = selectable_in("de draft\n", true);
      assert_eq!(from_code_in("de", &shown), None);
      assert_eq!(from_code_in("DE", &Lang::ALL), Some(Lang::De));
  }
  #[test] fn new_chains_and_locales() {
      assert_eq!(Lang::PtPt.chain(), &["pt-PT", "pt-BR", "en"]);
      assert_eq!(chromium_locale(Lang::PtPt), "pt-PT");
      assert_eq!(accept_languages(Lang::Fr, "fr-CA"), "fr-CA,fr,en");
      assert_eq!(accept_languages(Lang::Fr, "en-US"), "fr-FR,fr,en");
      assert_eq!(accept_languages(Lang::PtBr, "pt-PT"), "pt-BR,pt,en");
      assert_eq!(search_region("de-AT"), "at-de");
  }
  #[test] fn catalog_pt_pt_falls_back_to_brazil() {
      // an id pt-PT.ftl lacks comes from pt-BR, not English
      let c = Catalog::new(Lang::PtPt);
      assert_ne!(c.t("lang-menu", &[]), Catalog::new(Lang::En).t("lang-menu", &[]));
  }
  ```
  Also extend `codes_round_trip` and `fallback_chains` to all nine languages. Empty `PENDING` (Task 2). In `settings.rs`, change `unknown_language_in_settings_follows_windows` to use `"xx"` instead of `"fr"`.
- [ ] **Step 2: Run them to see them fail.** `t.ps1 -p brisk-core l10n`. Expected: compile errors (missing variants and functions).
- [ ] **Step 3: Implement** the Interfaces. In `l10n_runtime.rs`, replace `SPANISH_FILES` and `spanish_reviewed` (and its test) with a log line from `lang.is_draft()`: `"l10n: <code> is a draft (no current review)"`. `MARKS` is no longer needed there; remove it.
- [ ] **Step 4: Run the Rust suites and clippy.** `t.ps1 -p brisk-core`, `t.ps1 -p brisk`, then the clippy count. Expected: all pass, clippy 9.
- [ ] **Step 5: Commit** with the message "Rust: Portuguese, French, German, Italian; release hides drafts".

### Task 7: UI: the new languages in the menu, setup and drawing tool

**Files:**
- Modify: `ui/shared/l10n.ts`, `ui/setup/setup.ts`, `ui/topbar/menu.ts`, `ui/draw/lang.ts`
- Modify: `ui/tests/l10n.test.ts`, `ui/tests/lens.test.ts`, `ui/tests/pages-l10n.test.ts`, `ui/tests/setup.test.ts` or `ui/tests/menu.test.ts` (whichever already covers the language list)

**Interfaces:**
- Consumes: status.txt and the catalogues; Rust's codes (Task 6) must match.
- Produces (in `ui/shared/l10n.ts`):
  - `LangCode` adds `"pt-BR" | "pt-PT" | "fr" | "de" | "it"`, and `LANG_NAMES`, `TEXTS`, `CHAINS` and `INTL_LOCALE` follow the table. `LANG_NAMES` stays the raw names.
  - `export function draftsIn(status: string): Set<string>`.
  - `export function selectableIn(drafts: Set<string>, release: boolean): LangCode[]`.
  - `export function selectableLangs(): LangCode[]`: the status file via `?raw`, with release from `import.meta.env.VITE_BRISK_RELEASE === "1"`.
  - `export function langLabel(code: LangCode): string`: `LANG_NAMES[code]`, plus `" (draft)"` when it is a draft and this is not a release. The marker is not translated; it is a test-build marker.
  - `toCode` returns only selectable codes.
- `excalidrawLangCode(lang: LangCode)` returns `"es-ES" | "pt-BR" | "pt-PT" | "fr-FR" | "de-DE" | "it-IT" | "en"`.

- [ ] **Step 1: Write the failing tests.**
  - `l10n.test.ts`:
    - `selectableIn(new Set(["fr","de"]), true)` excludes fr and de and keeps en and es;
    - `selectableIn(…, false)` has all nine;
    - `initL10n("pt-PT")`: a message pt-PT.ftl lacks comes from pt-BR (pick an id pt-PT.ftl doesn't override and expect pt-BR's text);
    - `langLabel("fr")` ends with " (draft)" while fr is a draft in status.txt.
  - `lens.test.ts`: the existing "no Spanish wording says safe" test loops over every `LangCode` with its never-word (the Task 2 table).
  - `pages-l10n.test.ts`: `excalidrawLangCode("pt-PT") === "pt-PT"`, `("de") === "de-DE"`.
  - The setup and menu language lists show nine entries in selector order, with labels from `langLabel`.
- [ ] **Step 2: Run them to see them fail.** `cd ui && npx vitest run tests/l10n.test.ts tests/lens.test.ts tests/pages-l10n.test.ts tests/setup.test.ts tests/menu.test.ts`. Expected: failures on the missing exports and codes.
- [ ] **Step 3: Implement.** `setup.ts` and `menu.ts` build their lists from `selectableLangs()` and `langLabel()`. Add `/// <reference types="vite/client" />` or an `env.d.ts` entry if `import.meta.env` is not typed yet.
- [ ] **Step 4: Run the full UI suite and the build.** `cd ui && npm test && npm run build`. Expected: all pass; the build succeeds.
- [ ] **Step 5: Commit** with the message "UI: Portuguese, French, German, Italian; drafts labelled".

### Task 8: Release: refuse without Spanish, leave out drafts, installer and README

**Files:**
- Modify: `scripts/bundle.ps1`, `scripts/release.ps1`, `installer/brisk.iss`
- Modify: `README.md` (Languages section), `docs/manual-checklist.md`

**Interfaces:**
- Consumes: the Task 1 CLI (`--check`, `--write-status`, `--inno-defines`, `--readmes`).

- [ ] **Step 1: Edit `bundle.ps1`.**
  - Keep the `--check` gate and its message.
  - After it, run `python -I scripts/l10n_review.py --write-status` and show its output.
  - Set `$env:BRISK_RELEASE = '1'` and `$env:VITE_BRISK_RELEASE = '1'` for the npm build and cargo build steps, and remove both in a `finally`.
- [ ] **Step 2: Edit `brisk.iss` `[Languages]`.**
  - Keep english as is.
  - Wrap spanish in `#ifdef LangEs`.
  - Add the five rows from the table, each in `#ifdef Lang<Id>`.
  - Update the comment (ShowLanguageDialog stays auto).
- [ ] **Step 3: Edit `release.ps1`.**
  - Pass the lines from `l10n_review.py --inno-defines` to ISCC.
  - Replace the two fixed README copies with `installer/README-portable.txt` plus every path from `--readmes`.
- [ ] **Step 4: Verify the installer compiles with every language.**
  - Run, with a scratch output folder: `& $iscc /Q /DCompression=zip/1 /DSourceDir=<any existing bundle or a scratch folder with brisk.exe stand-in> /DIconFile=<ico> /DLangEs /DLangPtBR /DLangPtPT /DLangFr /DLangDe /DLangIt /O<scratch> installer\brisk.iss`. Expected: exit 0.
  - Then compile with no `Lang*` defines. Expected: exit 0, English only.
  - Delete both outputs.
- [ ] **Step 5: Verify the gate.** With the Spanish marks missing (as now), `pwsh -NoProfile -File scripts/bundle.ps1` exits 1 with "A release bundle ships only Spanish the owner has reviewed." before building anything. Do not run a full bundle.
- [ ] **Step 6: Update the docs.**
  - README "Languages": list the languages, explain draft versus shipped and that English and Spanish are required, and link `docs/l10n/reviewer-guide.md`.
  - `docs/manual-checklist.md`: add a section "Languages, Batch 1 (2026-12-23)". Per new language, check that the setup, the Family page, the block page, the PIN, the panel, the PDF tools and the drawing tool all read in that language, with "(draft)" in a test build. Check German text in the side panel and setup for clipping. Check that a release-flagged build hides draft languages. Record the UI bundle size before and after this batch (`ui/dist/assets` total).
- [ ] **Step 7: Run every suite.** Python tests, `t.ps1 -p brisk-core`, `t.ps1 -p brisk`, `cd ui && npm test && npm run build`, clippy count. Expected: all green, clippy 9.
- [ ] **Step 8: Commit** with the message "Release: required Spanish, drafts left out, installer and README per language".

## After the last task

- Measure the warm start once with a dev build in a fresh data folder: it stays within 535–593 ms. Note the number in `docs/manual-checklist.md`.
- Final whole-branch review, then a PR from `2026-12-23-languages-batch1` to `2026-12-23-languages`. The PR body lists the reviewer steps per language and the drafting calls.
