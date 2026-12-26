# Brisk installer, updates and portable version Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Install Brisk for the whole computer with one Inno Setup installer, have Brisk announce and install signed updates from GitHub Releases, and ship a portable zip that keeps its data beside itself.

**Architecture:** A pure `update` module in brisk-core parses versions, verifies the Ed25519-signed `latest.json` and checks file hashes. A new `updater.rs` in the brisk shell runs the daily check in the existing updater thread, shows a bar in the top bar, and downloads, verifies and launches the installer. A new `crates/brisk-release` CLI makes the owner's key and signs the manifest. `installer/brisk.iss` and `scripts/release.ps1` build the release. A `portable` cargo feature builds the portable brisk.dll.

**Tech Stack:** Rust (CEF 158 shell, ureq 3, serde_json, `ed25519-dalek` 2, `sha2` 0.10, `hex` 0.4, `windows` 0.62), TypeScript UI (Vite, Vitest), Inno Setup 6, PowerShell.

**Spec:** `docs/superpowers/specs/2026-12-23-brisk-installer-updates-design.md`

## Global Constraints

- Windows 11 x64. The input is the release bundle from `scripts/bundle.ps1`, with its approval gates.
- Only two new network requests: the update check and the installer download. Both are HTTPS GETs to GitHub through `net::agent` (fixed User-Agent `Brisk/<version> (+https://github.com/jpviola/Brisk)`, no cookies, no identifier).
- Check URLs: `https://github.com/jpviola/Brisk/releases/latest/download/latest.json` and `…/latest.json.sig`. Cap 5 KB each, 30 s timeout.
- Manifest URLs must start with `https://github.com/jpviola/Brisk/releases/download/`.
- Accept a manifest only if the signature verifies with the built-in key, the JSON parses, the version is newer than Brisk's own, and both URLs pass the prefix rule. Never move to an older or equal version.
- Never run a downloaded file whose size and SHA-256 don't match the manifest. Delete it on a mismatch.
- The version is the workspace version (`env!("CARGO_PKG_VERSION")`, now `0.1.0`), compared as semantic versions.
- Installing and updating never touch `%LOCALAPPDATA%\Brisk` (family settings, notes, drawings).
- The check runs in the 6-hour updater loop, but only after 24 h since the last successful check. That time is kept in `update-checked.txt` in the data folder.
- The bar shows at most once per start. **Later** hides it for the rest of the local calendar day, kept in `update-later.txt`.
- Exact copy:
  - "Brisk {version} is ready." + notes on one line + **Update now** / **Later**;
  - "Downloading the update… {n}%";
  - "Windows will ask for an administrator's permission to install it.";
  - "The update couldn't be downloaded. Brisk will try again later." + **Close**;
  - portable: "Brisk {version} is ready." + **Download** / **Later**;
  - setup page and `README-portable.txt`: "Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety."
- The portable build is the `portable` cargo feature. Only it reads the `portable` marker. The installed and development builds ignore the marker wherever they run from.
- The private key never enters the repository. Until the owner pastes a public key, Brisk has none and skips the check (logs "no update key built in").
- No Authenticode signing; the release script leaves a commented placeholder.
- **Line endings:**
  - CRLF: crates/brisk* `.rs` files except brisk-core `tabs.rs`, `family/config.rs` and `family/mod.rs` (LF); `ui/topbar/main.ts`, `ui/topbar/style.css`, `ui/topbar/index.html`, `ui/shared/protocol.ts`.
  - LF: new ui files, `scripts/*`, `installer/*`, README.md, docs.
- Commits end with `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Review Focus

1. **A redirect or an asset URL that leaves GitHub.** A manifest whose installer URL is `https://github.com.evil.example/…` or `https://github.com/someone/Brisk/releases/download/…` is refused. Test `prefix_lookalikes_are_refused` in Task 1.
2. **A download cut off midway, or longer than promised.** It never runs and leaves no file. Tests `short_download_is_not_run` and `oversized_download_stops_at_the_promised_size` in Task 3.
3. **The file swapped after hashing.** While Brisk holds the verified installer, another process can't write to it. Test `held_installer_refuses_writers` in Task 3.
4. **Later pressed, then Brisk restarted the same day.** The bar stays hidden; it returns the next day. Test `later_hides_until_the_next_day` in Task 1 and the UI test `later sends updateLater and hides the bar` in Task 2.
5. **A `portable` marker beside the installed build.** Data stays in `%LOCALAPPDATA%\Brisk`. Test `installed_build_ignores_the_marker` in Task 4.

