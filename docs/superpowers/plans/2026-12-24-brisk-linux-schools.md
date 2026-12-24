# Brisk for Linux, schools first: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build Brisk as a `.deb` package for school computer rooms on Debian 12 and
Ubuntu 22.04 and newer. A room is set up by `/etc/brisk/school.json`, and a teacher's PIN
lets one blocked site through until midnight. Windows Brisk stays as it is.

**Architecture:** One codebase.
- `brisk-core` gains the pure room-file logic (`family::school`) and pure Linux helpers:
  locale from the environment, and the sandbox preflight.
- `crates/brisk` gets a room mode in `FamilyRuntime`, plus a Linux twin for each Windows-only
  piece, chosen with `cfg(target_os)`. On Linux the `brisk` binary is the app.
- Pages learn "Linux" and "room" from attributes that `localize_html` writes on `<html>`.
- Packaging is a staged tree plus `dpkg-deb`. Updates come from a signed apt repository on
  GitHub Pages.

**Tech Stack:**
- Rust 2021 and CEF 158 (the `cef` crate 158.1.1, `build-util` tools);
- `chrono` for local time, `chacha20poly1305` for the key file, `notify-rust` (Linux only),
  `rpassword` (Linux only);
- TS with Vitest, and Fluent;
- Bash, `dpkg-deb`, `dpkg-shlibdeps`, `apt-ftparchive` and `gpg`;
- WSL Ubuntu 22.04, Docker Desktop, and a Hyper-V Ubuntu 24.04 VM.

**Spec:** `docs/superpowers/specs/2026-12-24-brisk-linux-schools-design.md`

## Global Constraints

**Platforms and Windows**
- Targets: Ubuntu 22.04 and 24.04, Debian 12, and Linux Mint 21/22, on x86-64 only. Build on
  Ubuntu 22.04 (WSL).
- Windows behaviour is unchanged. Every Windows test still passes, and Windows clippy stays
  at 9. Windows code may move into platform modules, but must not change.

**The room file**
- Path `/etc/brisk/school.json`, JSON, camelCase, unknown fields ignored, `"version": 1`.
- Fields:
  - `ageGroup`: required;
  - `pin`: required, `{ "salt": 32 hex, "hash": 64 hex }`, Argon2id with the existing
    parameters;
  - `allowed`, `blocked`: optional;
  - `dns`: `cleanBrowsing` (the default) or `cloudflare`. `off` is rejected.
- Room PINs are 8 to 12 digits. Home and Windows PINs stay 4 to 6.
- A present but invalid file fails closed: the `child` age group, no allowed sites, no PIN.
  An absent file means home mode, unchanged.

**Room behaviour**
- The block page offers only "Allow today", until the next local midnight. It says "Ask a
  teacher".
- The Family page is read-only. Setup, changes, the PIN change and allowing ads are all
  refused.
- Teacher allows and the PIN lockout live in memory only.
- `family.json` in a room keeps the user's own home config. Only `blocks_per_day`,
  `list_updated_ms` and `shield_trust` are copied in from the running state. The room's
  settings are never written to it.

**The sandbox**
- Brisk never passes `--no-sandbox`.
- On Linux, `harden_command_line` also removes `no-sandbox`, `disable-setuid-sandbox`,
  `disable-namespace-sandbox`, `no-zygote`, `single-process` and `disable-gpu-sandbox`.

**The `.deb` build**
- No update checks and no update bar; `apt` updates Brisk.
- No telemetry. Only the search query goes to search services. List downloads carry nothing
  about the user.

**Words**
- Each new message appears in all 14 catalogues. A language's catalogue stays a draft until
  its reviewer marks it.
- The Lens badge never says "safe" in any language.

**Owner rules**
- Reviewer handles are public, never emails. There is no "remove a PDF password" feature.
- Stop only processes this work started, by PID.
- Run cargo on Windows only through PowerShell with `scripts/dev-env.ps1`. On Linux, use
  `scripts/linux/dev-env.sh`.
- Installing the WSL system, the Hyper-V VM and any signing key needs the owner's OK at that
  step.

**Plan ruling against the spec**
- The spec says that with no working sandbox "Brisk shows an error page". CEF can't start
  without the sandbox, and Brisk never starts it unprotected, so there is no page to show.
- Instead, Brisk shows a desktop notification naming the cause, writes it to stderr and the
  log, and exits with code 3. This is in Task 6.

## Review Focus

1. **A student edits their own `family.json` in a room,** forging `tempAllowed`, a zeroed
   `pinGuard`, or `allowed`, or deletes the file. Expected: nothing loosens. Test: Task 2,
   `room_ignores_forged_local_state`.
2. **The room file is unreadable, for example mode 0600 root.** Expected: the same fail-closed
   behaviour as a malformed file, not home mode. A permission error is "unreadable", not
   "absent". Test: Task 2, `room_file_permission_denied_is_unreadable`.
3. **A teacher allow around midnight or a daylight-saving change.** Expected: it ends at the
   next local midnight. On a DST day it may not be exactly 24 h, and it never lasts past
   midnight. Test: Task 2, `next_local_midnight_is_after_now_and_within_a_day`.
4. **`LANG=C`, `LANG=C.UTF-8`, `POSIX`, empty, or `LC_ALL=pt_BR.UTF-8@euro`.** Expected: C and
   POSIX give English, and modifiers and encodings are stripped. Test: Task 5,
   `locale_from_env_cases`.
5. **The room file is removed after a term.** Expected: home mode returns with the user's own
   settings, and no school PIN or list is left behind. Test: Task 2,
   `removing_the_room_file_returns_home_settings`.

---

### Task 1: The room file in the core

