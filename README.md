# Brisk

A fast, minimal web browser for Windows 11, and for school computer rooms on Linux, built on
Chromium (CEF) with a Rust core and an HTML/CSS interface. Harmful sites are blocked by default: family DNS over HTTPS
(CleanBrowsing Family), local lists of harmful sites (pornography, drug and weapons sales,
terrorism, hate), forced SafeSearch and YouTube Restricted Mode, and blocked pop-ups.

Brisk Lite adds tools that work offline, each loading only when opened:

- **First run and family:** an age-group question, a parent PIN, per-site switches for social
  sites, and an "Ask a parent" unlock on the block screen.
- **Side panel (360 px, right):** notes per page with search, and reminders that show as
  Windows notifications.
- **Drawing board:** Excalidraw in its own tab, saved locally, with PNG and SVG export.
- **PDF tools:** open, reorder, rotate, delete, merge, split, pictures to PDF, PDF to pictures,
  fill forms, add text, pictures, highlights, ink and a signature, page numbers, watermark,
  password protection and compression, all on the computer. An "Edit PDF" button appears
  when a tab shows a PDF. There is no tool that removes a password.

**Brisk Lens** (Trust Layer, Phase 1) puts a small badge in the address bar that says what a
site is, from Brisk's own ratings list: Rated (educational, positive, family-friendly, or a
faith tradition), Be careful (lots of ads, or known for scams or false information), Content
varies (big video, blog and forum hosts) or Not rated yet. It never says "safe", rates sites
rather than pages, needs no network, and never loosens the family filter.

Design: [docs/superpowers/specs/2026-12-22-cef-browser-design.md](docs/superpowers/specs/2026-12-22-cef-browser-design.md) ·
Plan: [docs/superpowers/plans/2026-12-22-brisk-browser.md](docs/superpowers/plans/2026-12-22-brisk-browser.md) ·
CEF findings: [docs/cef-notes.md](docs/cef-notes.md) ·
Manual checks: [docs/manual-checklist.md](docs/manual-checklist.md) ·
Lite design: [docs/superpowers/specs/2026-12-22-brisk-lite-design.md](docs/superpowers/specs/2026-12-22-brisk-lite-design.md) ·
Lite plan: [docs/superpowers/plans/2026-12-22-brisk-lite.md](docs/superpowers/plans/2026-12-22-brisk-lite.md) ·
Trust Layer design: [docs/superpowers/specs/2026-12-23-brisk-trust-layer-design.md](docs/superpowers/specs/2026-12-23-brisk-trust-layer-design.md) ·
Trust Layer Phase 1 plan: [docs/superpowers/plans/2026-12-23-brisk-trust-layer-phase1.md](docs/superpowers/plans/2026-12-23-brisk-trust-layer-phase1.md) ·
Installer design: [docs/superpowers/specs/2026-12-23-brisk-installer-updates-design.md](docs/superpowers/specs/2026-12-23-brisk-installer-updates-design.md) ·
Installer plan: [docs/superpowers/plans/2026-12-23-brisk-installer-updates.md](docs/superpowers/plans/2026-12-23-brisk-installer-updates.md) ·
Linux design: [docs/superpowers/specs/2026-12-24-brisk-linux-schools-design.md](docs/superpowers/specs/2026-12-24-brisk-linux-schools-design.md) ·
Linux plan: [docs/superpowers/plans/2026-12-24-brisk-linux-schools.md](docs/superpowers/plans/2026-12-24-brisk-linux-schools.md)

## Requirements

- Windows 11 x64
- Visual Studio 2022 or later with the "Desktop development with C++" workload
- Rust (stable), Node.js 20+ and Python 3 (puts the Brisk icon into `brisk.exe`)
- CEF binaries in `%USERPROFILE%\.local\share\cef`, and the `bundle-cef-app` tool in
  `C:\brisk-build\tools` (one-time setup: see [docs/cef-notes.md](docs/cef-notes.md))
- PDFium for the PDF tools: `scripts/dev-env.ps1` downloads the prebuilt `pdfium.dll`
  (pdfium-binaries, chromium/8218, no JavaScript or XFA) into `C:\brisk-build\pdfium` on
  first use and sets `PDFIUM_DYNAMIC_LIB_PATH`; the bundle script copies it next to `brisk.exe`

