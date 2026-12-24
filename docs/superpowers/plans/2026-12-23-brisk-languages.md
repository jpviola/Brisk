# Brisk in Spanish (language versions) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every word Brisk shows comes from Fluent files in English, Spanish (Latin American base), Spanish (Argentina, voseo) and Spanish (Spain). The language follows Windows, can be set at setup and from the ⋯ menu, and a release refuses Spanish the owner hasn't reviewed.

**Architecture:**
- **Pure core:** a `l10n` module in brisk-core holds:
  - the language choice and its mappings (Windows locale → language, Chromium locale, Accept-Language, search region);
  - a Fluent `Catalog` for Rust's own text.
- **Shared files:** both sides read the same `.ftl` files in `ui/shared/l10n/`.
- **Interface:** `ui/shared/l10n.ts` gives every page `t()`. The page server rewrites each page's `<html lang>` to the chosen language, so a page draws its first frame already translated.
- **Review gate:** a Python script keeps the owner's reviewed marks in `data/l10n-reviewed.txt`, and `bundle.ps1` refuses stale ones.

**Tech Stack:** Rust (`fluent-bundle` 0.16, `unic-langid` 0.9, CEF 158), TypeScript (`@fluent/bundle` 0.19.1, Vite, Vitest with jsdom), Python 3 (review script), Inno Setup 6.

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-languages-design.md`

## Global Constraints

- **Languages and codes:** `en` (source), `es` (base, Latin American, "tú"), `es-AR` (only lines that differ: voseo), `es-ES` (only lines that differ: Spain's words).
  - Fallback: `es-AR` → `es` → `en`; `es-ES` → `es` → `en`.
- **Windows locale → language:**
  - `es-AR`, `es-UY`, `es-PY` → `es-AR`;
  - `es-ES` → `es-ES`;
  - any other `es-*` → `es`;
  - anything else → `en`.
- **Selector names (never translated):** "English", "Español (Argentina)", "Español (Latinoamérica)", "Español (España)".
- **Chromium locale:** `en` → `en-US`; `es` and `es-AR` → `es-419`; `es-ES` → `es`.
  - With English chosen on a non-English Windows, Chromium stays `en-US` (no mixed screens).
- **Accept-Language:**
  - `es-AR,es,en` (es-AR); `es-419,es,en` (es); `es-ES,es,en` (es-ES); `en-US,en` (English on English Windows);
  - English chosen on another Windows language: `<windows locale>,<its language>,en-US,en` (for example `pt-BR,pt,en-US,en`).
- **Search:** only when the template is the default (`https://duckduckgo.com/?q={query}&kp=1`), append `&kl=<region>` from the Windows locale.
  - Regions: `es-AR` → `ar-es`, `es-MX` → `mx-es`, `es-CL` → `cl-es`, `es-CO` → `co-es`, `es-PE` → `pe-es`, `es-ES` → `es-es`, other `es-*` → `xl-es`, `en-US` → `us-en`, `en-GB` → `uk-en`, `pt-BR` → `br-pt`, `pt-PT` → `pt-pt`, `fr-FR` → `fr-fr`, `de-DE` → `de-de`, `it-IT` → `it-it`, anything else → `wt-wt`.
  - `kp=1` stays. A custom template is never changed.
- **Settings:** `settings.json` gets `"language": null | "en" | "es" | "es-AR" | "es-ES"` (`null` = follow Windows).
  - An unknown value counts as `null`.
  - Not in the sealed family settings. No PIN to change it.
- **When a change applies:**
  - the top bar and setup relabel at once;
  - other open Brisk pages switch when next opened or reloaded (nothing reloads by itself);
  - Chromium's locale and Accept-Language switch at the next start.
- **Fluent:**
  - message ids are kebab-case, prefixed by area (`menu-…`, `adspin-…`, `family-…`, `pdf-…`, `rust-…`);
  - variables keep their English names in every language;
  - plurals use selectors, never "(s)";
  - bidi isolation marks are off for now (`useIsolating: false` / `set_use_isolating(false)`), so text and tests carry no U+2068/U+2069. Right-to-left languages turn them back on.
- **Exact English copy** from earlier specs becomes the `en` message text unchanged. Existing UI tests keep asserting English.
- **New copy:**
  - ⋯ menu "Language…" / es "Idioma…";
  - restart line "Chromium's menus change when Brisk restarts." / es "Los menús de Chromium cambian al reiniciar Brisk.".