**Files:**
- Create: `crates/brisk-core/src/family/school.rs`
- Modify: `crates/brisk-core/src/family/mod.rs` (add `pub mod school;`)
- Modify: `crates/brisk-core/src/family/pin.rs`
- Test: inline `#[cfg(test)]` in `school.rs` and `pin.rs`

**Interfaces:**
- Produces, in `brisk_core::family::school`:
  - `pub const ROOM_PIN_MIN: usize = 8; pub const ROOM_PIN_MAX: usize = 12;`
  - `pub fn valid_room_pin(pin: &str) -> bool`
  - `pub struct SchoolPolicy { pub age_group: AgeGroup, pub pin: PinHash, pub allowed: Vec<String>, pub blocked: Vec<String>, pub dns: DnsChoice }`
  - `pub enum SchoolError { Json(String), Version(u64), MissingAgeGroup, BadPin, DnsOff, BadDomain(String) }`
  - `pub fn parse(bytes: &[u8]) -> Result<SchoolPolicy, SchoolError>`
  - `pub fn apply(policy: &SchoolPolicy, home: &FamilyConfig) -> FamilyConfig`. The running
    config is a clone of `home`. Then `age_group`, `pin`, `allowed`, `blocked` and `dns` come
    from the policy; `social_choices`, `kind_choices` and `ads_allowed` are emptied;
    `shield_on = true`, `local_blocking = true`; and `temp_allowed` and `pin_guard` are reset
    to empty and default.
  - `pub fn strictest(home: &FamilyConfig) -> FamilyConfig`. Like `apply`, but with
    `age_group: Some(Child)`, `pin: None`, no allowed or blocked sites, and CleanBrowsing.
  - `pub fn persisted(home: &FamilyConfig, running: &FamilyConfig) -> FamilyConfig`. A clone
    of `home`, with `blocks_per_day`, `list_updated_ms` and `shield_trust` taken from
    `running`.
  - `pub fn make_file(age: AgeGroup, pin: &str, allowed: &[String], blocked: &[String], salt: [u8; 16]) -> Result<String, SchoolError>`.
    Pretty JSON, `"version": 1`, `dns` omitted. `BadPin` unless `valid_room_pin`.
- Produces, in `pin.rs`: `impl PinHash { pub fn to_hex(&self) -> (String, String); pub fn from_hex(salt: &str, hash: &str) -> Option<PinHash> }`.
  The serde form of `PinHash` is unchanged.

- [ ] **Step 1: Write the failing tests** in `school.rs`:
  - `parses_a_full_file`: every field read; domains normalised (`"WWW.School.Example"` gives
    `"school.example"`).
  - `defaults_dns_and_lists`: a minimal `{version, ageGroup, pin}` gives CleanBrowsing and
    empty lists.
  - `rejects_bad_files`, one assertion per case, matching the `SchoolError` variant:
    - not JSON gives `Json`;
    - `version: 2` gives `Version(2)`;
    - no `ageGroup` gives `MissingAgeGroup`;
    - a salt of 30 hex digits, or non-hex characters, gives `BadPin`;
    - `"dns": "off"` gives `DnsOff`;
    - `"allowed": ["not a domain"]` gives `BadDomain`.
  - `ignores_unknown_fields`.
  - `apply_takes_rules_from_the_file_and_resets_memory_state`. The home config has
    `temp_allowed = [("x.example", u64::MAX)]`, `pin_guard.consecutive_failures = 3`,
    `kind_choices` set, `ads_allowed = ["a.example"]` and `shield_on = false`. Check that every
    one of these is reset in the result, and that the rules equal the policy's.
  - `strictest_is_child_without_pin`.
  - `persisted_keeps_home_and_copies_only_harmless_state`. The result equals `home` except for
    the three copied fields. Check that the policy's PIN and lists aren't in it.
  - `make_file_round_trips`: `parse(make_file(...))` returns the same policy, and
    `verify_pin("12345678", &policy.pin)` holds.
  - `room_pin_length`: 7 and 13 digits are false; 8 and 12 are true; `"1234567a"` is false.

  In `pin.rs`: `pin_hash_hex_round_trips`; `from_hex` returns `None` for a wrong length or
  for non-hex characters.