Build output goes to `C:\brisk-build` (kept out of OneDrive by `.cargo/config.toml`).

## Build and run

```powershell
pwsh -NoProfile -File scripts/bundle.ps1      # release bundle in C:\brisk-build\bundle\Brisk\
C:\brisk-build\bundle\Brisk\brisk.exe
```

For development:

```powershell
. ./scripts/dev-env.ps1                       # MSVC + CEF_PATH for this session
cd ui; npm ci; npm run build; npm test; cd ..
cargo test --workspace
C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle   # debug bundle
python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe                    # its Brisk icon
```

Debug builds accept `--start-url=<url>` and allow `chrome://sandbox`. The development log is
`C:\brisk-build\brisk.log`. User data lives in `%LOCALAPPDATA%\Brisk\`.

## Installing and updating

**Installing.** Download `Brisk-Setup-<version>.exe` from
[Releases](https://github.com/jpviola/Brisk/releases) and run it. Windows asks for an
administrator once; Brisk is installed for everyone on the computer in `C:\Program Files\Brisk`,
with a Start menu entry and (ticked by default) a desktop shortcut. While the installer isn't
code-signed, Windows SmartScreen may say "Windows protected your PC": choose **More info**, then
**Run anyway**. Uninstalling (Settings, Installed apps) also needs an administrator, so a child
can't remove Brisk; it removes the program only, and each person's settings, notes and drawings
in `%LOCALAPPDATA%\Brisk` stay.

**Updates.** Once a day Brisk asks GitHub whether a new version is out. It sends nothing about
you: only a request for the release's `latest.json`, with Brisk's User-Agent. When a newer
version is there and its signature checks out, a bar under the toolbar says
"Brisk <version> is ready." with **Update now** and **Later**. **Update now** downloads the
installer, checks its size and SHA-256 against the signed manifest, and starts it; Windows asks
for an administrator, Brisk closes and opens again on the new version. **Later** hides the bar
until tomorrow. A file that fails any check is deleted and never runs.

**Portable copy.** `Brisk-Portable-<version>.zip` runs from any folder or USB stick and keeps
its data in a `Data` folder beside `brisk.exe`. It is for adults and teachers: for a child,
install Brisk and use Microsoft Family Safety. Its update bar offers **Download** (the release
page) instead of installing.

### Making a release (owner)

**Once: the update key.** Brisk only accepts update manifests signed with the owner's key.

```powershell
cargo run -q -p brisk-release -- keygen D:\keys\brisk-release.key   # a path OUTSIDE the repository
```

Paste the line it prints into `crates/brisk/src/update_key.rs` and commit that file. Keep the
private key file off the repository, with a backup (a USB stick or a password manager).
Losing it means installed copies can't receive updates: people would have to reinstall by hand
from a release signed with a new key. Leaking it means someone could sign a fake update: make a
new key, and publish a release people install by hand. Until a key is pasted, Brisk never checks
for updates.

**Each release.**

1. Raise `version` in the root `Cargo.toml` (`[workspace.package]`), run the tests and the
   manual checklist, and commit.
2. Install Inno Setup 6 once: `winget install --id JRSoftware.InnoSetup -e --scope user`.
3. Run `pwsh -NoProfile -File scripts/release.ps1 -KeyPath D:\keys\brisk-release.key -Notes "One or two plain sentences on what changed."`
   It runs `scripts/bundle.ps1` (its approval gates still apply), builds the installer and
   the portable zip, writes `latest.json` with sizes and SHA-256s, signs it and checks the
   signature against the key built into Brisk. Release builds use their own cargo and build
   folders (`C:\brisk-build\cargo` and `C:\brisk-build\rel`), and the script stops if any file
   contains this computer's user name or folders. Everything lands in `release/v<version>/`.
4. Publish with the `gh release create` command it prints. Installed copies see the release
   within a day.

### Linux: the Debian package and apt (owner)

Brisk for school computer rooms ships as a `.deb` for Ubuntu 22.04 and 24.04, Debian 12 and
Linux Mint 21 and 22. It builds on Ubuntu 22.04 (in WSL: `scripts/linux/setup-wsl.sh` once).
Installed copies don't check for updates themselves; apt updates them from Brisk's signed
repository at `https://apt.briskbrowser.org`.