---

### Task 1: Versions, the signed manifest and the release tool

**Files:**
- Create: `crates/brisk-core/src/update.rs` (LF)
- Modify: `crates/brisk-core/src/lib.rs` (add `pub mod update;`), `crates/brisk-core/Cargo.toml` (add `ed25519-dalek = "2"`, `sha2 = "0.10"`, `hex = "0.4"`; serde/serde_json if not already present)
- Create: `crates/brisk-release/Cargo.toml`, `crates/brisk-release/src/main.rs` (LF)
- Modify: root `Cargo.toml` members (add `"crates/brisk-release"`)

**Interfaces:**
- Produces (brisk-core `update`):
  - `pub struct Version { pub major: u64, pub minor: u64, pub patch: u64 }`: derives `Ord, Eq, Clone, Copy, Debug`. `Version::parse(s: &str) -> Option<Version>` accepts `MAJOR.MINOR.PATCH` (digits only, optional leading `v`). `Display` prints `1.2.3`.
  - `pub struct Asset { pub url: String, pub size: u64, pub sha256: String }` (serde).
  - `pub struct Manifest { pub version: String, pub date: String, pub notes: String, pub installer: Asset, pub portable: Asset }` (serde, field order as written).
  - `pub const RELEASES_PREFIX: &str = "https://github.com/jpviola/Brisk/releases/download/";`
  - `pub const MANIFEST_URL: &str = "https://github.com/jpviola/Brisk/releases/latest/download/latest.json";` and `SIGNATURE_URL` (the same + `.sig`).
  - `pub const MAX_MANIFEST_BYTES: usize = 5 * 1024;`
  - `pub enum UpdateRejected { BadSignature, Malformed, NotNewer, BadUrl }` (Debug, PartialEq).
  - `pub fn verify_manifest(json: &[u8], sig: &[u8], public_key: &[u8; 32], current: &Version) -> Result<Manifest, UpdateRejected>`. `sig` is the `.sig` file: 128 lowercase or uppercase hex characters, surrounding whitespace allowed. The signature is checked first, over the exact bytes of `json`.
  - `pub fn sha256_hex(r: &mut impl std::io::Read) -> std::io::Result<String>`: lowercase hex.
  - `pub fn check_due(last_ok_ms: Option<u64>, now_ms: u64) -> bool`: true when `None` or ≥ 24 h have passed (also true if `now_ms < last_ok_ms`, a clock moved back).
  - `pub fn later_hides(later_day: Option<&str>, today: &str) -> bool`: true only when `later_day == Some(today)`.
  - `pub fn release_page(version: &str) -> String`: `https://github.com/jpviola/Brisk/releases/tag/v{version}`.
- Produces (`brisk-release` binary):
  - `brisk-release keygen <private-key-path>`: refuses if the file exists. Writes the 32-byte secret as 64 hex chars and prints `pub const UPDATE_PUBLIC_KEY: Option<[u8; 32]> = Some(hex32("<64 hex>"));`.
  - `brisk-release sign <private-key-path> <latest.json>`: writes `<latest.json>.sig` (128 hex chars + `\n`).
  - `brisk-release verify <public-key-hex> <latest.json>`: exits 0 if `.sig` verifies, 1 if not. Used by the release script and the round-trip test.

- [ ] **Step 1: Write the failing tests** in `update.rs` `#[cfg(test)] mod tests`. Use a helper that signs with `SigningKey::from_bytes(&[7u8; 32])` and builds a manifest for version `0.2.0` with URLs `{RELEASES_PREFIX}v0.2.0/Brisk-Setup-0.2.0.exe` / `…Portable-0.2.0.zip`.
  - `versions_compare_numerically`:
    - `parse("0.10.0") > parse("0.9.1")`;
    - `parse("1.0.0") > parse("0.9.9")`;
    - `parse("v0.2.0") == parse("0.2.0")`;
    - `parse("0.2")`, `parse("0.2.0-beta")`, `parse("")` and `parse("a.b.c")` are `None`.
  - `good_manifest_is_accepted`: returns `Ok`, `version == "0.2.0"` against current `0.1.0`.
  - `tampered_byte_is_refused`: flip one byte of the JSON → `Err(BadSignature)`.
  - `other_key_is_refused`: signed with `[8u8; 32]` → `Err(BadSignature)`.
  - `truncated_or_malformed_is_refused`:
    - a validly signed `b"{\"version\":"` → `Err(Malformed)`;
    - a sig of 10 hex chars → `Err(BadSignature)`;
    - a sig that isn't hex → `Err(BadSignature)`.
  - `same_or_older_version_is_refused`: current `0.2.0` → `NotNewer`; current `0.3.0` → `NotNewer`; manifest version `"0.2"` → `Malformed`.
  - `prefix_lookalikes_are_refused`, each validly signed, expecting `Err(BadUrl)`:
    - installer URL `https://github.com.evil.example/jpviola/Brisk/releases/download/x.exe`;
    - portable URL `https://github.com/someone/Brisk/releases/download/x.zip`;
    - installer URL `http://github.com/jpviola/Brisk/releases/download/x.exe`.
  - `sha256_matches_known_value`: `sha256_hex(&mut &b"abc"[..])` == `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`.
  - `check_runs_daily`:
    - `check_due(None, 0)` is true;
    - `check_due(Some(0), 24*3600*1000 - 1)` is false;
    - `check_due(Some(0), 24*3600*1000)` is true;
    - `check_due(Some(1000), 10)` is true.
  - `later_hides_until_the_next_day`:
    - `later_hides(Some("2026-12-23"), "2026-12-23")` is true;
    - `later_hides(Some("2026-12-23"), "2026-12-24")` is false;
    - `later_hides(None, "2026-12-23")` is false.