- [ ] **Step 2: Run them and see them fail.**
  `pwsh -NoProfile -Command "& <scratchpad>/t.ps1 -p brisk-core school *> \$null"`, then read
  `t.log`. Expected: compile errors (the module doesn't exist).
- [ ] **Step 3: Implement** `school.rs` and the hex helpers. Use a private serde struct
  `RoomFile` with `#[serde(rename_all = "camelCase")]`, without `deny_unknown_fields`.
  `version` is read first, as a `u64`. Domains go through `normalize_domain`.
- [ ] **Step 4: Run them and see them pass.** Then run all of `brisk-core`. Expected: 310
  existing tests plus the new ones pass.
- [ ] **Step 5: Commit:** "Room settings file in the core".

### Task 2: Room mode in the shell's family runtime, and local time

**Files:**
- Create: `crates/brisk/src/clock.rs`
- Modify: `crates/brisk/src/family_runtime.rs`, `crates/brisk/src/updater.rs` (use
  `clock::local_today`), `crates/brisk/src/lib.rs` (`mod clock;`),
  `crates/brisk/Cargo.toml` (`chrono = { version = "0.4", default-features = false, features = ["clock", "std"] }`),
  `crates/brisk-core/src/protocol.rs` (`AllowFor::Today`), `ui/shared/protocol.ts` (the
  `AllowFor` union adds `"today"`)
- Test: inline tests in `family_runtime.rs` and `clock.rs`

**Interfaces:**
- Consumes: Task 1 (`school::parse`, `apply`, `strictest`, `persisted`).
- Produces:
  - `clock::local_today() -> String` (`YYYY-MM-DD`) and
    `clock::next_local_midnight_ms(now_ms: u64) -> u64`.
  - `pub enum Room { Home, Managed, Unreadable }`, with `#[derive(Clone, Copy, PartialEq, Debug)]`.
  - `pub fn read_room(path: &Path) -> RoomRead`, where
    `pub enum RoomRead { Absent, Policy(SchoolPolicy), Unreadable(String) }`. Only `NotFound`
    gives `Absent`; any other I/O error, or a parse error, gives `Unreadable`.
  - `pub const ROOM_FILE: &str = "/etc/brisk/school.json";`
  - `FamilyRuntime::load_with(data_dir, now_ms, snapshot, categories, room: RoomRead) -> FamilyRuntime`.
    `load(data_dir, now_ms)` passes `read_room(Path::new(ROOM_FILE))` on Linux and
    `RoomRead::Absent` on Windows.
  - `FamilyRuntime::room(&self) -> Room`.

**Behaviour in `Managed` or `Unreadable`:**
- `needs_setup()` is false.
- These return their refusal without changing anything: `complete_setup` (`AlreadySet`),
  `apply_with_token`, `change_pin` and `apply_change` (false), and `allow_ads_with_pin`
  (`Err(None)`).
- `allow_with_pin` accepts only `AllowFor::Today`, with
  `allow_until(domain, clock::next_local_midnight_ms(now_ms))`. Any other duration is
  refused as a wrong PIN without being counted. In home mode, `Today` behaves as
  `Hour`.
- `check_pin` and the allows change memory only. `save()` writes
  `school::persisted(&home, &running)`, sealed as today.
- `unlock` works (the read-only view).

- [ ] **Step 1: Write the failing tests** in `family_runtime.rs`. A helper
  `room_runtime(dir, RoomRead)` calls `load_with` with an empty snapshot.
  - `room_skips_setup_and_refuses_changes`: covers each refusal listed above.
  - `room_allow_today_lasts_until_midnight`: `Today` allows the domain; at
    `next_local_midnight_ms(now) - 1` it is allowed, at `next_local_midnight_ms(now)` it is
    blocked; `Hour` and `Always` are refused.
  - `room_ignores_forged_local_state` (Review Focus 1): seal a `family.json` with
    `temp_allowed` `[("porn.example", u64::MAX)]`, `allowed` `["games.example"]` and a zero
    lockout, then load with a `Policy` that blocks `games.example`. Check that both stay
    blocked and that the lockout starts from the default.
  - `room_lockout_is_not_saved`: after wrong PINs, the `family.json` on disk still has the
    home `pin_guard`.
  - `room_file_permission_denied_is_unreadable` (Review Focus 2): `read_room` on a directory
    path gives `Unreadable`, not `Absent`. A directory read fails on both systems.
  - `unreadable_room_is_child_without_pin`: `allow_with_pin` returns `Err(None)`, and
    `view().age_group` is `Some(Child)`.
  - `removing_the_room_file_returns_home_settings` (Review Focus 5): run in a room, save, then
    load with `Absent`. Check that the home PIN and age group are back and that the policy's
    lists aren't present.
  - In `clock.rs`: `next_local_midnight_is_after_now_and_within_a_day` (Review Focus 3).
    For `now` across a year in 6-hour steps, check `now < m <= now + 25 h`, and that
    `local_today()` at `m - 1` differs from the date at `m`.
- [ ] **Step 2: Run them and see them fail** (`t.ps1 -p brisk family_runtime`). Expected:
  compile errors.
- [ ] **Step 3: Implement.** Keep `home: FamilyConfig` next to the running
  `config: Arc<Mutex<FamilyConfig>>`. `update_sealed`, used by the updater thread, must also
  write `persisted(...)` in a room. Pass the room through to it, or store a `Room` and a
  clone of `home` behind a mutex. `updater::local_today` becomes `clock::local_today`.
- [ ] **Step 4: Run them and see them pass.** Then run both crates (`rust-all.ps1`).
  Expected: all pass. Windows clippy stays at 9.
- [ ] **Step 5: Commit:** "Room mode in the family runtime".

### Task 3: Words for Linux and rooms, in 14 languages

**Files:**
- Modify: `ui/shared/l10n/{en,es,es-AR,es-ES,pt-BR,pt-PT,fr,de,it,ar,he,zh-Hans,ja,ko}.ftl`.
  `es-AR`, `es-ES` and `pt-PT` only where their wording differs from the base.
- Modify: `ui/shared/l10n/status.txt` (regenerated), `ui/tests/catalogues.test.ts`
- Test: the existing catalogue tests (Rust `l10n.rs` and TS `catalogues.test.ts`), plus
  `python -I scripts/test_l10n_review.py`

**Interfaces:**
- Produces these message ids. The English text is fixed here; every other language translates
  it.

| Id | English |
|---|---|
| `lang-follow-system` | `Follow the system language` |
| `rust-pdf-no-downloads` (reworded, every language) | `This computer has no Downloads folder, so there's nowhere to save.` |
| `family-limits-linux` | `What Brisk can't do: it only protects browsing inside Brisk. A student who uses another browser bypasses it, so remove other browsers and give each student a standard account, not an administrator one.` |
| `blocked-ask-teacher` | `Ask a teacher` |
| `blocked-allow-today` | `Allow today` |
| `family-school-managed` | `This computer's settings come from your school. Ask the school's IT to change them.` |
| `family-school-unreadable` | `This computer's school settings can't be read, so the strictest settings apply. Ask the school's IT.` |
| `pin-room-hint` | `8 to 12 digits` |
| `school-file-age` | `Age group (child, teen, adult):` |
| `school-file-pin` | `School PIN (8 to 12 digits):` |
| `school-file-pin-again` | `The same PIN again:` |
| `school-file-pin-mismatch` | `The two PINs differ. Nothing was written.` |
| `school-file-pin-invalid` | `A school PIN has 8 to 12 digits. Nothing was written.` |
| `school-file-written` | `Wrote { $path }. Copy it to /etc/brisk/school.json on each computer.` |
| `school-file-cant-write` | `Can't write { $path }: { $error }` |

- **Age group names:** the CLI accepts exactly `AgeGroup`'s serde names: `child`, `teen`,
  `adult`.
- **Ids are a plan call.** If an existing id already says one of these, reuse it and record
  a ruling.
- **"Safe":** none of these may use a word for "safe".

- [ ] **Step 1: Write the failing test.** In `catalogues.test.ts`,
  `linux_and_room_messages_exist_everywhere`: every catalogue's resolved bundle (via `t()`
  under each language) returns a non-English string for each new id. `es-AR`, `es-ES` and
  `pt-PT` may inherit theirs. Also check that `rust-pdf-no-downloads` in `en` no longer
  contains "Windows".