- **Spanish style:**
  - RAE punctuation (¿?, ¡!), sentence case, the same tone as the English;
  - `es-AR` uses voseo imperatives and present ("Elegí", "Escribí", "Tocá", "podés");
  - `es-ES` changes only words that differ (ordenador, …) and keeps "tú".
- **Reviewed marks:** in `data/l10n-reviewed.txt`, one line per reviewed file: `<path> <YYYY-MM-DD> sha256:<hex>`.
  - The hash covers the file's text and the English text it translates, normalised (CRLF → LF, trailing whitespace at the end dropped).
  - Reviewed files: `ui/shared/l10n/es.ftl`, `es-AR.ftl`, `es-ES.ftl`, `installer/brisk-es.isl`, `installer/README-portable-es.txt`.
  - Ruling against the spec's "each file starts with" wording: a mark line inside `README-portable-es.txt` would be shown to users. One marks file keeps the same behaviour.
- **Installer:** Inno Setup's own `compiler:Languages\Spanish.isl` as it ships (not reviewed, not gated).
- **Dependencies and licences:**
  - `@fluent/bundle` 0.19.1 (Apache-2.0);
  - `fluent-bundle` 0.16 and `unic-langid` 0.9 (Apache-2.0 / MIT);
  - regenerate THIRD-PARTY-NOTICES with `scripts/notices.py`.
- **Budgets:** optimised warm start stays under 1 s.
- **Line endings:** keep each existing file's line endings; new files LF.
- **Commits** end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Rust tests** run in PowerShell after `. ./scripts/dev-env.ps1`, never from Git Bash.

## Review Focus

1. **`settings.json` holds a language Brisk doesn't know** (a later version's `"fr"`, a hand edit, `"ES-ar"`). Brisk follows Windows and never crashes or shows blank text. Test `unknown_language_in_settings_follows_windows` in Task 1.
2. **Windows reports an odd locale** (`es-419`, `es_AR`, `ES-ar`, `""`, `x-iv`, `zh-Hans-CN`). The mapping still picks a sensible language and region. Test `windows_locale_variants` in Task 1.
3. **A message fails at run time** (a missing variable, an id missing from every file). The person sees the English text, or at worst the id, never an empty label. Tests `t_falls_back_when_a_variable_is_missing` (Rust, Task 2) and `t never returns empty` (TS, Task 2).
4. **The language is switched while the ⋯ menu or the PIN pad is open, with digits typed.** The top bar relabels in place: the pad stays open with its digits, and the menu stays open. Test `switching_language_relabels_open_pin_pad` in Task 4.
5. **The owner saves a reviewed file in Notepad (CRLF) without changing a word.** The mark stays valid. A real change to the Spanish or to the English it covers makes it stale. Test `test_mark_ignores_line_endings` in Task 7.

---

### Task 1: The language choice

**Files:**
- Create: `crates/brisk-core/src/l10n.rs` (choice and mappings only in this task)
- Modify: `crates/brisk-core/src/lib.rs` (`pub mod l10n;`), `crates/brisk-core/src/settings.rs` (`language`)

**Interfaces:**
- Produces:
  - `pub enum Lang { En, Es, EsAr, EsEs }` (Copy, Eq, Debug), with:
    - `const ALL: [Lang; 4]`;
    - `fn code(self) -> &'static str` ("en", "es", "es-AR", "es-ES");
    - `fn from_code(s: &str) -> Option<Lang>` (exact codes, case-insensitive);
    - `fn chain(self) -> &'static [&'static str]` (fallback codes, for example `["es-AR", "es", "en"]`);
    - `fn native_name(self) -> &'static str`.
  - `pub fn lang_for_windows(locale: &str) -> Lang`
  - `pub fn chromium_locale(lang: Lang) -> &'static str`
  - `pub fn accept_languages(lang: Lang, windows_locale: &str) -> String`
  - `pub fn search_region(windows_locale: &str) -> &'static str`
  - `pub fn with_search_region(template: &str, default_template: &str, region: &str) -> String` (appends `&kl=` only to the default)
  - `Settings.language: Option<String>`, and `Settings::lang(&self, windows_locale: &str) -> Lang` (the stored code if known, else `lang_for_windows`)