- [ ] **Step 2: Run them to verify they fail**
  Run (bash): `export CEF_PATH="$USERPROFILE/.local/share/cef"; cargo test -p brisk-core update:: -q`
  Expected: compile error, `update` module items not found.

- [ ] **Step 3: Implement `crates/brisk-core/src/update.rs`.** Check order in `verify_manifest`:
  1. decode the hex signature (else `BadSignature`);
  2. verify with `VerifyingKey::from_bytes(public_key)` and `verify_strict` (else `BadSignature`);
  3. `serde_json::from_slice` (else `Malformed`);
  4. `Version::parse(&m.version)` (else `Malformed`);
  5. newer than `current` (else `NotNewer`);
  6. both URLs `starts_with(RELEASES_PREFIX)` (else `BadUrl`).

  Also reject a `json` longer than `MAX_MANIFEST_BYTES` as `Malformed`.

- [ ] **Step 4: Run the tests to verify they pass**
  Run: `cargo test -p brisk-core update:: -q`
  Expected: all pass.

- [ ] **Step 5: Write the release tool's failing round-trip test** at `crates/brisk-release/tests/round_trip.rs`, using `env!("CARGO_BIN_EXE_brisk-release")` and a `tempfile::tempdir()`.
  - `keygen_sign_verify_round_trip`:
    - `keygen dir/k` exits 0;
    - its stdout contains `Some(hex32("` followed by 64 hex chars;
    - a second `keygen dir/k` exits non-zero (refuses to overwrite);
    - `sign dir/k dir/latest.json` writes `latest.json.sig` of 129 bytes;
    - `verify <printed hex> dir/latest.json` exits 0;
    - after one byte of `latest.json` changes, `verify` exits 1.

  Dependencies: `ed25519-dalek` (with `rand_core` feature), `rand` 0.8 (`OsRng`), `hex`; `tempfile` as a dev-dependency.

- [ ] **Step 6: Run it to verify it fails, implement `main.rs`, run it to verify it passes**
  Run: `cargo test -p brisk-release -q`
  Expected: first a build failure (no binary), then PASS.

- [ ] **Step 7: Commit**
  ```bash
  git add Cargo.toml Cargo.lock crates/brisk-core crates/brisk-release
  git commit -m "Signed update manifest, version compare and the release key tool"
  ```

---

### Task 2: The daily check and the update bar

**Files:**
- Create: `crates/brisk/src/updater.rs` (CRLF), `crates/brisk/src/update_key.rs` (CRLF)
- Create: `crates/brisk/src/ui_task.rs` (CRLF): move `post_ui` and its `RunOnUi` task out of `pdf_bridge.rs` as `pub(crate) fn post_ui(delay_ms: i64, f: impl FnOnce() + Send + 'static)`. `pdf_bridge.rs` then imports it.
- Modify: `crates/brisk/src/lib.rs` (modules), `crates/brisk/src/family_runtime.rs` (call `crate::updater::check_if_due(&dir)` after `kind_lists::update_if_due`), `crates/brisk/src/controller.rs` (Ready handler and the three new UI messages), `crates/brisk/Cargo.toml` (windows feature `Win32_System_SystemInformation`)
- Modify: `crates/brisk-core/src/protocol.rs`, `crates/brisk-core/src/pages.rs` (top-bar-only guard)
- Modify: `ui/shared/protocol.ts`, `ui/topbar/index.html`, `ui/topbar/main.ts`, `ui/topbar/style.css`
- Create: `ui/topbar/updatebar.ts` (LF), `ui/tests/updatebar.test.ts` (LF)