- [ ] **Step 2: Run it and see it fail** (`cd ui && npx vitest run tests/catalogues.test.ts`).
- [ ] **Step 3: Add the messages to all 14 catalogues,** in `en.ftl` order next to their
  neighbours (lang, blocked, family, pin, and a new `school-file` group at the end). Then run
  `python -I scripts/l10n_review.py --write-status`.
- [ ] **Step 4: Run** the UI suite, the Rust catalogue tests and the Python tests. Expected:
  all pass. The never-safe tests still pass.
- [ ] **Step 5: Commit:** "Words for Linux and school rooms".

### Task 4: Pages follow Linux and room flags; Linux fonts

**Files:**
- Modify: `crates/brisk/src/scheme.rs` (`localize_html`),
  `ui/shared/l10n.ts` (or a new `ui/shared/page-flags.ts`), `ui/shared/pinpad.ts`,
  `ui/blocked/blocked.ts`, `ui/family/family.ts`, `ui/topbar/menu.ts`,
  `ui/topbar/index.html` (the top bar is served through `localize_html` too; check this),
  `ui/shared/brand.css`, `ui/tests/brand.test.ts`
- Test: `ui/tests/{blocked,family,menu,pinpad,brand}.test.ts`, plus `scheme.rs` inline tests

**Interfaces:**
- Consumes: Task 2 `Room`; Task 3 ids.
- Produces:
  - `pub struct PageFlags { pub linux: bool, pub room: Room }`.
  - `localize_html(html: &str, lang: Lang, flags: PageFlags) -> String` adds
    ` data-os="linux"` when `linux` is true, and ` data-room="managed"` or
    ` data-room="unreadable"` for those rooms. Nothing is added for Windows or home.
  - TS `pageFlags(): { linux: boolean; room: "home" | "managed" | "unreadable" }`, read from
    `document.documentElement.dataset`.
  - `setupPinpad` takes its limits from `pageFlags()`: 8 to 12 digits when
    `room !== "home"`, otherwise 4 to 6. In a room the hint is `pin-room-hint`.

**Page behaviour with flags:**
- **Block page in a room:** the button says `blocked-ask-teacher`. There's no duration choice
  and it sends `duration: "today"`. `blocked-allow-today` is the confirm label. In
  `unreadable` the ask button is hidden and the `family-school-unreadable` text is shown.
- **Family page in a room:** after unlocking, every control is disabled or absent (lists
  read-only, no add or remove, no switches, no PIN change, no reset), with
  `family-school-managed` or `family-school-unreadable` at the top. The limits paragraph is
  `family-limits-linux` when `linux` is true.
- **⋯ menu:** with `linux`, "Follow the system language" (`lang-follow-system`), and no "Add
  a desktop shortcut".
- **`brand.css`:** each `--font-ui` stack gets its Linux fonts after the Windows ones:
  - Latin: `"Noto Sans", "DejaVu Sans"`;
  - ar: `"Noto Sans Arabic"`;
  - he: `"Noto Sans Hebrew"`;
  - zh-Hans: `"Noto Sans CJK SC"`;
  - ja: `"Noto Sans CJK JP"`;
  - ko: `"Noto Sans CJK KR"`;
  - then the existing generic fallback.

- [ ] **Step 1: Write the failing tests:**
  - `scheme.rs`: `localize_html_writes_page_flags`. Windows and home add nothing; Linux and
    managed add both attributes.
  - `blocked.test.ts`: `room_block_page_allows_today_only`. Set
    `document.documentElement.dataset.room = "managed"`. Check the button text equals
    `t("blocked-ask-teacher")`, there are no duration radios, and the sent message has
    `duration: "today"`. Also `unreadable_block_page_has_no_ask`.
  - `family.test.ts`: `room_family_page_is_read_only`. After `familyUnlocked`, there are no
    enabled `input`, `button.remove`, `form.add` or switch elements, and the managed note is
    shown. Also `linux_family_page_has_linux_limits`.
  - `menu.test.ts`: `linux_menu_follows_system_and_has_no_shortcut`.
  - `pinpad.test.ts`: `room_pinpad_takes_8_to_12_digits`. 7 digits leave submit disabled,
    and typing a 13th digit is cut off. The home pad keeps 4 to 6.
  - `brand.test.ts`: the exact stacks above.

  Reset the `dataset` in `afterEach`.
- [ ] **Step 2: Run them and see them fail.**
- [ ] **Step 3: Implement.** Every caller of `localize_html` passes `PageFlags`:
  `linux: cfg!(target_os = "linux")`, `room` from the family runtime. The pseudo-locale page
  tests must still pass.