- [ ] **Step 1: Write the failing tests** in `l10n.rs`, with the Global Constraints' exact values:
  - `windows_locale_maps_to_language`: es-AR/es-UY/es-PY → EsAr, es-ES → EsEs, es-MX → Es, en-US → En, pt-BR → En;
  - `windows_locale_variants`: `es_AR` and `ES-ar` → EsAr, `es-419` → Es, `""`, `x-iv` and `zh-Hans-CN` → En; and `search_region` of `es_AR` is `ar-es` and of `""` is `wt-wt`;
  - `chromium_locales`: En → en-US, Es and EsAr → es-419, EsEs → es;
  - `accept_language_lists`: the four lists, plus `accept_languages(En, "pt-BR") == "pt-BR,pt,en-US,en"`;
  - `search_regions_from_the_table`: every row of the regions list;
  - `region_only_on_the_default_template`: the default gets `&kl=ar-es` appended; a custom template is returned unchanged;
  - `fallback_chains` and `codes_round_trip`.

  In `settings.rs`:
  - `language_defaults_to_following_windows`: an old file without `language` gives `lang("es-AR") == EsAr`;
  - `unknown_language_in_settings_follows_windows`: `"fr"` on es-AR Windows gives EsAr, and `"ES-ar"` is read as es-AR (`from_code` is case-insensitive);
  - `chosen_language_wins`: `"es-ES"` on es-AR Windows gives EsEs.
- [ ] **Step 2: Run them to verify they fail.** Run `cargo test -p brisk-core l10n settings -q`. Expected: compile errors (no `l10n` module).
- [ ] **Step 3: Implement** the Interfaces in `l10n.rs` and `settings.rs`.
  - Normalise a locale by replacing `_` with `-` and comparing case-insensitively on language and region.
  - Unknown → the `else` row.
- [ ] **Step 4: Run them to verify they pass.** Same command. Expected: PASS.
- [ ] **Step 5: Commit** `git add crates/brisk-core && git commit -m "Language choice and its mappings"`.

### Task 2: Fluent catalogues on both sides, and their rules

**Files:**
- Create:
  - `ui/shared/l10n/en.ftl`, `es.ftl`, `es-AR.ftl`, `es-ES.ftl` (this task: a header comment plus the `lang-*` and `restart-*` messages only);
  - `ui/shared/l10n.ts`;
  - `ui/tests/l10n.test.ts`, `ui/tests/l10n-helpers.ts`.
- Modify:
  - `crates/brisk-core/Cargo.toml` (`fluent-bundle = "0.16"`, `unic-langid = "0.9"`);
  - `crates/brisk-core/src/l10n.rs` (`Catalog`, file rules);
  - `ui/package.json` (`@fluent/bundle` 0.19.1).

**Interfaces:**
- Consumes: Task 1's `Lang`, `Lang::chain`.
- Produces:
  - **Rust:**
    - `pub enum Arg<'a> { Str(&'a str), Num(f64) }`;
    - `pub struct Catalog` with `Catalog::new(lang: Lang) -> Catalog` (the built-in files), `Catalog::from_texts(lang: Lang, texts: &[&str]) -> Catalog` (Fluent sources in fallback order; `new` uses it, and tests use it with their own messages), `fn lang(&self) -> Lang` and `fn t(&self, id: &str, args: &[(&str, Arg)]) -> String`.
    - Files come in with `include_str!("../../../ui/shared/l10n/<code>.ftl")`; bundles are built in `chain()` order.
  - **TS** (`ui/shared/l10n.ts`):
    - `type LangCode = "en" | "es" | "es-AR" | "es-ES"`;
    - `initL10n(lang?: string): void` (default `document.documentElement.lang`; unknown → `"en"`; `"x-pseudo"` → pseudo mode);
    - `t(id: string, args?: Record<string, string | number>): string`;
    - `currentLang(): LangCode`;
    - `setLang(lang: string): void` (rebuilds and notifies);
    - `onLangChange(cb: () => void): () => void` (returns unsubscribe);
    - `formatDate(ms: number, options: Intl.DateTimeFormatOptions): string` (uses `currentLang()`);
    - `LANG_NAMES: Record<LangCode, string>`.
    - The files come in with Vite `?raw` imports.
  - **Pseudo mode:** `t()` returns `⟦<english text>⟧`.
  - **Test helper:** `expectLocalized(root: Element): void` in `ui/tests/l10n-helpers.ts`.
    - It fails on any non-blank text node, or `aria-label` / `title` / `placeholder` / `alt` value, not wrapped in `⟦⟧`.
    - It skips subtrees marked `data-l10n-data` (site names, addresses, user content).