**Interfaces:**
- Consumes: Task 1's `verify_manifest`, `check_due`, `later_hides`, `release_page`, `MANIFEST_URL`, `SIGNATURE_URL`, `MAX_MANIFEST_BYTES`, `Version`, `Manifest`.
- Produces:
  - **protocol.rs `RustMessage`** (serde tag `type`, camelCase as the enum already does):
    - `UpdateAvailable { version: String, notes: String, portable: bool }`;
    - `UpdateProgress { percent: u8 }`;
    - `UpdateInstalling`;
    - `UpdateFailed`.
  - **protocol.rs `UiMessage`:** `UpdateNow`, `UpdateLater`, `UpdateDownload`.
  - **protocol.ts:** the same variants: `{type:"updateAvailable"; version: string; notes: string; portable: boolean}`, `{type:"updateProgress"; percent: number}`, `{type:"updateInstalling"}`, `{type:"updateFailed"}`, `{type:"updateNow"}`, `{type:"updateLater"}`, `{type:"updateDownload"}`.
  - **`update_key.rs`:** `pub const UPDATE_PUBLIC_KEY: Option<[u8; 32]> = None;` plus `pub const fn hex32(s: &str) -> [u8; 32]` (const hex decode; panics at compile time on bad input).
  - **`updater.rs`:**
    - `pub const PORTABLE_BUILD: bool = cfg!(feature = "portable");`
    - `pub fn check_if_due(data_dir: &Path)`: reads `update-checked.txt` (decimal ms). If `check_due` and a key is built in, it fetches both files with `net::agent(30 s)` and reads each through `.take(MAX_MANIFEST_BYTES + 1)`. On success it writes `update-checked.txt` with `now_ms`, stores the manifest in `static PENDING: Mutex<Option<Manifest>>`, and calls `offer()` through `post_ui(0, …)`. A rejection or failure is logged and leaves `update-checked.txt` unchanged.
    - `pub fn offer()` (UI thread): if a manifest is pending, the bar hasn't shown this start (`static SHOWN: AtomicBool`), `later_hides` is false (it reads `update-later.txt`) and `controller::current()` exists, it sends `UpdateAvailable { version, notes: one_line(&m.notes), portable: PORTABLE_BUILD }` and sets SHOWN.
    - `pub fn later(data_dir: &Path)`: writes `local_today()` to `update-later.txt`.
    - `pub fn release_page_url() -> Option<String>`: from the pending manifest.
    - `fn one_line(s: &str) -> String`: first line, trimmed, at most 140 chars with `…` when cut.
    - `fn local_today() -> String`: `YYYY-MM-DD` from `GetLocalTime`.
  - **Controller:**
    - `UiMessage::Ready` also calls `crate::updater::offer()`;
    - `UpdateLater` calls `updater::later(&crate::data_dir())`;
    - `UpdateDownload` opens `release_page_url()` in a new tab, as `OpenUrl` does;
    - `UpdateNow` calls `crate::updater::install()` (Task 3; in this task a stub that sends `UpdateFailed`).
  - **pages.rs:** `UpdateNow | UpdateLater | UpdateDownload` join the top-bar-only list at line 56.
  - **`updatebar.ts`:** `export function setupUpdateBar(root: HTMLElement, send: (m: UiMessage) => void, onResize: () => void): { receive(msg: RustMessage): boolean; height(): number }`. `receive` returns true when it handled the message. The bar is `<div id="updatebar" hidden>` in `index.html`, below the find bar; its height counts in `updateHeight()` like the find bar's.

- [ ] **Step 1: Write the failing Rust tests**
  - In protocol.rs tests, `update_messages_round_trip`:
    - `{"type":"updateNow"}`, `{"type":"updateLater"}` and `{"type":"updateDownload"}` parse to the new `UiMessage`s;
    - `RustMessage::UpdateAvailable{version:"0.2.0".into(), notes:"n".into(), portable:false}` serialises to `{"type":"updateAvailable","version":"0.2.0","notes":"n","portable":false}`;
    - `UpdateProgress{percent:45}` serialises to `{"type":"updateProgress","percent":45}`.
  - In pages.rs tests: each of `UpdateNow`, `UpdateLater` and `UpdateDownload` is refused from `brisk://newtab/` and allowed from `brisk://ui/`, using the same helper the existing guard tests use.
  - In updater.rs tests:
    - `one_line_takes_the_first_line_and_shortens`: `"a\nb"` → `"a"`; 200 × `x` → 140 chars ending `…`.
    - `hex32_decodes`: `hex32("00…01")` (64 chars) ends in `1`.
    - `no_key_means_no_check`: `check_if_due` with a temp dir and `UPDATE_PUBLIC_KEY == None` creates no `update-checked.txt`.

