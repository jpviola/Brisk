# Brisk: installer, updates and portable version (design)

Date: 2026-12-23. Status: draft for the owner's review.

## Intent

Today Brisk is a folder built on the developer's machine. Parents need to install it like any
Windows program, and to get new versions without hunting for them. The owner asked for:

1. an installer program;
2. Brisk itself announcing new versions, with the choice to update;
3. a portable version as well.

Who it's for: mainly parents installing on a home PC (owner, 2026-12-23). Success: a parent
downloads one file, installs Brisk once with an administrator's permission, and from then on
Brisk says when a new version is ready and installs it on request. A child without
administrator rights can't remove or replace Brisk.

## Goals

- One installer, `Brisk-Setup-<version>.exe`, that installs Brisk for the whole computer.
- Brisk checks for a new version once a day and shows a bar: "Brisk <version> is ready."
  **Update now** / **Later**.
- **Update now** downloads the new installer, verifies it, installs it, and Brisk restarts.
- A portable zip, `Brisk-Portable-<version>.zip`, for adults and teachers, that keeps its data
  next to itself.
- A release script that produces the installer, the zip and the signed update manifest from
  one command.

## Non-goals

- An MSI or Microsoft Store package (an MSI can come later if schools ask).
- Silent background updates without asking, delta updates, an update service running as SYSTEM.
- Code signing (Authenticode). The installer works unsigned; Windows SmartScreen shows "unknown
  publisher" until the owner buys a certificate. The release script leaves a place for it.
- Linux or macOS packages.
- An installer in other languages (the languages project adds them; Inno Setup supports them).

## Anti-goals (failure even if it works)

- Brisk running a downloaded file it hasn't verified. A swapped file on GitHub, or on the way
  down, must never run.
- An update that resets or weakens the family settings, or an installer that touches them.
- Moving to an older version through an update.
- An update check that sends anything about the user, or a bar that nags (more than once per
  start, or again the same day after **Later**).
- A child without administrator rights able to uninstall or replace Brisk.

## Constraints

- Windows 11 x64; the release bundle from `scripts/bundle.ps1` (with its approval gates) is the
  input.
- Network rule: only the update check and the installer download are new. Both are HTTPS
  requests to GitHub with no cookies, no identifier and the fixed User-Agent
  `Brisk/<version> (+https://github.com/jpviola/Brisk)`.
- The version is the workspace version in `Cargo.toml` (now 0.1.0), semantic versioning.
- Family settings live per user in `%LOCALAPPDATA%\Brisk` and stay there; installing and
  updating never touch that folder.

## Approaches considered

- **A. Inno Setup installer plus Brisk's own updater (chosen by the owner).** Free and widely
  used. Brisk checks GitHub Releases and verifies a signed manifest itself.
- **B. The same with an MSI (WiX).** The format schools use for mass installs, but harder to build
  and customise. Not needed for parents.
- **C. Microsoft Store.** Free signing and updates, but per-user installs (easier for a child to
  remove), packaging and review hurdles for a CEF browser, and no portable version.

## Design

### The installer

- Built with Inno Setup 6 from `installer/brisk.iss`. It packs the release bundle folder.
- Installs to `C:\Program Files\Brisk` for all users and asks for an administrator once (UAC).
- Creates a Start menu entry. A ticked-by-default box on the last page adds a desktop shortcut.
  Both use the brand icon and Brisk's AppUserModelID, as `identity.rs` does today.
- Registers in Windows "Installed apps" with the brand icon, the version and an uninstaller.
  Uninstalling needs an administrator, so a child can't remove Brisk. It removes the program
  folder only; each user's settings, notes and drawings stay (a reinstall finds them).
- Run by an update, the installer closes Brisk if it is still open, replaces the files and
  starts Brisk again.
- Licence page: GPL-3.0, with THIRD-PARTY-NOTICES.txt installed beside brisk.exe.

### Releases and the signed manifest