- `scripts/package-deb.sh VERSION` builds `build/deb/brisk_<VERSION>_amd64.deb` (the same
  approval gates as the Windows bundle; `--test` builds a test package that must not be
  published). `scripts/test-deb.sh IMAGE` checks it in a clean container.
- `scripts/release-linux.sh VERSION --key FINGERPRINT` adds it to the signed repository, and
  `scripts/publish-linux.sh r2:brisk-apt` uploads that to Cloudflare R2 (your step). The
  signing key, the domain and bucket, and IT's steps are in [packaging/apt/README.md](packaging/apt/README.md).
- Schools follow the school guide in `docs/school-guide/` (installed in
  `/usr/share/doc/brisk/school-guide/`).

## Linux (school computer rooms)

Brisk for Linux is built for school rooms first and ships as a `.deb`. The code is the same
as on Windows; the Linux parts sit next to their Windows twins.

**Targets.** Ubuntu 22.04 and 24.04, Debian 12, and Linux Mint 21 and 22, on 64-bit PCs
(x86-64). It is built on Ubuntu 22.04, which on Windows means WSL.

**The room file.** `/etc/brisk/school.json` turns a computer into a room computer. Make it
with `brisk --make-school-file school.json` and copy it to each computer (the school guide in
`docs/school-guide/` walks IT through it). It is JSON, version 1:

- `ageGroup` (`child`, `teen` or `adult`) and `pin` (the teacher's 8 to 12 digit PIN, stored
  as an Argon2id salt and hash) are required;
- `allowed` and `blocked` site lists are optional;
- `dns` is `cleanBrowsing` (the default) or `cloudflare`; it can't be turned off.

With the file in place, setup is skipped, the Family page is read-only, and the block page
says "Ask a teacher" and offers only "Allow today", which lasts until midnight or until Brisk
closes. Students can't loosen anything by editing their own files. A file Brisk can't read or
understand gives the strictest settings with no way to ask. Removing the file brings back the
computer user's own home settings.

**Building.** Run `scripts/linux/setup-wsl.sh` once in the Ubuntu 22.04 system (it installs
the build tools, CEF and PDFium), then `source scripts/linux/dev-env.sh` before
`cargo build` or `cargo test`. On Linux the `brisk` program is the browser itself.

**The package.** `scripts/package-deb.sh VERSION` builds it (see the owner section above).
It installs to `/opt/brisk`, with `brisk` on the path, a menu entry, and an offer to be the
default browser that doesn't take over from one already set. Updates come from the signed apt
repository; the `.deb` has no update checks or update bar.

**The sandbox.** Brisk never runs without Chromium's sandbox. It uses user namespaces where it
can, which on Ubuntu 24.04 needs the AppArmor profile the package loads, and falls back to the
setuid `chrome-sandbox` helper. If neither works, Brisk doesn't start: it says why in a
desktop notification, on the terminal and in its log
(`~/.local/share/Brisk/brisk.log`), and exits with code 3. `scripts/linux/vm-checks.sh`
checks all three cases on a real Ubuntu 24.04 kernel.

**Limits.**

- No Arm computers, and no AppImage for families yet.
- Reminders pop up only while Brisk is open; one that came due while it was closed shows as
  missed.
- A teacher's "Allow today" and the PIN lockout are kept in memory only, on that computer.
- Text typed onto a PDF uses the Noto, WenQuanYi or DejaVu fonts the package recommends.

## Updating Chromium

Chromium comes from the `cef` crate, pinned to an exact version in `crates/brisk/Cargo.toml`.
To update: bump that version, download the matching CEF binaries into
`%USERPROFILE%\.local\share\cef`, rebuild `bundle-cef-app` from the matching cef-rs checkout,
run all tests and the manual checklist, and commit the bump on its own.

## Blocklist

`crates/brisk/assets/blocklist-snapshot.txt` is the HaGeZi NSFW list (GPL-3.0, see
`blocklist-NOTICE.txt`), shipped as a separate file next to `brisk.exe`. Refresh it with
`pwsh -File scripts/update-snapshot.ps1`. Installed copies download a fresh list weekly.

## Harmful sites