- [ ] **Step 2: Write the failing UI tests** in `ui/tests/updatebar.test.ts`, using the DOM helpers in `ui/tests/helpers.ts`:
  - `available shows version, notes and two buttons`: after `updateAvailable{version:"0.2.0",notes:"Faster tabs.",portable:false}` the bar is visible, its text contains "Brisk 0.2.0 is ready." and "Faster tabs.", and the buttons read "Update now" and "Later".
  - `update now sends updateNow`.
  - `later sends updateLater and hides the bar`.
  - `progress shows the percent`: `updateProgress{percent:45}` → text "Downloading the update… 45%", no buttons.
  - `installing shows the administrator line`: text "Windows will ask for an administrator's permission to install it."
  - `failure shows close`: `updateFailed` → "The update couldn't be downloaded. Brisk will try again later.", button "Close"; clicking it hides the bar and sends nothing.
  - `portable shows download`: `portable:true` → buttons "Download" and "Later"; Download sends `updateDownload` and hides the bar.
  - `resize is called on every show and hide`.

- [ ] **Step 3: Run them to verify they fail**
  Run: `cargo test -p brisk-core protocol pages -q; cargo test -p brisk updater -q` and `cd ui && npx vitest run tests/updatebar.test.ts`
  Expected: compile errors and a missing module.

- [ ] **Step 4: Implement** the protocol variants (Rust and TS), the guard, `update_key.rs`, `ui_task.rs` (moving `post_ui` with no behaviour change), `updater.rs`, the controller arms, the loop call, the bar markup and CSS (same look as `#findbar`), and `updatebar.ts`. Wire `main.ts` so its message switch passes the update messages to the bar.

- [ ] **Step 5: Run the tests to verify they pass, then the suites**
  Run: `cargo test --workspace -q` and `cd ui && npm test && npm run build`
  Expected: all pass; build OK.

- [ ] **Step 6: Commit**
  ```bash
  git add crates ui
  git commit -m "Daily signed update check and the update bar"
  ```

---

### Task 3: Download, verify and run the installer

**Files:**
- Create: `crates/brisk/src/update_install.rs` (CRLF)
- Modify: `crates/brisk/src/updater.rs` (`install()` replaces the stub), `crates/brisk/src/lib.rs`