- [ ] **Step 1: Write the failing tests.**
  - **Rust** (`l10n.rs`):
    - `every_file_parses`: the four files parse with no Fluent errors;
    - `base_spanish_has_every_english_message`;
    - `variants_only_override_base_messages`: every id in `es-AR` and `es-ES` exists in `es`;
    - `translations_use_the_english_variables`: the same set of `$names` per message in every file;
    - `no_parenthesised_plurals`: no message text contains `(s)` or `(es)`;
    - `catalog_falls_back_along_the_chain`: `Catalog::from_texts(EsAr, &["a = Vos", "a = Tú\nb = Base", "a = You\nb = Base en\nc = Only English"])` gives "Vos", "Base", "Only English" for `a`, `b`, `c`;
    - `t_falls_back_when_a_variable_is_missing`: `from_texts(Es, &["hi = Hola { $name }", "hi = Hi { $name }"])` called without `name` returns non-empty text;
    - `unknown_id_returns_the_id`.
  - **TS** (`l10n.test.ts`):
    - `initL10n("es-AR")` then `t("lang-menu")` gives `"Idioma…"`;
    - an unknown lang gives English;
    - `t never returns empty` for an unknown id (returns the id);
    - pseudo mode wraps;
    - `setLang` calls `onLangChange` subscribers;
    - `formatDate(Date.UTC(2026, 11, 23, 14, 30), {dateStyle: "short"})` in `es-AR` contains `23/12/`;
    - `expectLocalized` fails on a bare text node and passes on a wrapped one and on a `data-l10n-data` subtree.
- [ ] **Step 2: Run them to verify they fail.** Run `cargo test -p brisk-core l10n -q` and `cd ui && npx vitest run tests/l10n.test.ts`. Expected: compile errors / module not found.
- [ ] **Step 3: Implement.**
  - Write the messages `lang-menu` = "Language…" / es "Idioma…" and `restart-chromium` (the exact copy above) in the four files.
  - Implement the Rust `Catalog` and the TS module per the Interfaces, with isolation off.
  - The rule tests read the files from disk via `include_str!`.
- [ ] **Step 4: Run them to verify they pass.** Same commands. Expected: PASS.
- [ ] **Step 5: Commit** `git add crates/brisk-core ui/shared ui/tests ui/package.json ui/package-lock.json && git commit -m "Fluent catalogues for Rust and the interface"`.

### Task 3: The shell speaks the chosen language

**Files:**
- Create: `crates/brisk/src/l10n_runtime.rs`
- Modify:
  - `crates/brisk/Cargo.toml` (windows feature `Win32_Globalization`);
  - `crates/brisk/src/lib.rs` (CEF `locale`, `accept_language_list`);
  - Create `data/l10n-reviewed.txt` (header comment only: what the file is, the line format, "added by scripts/l10n_review.py");
  - `crates/brisk/src/scheme.rs` (rewrite `<html lang="en">`);
  - `crates/brisk-core/src/protocol.rs` (`SetLanguage`, `Language`);
  - `crates/brisk-core/src/pages.rs` (allowed from TopBar and Setup only);
  - `crates/brisk/src/controller.rs`;
  - `crates/brisk-core/src/input.rs` or the caller of `search_url` (region);
  - every Rust file with user-visible text (at least `pdf_bridge.rs`, `tools/reminders.rs` errors, `family/kinds.rs` labels, `trust/tags.rs` labels shown in the Lens, `suggest.rs` "Search for …", the "New tab" title, `tools/notes.rs` export header and file name, `notify.rs` toast, `identity.rs` shortcut description);
  - `ui/shared/l10n/*.ftl` (the `rust-…` messages in all four).

