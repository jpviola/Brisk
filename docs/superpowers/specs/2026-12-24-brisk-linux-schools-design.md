# Brisk for Linux, schools first: design

Date: 2026-12-24. Status: approved approach, design written for review.
Branch: `2026-12-24-linux-schools`, stacked on `2026-12-24-languages-batch2` (PR #10).

## 1. Intent

Brisk is a Windows browser for families and schools. It has a family filter, Shield, PDF
tools, drawing, notes and 14 languages. Many school computer rooms, especially in Latin
America, run Debian- or Ubuntu-based Linux (for example Argentina's Huayra). The owner wants
Brisk there.

- **Order:** schools first, as a `.deb` package that IT installs on every machine in a room.
  Families come later, as an AppImage (its own project).
- **A room is set up once.** IT copies one settings file to every machine, and the students
  at the keyboard can't loosen it.
- **Success:** IT can install Brisk on a room of Ubuntu 22.04/24.04, Debian 12 or Mint
  machines with one package and one file. Brisk then starts with the school's settings, no
  setup screen, the same filter and tools as on Windows, and the page sandbox on.

## 2. Goals, non-goals, anti-goals

**Goals**
1. One Brisk codebase that builds for Windows and Linux (x86-64). Windows behaviour is
   unchanged.
2. A `.deb` package for Ubuntu 22.04 and 24.04, Debian 12 and Linux Mint 21/22. School
   systems are covered when they are built on one of these (owner, 2026-12-24: "Debian 12
   and Ubuntu 22.04 are enough"). Older bases, such as Huayra on Debian 10, are not targets.
3. A room settings file, `/etc/brisk/school.json`. When it is present and valid, it sets the
   age group, the adult PIN and the school's allowed and blocked sites. Brisk skips first-run
   setup, and those settings can't be changed in Brisk.
4. In a room set up by the file, a teacher's PIN lets **one blocked site through on that
   machine, until midnight that day**, and nothing more.
5. Updates through `apt`: a signed package source that IT adds once.
6. Every Linux-facing word in all 14 languages. New messages are drafts, like the rest.

**Non-goals (later projects)**
- The families' AppImage, and its in-browser update bar on Linux.
- A full school mode: school name and branding on the block page, focus mode, a school home
  page, reading view, citations.
- Reading `school.json` on Windows (`C:\ProgramData\Brisk\school.json`). The reader lives in
  the shared core so this is cheap later, but Windows doesn't look for the file in this
  project.
- ARM computers, Fedora/RPM, Flatpak, Snap.
- Managing a room from a central console.

**Anti-goals (failures even if it works)**
- A student can loosen the room's rules from the keyboard, including by editing or deleting
  files in their own home folder.
- Brisk asks a student for an administrator password, or shows them update prompts they
  can't act on.
- Brisk runs with Chromium's page sandbox switched off.
- Brisk sends anything about the school, the machine or the students anywhere. The
  existing rules stand: only the search query goes to search services, and list downloads
  carry nothing about the user.
- The Linux build drifts from the Windows one: a feature or fix that lands on one platform
  only, without a stated reason.

## 3. Approaches (chosen: A)

- **A. One codebase with per-platform pieces (chosen).** `crates/brisk` keeps one
  controller. The six Windows-only pieces each get a Linux implementation, chosen at build
  time (`cfg(target_os)`). `brisk-core` stays pure and gains the school-file logic.
  - For: every fix reaches both platforms, and the room file is shared with Windows later.
  - Cost: some `cfg` plumbing, and Linux builds and tests run in WSL.
- **B. A separate Linux shell reusing only `brisk-core`.** Faster to start, but every change
  to the browser would be done twice. Rejected: it drifts.
- **C. WebKitGTK (GNOME Web's engine) on Linux.** Lighter, but Shield, the PDF tools and page
  behaviour would differ, and much would be rewritten. Rejected: it isn't the same Brisk.

## 4. Design

### 4.1 The room settings file

**Location and permissions**
- Path: `/etc/brisk/school.json`, owned by root, mode 0644. The package creates
  `/etc/brisk/` but never ships or overwrites the file.
- Brisk runs as the student and only reads it. Students can't write in `/etc`, which is what
  keeps the room's rules in place.

**Contents.** UTF-8 JSON, camelCase, unknown fields ignored:

```json
{
  "version": 1,
  "ageGroup": "child",
  "pin": { "salt": "<32 hex>", "hash": "<64 hex>" },
  "allowed": ["school.example", "classroom.example"],
  "blocked": ["games.example"],
  "dns": "cleanBrowsing"
}
```

- **`ageGroup`:** the existing `AgeGroup` values. Required.
- **`pin`:** the existing `PinHash` (Argon2id, same parameters), as hex. Required.
- **`allowed`, `blocked`:** domains, normalised like the Family page's lists. Optional.
- **`dns`:** `cleanBrowsing` or `cloudflare`. Optional, default `cleanBrowsing`. `off` is not
  accepted in a room file.
- Kinds of site and social sites follow the age group's defaults. Shield is always on. The
  file has no way to allow ads on a site.

**Precedence.** When the file is valid, it replaces the matching settings from the user's
own `family.json`, which are ignored while the file is there.

Everything a student owns can be edited or deleted by that student, and so can the key that
seals it. So in a room (my call, after the builder check):
- **Teacher allows and the PIN lockout live in memory only.** They are never read from or
  written to the user's `family.json`. Restarting Brisk clears today's teacher allows and the
  lockout count.
- **Only harmless state is kept in the user's files:** blocks per day, list update times and
  the Shield trust fingerprints. Forging these lets nothing through: the fingerprints only
  decide whether a downloaded list is reused or fetched again.
- **The room's settings are never sealed into `family.json`,** so removing the file leaves no
  school PIN or list behind.
- **The file stores the PIN hash as hex.** `PinHash` gets a hex form for the file; its
  existing stored form doesn't change.

**A file that is present but invalid** (unreadable, bad JSON, wrong version, missing or
invalid `ageGroup`/`pin`) **fails closed:**
- the strictest settings apply: the `child` age group, no allowed sites, no teacher allow
  (there is no valid PIN);
- the Family page and block page say this computer's school settings can't be read, and to
  ask the school's IT;
- Brisk logs why.

An absent file means home mode: today's behaviour.

**The core API** (`brisk-core::family::school`):
- `parse(bytes) -> Result<SchoolPolicy, SchoolError>`
- `apply(policy, &mut FamilyConfig)`, which overlays the file onto the loaded config
- `strictest() -> FamilyConfig` for the invalid case

All of it is pure and unit-tested. The shell reads the file once at start.

**What the PIN does in a room**
- The block page offers **"Allow today"** only (no "for an hour", no "always"). A correct PIN
  calls the existing `allow_until(domain, next_local_midnight)`.
- The existing lockout after wrong PINs applies.
- The Family page opens read-only with the PIN. It shows the settings, the room-managed note
  and the blocks per day, and nothing can be changed.
- The block page says "Ask a teacher" instead of "Ask a parent".
- The PIN does not override what the existing filter never lets a temporary allow override.
  The rules stay exactly those of `Filter::decide` today.

**Making the file: `brisk --make-school-file <path>`**
- IT runs it once. It asks for the age group, asks for the PIN twice (not echoed), and
  optionally reads allowed and blocked lists from text files.
- It writes the JSON with a fresh salt. Copying it to `/etc/brisk/` on each machine is IT's
  job; the guide gives the commands.
- It refuses PINs shorter than 8 or longer than 12 digits (see 4.9). In a room the PIN pads
  accept 8 to 12 digits. Home mode, and Windows, keep 4 to 6.

### 4.2 Platform pieces (the six Windows-only parts)

Each piece sits behind a small module whose interface is shared, with `windows.rs` and
`linux.rs` implementations. Windows code moves; it doesn't change.

| Piece | Windows today | Linux |
|---|---|---|
| Settings protection (`family_runtime` `Protector`) | DPAPI, current user | A random 32-byte key in `<data>/key` (mode 0600) and ChaCha20-Poly1305. A missing or wrong key reads as tampered, so the strictest defaults apply, as today. Like DPAPI, this guards against other users and casual edits, not against the same user. In a room it holds only local state; the rules are in `/etc`. |
| Reminder pop-ups (`notify`) | WinRT toasts with the `brisk-app:` protocol | Desktop notifications over D-Bus (`org.freedesktop.Notifications`, via `notify-rust`). Reminders pop up only while Brisk is open (owner, 2026-12-24). Any that came due while it was closed show as missed when Brisk next opens, using the existing "missed" state. A click opens the reminder. With no notification service, Brisk logs it and the reminder still shows in the side panel. |
| Identity (`identity`) | AppUserModelID, Start menu shortcut, registry protocol | Nothing at runtime. The package installs `brisk.desktop` (with `x-scheme-handler/brisk-app`, `http`, `https` and `text/html`) and icons. |
| Update install (`update_install`, `updater`) | Downloads and runs the signed installer | Off in the `.deb` build: no checks, no bar. `apt` updates Brisk. |
| System language and local date (`l10n_runtime`, `updater::local_today`) | `GetUserDefaultLocaleName`, `GetLocalTime` | Language from `LC_ALL`, then `LC_MESSAGES`, then `LANG` (`es_AR.UTF-8` becomes `es-AR`), then fed into the existing language rules, generalised from "Windows locale" to "system locale". Local date and next midnight come from the system time zone. |
| Fonts for text typed onto a PDF (`brisk-pdf/src/edit.rs`) | A list of files in `%WINDIR%\Fonts` | A list of known Noto and DejaVu files under `/usr/share/fonts` (the packages the `.deb` recommends), covering the same scripts. Missing files fall back as on Windows today (Helvetica, Latin only). |
| Development log (`lib.rs::log`) | `C:/brisk-build/brisk.log` | `<data>/brisk.log`, capped (for example the last 1 MB). Windows unchanged. |

**Also Linux-specific**
- **Start-up:** on Linux the `brisk` binary is the app (no CEF bootstrap, no `cdylib`
  entry). It runs CEF's sub-process and initialise steps directly.
- **PDFium:** loaded as `libpdfium.so` from beside the binary, from the same pdfium-binaries
  project as `pdfium.dll`.
- **Desktop shortcut:** the ⋯ menu's "Add a desktop shortcut" is hidden on Linux; the
  package's menu entry covers it.
- **Data folder:** `dirs::data_local_dir()` (`~/.local/share/Brisk`), as today. Notes,
  drawings and history stay per Linux account. If a room shares one account, students share
  them; the guide says so.

### 4.3 The page sandbox

Chromium isolates web pages with Linux user namespaces, or with a setuid helper. Ubuntu 24.04
restricts unprivileged user namespaces through AppArmor. The package:
- installs CEF's `chrome-sandbox` owned by root, mode 4755, in `/opt/brisk/`;
- installs an AppArmor profile, `/etc/apparmor.d/brisk`, for `/opt/brisk/brisk` granting
  `userns`, and reloads it on systems with AppArmor.

Brisk never passes `--no-sandbox`. On Linux, `harden_command_line` also removes the switches
that turn the sandbox off or weaken it (`no-sandbox`, `disable-setuid-sandbox`,
`disable-namespace-sandbox`, `no-zygote`, `single-process`, `disable-gpu-sandbox`), so a
student can't start `/usr/bin/brisk --no-sandbox`. Windows keeps its current list. If neither
sandbox works, Brisk shows an error page naming the cause instead of running without the
sandbox.

### 4.4 The package

- **Name:** `brisk`, architecture `amd64`.
- **Files:**
  - the app in `/opt/brisk/` (binary, CEF files, `libpdfium.so`, data files,
    THIRD-PARTY-NOTICES);
  - a `/usr/bin/brisk` link;
  - `/usr/share/applications/brisk.desktop`;
  - icons in `/usr/share/icons/hicolor/`;
  - the AppArmor profile;
  - `/etc/brisk/`;
  - docs in `/usr/share/doc/brisk/`: copyright, changelog, and the school guide in the 14
    languages.
- **Default browser:** `postinst` registers `/usr/bin/brisk` as an `x-www-browser` and
  `gnome-www-browser` alternative, at a priority that doesn't take over unless IT chooses it.
  The guide shows IT how to make Brisk the default and remove other browsers.
- **Depends** on the libraries CEF needs, found with `dpkg-shlibdeps` on the built files.
- **Recommends** `fonts-noto-core`, `fonts-noto-cjk` and `fonts-dejavu-core`.
- **Built by** `scripts/package-deb.sh` with `dpkg-deb`, from a staged tree. No new
  packaging framework.

### 4.5 Updates through apt

- Each release builds the `.deb` and publishes it on GitHub Releases. It also publishes an apt
  repository (`dists/stable/main/binary-amd64`, `Packages`, `Release`, `InRelease`), signed
  with an OpenPGP key that only the owner holds. (Changed 2026-12-26: hosted on Cloudflare R2
  at `https://apt.briskbrowser.org`, not GitHub Pages, which refuses files over 100 MB.)
- IT adds the source once: the keyring file plus one `sources` line, given in the guide.
- Owner step, like the Windows update key: generate the signing key and keep it offline. The
  release script refuses to publish without it.
- The repository is plain files: no server and no cost.

### 4.6 Words (all 14 languages)

New or changed messages, drafted in every language and left as drafts until each language's
reviewer marks them:

| Id | What it says |
|---|---|
| `lang-follow-system` | "Follow the system language". On Linux only, in place of "Follow Windows". |
| `rust-pdf-no-downloads` | Reworded to be platform-neutral ("This computer has no Downloads folder…"). This changes the message in every language, so existing review marks on these files need a fresh review, as the review tool already enforces. |
| `family-limits-linux` | The Family page's limits paragraph for Linux: no mention of Microsoft Family Safety. It advises that IT removes other browsers and gives each student a standard (non-administrator) account. |
| `blocked-ask-teacher`, `blocked-allow-today` | The block page in a room. |
| `family-school-managed`, `family-school-unreadable` | The Family page's notes in a room. |
| `school-file-*` | The prompts and errors of `--make-school-file`. |

Platform-specific choices live in the shell. The pages receive which message ids to use, so
no page code tests the operating system.

### 4.7 Fonts

`ui/shared/brand.css` appends Linux fonts to each `:lang()` stack, after the Windows ones:
- **Latin:** Noto Sans, DejaVu Sans.
- **Arabic and Hebrew:** Noto Sans Arabic, Noto Sans Hebrew.
- **Chinese, Japanese and Korean:** Noto Sans CJK SC, Noto Sans CJK JP, Noto Sans CJK KR.

Allo stays the brand font. Brisk ships no new font files; the package recommends the Noto
packages.

### 4.8 Build and test

- **Build host:** WSL with Ubuntu 22.04, the oldest target. Building there keeps the glibc
  requirement low enough for every target. Installing that WSL system is an owner-approved
  step when building starts.
- **CEF:** CEF 158's Linux x64 distribution, fetched by the existing `cef` crate build
  utility, like on Windows.
- **Tests:**
  - `cargo test` for both crates passes on Windows and on Linux.
  - UI tests (Vitest) don't depend on the platform.
  - Clippy stays at its current count on Windows and gets a recorded baseline on Linux.
- **Package checks without a screen:** install the `.deb` in clean Ubuntu 22.04, Ubuntu
  24.04 and Debian 12 containers (Docker Desktop is already on the owner's PC), then check:
  - the files, the sandbox helper's owner and mode, the AppArmor profile and the alternatives
    entry;
  - removing the package leaves `/etc/brisk/school.json` in place;
  - a headless start under `xvfb-run` reaches the log's `ui ready`, with and without a room
    file, and with an invalid one;
  - the sandbox stays on: no `--no-sandbox`, and the log says which sandbox is active.
- **Sandbox and AppArmor on a real kernel:** containers on WSL2 can't exercise these (no
  AppArmor; Docker's seccomp rules), so they are checked on a Hyper-V virtual machine with
  Ubuntu 24.04 desktop, on the owner's Windows 11 Pro (owner, 2026-12-24). I prepare it
  with the owner's OK when building starts. There I check:
  - the `.deb` installs;
  - the user-namespace sandbox is active under the AppArmor profile;
  - with the profile removed, the setuid helper takes over;
  - with both off, Brisk shows its error page rather than running unprotected.
- **On-screen checks (the owner, on the virtual machine):** a new
  `docs/manual-checklist.md` section, covering:
  - setup skipped with a room file;
  - the read-only Family page;
  - "Allow today", and the site blocked again the next day;
  - notifications;
  - Chinese, Japanese and Korean shown with Noto;
  - Arabic and Hebrew mirrored;
  - the default-browser steps from the guide.

### 4.9 Known limits (stated in the guide)

- **The PIN can be guessed.** The room file must be readable by students, because Brisk runs
  as them. A student who copies it can try PINs offline. The lockout only slows guessing at
  the keyboard, and a restart clears it. That is why room PINs are 8 to 12 digits. Even so, a
  guessed PIN only lets one site through, on one machine, until midnight or the next restart.
  It never changes the room's rules.
- **Brisk protects browsing in Brisk only.** In a room, IT removes other browsers and gives
  students standard accounts.
- **A shared student account shares notes and drawings.**

## 5. What's left to the builder

- The exact module layout for the platform pieces, and how `cfg` gates the `cdylib` and the
  sandbox feature, provided Windows builds and behaviour are unchanged.
- The `notify-rust` or `zbus` version, and the ChaCha20-Poly1305 crate (RustCrypto). Both
  must be GPL-compatible and added to THIRD-PARTY-NOTICES through `scripts/notices.py`.
- The log cap size, and the exact priority for the alternatives.
- The CEF Linux distribution details, and which CEF files go into `/opt/brisk`.
- How the shell tells the pages to use the room or Linux message ids (an existing message
  carrying a flag, or a new one).