A release on GitHub (`https://github.com/jpviola/Brisk/releases`), tagged `v<version>`, carries:

- `Brisk-Setup-<version>.exe`
- `Brisk-Portable-<version>.zip`
- `latest.json`, the update manifest
- `latest.json.sig`, an Ed25519 signature of the exact bytes of `latest.json`

`latest.json`:

```json
{
  "version": "0.2.0",
  "date": "2027-01-15",
  "notes": "One or two plain sentences on what changed.",
  "installer": { "url": "https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Setup-0.2.0.exe", "size": 123456789, "sha256": "…" },
  "portable": { "url": "https://github.com/jpviola/Brisk/releases/download/v0.2.0/Brisk-Portable-0.2.0.zip", "size": 123456789, "sha256": "…" }
}
```

- The Ed25519 **public** key is built into Brisk. The **private** key is made once by the
  owner with the release tool and never enters the repository (see "The owner's key").
- Brisk accepts a manifest only if the signature verifies with the built-in key, the JSON parses,
  the version is newer than its own, and both URLs start with
  `https://github.com/jpviola/Brisk/releases/download/`.
- The downloaded installer must match the manifest's size and SHA-256 before it runs.

### The update check

- In the existing family updater thread: at start and then once every 24 hours, Brisk fetches
  `https://github.com/jpviola/Brisk/releases/latest/download/latest.json` and `.sig` (5 KB cap
  each, 30 s timeout). A failure is logged and retried at the next check.
- A newer, verified version is offered once per start. **Later** hides the bar until the next
  start, and at most once per day.

### What the user sees

A bar under the toolbar, built the same way as the find bar (the top bar grows while it shows):

- "Brisk 0.2.0 is ready." + the manifest's notes, shortened to one line, + **Update now** / **Later**.
- After **Update now**: "Downloading the update… 45%". Then: "Windows will ask for an
  administrator's permission to install it." The installer starts and Brisk closes.
- If the download or the check fails: "The update couldn't be downloaded. Brisk will try again
  later." + **Close**.
- Portable copies show "Brisk 0.2.0 is ready." + **Download** (opens the release page in a tab)
  / **Later**, since a portable copy can't install itself.

A child sees the same bar. Installing needs an administrator, so a child can't complete it
alone; **Later** is always there.

### The portable version

- **A separate build.** The zip's brisk.dll is built with a `portable` cargo feature; the
  installed build is not. Only the portable build reads the `portable` marker file. The installed
  build ignores it wherever it runs from, so copying `C:\Program Files\Brisk` into a user folder
  and adding the marker still uses that Windows account's own family settings (owner,
  2026-12-23: block the folder-copy route).
- The zip holds the portable bundle plus a file named `portable` and `README-portable.txt`.
- When the portable build finds `portable` next to brisk.exe, it keeps its data in a `Data`
  folder beside it instead of `%LOCALAPPDATA%\Brisk`.
- Its family settings are still encrypted with Windows' per-user key. On another computer or
  user account they can't be read, so Brisk starts at its strictest settings and asks for a new
  PIN (fail closed).
- **Labelled for what it is.** The first-run setup page of a portable copy says "Portable copy:
  for adults and teachers. For a child, install Brisk and use Microsoft Family Safety." So does
  `README-portable.txt`.
- **Accepted risk (owner, 2026-12-23).** A child can download the portable zip and set its PIN,
  just as they could download any other browser. Brisk's limits text already recommends Microsoft
  Family Safety, which can restrict a child's account to approved programs, and so covers both.

### The owner's key

- `crates/brisk-release` (a small command-line tool in the workspace): `keygen` writes a private
  key file and prints the public key to paste into Brisk; `sign latest.json` writes the signature.
- The private key file lives on the owner's computer, outside the repository, with a backup on a
  USB stick or a password manager. Losing it means existing installs can't receive updates
  (users would reinstall by hand). Leaking it means someone could sign a fake update. A new key
  then needs a new release that people install by hand.