**Interfaces:**
- Consumes: Tasks 1–2.
- Produces:
  - `l10n_runtime::windows_locale() -> String` (`GetUserDefaultLocaleName`; `""` on failure);
  - `l10n_runtime::start(settings: &Settings)`;
  - `l10n_runtime::current() -> Lang`;
  - `l10n_runtime::set(lang: Option<Lang>)` (swaps the global catalogue and saves settings);
  - `l10n_runtime::t(id, args) -> String` (a global `RwLock<Catalog>`).
  - `l10n_runtime::spanish_reviewed(marks: &str) -> bool` (true when `data/l10n-reviewed.txt`, built in with `include_str!`, has a line for each of the three `.ftl` files; the hash itself is checked at release). At start, when the chosen language is Spanish and it returns false, Brisk logs `l10n: this build's Spanish is not reviewed yet`.
  - `UiMessage::SetLanguage { lang: Option<String> }` (`null` = follow Windows).
  - `RustMessage::Language { lang: String, choice: Option<String> }`, sent to the top bar and setup on their ready message and after every change.
  - `scheme::localize_html(html: &str, lang: Lang) -> String`.

- [ ] **Step 1: Write the failing tests.**
  - `localize_html_sets_lang_and_dir`: `<html lang="en">` → `<html lang="es-AR" dir="ltr">`; HTML without the attribute is returned unchanged.
  - `served_pages_carry_the_language`: `lookup`-based serving returns the rewritten lang for `brisk://ui/`.
  - `set_language_parses` and `language_message_serialises` (camelCase JSON).
  - `set_language_only_from_top_bar_and_setup` (pages.rs).
  - `reminder_errors_follow_the_language`: the `ReminderError` text in `EsAr` is the Spanish catalogue's.
  - `kind_labels_follow_the_language`.
  - `search_uses_the_windows_region`.
  - `spanish_reviewed_needs_all_three_ftl_marks`: a marks text with lines for `es.ftl` and `es-AR.ftl` only gives false; with `es-ES.ftl` too, true; comments are ignored.
- [ ] **Step 2: Run them to verify they fail.** Run `cargo test --workspace -q`. Expected: compile errors.
- [ ] **Step 3: Implement.**
  - CEF settings take `chromium_locale` and `accept_languages` at startup.
  - The scheme handler rewrites only `text/html` responses.
  - The controller handles `SetLanguage`: it saves, swaps the catalogue, sends `Language`, and re-sends any Rust-made text the top bar shows (active tab title, Lens).
  - Every user-visible Rust string moves to a `rust-…` message, written in English, Spanish base, Argentine and Spain forms.
  - Find them with `rg '"[A-Z][a-z]+[ ,][^"]*"' crates --type rust`; what remains must be logs, tests or data.
- [ ] **Step 4: Run them to verify they pass.** Same command. Expected: PASS. Then repeat the `rg` and confirm only logs, tests and data remain.
- [ ] **Step 5: Commit** `git add crates ui/shared/l10n && git commit -m "The shell speaks the chosen language"`.

### Task 4: Top bar, new tab and block screens

**Files:**
- Modify:
  - `ui/topbar/*.ts` (main, menu, adspin, lens, updatebar, tabstrip, tools, addressbar);
  - `ui/shared/pinpad.ts`, `ui/shared/protocol.ts`;
  - `ui/newtab/*.ts`, `ui/blocked/*.ts`;
  - `ui/shared/l10n/*.ftl`;
  - their tests.

**Interfaces:**
- Consumes: Task 2's `t`, `initL10n`, `setLang`, `onLangChange`, `LANG_NAMES`; Task 3's `SetLanguage` / `Language`.
- Produces:
  - a ⋯ menu "Language…" item opening a small list of the four `LANG_NAMES` plus "Follow Windows" (`lang-follow-windows`), with the restart line under it;
  - the top bar relabels in place on `Language`.

- [ ] **Step 1: Write the failing tests.**
  - For each page (topbar, newtab, blocked): render it under `initL10n("x-pseudo")` with its existing fixtures, then `expectLocalized(document.body)`.
  - `language_item_sends_set_language`: choosing "Español (Argentina)" sends `{type: "setLanguage", lang: "es-AR"}`, and "Follow Windows" sends `lang: null`.
  - `switching_language_relabels_open_pin_pad`: open the ads PIN pad, type two digits, deliver `{type: "language", lang: "es-AR"}`. Then:
    - the pad is still open with two digits entered;
    - its title reads the Argentine text;
    - the ⋯ menu, if open, stays open.
  - `block_screen_kind_text_in_spanish`: with `es`, a drugs block shows the Spanish line.