Brisk blocks kinds of harmful site, and the block screen names the kind ("This site sells
drugs"). "Ask a parent" (the PIN, for an hour or always) works on every kind.

| Kind | Rule | Lists |
|---|---|---|
| Pornography and child sexual abuse | Always | HaGeZi NSFW; the family DNS |
| Drug sales | Always | Block List Project "drugs" (weekly update); Brisk list |
| Weapons sales and weapon-making | Always | UT1 "dangerous_material"; Brisk list |
| Terrorism | Always | Brisk list |
| Hate, xenophobia, antisemitism | Always | UT1 "agressif"; Brisk list |
| Dating, chat with strangers | Parent switch | Brisk's dating and strangers lists |
| Cults and fanatical groups | Parent switch | UT1 "sect"; Brisk list |
| Esoteric, new age, astrology (incl. Osho) | Parent switch | UT1 "astrology"; Brisk list |
| Pseudo-science, UFO scams, the paranormal | Parent switch | Brisk list |

"Always" kinds follow the Family page's "Brisk's harmful-site lists" switch (on by default). The
parent switches are on (blocked) for children and teenagers and off for adults; the Family
page's "Kinds of sites" section changes them.

- `data/blocked-sites.txt` is Brisk's hand-picked list (CC BY 4.0), with the same rules as the
  ratings list: built in, a weekly download from this repository's `main` accepted only when
  approved, and a release bundle that refuses an unapproved list. Each section cites its source.
- `crates/brisk/assets/lists/open/` holds the open lists, built into `brisk.dll` (credits in its
  `NOTICE.txt` and in THIRD-PARTY-NOTICES.txt). Refresh the UT1 lists before a release with
  `python -I scripts/ut1_snapshot.py`. The drugs list is also downloaded weekly.
- Downloaded copies of the Brisk list and the drugs list apply at the next start. A downloaded
  Brisk list is used only if its `# updated` date is no older than the built-in one's; a
  downloaded drugs list adds to the built-in one and never removes its entries.
- Sites with a `faith:` tag in the ratings list built into Brisk, and the hand-picked sites in
  `crates/brisk/assets/lists/open/exceptions.txt` (medical references, recognised religious
  communities, study centres), are removed from the open lists when they load. Both are built in;
  a download never changes them. The owner reviews `exceptions.txt` with the Brisk list.
- The UT1 lists are fetched over plain HTTP (the university's only method): review the git diff
  of `lists/open/` before committing a refresh.

## Shield (ads and trackers)

Shield blocks ads and trackers on every web page, for every age group, and hides the empty
boxes the ads leave behind. It checks each picture, script and frame a page loads (including
ads served from the site's own address, like `elpais.com/ads/…`), drops ad pop-ups that open on
a click, and adds `display: none` rules for ad boxes. It runs after the family filter and never
turns a family block into a load. Brisk's own pages (`brisk://`) are never touched.

Only a parent with the PIN can change it:

- Family page, "Ads and trackers": the "Block ads and trackers" switch, and "Sites where ads
  are allowed" (a site and its subdomains).
- On a site that breaks, the ⋯ menu's "Site not working? Allow ads here…" asks for the PIN,
  adds the site and reloads it. A wrong PIN counts toward the usual lockout.

The lists are built into `brisk.dll` from `crates/brisk/assets/lists/shield/` (credits in its
`NOTICE.txt` and in THIRD-PARTY-NOTICES.txt):

| List | Licence | Address |
|---|---|---|
| EasyList | GPL-3.0 or CC BY-SA 3.0 | `https://easylist.to/easylist/easylist.txt` |
| EasyPrivacy | GPL-3.0 or CC BY-SA 3.0 | `https://easylist.to/easylist/easyprivacy.txt` |
| EasyList Spanish | GPL-3.0 or CC BY-SA 3.0 | `https://easylist-downloads.adblockplus.org/easylistspanish.txt` |

- Installed copies download the three lists weekly. A download is kept only if it has at least
  half the current list's rules, and it applies at the next start. Its SHA-256 goes into the
  sealed family settings. At start Brisk uses a downloaded list only if it matches that
  fingerprint, its `! Version:` is newer than the built-in one's and it has at least half its
  rules, so an emptied or edited file falls back to the built-in list. The downloads send
  nothing about the user (the same User-Agent as the other lists, no cookies).
- The engine is Brave's `adblock` crate (MPL-2.0). It is saved in the data folder's `shield`
  folder, with its fingerprint in the sealed settings, and rebuilt when the lists change or the
  saved file doesn't match (about 0.2 s; loading the saved one takes about 20 ms).
- Hiding adds only `display: none` rules: a list selector that could add other CSS is dropped,
  and nothing Brisk-specific is put on a web page's `window`.
- Refresh the built-in lists before a release with `python -I scripts/shield_snapshot.py`.
- Not promised: YouTube's video ads (some are caught, YouTube changes how it serves them
  often). Out of scope: cookie banners, newsletter pop-ups and other annoyances.

## Ratings list

`data/ratings.txt` is Brisk's hand-picked list of rated sites (CC BY 4.0). It is built into
`brisk.dll`, and installed copies check weekly for a newer copy at
`https://raw.githubusercontent.com/jpviola/Brisk/main/data/ratings.txt`. That download sends
nothing about the user: no cookies, no identifier, and the same User-Agent for everyone,
`Brisk/<version> (+https://github.com/jpviola/Brisk)` (the blocklist download uses it too). A
download replaces the list only if it is marked approved, at most 1% of its lines are
unreadable, and it has at least half as many sites as the built-in list. The release bundle
script refuses to build until the list carries the line `# status: approved YYYY-MM-DD`, which
the owner sets after reviewing it.

## Languages

Brisk speaks English; Spanish (Latin America), Spanish (Argentina, with voseo; also used in
Uruguay and Paraguay) and Spanish (Spain); Portuguese (Brazil) and Portuguese (Portugal);
French; German; Italian; Arabic; Hebrew; Chinese (Simplified); Japanese; and Korean.
Claude, an AI model by Anthropic, drafted the Portuguese, French, German, Italian, Arabic,
Hebrew, Chinese, Japanese and Korean; each waits for a native reviewer.

- **Required, shipped and draft:** English and Spanish are required. The release bundle
  script refuses to build until every Spanish file has a current review mark. Each other
  language ships only when every file it uses has a current mark; otherwise it is a *draft*. A
  release build leaves drafts out of the language lists, the installer and the portable copy.
  A development build lists them with "(draft)" after the name, so they can be tried.
  `ui/shared/l10n/status.txt` (written by `python -I scripts/l10n_review.py --write-status`,
  and rewritten by the bundle script before every build) says which is which.
- **How it's chosen:** Brisk follows Windows' language, among the languages this build offers.
  Spanish: `es-AR`, `es-UY` and `es-PY` give Argentina, `es-ES` gives Spain, and any other
  Spanish gives Latin America. Portuguese: Portugal, Angola, Mozambique, Cape Verde,
  Guinea-Bissau, São Tomé and Príncipe and East Timor give Portugal, and any other Portuguese
  gives Brazil. Any French, German, Italian, Arabic, Japanese or Korean gives that language,
  and so does Hebrew (`he`, or the old code `iw`). Chinese: Simplified (`zh-Hans`, `zh-CN`,
  `zh-SG`) gives Chinese (Simplified); Traditional (`zh-Hant`, `zh-TW`, `zh-HK`, `zh-MO`)
  gives English until Traditional Chinese is added. Anything else gives English. The first-run setup has a language list above its first
  question, and the top bar's ⋯ menu has "Language…" with "Follow Windows" and the languages.
  The choice is `"language"` in `settings.json` (`null` = follow Windows); it needs no PIN. A
  saved language that a release build doesn't offer is ignored, and Brisk follows Windows.
- **What follows it:** the top bar and setup relabel at once; other open Brisk pages switch
  when next opened. Chromium's own menus and error pages, and the language sites are asked
  for (`Accept-Language`), switch at the next start. For French, German, Italian, Arabic,
  Hebrew, Japanese and Korean, sites are asked for Windows' region when Windows is in the same
  language (`fr-CA,fr,en` in Canada, `ar-EG,ar,en` in Egypt), otherwise France, Germany,
  Italy, Saudi Arabia, Israel, Japan or Korea; Chinese (Simplified) asks for `zh-CN,zh,en`. With the default search, DuckDuckGo gets the
  region of Windows' locale (`&kl=ar-es` in Argentina, `&kl=ca-fr` in French Canada); a custom
  search address is never changed, and the search sends only the query. The installer picks
  its language from Windows' display language, among English and the shipped languages. The
  portable copy carries `README-portable.txt` plus the shipped languages' READMEs (Portugal
  shares Brazil's).
- **Right to left and fonts:** Arabic and Hebrew read right to left: the top bar and every
  page mirror, and the back and forward arrows turn round. Addresses, site names, PINs, page
  numbers and file names stay left to right inside them, and a sentence that names a site
  keeps its word order. The pages use Windows' own fonts: Segoe UI and Tahoma for Arabic and
  Hebrew, Microsoft YaHei UI for Chinese, Yu Gothic UI and Meiryo UI for Japanese (lines never
  break before small kana), and Malgun Gothic for Korean. Brisk carries no font files.
- **Where the words are:** `ui/shared/l10n/en.ftl` is the source. `es.ftl`, `pt-BR.ftl`,
  `fr.ftl`, `de.ftl`, `it.ftl`, `ar.ftl`, `he.ftl`, `zh-Hans.ftl`, `ja.ftl` and `ko.ftl` are
  complete. `es-AR.ftl`, `es-ES.ftl` and `pt-PT.ftl` hold
  only the lines that differ from their base (Portugal's falls back to Brazil's, not to
  English). Both the pages and the Rust shell read these [Fluent](https://projectfluent.org/)
  files. The installer's own words are in `installer/brisk-<code>.isl` (Inno Setup's own
  translations ship as they are). Inno Setup 6 installs no Simplified Chinese file, so Brisk
  carries `installer/ChineseSimplified.isl` from Inno Setup's unofficial translations
  (THIRD-PARTY-NOTICES, section 9); the Chinese reviewer marks it with `zh-Hans.ftl` and
  `brisk-zh-Hans.isl`.
- **Reviewing a language:** [docs/l10n/reviewer-guide.md](docs/l10n/reviewer-guide.md) is
  for the person reviewing: who reads Brisk, the tone, the glossary, and how to mark. The
  command is `python -I scripts/l10n_review.py <file> --reviewer <handle>`, once for each
  file the language uses. It prints what changed since that file's last review (or the whole
  file) and records a mark in `data/l10n-reviewed.txt`. The handle is public: a short name or
  initials, never an email; leaving it out records "owner". A mark covers the file and the
  English it translates, so a later change to either needs a new review; saving in Notepad
  without changing a word keeps it. `python -I scripts/l10n_review.py --check` lists what
  Spanish still needs review. Brisk logs "l10n: <code> is a draft (no current review)" when it
  starts in a draft language.
- **Adding a language:** add `<code>.ftl` next to `en.ftl` with every message (variables keep
  their English names; plurals use selectors), and its installer file and portable README.
  Add the code to the `LANGUAGES` table in `scripts/l10n_review.py`, to `Lang` in
  `crates/brisk-core/src/l10n.rs` and to `ui/shared/l10n.ts` (selector name, fallback chain,
  date locale) with its Windows, Chromium, `Accept-Language` and search mappings, and to
  Excalidraw's language in `ui/draw/lang.ts`. Add its word for "safe" to the Lens tests
  (`ui/tests/catalogues.test.ts` and `lens.test.ts`), a `:lang()` font entry in
  `ui/shared/brand.css` if it needs other fonts, and an `#ifdef Lang<Id>` row in
  `installer/brisk.iss`. Right-to-left languages also turn Fluent's isolation marks back on;
  the styles already use logical directions and `flip-rtl` icons.

## Licence

Brisk is free software under the GNU General Public License, version 3 or (at your option) any
later version: see `LICENSE`. The ratings list `data/ratings.txt` is licensed separately under
CC BY 4.0, and each bundled third-party part keeps its own licence (see Notices).

## Notices

`THIRD-PARTY-NOTICES.txt` lists the licences of everything a release ships (CEF, PDFium, the
blocklist, fonts, the npm packages in the interface and the Rust crates in `brisk.exe`); the
bundle script copies it next to `brisk.exe`, beside Chromium's own `CREDITS.html`. After changing dependencies, regenerate it from the repo root with
`python scripts/notices.py` (needs `CEF_PATH` set, as for cargo, and `npm ci` done in `ui/`).