- [ ] **Step 4: Run** the UI suite and build, and both Rust crates. Expected: all pass;
  clippy 9.
- [ ] **Step 5: Commit:** "Pages for school rooms and Linux".

### Task 5: Platform pieces that can be tested on Windows

**Files:**
- Modify: `crates/brisk-core/src/l10n.rs`
- Create: `crates/brisk-core/src/sandbox.rs`
- Create: `crates/brisk/src/keyfile.rs`
- Modify: `crates/brisk/src/family_runtime.rs` (`forbidden_switch_on`), `crates/brisk/Cargo.toml`
  (`chacha20poly1305 = "0.10"`), `crates/brisk-pdf/src/edit.rs`
- Test: inline tests in each

**Interfaces:**
- **`brisk_core::l10n`:**
  - `pub fn locale_from_env(lc_all: Option<&str>, lc_messages: Option<&str>, lang: Option<&str>) -> String`.
    It takes the first non-empty value, drops `.encoding` and `@modifier`, turns `_` into
    `-`, and maps `C`/`POSIX` (any case) or nothing to `"en-US"`.
  - `lang_for_windows`, `accept_languages` and `search_region` keep their names and work on
    this string unchanged. Add a doc line: "Windows or system locale".
- **`brisk_core::sandbox`:**
  - `pub struct SandboxFacts { pub helper_setuid_root: bool, pub userns_allowed: bool, pub apparmor_restricts_userns: bool, pub apparmor_profile_loaded: bool }`.
  - `pub enum SandboxKind { Namespaces, SetuidHelper }`.
  - `pub enum SandboxProblem { NoneAvailable }`.
  - `pub fn choose(f: &SandboxFacts) -> Result<SandboxKind, SandboxProblem>`. Namespaces win
    when `userns_allowed && (!apparmor_restricts_userns || apparmor_profile_loaded)`, then
    the setuid helper, otherwise `NoneAvailable`.
- **`brisk::keyfile`:**
  - `pub struct KeyFileProtector { pub path: PathBuf }`, implementing
    `brisk_core::family::config::Protector`.
  - The key is 32 random bytes, created on first `protect` with mode 0600 (Unix) and never
    overwritten if it exists. The sealed form is a 12-byte nonce plus the ciphertext.
  - `unprotect` returns `None` for a missing key, a wrong key or a damaged blob.
- **`forbidden_switch_on(name: &str, linux: bool) -> bool`:** today's list, plus on Linux
  `no-sandbox`, `disable-setuid-sandbox`, `disable-namespace-sandbox`, `no-zygote`,
  `single-process` and `disable-gpu-sandbox`. `forbidden_switch(name)` stays as
  `forbidden_switch_on(name, cfg!(target_os = "linux"))`.
- **`brisk-pdf` `edit.rs`:**
  - `fn text_font_paths() -> Vec<PathBuf>`. On Windows it is today's list in `fonts_dir()`.
    On Linux it is these absolute paths, kept if they exist:
    - `/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf`
    - `/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf`
    - `/usr/share/fonts/truetype/noto/NotoSansHebrew-Regular.ttf`
    - `/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`
    - `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf`
  - `pick_font` iterates `text_font_paths()`. If the face index matters for `.ttc` files,
    use face 0 and record a ruling.

- [ ] **Step 1: Write the failing tests:**
  - **`locale_from_env_cases`** (Review Focus 4):

    | Input (`LC_ALL`, `LC_MESSAGES`, `LANG`) | Result |
    |---|---|
    | `(None, None, Some("es_AR.UTF-8"))` | `es-AR` |
    | `(Some("pt_BR.UTF-8@euro"), None, Some("en_US"))` | `pt-BR` |
    | `(Some(""), Some("fr_CA"), None)` | `fr-CA` |
    | `(None, None, Some("C.UTF-8"))` | `en-US` |
    | `(None, None, Some("POSIX"))` | `en-US` |
    | `(None, None, None)` | `en-US` |
    | `(None, None, Some("zh_TW.UTF-8"))` | `zh-TW` |

    Also check `lang_for_windows(&locale_from_env(None, None, Some("zh_TW.UTF-8")))` gives
    `Lang::En`, and `he_IL` gives `Lang::He`.
  - **`sandbox_choice_table`:** every relevant combination, including "restricted, no
    profile, helper present" giving `SetuidHelper`, and all false giving `NoneAvailable`.
  - **Key file:** `keyfile_round_trips`; `keyfile_wrong_key_is_none` (seal, replace the key
    file, unseal); `keyfile_keeps_existing_key`; `keyfile_mode_is_0600`, under
    `#[cfg(unix)]`.
  - **Switches:** `linux_forbids_sandbox_switches` (`forbidden_switch_on("no-sandbox", true)`
    is true, `(…, false)` is false); the existing list is still forbidden on both.
  - **`brisk-pdf`:** `linux_font_paths_are_absolute_and_known`, under
    `#[cfg(target_os = "linux")]`. On Windows, the existing font tests still pass.
- [ ] **Step 2: Run them and see them fail** (both crates, and `brisk-pdf`).
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** every Rust crate. Expected: all pass; Windows clippy 9.
- [ ] **Step 5: Commit:** "Linux pieces testable on Windows".

### Task 6: Brisk builds and runs on Linux

**Owner OK needed at Step 1:** installing Ubuntu 22.04 in WSL.