- [ ] **Step 2: Run them to verify they fail.** Run `cd ui && npm test`. Expected: the new tests fail (text not wrapped, no language item).
- [ ] **Step 3: Implement.**
  - Replace every visible string, `aria-label`, `title` and `placeholder` with `t()`.
  - Mark site names, addresses and tab titles `data-l10n-data`.
  - Write the `en` messages with the exact English, then their `es`, `es-AR` (only where voseo or Argentine words differ) and `es-ES` (only where Spain differs) forms.
  - Pages call `initL10n()` before their first render.
- [ ] **Step 4: Run them to verify they pass.** Run `npm test && npm run build`, plus `cargo test -p brisk-core l10n -q` (file rules). Expected: PASS.
- [ ] **Step 5: Commit** `git add ui && git commit -m "Top bar, new tab and block screens in Spanish"`.

### Task 5: Setup, Family page, panel, PDF tools and drawing

**Files:**
- Modify:
  - `ui/setup/*`, `ui/family/*`, `ui/panel/*` (notes, reminders), `ui/pdf/*`;
  - `ui/draw/list.ts`, `ui/draw/editor.tsx`;
  - `ui/shared/l10n/*.ftl`;
  - their tests.

**Interfaces:**
- Consumes: Tasks 2–4.
- Produces:
  - a setup screen selector above the age question showing `LANG_NAMES` (the current choice selected), sending `SetLanguage` and relabelling in place;
  - Excalidraw `langCode`: `"es-ES"` for any Spanish, `"en"` otherwise;
  - all dates through `formatDate`.

- [ ] **Step 1: Write the failing tests.**
  - `expectLocalized` under pseudo mode for setup, family, panel (notes and reminders), pdf and the drawing list.
  - `setup_language_selector_sends_and_relabels`.
  - `drawing_editor_gets_spanish_lang_code` (the prop value for `es-AR` is `es-ES`).
  - `reminder_times_use_the_chosen_language` (a reminder's time in `es-AR` formats like `formatDate`).
- [ ] **Step 2: Run them to verify they fail.** Run `cd ui && npm test`. Expected: new tests fail.
- [ ] **Step 3: Implement** as in Task 4, plus the selector, `langCode`, and replacing the `undefined` locales in `draw/list.ts`, `family.ts`, `notes.ts` and `reminders.ts` with `formatDate`.
- [ ] **Step 4: Run them to verify they pass.** Run `npm test && npm run build` and `cargo test -p brisk-core l10n -q`. Expected: PASS.
- [ ] **Step 5: Commit** `git add ui && git commit -m "Setup, Family page, panel, PDF tools and drawing in Spanish"`.

### Task 6: Ready for right-to-left and other scripts

**Files:**
- Modify: every `ui/**/style.css` and `ui/shared/*.css` with physical left/right (22 rules today), `ui/shared/brand.css` (font stack per language), the `ui/tests/brand.test.ts` style checks.

**Interfaces:**
- Produces:
  - `--font-ui` / `--font-display` chosen by `:lang()` in one place in `brand.css` (only Latin entries now);
  - the class `flip-rtl` on pointing icons (back, forward, chevrons), with `[dir="rtl"] .flip-rtl { transform: scaleX(-1); }`.

- [ ] **Step 1: Write the failing test** `no_physical_directions_in_css` in `brand.test.ts`.
  - It reads every CSS file under `ui/` except `node_modules` and `dist`.
  - It fails on `margin-left|margin-right|padding-left|padding-right|border-left|border-right|text-align: (left|right)|float: (left|right)|(^|[^-])left:|(^|[^-])right:`.
  - Add `pointing_icons_flip_in_rtl`: the back, forward and chevron icons carry `flip-rtl`.
- [ ] **Step 2: Run it to verify it fails.** Run `cd ui && npx vitest run tests/brand.test.ts`. Expected: FAIL listing the 22 rules.
- [ ] **Step 3: Implement.**
  - Convert to logical properties (`margin-inline-start`, `inset-inline-end`, `text-align: start`, …).
  - Move the font stacks under `:lang()`.
  - Add `flip-rtl`.
- [ ] **Step 4: Run it to verify it passes.** Run `npm test && npm run build`. Expected: PASS. Every page must look unchanged in `ltr` (checklist row).
- [ ] **Step 5: Commit** `git add ui && git commit -m "Logical CSS and per-language fonts, ready for right-to-left"`.

### Task 7: Installer, portable copy, the reviewed mark, docs and measurements

**Files:**
- Create:
  - `installer/brisk-en.isl`, `installer/brisk-es.isl` (`[CustomMessages]` `DesktopIcon`, `StartBrisk`);
  - `installer/README-portable-es.txt`;
  - `scripts/l10n_review.py`, `scripts/test_l10n_review.py`;
  - (`data/l10n-reviewed.txt` already exists from Task 3, with only its header comment).
- Modify:
  - `installer/brisk.iss` (`[Languages]` english `compiler:Default.isl,brisk-en.isl` and spanish `compiler:Languages\Spanish.isl,brisk-es.isl`; `{cm:DesktopIcon}`, `{cm:StartBrisk}`);
  - `scripts/release.ps1` (copy `README-portable-es.txt` into the portable stage);
  - `scripts/bundle.ps1` (gate);
  - `README.md` ("Languages" section);
  - `docs/manual-checklist.md` ("Languages (2026-12-23)");
  - `THIRD-PARTY-NOTICES.txt` (regenerated).

**Interfaces:**
- Produces:
  - `l10n_review.py <path>` prints the Spanish lines and English lines changed since that file's last mark (a `git diff` from the mark's date, or the whole file when there is none), asks nothing, and writes or replaces its line in `data/l10n-reviewed.txt` with today's date and hash;
  - `l10n_review.py --check` exits 1, naming each reviewed file whose mark is missing or stale.
  - English counterparts: `.ftl` → the `en.ftl` text of the same message ids; `brisk-es.isl` → `brisk-en.isl`; `README-portable-es.txt` → `README-portable.txt`.

