# Brisk in Spanish: language versions (design)

Date: 2026-12-23. Status: draft for the owner's review.

## Intent

Every word Brisk shows today is English, written straight into the code. The owner wants
language versions, Spanish first, for families and schools in **Argentina, then the rest of
Latin America, then Spain**, in that order. The most-used western languages follow (English
stays; Portuguese, French, German, Italian), then Arabic, Chinese, Korean, Japanese and Hebrew,
so right-to-left layout and other scripts must be planned for now.

Why (the builder's reading, not contradicted by the owner): Brisk is for children, parents and
teachers; an English-only browser shuts out the people it is meant for in its first markets.

Success: on a Windows set to Spanish (Argentina), everything Brisk itself shows reads as natural
Argentine Spanish with voseo ("Elegí la edad", "Escribí el PIN"): menus, setup, the Family page,
block screens, PIN pads, the tools, messages, notifications, dates, Chromium's own menus and
error pages, the drawing tool and the installer. Nothing shows in English by mistake, and no
release ships Spanish the owner hasn't reviewed.

## Decisions the owner made

- **Order:** Argentina, then Latin America, then Spain.
- **Variants: a base and differences (approach A).** One Spanish base, written in Latin American
  Spanish with "tú"; an Argentina file holding only the lines that change for voseo; a Spain file
  holding only the lines that change for Spain ("ordenador" and the like).
- **Voseo in Argentina.**
- **The owner reviews the Spanish,** and a release refuses Spanish without the owner's reviewed
  mark (as `data/ratings.txt` works today).
- **Format: Fluent** (Mozilla's localisation format, `.ftl` files), on both the interface
  (TypeScript) and the Rust side.
- **Uruguay and Paraguay get the Argentine (voseo) version** (confirmed 2026-12-23).
- **The installer's standard text is Inno Setup's own Spanish, as it ships** (owner, 2026-12-23):
  Brisk's own installer lines still come from the reviewed files; Inno's stock lines ("Siguiente",
  "Cancelar", "Haz clic…") are not reviewed and not gated.

## Goals

- All of Brisk's own text comes from Fluent files: `en` (the source), `es` (base), `es-AR` and
  `es-ES` (differences only). A missing line falls back `es-AR` → `es` → `en`.
- The language is chosen automatically from Windows, can be corrected on the first setup screen,
  and changed later from the ⋯ menu.
- Chromium's own text (context menus, error pages, file dialogs, "Leave site?") follows the
  choice, and websites are asked for Spanish first.
- Adding the next language means adding files, not touching pages.
- Layout is ready for right-to-left languages.

## Non-goals

- Translating websites.
- The README and developer docs (stay English).
- Brisk's data lists and their notes (`data/ratings.txt`, `data/blocked-sites.txt`, the open
  lists, site names such as "TikTok"): they are data, not interface.
- Release notes in the update bar: shown as the owner writes them in the release.
- A Spanish spell-checker (Chromium's dictionaries download from Google; Brisk sends nothing).
- New fonts in this project (Allo covers Spanish: ñ, á, ¿, ¡). Fonts for Arabic, Hebrew and
  Asian scripts come with those languages.
- Languages beyond English and the three Spanish files.

## Anti-goals (failure even if it works)

- A screen mixing languages because a line was missed.
- A release with Spanish the owner hasn't reviewed, or reviewed before it was last changed.
- The interface and the Rust side drifting apart (two catalogues saying different things).
- The language choice sending anything new about the user beyond the standard language header.
- Changing the language loosening any protection.

## What people see

### Choosing the language

- **First start:** from the Windows user's locale (`GetUserDefaultLocaleName`):
  - `es-AR`, `es-UY`, `es-PY` → Español (Argentina) (voseo is standard in all three; owner
    confirmed 2026-12-23);
  - `es-ES` → Español (España);
  - any other `es-*` → Español (Latinoamérica), the base;
  - anything else → English.
- **Setup:** the first screen shows a small selector ("Español (Argentina) ▾") above the age
  question, so a parent fixes a wrong guess before going on.
- **Later:** a "Language" item in the ⋯ menu opens the same four choices. No PIN: changing the
  language weakens nothing.
- **Names in the selector**, each in its own language: "English", "Español (Argentina)",
  "Español (Latinoamérica)", "Español (España)".
- **When it applies (builder's call):** changing the language never discards work. The top bar
  and the setup screen switch at once. Other open Brisk pages (a PDF being edited, a drawing, a
  half-written note) switch the next time they are opened or reloaded; nothing reloads by itself.
  Chromium's menus and error pages and the language header switch at the next start; the
  selector says so in one line ("Los menús de Chromium cambian al reiniciar Brisk.").
- **Windows in a language Brisk doesn't have yet (builder's call):** Brisk shows English and
  Chromium's menus stay English (no mixed screens), but websites are asked for the Windows
  language first: on Portuguese (Brazil) Windows the header is `pt-BR,pt,en-US,en`.

### What follows the choice

| Part | How |
|---|---|
| Brisk's pages: top bar, ⋯ menu, new tab, setup, Family page, block screens, PIN pads, Lens popover, update bar, panel (notes, reminders), PDF tools, drawing list | Fluent in the interface |
| Messages Rust sends to pages (PDF errors and progress, reminder errors, "Search for …", "New tab", harmful-site kind names) | Fluent on the Rust side, same files |
| Things Rust makes itself: reminder toasts, the notes export header and file name, the Start-menu shortcut description | Fluent on the Rust side |
| Dates and times (23/12/2026, 14:30) | `Intl` with the chosen language instead of the system default |
| Chromium: context menu, error pages, dialogs | CEF's `locale` setting (the bundle's `locales` folder already has Spanish) |
| Websites | CEF's `accept_language_list`: `es-AR,es,en` (Argentina), `es-419,es,en` (base), `es-ES,es,en` (Spain), `en-US,en` (English on English Windows); on any other Windows language, that language first (`pt-BR,pt,en-US,en`) |
| Search | With the default DuckDuckGo template only: region `kl` from the Windows locale (`ar-es`, `mx-es`, `es-es`, …; `xl-es` when unknown); a parent's custom template is left alone. `kp=1` (strict) is unchanged |
| Drawing tool | Excalidraw's own `langCode` (`es-ES` for every Spanish choice: it has only one Spanish) |
| Installer | Inno Setup `[Languages]` English and Spanish (`compiler:Languages\Spanish.isl`, as it ships), chosen from the Windows display language; Brisk's own installer lines ("Add a desktop shortcut", "Start Brisk") in Spanish from the reviewed text |
| Portable copy's `README-portable.txt` | A Spanish copy beside the English one, under the same reviewed mark (builder's call) |

