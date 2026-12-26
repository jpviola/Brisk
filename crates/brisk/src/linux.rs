//! Brisk on Linux: the entry point for every process, the sandbox preflight, the school
//! file tool (`brisk --make-school-file <path>`), and the capped log file. The log cap is
//! plain code, so its test runs on every platform.

use std::io::Write;
use std::path::Path;

/// Past this size the log is cut to its last `LOG_KEEP` bytes.
const LOG_MAX: u64 = 1024 * 1024;
const LOG_KEEP: usize = 512 * 1024;

/// Appends `line` to the log at `path`, first cutting a log over 1 MB to its last 512 KB
/// (from the start of a line).
#[cfg_attr(windows, allow(dead_code))]
pub fn append_capped(path: &Path, line: &str) {
    append_capped_with(path, line, LOG_MAX, LOG_KEEP);
}

fn append_capped_with(path: &Path, line: &str, max: u64, keep: usize) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if std::fs::metadata(path).is_ok_and(|m| m.len() > max) {
        if let Ok(bytes) = std::fs::read(path) {
            let cut = bytes.len().saturating_sub(keep);
            let start = bytes[cut..].iter().position(|&b| b == b'\n').map_or(cut, |i| cut + i + 1);
            let _ = std::fs::write(path, &bytes[start..]);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

#[cfg(target_os = "linux")]
pub use entry::main;

#[cfg(target_os = "linux")]
mod entry {
    use brisk_core::family::ages::AgeGroup;
    use brisk_core::family::school;
    use brisk_core::l10n::Arg;
    use brisk_core::sandbox::{choose, confined_by_brisk_profile, SandboxFacts, SandboxKind};
    use brisk_core::settings::Settings;
    use std::io::{BufRead, Write};
    use std::path::{Path, PathBuf};

    /// Every process starts here. The school file tool runs and exits; the browser process
    /// checks for a working sandbox first and never starts without one (exit 3).
    pub fn main() -> i32 {
        let _ = crate::START.set(std::time::Instant::now());
        let argv: Vec<String> = std::env::args().collect();
        if let Some(i) = argv.iter().position(|a| a == "--make-school-file") {
            load_words();
            return match argv.get(i + 1) {
                Some(path) => make_school_file(Path::new(path)),
                None => {
                    eprintln!("usage: brisk --make-school-file <path>");
                    1
                }
            };
        }
        // Subprocesses (renderer, GPU, zygote) carry --type=; only the browser checks.
        if !argv.iter().any(|a| a.starts_with("--type=")) {
            match choose(&sandbox_facts()) {
                Ok(kind) => crate::log(match kind {
                    SandboxKind::Namespaces => "sandbox: namespaces",
                    SandboxKind::SetuidHelper => "sandbox: setuid helper",
                }),
                Err(_) => {
                    refuse_to_start();
                    return 3;
                }
            }
        }
        crate::run_browser(cef::args::Args::new(), std::ptr::null_mut())
    }

    /// The interface language, as the browser would choose it, for words shown before CEF.
    fn load_words() {
        crate::l10n_runtime::start(&Settings::load(&crate::data_dir().join("settings.json")));
    }

    fn t(id: &str, args: &[(&str, Arg)]) -> String {
        crate::l10n_runtime::t(id, args)
    }

    /// No sandbox: say why in the log, on stderr and in a desktop notification.
    fn refuse_to_start() {
        load_words();
        let message = t("rust-sandbox-missing", &[]);
        crate::log("sandbox: none available (no user namespaces, no setuid chrome-sandbox); not starting");
        eprintln!("{message}");
        if let Err(e) = notify_rust::Notification::new().appname("Brisk").summary("Brisk").body(&message).show() {
            crate::log(&format!("sandbox: can't show the notification: {e}"));
        }
    }

    fn read_trimmed(path: &str) -> Option<String> {
        std::fs::read_to_string(path).ok().map(|s| s.trim().to_string())
    }

    /// What this computer allows (see brisk_core::sandbox).
    fn sandbox_facts() -> SandboxFacts {
        use std::os::unix::fs::MetadataExt;
        let helper: Option<PathBuf> = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("chrome-sandbox")));
        let helper_setuid_root = helper.and_then(|p| std::fs::metadata(p).ok()).is_some_and(|m| m.uid() == 0 && m.mode() & 0o4000 != 0);
        // Debian's switch, when present, must be on; the namespace limit must be above zero.
        let userns_allowed = read_trimmed("/proc/sys/kernel/unprivileged_userns_clone").is_none_or(|v| v == "1")
            && read_trimmed("/proc/sys/user/max_user_namespaces").and_then(|v| v.parse::<u64>().ok()).is_some_and(|n| n > 0);
        let apparmor_restricts_userns = read_trimmed("/proc/sys/kernel/apparmor_restrict_unprivileged_userns").is_some_and(|v| v == "1");
        // The kernel's list of loaded profiles is root-only; this process's own label isn't.
        let apparmor_profile_loaded = std::fs::read_to_string("/proc/self/attr/apparmor/current")
            .or_else(|_| std::fs::read_to_string("/proc/self/attr/current"))
            .is_ok_and(|label| confined_by_brisk_profile(&label));
        SandboxFacts { helper_setuid_root, userns_allowed, apparmor_restricts_userns, apparmor_profile_loaded }
    }

    /// Asks for the age group and the school PIN (twice, unechoed), then writes the room file
    /// at `path`, readable by everyone (mode 0644). 0 when written, 1 otherwise.
    fn make_school_file(path: &Path) -> i32 {
        let stdin = std::io::stdin();
        let age = loop {
            print!("{} ", t("school-file-age", &[]));
            let _ = std::io::stdout().flush();
            let mut line = String::new();
            if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
                return 1;
            }
            match line.trim().to_ascii_lowercase().as_str() {
                "child" => break AgeGroup::Child,
                "teen" => break AgeGroup::Teen,
                "adult" => break AgeGroup::Adult,
                _ => continue,
            }
        };
        let Ok(pin) = rpassword::prompt_password(format!("{} ", t("school-file-pin", &[]))) else { return 1 };
        if !school::valid_room_pin(pin.trim()) {
            eprintln!("{}", t("school-file-pin-invalid", &[]));
            return 1;
        }
        let Ok(again) = rpassword::prompt_password(format!("{} ", t("school-file-pin-again", &[]))) else { return 1 };
        if pin.trim() != again.trim() {
            eprintln!("{}", t("school-file-pin-mismatch", &[]));
            return 1;
        }
        let salt: [u8; 16] = rand::random();
        let Ok(text) = school::make_file(age, pin.trim(), &[], &[], salt) else {
            eprintln!("{}", t("school-file-pin-invalid", &[]));
            return 1;
        };
        let shown = path.display().to_string();
        match write_world_readable(path, text.as_bytes()) {
            Ok(()) => {
                println!("{}", t("school-file-written", &[("path", Arg::Str(&shown))]));
                0
            }
            Err(e) => {
                let error = e.to_string();
                eprintln!("{}", t("school-file-cant-write", &[("path", Arg::Str(&shown)), ("error", Arg::Str(&error))]));
                1
            }
        }
    }

    fn write_world_readable(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o644).open(path)?;
        file.write_all(bytes)?;
        // An existing file keeps its old mode on open: set it.
        file.set_permissions(std::fs::Permissions::from_mode(0o644))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_is_capped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brisk.log");
        for i in 0..100 {
            append_capped_with(&path, &format!("line {i:03}"), 200, 100);
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.len() <= 200 + "line 000\n".len(), "{}", text.len());
        assert!(text.starts_with("line "), "cut at a line start: {text:?}");
        assert!(text.ends_with("line 099\n"));
        assert!(!text.contains("line 000"));
        // Under the limit nothing is cut.
        let small = dir.path().join("small.log");
        append_capped_with(&small, "a", 200, 100);
        append_capped_with(&small, "b", 200, 100);
        assert_eq!(std::fs::read_to_string(&small).unwrap(), "a\nb\n");
    }

    #[test]
    fn log_folder_is_created() {
        // The first start logs its sandbox line before anything else makes the data folder.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("share").join("Brisk").join("brisk.log");
        append_capped_with(&path, "sandbox: namespaces", 200, 100);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "sandbox: namespaces\n");
    }
}