### The release script

`scripts/release.ps1`:

1. Runs `scripts/bundle.ps1` (its approval gates still apply).
2. Builds the installer with Inno Setup's `ISCC.exe`.
3. Builds brisk again with the `portable` feature and zips the portable version.
4. Writes `latest.json` with sizes and SHA-256s.
5. Signs it with `brisk-release sign`.
6. Prints the `gh release create` command.

Publishing the release stays the owner's step. There is a commented placeholder for
Authenticode signing.

## Testing

- **Manifest:**
  - accepted with a good signature;
  - refused for a tampered byte, a signature from another key, a truncated or malformed file,
    the same or an older version, or a URL outside the repository's releases.
- **Versions:** semantic version compare (0.10.0 > 0.9.1; 1.0.0 > 0.9.9).
- **Installer download:** a size or SHA-256 mismatch never runs; the file is deleted.
- **Portable:** the data folder is `Data` beside the exe only in the portable build and only when
  the `portable` marker exists; the installed build ignores the marker.
- **UI:** each bar state and its buttons; **Later** hides the bar until the next start.
- **Release tool:** keygen, sign and verify round trip.
- **Manual (owner):** install, Start menu and desktop shortcut, uninstall needing an
  administrator, an update from a local test release, portable on a USB stick.

## Order of work

1. Version compare, the manifest format and signature check, and the release tool
   (keygen, sign).
2. The update check in the updater thread and the bar in the top bar.
3. Download, verify and run the installer.
4. The Inno Setup script and the portable mode.
5. The release script, README, checklist.

## Builder's calls (from the builder check)

- **Update timing.** The update check runs inside the 6-hour updater loop but only when 24 hours
  have passed since the last successful check (time kept in a small file in the data folder).
- **Later.** "Later" lasts for the rest of the calendar day: the bar returns at the first start on
  a later day.
- **Restart as the right user.** After an elevated install, the installer's final "start Brisk"
  step runs as the original user (Inno Setup `runasoriginaluser`), never as the administrator who
  typed the password.
- **No swap before running.** The installer is downloaded into a fresh folder under the user's
  temp folder, then hashed and run from a handle held open and denying writes, so it can't be
  swapped between the check and the start.
- **One Start menu entry.** The installed build stops creating the per-user Start menu entry that
  `identity.rs` writes today, because the installer creates the all-users one. The portable and
  development builds keep it.
- **Redirects.** GitHub's release downloads redirect to its content host; the download follows
  redirects but checks the starting URL against the manifest rule.
- **Other accounts.** Copies of Brisk open in other Windows accounts during an update are closed
  by the installer (Restart Manager). If one can't be closed, the installer asks to retry, or to
  finish after a reboot.
- **How Inno Setup elevates (found in the final review).** Inno's loader starts *without*
  administrator rights, unpacks its setup program into the temp folder and asks for an
  administrator part way through. So Brisk doesn't close itself after starting the installer.
  It keeps the installer file locked and waits for the installer to exit, and Restart Manager
  (`CloseApplications=force`) closes Brisk once setup really runs. If the installer exits while
  Brisk is still open (a declined administrator prompt, or an error), nothing was installed:
  Brisk deletes the file and shows the failure bar. Known limit: the copy Inno unpacks and runs
  as administrator lives in the user's temp folder, which Brisk can't lock.
- **A found update is kept.** A verified newer manifest is saved with its signature in the data
  folder, checked again at each start and offered, until that version is installed.

## Left to the builder

- The exact Inno Setup pages and wording beyond what's above.
- The Ed25519 crate (`ed25519-dalek`) and SHA-256 crate (`sha2`), and the JSON shape's field
  order.
- How the bar fits the top bar's layout, following the find bar.

## Decided by the owner (2026-12-23)

- Approach A: Inno Setup installer plus Brisk's own updater, and a portable zip.
- Mainly parents on a home PC: install for the whole computer, administrator once.