**Files:**
- Create: `scripts/linux/dev-env.sh`, `scripts/linux/setup-wsl.sh`, `crates/brisk/src/linux.rs`
- Modify: `crates/brisk/Cargo.toml`. Move `windows`, `windows-sys` and `windows-core` under
  `[target.'cfg(windows)'.dependencies]`. Add
  `[target.'cfg(target_os = "linux")'.dependencies] notify-rust = { version = "4", default-features = false, features = ["d"] }, rpassword = "7", libc = "0.2"`.
  The `sandbox` feature applies on Windows only (see Step 3).
- Modify: `crates/brisk/src/{lib.rs,main.rs,app.rs,controller.rs,family_runtime.rs,l10n_runtime.rs,notify.rs,identity.rs,updater.rs,update_install.rs,pdf_bridge.rs}`
- Test: everything in `cargo test` for both crates and `brisk-pdf` on Linux, plus a headless
  start

**Interfaces:**
- Consumes: Tasks 1–5.
- **On Linux:**
  - `crate::data_dir()` stays `~/.local/share/Brisk`.
  - `log()` appends to `<data>/brisk.log` and cuts the file to its last 512 KB when it passes
    1 MB.
  - `l10n_runtime::windows_locale()` returns `locale_from_env(env LC_ALL, LC_MESSAGES, LANG)`.
    Keep the name and add a doc line.
  - `DpapiProtector` usages become `platform_protector(data_dir)`: `DpapiProtector` on
    Windows, `KeyFileProtector { path: data_dir.join("key") }` on Linux.
  - The `identity`, `update_install` and Windows `notify` modules are `cfg(windows)`.
  - `updater` checks never start on Linux.
  - `controller`'s `addDesktopShortcut` is a no-op on Linux; the menu hides it anyway.
  - `notify.rs` Linux twin: `schedule` and `unschedule` keep an in-memory timer list on a
    thread, while Brisk runs, and show via `notify_rust::Notification`. `resync` at start
    leaves past-due reminders to the side panel's existing "missed" state, without a pop-up
    for each.
  - `pdf_bridge` loads `libpdfium.so` from beside the binary. In debug it loads
    `$PDFIUM_DYNAMIC_LIB_PATH`.
  - `main.rs` on Linux:
    - `brisk --make-school-file <path>` runs the CLI: prompts with Task 3's words, reading
      PINs through `rpassword`, then `school::make_file` with `rand` salt, then writes the
      file with mode 0644. Exit 0 on success, 1 on error.
    - Otherwise it runs the sandbox preflight, gathering `SandboxFacts`:
      - `helper_setuid_root`: `chrome-sandbox` beside the exe, uid 0, mode & 0o4000;
      - `userns_allowed`: `/proc/sys/kernel/unprivileged_userns_clone`, if present, is 1,
        and `/proc/sys/user/max_user_namespaces` > 0;
      - `apparmor_restricts_userns`: `/proc/sys/kernel/apparmor_restrict_unprivileged_userns`
        is 1;
      - `apparmor_profile_loaded`: `/sys/kernel/security/apparmor/profiles` contains
        `brisk`.

      On `NoneAvailable` it logs, writes to stderr, shows a notification ("Brisk can't start
      safely: the page sandbox isn't available on this computer"; a Rust-side message, added
      as `rust-sandbox-missing` in 14 languages), and exits 3. Otherwise it logs the kind
      and runs the same start-up as `RunWinMain`. Factor that body into
      `fn run_browser(args, sandbox_info) -> i32`, shared by both entries.
  - `harden_command_line` already strips the switches (Task 5).
- **`scripts/linux/dev-env.sh`:** sets `CEF_PATH=$HOME/.local/share/cef` (filled by the cef
  crate's `export-cef-dir` tool for linux64) and `PDFIUM_DYNAMIC_LIB_PATH` (pdfium-binaries
  `chromium/8218` `pdfium-linux-x64.tgz`, the same release as Windows).
- **`scripts/linux/setup-wsl.sh`** (run inside the new WSL Ubuntu 22.04): installs
  `build-essential pkg-config libgtk-3-dev libnss3 libxss1 libasound2 xvfb dbus-x11 nodejs npm`
  (Node 20 or later), plus rustup stable and the cef tools. It clones the repo from the
  Windows path into `~/brisk`, because building on `/mnt/c` is slow.

- [ ] **Step 1: With the owner's OK,** run
  `wsl --install -d Ubuntu-22.04 --no-launch`, create the user, and run `setup-wsl.sh`.
  Expected: `cargo --version` and `node --version` work inside WSL.
- [ ] **Step 2: Write the failing check.** On Linux, `cargo test -p brisk-core -p brisk-pdf`
  passes and `cargo build -p brisk` fails (Windows crates). Record the first errors.
- [ ] **Step 3: Implement** the `cfg` split and `linux.rs` as listed. `crate-type` stays
  `["cdylib"]` plus the bin. If a `cdylib` won't build on Linux, record a ruling and move
  `crate-type` into a target table (or gate `RunWinMain` with `cfg(windows)`). Windows
  output must be byte-identical in behaviour. Tests that use Windows paths (`identity` and
  `update_install` tests) get `cfg(windows)`. Add a `linux.rs` test for the log cap
  (`log_is_capped`).
- [ ] **Step 4: Run on Linux:**
  - `cd ui && npm ci && npm run build`;
  - `cargo test -p brisk-core -p brisk -p brisk-pdf`;
  - `cargo clippy --workspace --all-targets -q` (record the count as the Linux baseline);
  - `cargo build --release -p brisk`, then stage CEF next to the binary;
  - `xvfb-run -a ./brisk`, with `chrome-sandbox` chowned to root and set to 4755 inside WSL.
    The log shows `ui ready` and `sandbox: setuid helper` or `sandbox: namespaces`.

  Expected: all pass, `ui ready` within 5 s, and stop the process by PID. Then run the
  Windows checks: `rust-all.ps1`, UI, and clippy 9.