## Files and the reviewed mark

- `ui/shared/l10n/en.ftl`, `es.ftl`, `es-AR.ftl`, `es-ES.ftl` (or one folder the builder picks),
  built into the interface and included in the Rust build (`include_str!`). One set of files for
  both sides.
- `en.ftl` is the source: every message exists there first.
- `es.ftl` holds every message. `es-AR.ftl` and `es-ES.ftl` hold only messages that differ.
- **The reviewed mark.** Each reviewed Spanish file (the three `.ftl` files, the Spanish
  installer lines and the Spanish portable README) starts with
  `# status: reviewed YYYY-MM-DD sha256:<hash>`, where the hash covers the rest of the file
  **and the English text of the messages it translates** (builder's call: rewording English can
  change what the Spanish should say).
  - The owner adds it with a small script (`python -I scripts/l10n_review.py es-AR`), which
    prints the Spanish lines and English lines changed since the last mark, then writes the mark.
  - Any later edit to the file, or to the English it covers, makes the hash stop matching, so
    the mark goes stale by itself.
  - `scripts/bundle.ps1` (and so `release.ps1`) refuses to build when any Spanish file's mark is
    missing or stale, naming the file.
  - Development builds run with unreviewed Spanish and say so in `brisk.log`.

## Rules the tests enforce

- Every file parses with no Fluent errors.
- `es.ftl` has every message in `en.ftl`; `es-AR.ftl` and `es-ES.ftl` contain only messages that
  exist in `es.ftl`.
- A translation uses the same variables (`{ $site }`, `{ $count }`) as the English message.
- Plurals use Fluent's plural selectors, never "(s)".
- **No hard-coded text:** each page is rendered in its tests with a pseudo-language that wraps
  every message (for example `⟦…⟧`); any visible text node or `aria-label`/`title`/`placeholder`
  not wrapped fails the test. Site names, addresses and user content are marked as data.
- Rust: every message key Rust uses exists in `en.ftl` (checked at test time), and the Rust side
  loads all four files without errors.
- The Windows-locale mapping and the `accept_language_list` / search region per choice are unit
  tested.

## Ready for the next languages

- **Right to left:** all CSS moves to logical properties (`margin-inline-start`, `inset-inline-end`,
  `text-align: start`) in this project, and each page sets `dir` from the language (always `ltr`
  for now). Icons that point (back, forward, chevrons) are marked to flip under `rtl`.
- **Fonts:** the interface's font stack is set per language in one place, so Arabic, Hebrew and
  Asian scripts add a font without touching pages.
- **Plurals:** Fluent and `Intl.PluralRules` cover languages with several plural forms (Arabic
  has six).

## Constraints

- No flash of English: a page shows its first frame already in the chosen language. The
  scheme handler (or the page's first script) knows the language before the first paint; the
  builder picks the mechanism.
- The language choice lives in Brisk's settings file (`settings.json`, `language: null` = follow
  Windows), not in the sealed family settings.
- Spanish runs 20–30% longer: layouts that fix widths (the ⋯ menu, PIN pads, toolbar buttons, the
  Family page's switches) must hold the Spanish text without cutting it; checked on screen.
- Startup stays under the 1 s budget (the catalogues are small text).
- Fluent libraries: `@fluent/bundle` (and, if it helps, `@fluent/dom` or a small own binding) in
  the interface; `fluent-bundle` in Rust. Licences go into THIRD-PARTY-NOTICES.
- The copy rules already in force stay: exact English copy from earlier specs becomes the `en`
  message text unchanged.

## Approaches considered

- **A. Fluent files (chosen).** Base-and-differences fallback built in, proper plurals, plain
  files the owner can review, libraries for both TypeScript and Rust. Costs one small library on
  each side.
- **B. Brisk's own JSON files and function.** Nothing new to install, but fallback and plurals
  would be hand-written, and JSON is harder to review.
- **C. i18next.** Complete but heavy, web-oriented, no Rust counterpart, and its formats fit
  "differences only" less well.

On variants, the owner chose a base with differences over one neutral Spanish (stiff, especially
in Argentina) and over Argentina-only first (others would see voseo).

## Left to the builder

- The exact folder and message-key naming scheme.
- How a page learns the language before its first paint.
- Whether the interface uses `@fluent/dom` or a small own binding.
- The wording of the Spanish itself, for the owner to review.
- The order of pages in the plan.