- [ ] **Step 1: Write the failing tests** in `scripts/test_l10n_review.py` (unittest, temp folders):
  - `test_mark_ignores_line_endings`: a file marked, then saved with CRLF, still checks;
  - `test_spanish_edit_makes_mark_stale`;
  - `test_english_edit_makes_mark_stale`: change the English text of one message the Spanish file translates;
  - `test_missing_mark_fails_check`;
  - `test_unrelated_english_edit_keeps_mark`: an `en.ftl` message absent from `es-AR.ftl` changes and the `es-AR` mark stays valid.
- [ ] **Step 2: Run them to verify they fail.** Run `python -I -m unittest discover -s scripts -p "test_l10n*.py"`. Expected: import error.
- [ ] **Step 3: Implement.**
  - The script.
  - The `bundle.ps1` gate after the existing approval checks. Message: `<path>: the Spanish isn't reviewed (run python -I scripts/l10n_review.py <path>)`.
  - The installer files and portable README in English and Spanish (`brisk-es.isl` uses neutral "tú", like Inno's own Spanish).
  - The README "Languages" section: how the language is chosen; what follows it; the review step; how to add a language.
  - Checklist rows:
    - Spanish (Argentina) Windows first run: setup in Argentine Spanish; the selector shows "Español (Argentina)";
    - change to "Español (España)" from the ⋯ menu: the top bar relabels at once; a PDF open in the PDF tools keeps its work;
    - after a restart: Chromium's right-click menu and an error page in Spanish;
    - a Spanish search: DuckDuckGo shows Argentine results;
    - longest Spanish labels not cut (⋯ menu, PIN pads, Family switches, toolbar);
    - every page looks unchanged in English after the logical-CSS change;
    - the installer in Spanish on a Spanish Windows;
    - the portable copy's Spanish README.
  - Regenerate THIRD-PARTY-NOTICES.
- [ ] **Step 4: Run everything.**
  - `python -I -m unittest discover -s scripts -p "test_l10n*.py"`;
  - `cargo test --workspace -q`;
  - `cd ui && npm test && npm run build`;
  - clippy (`cargo clippy --workspace --all-targets -q`: only the pre-existing warnings);
  - `python -I scripts/l10n_review.py --check`. Expected: exits 1, naming all five files, because the owner hasn't reviewed yet.
  - Measure the optimised warm start on a scratch portable bundle (4 runs, under 1 s; stop only your own processes by PID; delete the bundle) and record it in the checklist.
- [ ] **Step 5: Commit** `git add installer scripts data README.md docs/manual-checklist.md THIRD-PARTY-NOTICES.txt && git commit -m "Installer and portable copy in Spanish, the reviewed mark, docs"`.