- [ ] **Step 5: Commit:** "Brisk builds and runs on Linux".

### Task 7: The `.deb` package

**Files:**
- Create: `packaging/deb/control.in`, `packaging/deb/postinst`, `packaging/deb/prerm`,
  `packaging/deb/postrm`, `packaging/deb/brisk.desktop`, `packaging/deb/apparmor-brisk`,
  `packaging/deb/copyright`
- Create: `scripts/package-deb.sh`, `scripts/test-deb.sh`
- Create: `docs/school-guide/en.md` and the 13 others (drafts, like the catalogues)
- Modify: `scripts/notices.py` (`--target`, default the Windows triple;
  `x86_64-unknown-linux-gnu` on Linux; PDFium's `.so` licence files)

**Interfaces:**
- **`scripts/package-deb.sh VERSION`** stages `build/deb/brisk_<VERSION>_amd64/` and runs
  `dpkg-shlibdeps` on `/opt/brisk/brisk` and `libcef.so` to fill `Depends`. It writes
  `build/deb/brisk_<VERSION>_amd64.deb`, with these files:
  - `/opt/brisk/`: brisk, the CEF runtime, `chrome-sandbox`, `libpdfium.so`, the blocklist
    snapshot and its notice, and THIRD-PARTY-NOTICES.txt;
  - `/usr/bin/brisk`, a link to `/opt/brisk/brisk`;
  - `/usr/share/applications/brisk.desktop`;
  - icons at `/usr/share/icons/hicolor/{16,32,48,64,128,256,512}x…/apps/brisk.png`, from
    `scripts/make-icons.py` outputs;
  - `/etc/apparmor.d/brisk`;
  - `/etc/brisk/` (an empty directory);
  - `/usr/share/doc/brisk/{copyright,changelog.gz,school-guide/*.md}`.
- **`control.in`:**
  - `Package: brisk`, `Architecture: amd64`, `Section: web`, `Priority: optional`;
  - `Recommends: fonts-noto-core, fonts-noto-cjk, fonts-dejavu-core`;
  - `Provides: www-browser`.
- **`postinst configure`:**
  - `chown root:root /opt/brisk/chrome-sandbox; chmod 4755 /opt/brisk/chrome-sandbox`;
  - `apparmor_parser -r /etc/apparmor.d/brisk` if `apparmor_parser` exists and AppArmor is
    enabled;
  - `update-alternatives --install /usr/bin/x-www-browser x-www-browser /usr/bin/brisk 40`,
    and the same for `gnome-www-browser`;
  - `update-desktop-database -q` and `gtk-update-icon-cache -q` if present.
- **`prerm remove`:** `update-alternatives --remove` for both.
- **`postrm purge`:** remove `/etc/apparmor.d/brisk`. Never touch
  `/etc/brisk/school.json`. dpkg treats it as not owned by the package, so even a purge
  keeps it. State this in the guide.
- **`apparmor-brisk`:**
  `abi <abi/4.0>, include <tunables/global> profile brisk /opt/brisk/brisk flags=(unconfined) { userns, include if exists <local/brisk> }`.
  On Ubuntu 22.04, whose AppArmor has no abi 4.0, `postinst` skips loading it; the userns
  restriction doesn't exist there.
- **`brisk.desktop`:**
  - `Name=Brisk`, `Exec=/usr/bin/brisk %U`, `Icon=brisk`, `Categories=Network;WebBrowser;`;
  - `MimeType=text/html;x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/brisk-app;`;
  - `StartupWMClass` set to the window class Brisk actually reports (check it with `xprop` in
    Task 6's run).
- **`scripts/test-deb.sh IMAGE`**, run for `ubuntu:22.04`, `ubuntu:24.04` and `debian:12`.
  In Docker it installs the `.deb` with `apt-get install -y ./brisk_*.deb`, then checks:
  1. every file above exists;
  2. `stat -c %U:%a /opt/brisk/chrome-sandbox` gives `root:4755`;
  3. `update-alternatives --query x-www-browser` lists `/usr/bin/brisk`;
  4. `brisk --make-school-file /tmp/s.json`, fed by `expect`/stdin, writes a file that Task
     1's parser accepts (a small check through `python3 -c json`);
  5. three `xvfb-run -a timeout 20 brisk` runs reach `ui ready`: no room file; the file from
     check 4 copied to `/etc/brisk/`; an invalid file. Each run's log has the matching
     `family: room …` line, which Task 2 should log;
  6. `apt-get remove -y brisk && apt-get purge -y brisk` leaves `/etc/brisk/school.json`.

  Docker blocks the sandbox, so check 5 runs the container with
  `--cap-add SYS_ADMIN --security-opt seccomp=unconfined`. This is noted in the script as a
  container-only relaxation; Brisk itself never disables the sandbox.
- **School guide** (`en.md`, about one page): what Brisk does in a room; installing the
  `.deb`; adding the apt source (Task 8 fills in the URL); making `school.json`; copying it
  with `sudo install -m 0644 -o root school.json /etc/brisk/`; making Brisk the default
  (`sudo update-alternatives --set x-www-browser /usr/bin/brisk` and
  `xdg-settings set default-web-browser brisk.desktop` per user); removing other browsers;
  standard accounts; and the known limits from spec 4.9. The 13 other languages translate
  it.

- [ ] **Step 1: Write the failing check.** Run `scripts/test-deb.sh ubuntu:22.04`. Expected:
  it fails (no package).
- [ ] **Step 2: Implement** the files and scripts. Task 2's runtime logs
  `family: room home|managed|unreadable (<reason>)` at load; add it there if Task 2 didn't.
- [ ] **Step 3: Run** `scripts/package-deb.sh 0.1.0`, then `scripts/test-deb.sh` on all three
  images. Expected: every check passes on each, and `lintian` shows no errors (warnings are
  recorded).
- [ ] **Step 4: Run** the Windows suites (`notices.py` default output unchanged:
  `git diff --exit-code THIRD-PARTY-NOTICES.txt`), and the Linux `cargo test`.
- [ ] **Step 5: Commit:** "The Debian package".

### Task 8: Updates through a signed apt repository

**Owner OK needed:** the real signing key is the owner's. This task uses a throwaway test key
only.

**Files:**
- Create: `scripts/release-linux.sh`, `packaging/apt/README.md`
- Modify: `docs/school-guide/*.md` (the source lines), `README.md` (a Linux release section)

**Interfaces:**
- **`scripts/release-linux.sh VERSION --key <gpg key id> [--repo-dir DIR]`:**
  1. builds the `.deb` (Task 7);
  2. copies it into `DIR/pool/main/b/brisk/`;
  3. runs `apt-ftparchive packages` into `DIR/dists/stable/main/binary-amd64/Packages(.gz)`
     and `apt-ftparchive release` with `Origin: Brisk`, `Suite: stable`,
     `Codename: stable`, `Architectures: amd64`, `Components: main`;
  4. signs `InRelease` (`gpg --clearsign`) and `Release.gpg`;
  5. exports the public key to `DIR/brisk-archive-keyring.gpg`.

  It refuses, with exit 1 and a message, when `--key` is missing or `gpg` doesn't hold the
  secret key. `DIR` is the checkout of the `gh-pages` branch. The script never pushes:
  publishing is a separate `git push`, which the owner runs.
- **IT's source lines** (in the guide):
  `sudo install -m 0644 brisk-archive-keyring.gpg /usr/share/keyrings/`, then
  `deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] https://jpviola.github.io/Brisk stable main`
  in `/etc/apt/sources.list.d/brisk.list`.

- [ ] **Step 1: Write the failing check,** `scripts/test-apt.sh`. In `debian:12`, it serves a
  repo dir over `python3 -m http.server`, adds the source with the test keyring, then
  `apt-get update && apt-get install -y brisk`. Then it builds 0.1.1 and checks that
  `apt-get upgrade` installs it. A repo signed with a different key must make
  `apt-get update` fail. Expected now: it fails (no script).
- [ ] **Step 2: Implement** the release script and the README. Generate the throwaway key in
  a temporary `GNUPGHOME`, deleted afterwards.
- [ ] **Step 3: Run** `test-apt.sh`. Expected: install, upgrade and wrong-key refusal all
  behave as described.
- [ ] **Step 4: Run** the Windows and Linux suites.
- [ ] **Step 5: Commit:** "Signed apt repository for updates".

### Task 9: Real-kernel sandbox checks, docs and checklist

**Owner OK needed at Step 1:** creating a Hyper-V VM.

**Files:**
- Create: `scripts/linux/vm-checks.sh`
- Modify: `docs/manual-checklist.md` (section "Linux, schools (2026-12-24)"), `README.md`
  (a "Linux" section: targets, room file, building, the package, limits)

**Interfaces:**
- **`vm-checks.sh`,** run inside the Ubuntu 24.04 desktop VM with the `.deb` copied in:
  1. install the `.deb`;
  2. start Brisk: the log says `sandbox: namespaces`;
  3. `sudo apparmor_parser -R /etc/apparmor.d/brisk`, then start again: the log says
     `sandbox: setuid helper`;
  4. `sudo chmod 0755 /opt/brisk/chrome-sandbox` with the profile still removed, then start:
     exit code 3, the log names the problem, and no browser window appears;
  5. restore with `sudo dpkg-reconfigure brisk` (or re-run `postinst`): back to namespaces.

  Each start is stopped by its PID.

- [ ] **Step 1: With the owner's OK,** create the VM with
  `New-VM -Name brisk-ubuntu-2404 -Generation 2 -MemoryStartupBytes 4GB` from the Ubuntu
  24.04 desktop ISO (or Hyper-V Quick Create "Ubuntu 24.04 LTS"), and install it. Expected:
  the VM boots to a desktop.
- [ ] **Step 2: Run** `vm-checks.sh`. Expected: all four outcomes as listed. If any differs,
  that's a finding to fix before going on.
- [ ] **Step 3: Write** the checklist section, for the owner to run by eye in the VM:
  - with no room file: setup runs;
  - with a room file:
    - setup is skipped;
    - the Family page is read-only with the note;
    - the block page says "Ask a teacher" and "Allow today", and the site opens;
    - after a restart, or after midnight, it is blocked again;
  - an invalid file: strictest settings, no ask button;
  - a reminder pops up while Brisk is open, and one due while closed shows as missed;
  - Chinese, Japanese and Korean pages and a PDF with typed CJK text show Noto, not boxes;
  - Arabic and Hebrew are mirrored;
  - the guide's default-browser steps work;
  - `apt upgrade` from the test repo.

  "Checked without the screen" rows hold Tasks 6–8's results and the Linux clippy baseline.
- [ ] **Step 4: Run** every suite on Windows and Linux.
- [ ] **Step 5: Commit:** "Linux checks, README and checklist".

## After the last task

- **Final review:** a whole-branch review on the most capable model, with this plan's Review
  Focus.
- **PR:** open from `2026-12-24-linux-schools` to `2026-12-24-languages-batch2`. The body
  lists the owner's steps:
  - generate the apt signing key, then publish `gh-pages` and enable GitHub Pages;
  - review the new messages and the school guide in each language;
  - run the VM checklist.
- **Not in this plan:** the families' AppImage; reading the room file on Windows; full school
  mode.