**Interfaces:**
- Consumes: Task 1's `Asset`, `sha256_hex`; Task 2's `PENDING`, `post_ui`, `controller::current()`, the `UpdateProgress` / `UpdateInstalling` / `UpdateFailed` messages.
- Produces (`update_install.rs`):
  - `pub enum InstallError { Network(String), Size, Hash, Io(std::io::Error) }`
  - `pub fn fresh_dir(base: &Path) -> std::io::Result<PathBuf>`: creates `base/brisk-update-<pid>-<now_ms>` with `create_dir`, which fails if it exists.
  - `pub fn save_capped(body: &mut impl Read, dest: &Path, size: u64, progress: impl FnMut(u8)) -> Result<(), InstallError>`: writes at most `size` bytes. It fails with `Size` if the body is shorter, or still has bytes after `size`. It reports whole percents only when they change. On error it deletes `dest`.
  - `pub fn verify_and_hold(path: &Path, asset: &Asset) -> Result<std::fs::File, InstallError>`: opens with `share_mode(FILE_SHARE_READ)` (std `OpenOptionsExt`, value 1), checks the length, then `sha256_hex` through that handle. On a mismatch it drops the handle, deletes the file and its folder, and returns `Size` or `Hash`. On success it returns the handle, which the caller keeps open until the installer has started.
  - `pub fn launch_installer(path: &Path) -> std::io::Result<()>`: `ShellExecuteExW` with verb `open` (the installer's manifest asks for elevation, so Windows shows UAC). Parameters: `/SILENT /SP- /SUPPRESSMSGBOXES /NORESTART /CLOSEAPPLICATIONS`.
    - *Corrected in the final review:* Inno's loader is `asInvoker` and elevates part way through, so `launch_installer` waits for the process and returns its exit code. `run_and_wait` keeps the file locked meanwhile and treats any exit while Brisk runs as "not installed". Brisk no longer closes itself; Restart Manager (`CloseApplications=force`) does.
  - `updater::install()` (UI thread):
    1. take the pending manifest;
    2. spawn thread `brisk-update`: `fresh_dir(temp_dir)`, GET `installer.url` with `net::agent(30 min)`, `save_capped` with progress posted as `UpdateProgress`;
    3. `verify_and_hold`;
    4. post `UpdateInstalling`, call `launch_installer` while still holding the handle, wait 2 s, then post a UI task that closes the window the way the window close button does;
    5. any error: log it, post `UpdateFailed`, delete the folder.

    A pending manifest whose `installer.url` fails `starts_with(RELEASES_PREFIX)` is refused again here, as a belt-and-braces check.

- [ ] **Step 1: Write the failing tests** in `update_install.rs`, using `tempfile`:
  - `short_download_is_not_run`: body of 10 bytes, `size` 20 → `Err(Size)`, `dest` doesn't exist.
  - `oversized_download_stops_at_the_promised_size`: body of 30 bytes, `size` 20 → `Err(Size)`, `dest` doesn't exist.
  - `progress_reports_whole_percents_once`: 200-byte body read in 1-byte chunks (a reader that yields one byte at a time) → progress values strictly increase, the last is 100.
  - `hash_mismatch_deletes_the_file`: file `abc`, asset with size 3 and a wrong hash → `Err(Hash)`, the file and its fresh folder are gone.
  - `size_mismatch_deletes_the_file`: asset size 4 → `Err(Size)`, the file is gone.
  - `held_installer_refuses_writers`: on a match, `OpenOptions::new().write(true).open(path)` fails while the returned handle lives, and `std::fs::remove_file(path)` fails too.
  - `fresh_dir_never_reuses`: two calls give different existing folders; a pre-created path with the same name makes `create_dir` fail.

- [ ] **Step 2: Run them to verify they fail**
  Run: `cargo test -p brisk update_install -q`
  Expected: compile error, the module is missing.

- [ ] **Step 3: Implement `update_install.rs` and `updater::install()`.** Add the `windows` features needed for `ShellExecuteExW` (`Win32_UI_Shell` is present; add `Win32_UI_WindowsAndMessaging` if `SW_SHOWNORMAL` needs it).

- [ ] **Step 4: Run the tests to verify they pass, then the workspace suite and clippy**
  Run: `cargo test --workspace -q`; PowerShell `. .\scripts\dev-env.ps1 *> $null; cargo clippy --workspace --all-targets -q`
  Expected: all pass; clippy shows only the pre-existing warnings.

- [ ] **Step 5: Commit**
  ```bash
  git add crates/brisk
  git commit -m "Download, verify and launch the update installer"
  ```

---

### Task 4: Portable mode, one Start menu entry and the Inno Setup script

**Files:**
- Create: `crates/brisk/src/portable.rs` (CRLF)
- Modify: `crates/brisk/Cargo.toml` (`portable = []` feature), `crates/brisk/src/lib.rs` (`data_dir()` uses `portable::choose_data_dir`), `crates/brisk/src/identity.rs` (skip the per-user Start menu shortcut when installed), `crates/brisk/src/controller.rs` (line 125 uses `portable::setup_url()`)
- Modify: `ui/setup/main.ts`, `ui/setup/setup.ts`, `ui/tests/setup.test.ts`
- Create: `installer/brisk.iss` (LF), `installer/README-portable.txt` (LF)
- Modify: `scripts/exe_icon.py` (`--ico` option)

**Interfaces:**
- Consumes: Task 2's `updater::PORTABLE_BUILD`.
- Produces:
  - `portable::choose_data_dir(exe_dir: &Path, portable_build: bool, local: PathBuf) -> PathBuf`: returns `exe_dir/Data` only when `portable_build` and `exe_dir/portable` is a file. Otherwise returns `local`.
  - `portable::is_portable() -> bool`: `PORTABLE_BUILD` and the marker beside `current_exe()`.
  - `portable::setup_url() -> &'static str`: `"brisk://setup/?portable=1"` when `is_portable()`, else `controller::SETUP_URL`.
  - `portable::installed(exe_dir: &Path) -> bool`: `exe_dir/unins000.exe` exists (Inno's uninstaller). `identity::ensure_identity` skips `ensure_shortcut` when this is true. The AppUserModelID and protocol registration stay.
  - `setupSetup(root, send, portable: boolean)`: when `portable`, a `<p class="portable-note">` above the step reads exactly "Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety." `setup/main.ts` passes `new URLSearchParams(location.search).has("portable")`.

- [ ] **Step 1: Write the failing tests**
  - In `portable.rs`, each with a tempdir:
    - `portable_build_with_marker_uses_data_beside_exe` → `exe_dir/Data`;
    - `portable_build_without_marker_uses_local`;
    - `installed_build_ignores_the_marker` (marker present, `portable_build` false) → `local`;
    - `a_marker_folder_is_not_a_marker` (`portable` is a directory) → `local`;
    - `uninstaller_beside_exe_means_installed`.
  - In `setup.test.ts`:
    - `portable setup shows the note`: exact text above;
    - `installed setup has no note`.

- [ ] **Step 2: Run them to verify they fail**
  Run: `cargo test -p brisk portable -q` and `cd ui && npx vitest run tests/setup.test.ts`
  Expected: missing module and a failing assertion.

- [ ] **Step 3: Implement** `portable.rs`, the feature, `data_dir()`, the identity skip, `setup_url()`, and the setup note (styled like `.lead`).

- [ ] **Step 4: Write `installer/brisk.iss`** (Inno Setup 6). Values:
  - `AppId={{` + a fixed GUID generated once + `}`; `AppName=Brisk`; `AppVersion` from `/DAppVersion=` (default `0.1.0`).
  - `AppPublisher=Brisk`; `AppPublisherURL=https://github.com/jpviola/Brisk`.
  - `DefaultDirName={autopf}\Brisk`; `DisableDirPage=yes`; `DisableProgramGroupPage=yes`.
  - `PrivilegesRequired=admin`; `ArchitecturesAllowed=x64compatible`; `ArchitecturesInstallIn64BitMode=x64compatible`.
  - `SetupIconFile={#IconFile}`, passed as `/DIconFile=`. Brisk has no `.ico` today. Add `--ico <out.ico>` to `scripts/exe_icon.py`: it writes an ICO file from the same brand PNGs in `crates/brisk/assets/icon` (PNG-compressed entries, the same data it puts in brisk.exe). Check: `python scripts/exe_icon.py --ico <scratchpad>/b.ico` makes a file whose first four bytes are `00 00 01 00`.
  - `UninstallDisplayIcon={app}\brisk.exe`; `LicenseFile=..\LICENSE`.
  - `OutputBaseFilename=Brisk-Setup-{#AppVersion}`; `OutputDir` from `/O`; source folder from `/DSourceDir=`.
  - `CloseApplications=yes`; `RestartApplications=no`.
  - `[Files]`: `Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion`.
  - `[Icons]`:
    - `{autoprograms}\Brisk` → `{app}\brisk.exe` with `AppUserModelID: "<the id identity.rs sets>"`;
    - `{autodesktop}\Brisk`, with the same id and `Tasks: desktopicon`.
  - `[Tasks]`: `desktopicon`, "Add a desktop shortcut", no `unchecked` flag (ticked by default).
  - `[Run]`: `Filename: "{app}\brisk.exe"; Flags: nowait postinstall runasoriginaluser`, description "Start Brisk".
  - No `[UninstallDelete]` touching `{localappdata}`.

- [ ] **Step 5: Write `installer/README-portable.txt`.** It holds the exact portable sentence, then three short lines:
  - keep the folder together;
  - the `Data` folder holds this copy's settings;
  - on another computer or account Brisk starts at its strictest settings and asks for a new PIN.

- [ ] **Step 6: Run the suites and compile the portable build**
  Run:
  - `cargo test --workspace -q`;
  - `cargo build -p brisk --features portable -q`;
  - `cd ui && npm test && npm run build`.

  Expected: all pass, and the portable build compiles.

- [ ] **Step 7: Check the Inno script.** If `ISCC.exe` is missing, try `winget install --id JRSoftware.InnoSetup -e --scope user`. If that needs an administrator prompt, record a ruling and leave the compile to the owner's checklist.
  - Run: `& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" /DSourceDir=C:\brisk-build\bundle\Brisk /DIconFile=<scratchpad>\b.ico /DAppVersion=0.1.0 /O<scratchpad> installer\brisk.iss`.
  - Expected: `Successful compile`. Delete the scratch output afterwards; never run the installer.

- [ ] **Step 8: Commit**
  ```bash
  git add crates/brisk ui installer scripts/exe_icon.py
  git commit -m "Portable build, one Start menu entry and the Inno Setup script"
  ```

---

### Task 5: Release script and docs

**Files:**
- Create: `scripts/release.ps1` (LF)
- Modify: `README.md` (an "Installing and updating" section and the owner's release steps), `docs/manual-checklist.md` (an "Installer and updates (2026-12-23)" section), `.gitignore` (`release/`)

**Interfaces:**
- Consumes:
  - `brisk-release sign` / `verify` (Task 1);
  - `installer/brisk.iss` with `/DSourceDir`, `/DIconFile`, `/DAppVersion`, `/O`, and `exe_icon.py --ico` (Task 4);
  - the `portable` feature (Task 4);
  - `scripts/bundle.ps1` and its output folder (read the `$out` variable there).
- Produces: `scripts/release.ps1 -KeyPath <private key>`. It writes into `release/v<version>/`:
  - `Brisk-Setup-<v>.exe`;
  - `Brisk-Portable-<v>.zip`;
  - `latest.json`;
  - `latest.json.sig`.

- [ ] **Step 1: Write `scripts/release.ps1`**, in order. It stops on the first failure (`$ErrorActionPreference='Stop'` and checks of `$LASTEXITCODE`).
  1. Read the version from the root `Cargo.toml` `[workspace.package]`.
  2. Refuse if `crates/brisk/src/update_key.rs` still has `None` ("Run brisk-release keygen first and paste the key").
  3. Run `scripts/bundle.ps1`.
  4. Write `release/tmp/brisk.ico` with `python scripts/exe_icon.py --ico`. Then run `ISCC.exe` on `installer/brisk.iss` with `/DSourceDir=` (the bundle folder, `$out` in bundle.ps1: `C:/brisk-build/bundle/Brisk`), `/DIconFile=`, `/DAppVersion=` and `/O`.
  5. Build the portable copy:
     - `cargo build --release -p brisk --features portable --target-dir target/portable`;
     - copy the bundle to `release/tmp/Brisk`;
     - replace its `brisk.dll` with `target/portable/release/brisk.dll`;
     - add an empty `portable` file and `installer/README-portable.txt`;
     - `Compress-Archive` into `Brisk-Portable-<v>.zip`;
     - delete `release/tmp`.
  6. Write `latest.json` (UTF-8, no BOM, LF) with:
     - version;
     - today's date;
     - notes from `-Notes` (required);
     - both assets' URLs (`https://github.com/jpviola/Brisk/releases/download/v<v>/<file>`), sizes and lowercase SHA-256s (`Get-FileHash`).
  7. Run `cargo run -q -p brisk-release -- sign $KeyPath latest.json`, then `verify` with the hex in `update_key.rs`.
  8. Leave a commented Authenticode placeholder before step 6, for `signtool sign` on the setup exe.
  9. Print `gh release create v<v> <the four files> --title "Brisk <v>" --notes "<notes>"` and don't run it.

- [ ] **Step 2: Dry-run the parts that need no key**
  Run: PowerShell `pwsh -NoProfile -Command "& { . ./scripts/release.ps1 -KeyPath x -Notes t }"`.
  Expected: it stops at step 2 with the keygen message, before building anything.

- [ ] **Step 3: Write the docs.**
  - **README:**
    - how a parent installs (download `Brisk-Setup-<v>.exe`, SmartScreen "More info → Run anyway" while unsigned);
    - the update bar;
    - portable is for adults and teachers;
    - the owner's one-time `keygen` (key outside the repository, a backup on a USB stick or password manager, and what losing or leaking it means, from the spec);
    - the release steps.
  - **Checklist (owner, manual):**
    - install with UAC, Start menu and desktop shortcut, listed in Installed apps;
    - uninstall needs an administrator and keeps `%LOCALAPPDATA%\Brisk`;
    - an update from a local test release (a key and manifest made for the test, served as a draft release) installs and restarts Brisk as the same user;
    - Later hides the bar until tomorrow;
    - a tampered `latest.json` shows no bar;
    - portable on a USB stick keeps `Data` beside it and shows the setup note;
    - the folder copy of Program Files plus a marker still uses `%LOCALAPPDATA%\Brisk`.

- [ ] **Step 4: Run the full suites**
  Run: `cargo test --workspace -q`; `cd ui && npm test && npm run build`; clippy as in Task 3.
  Expected: all pass; only pre-existing clippy warnings.

- [ ] **Step 5: Commit**
  ```bash
  git add scripts/release.ps1 README.md docs/manual-checklist.md .gitignore
  git commit -m "Release script and installer docs"
  ```
