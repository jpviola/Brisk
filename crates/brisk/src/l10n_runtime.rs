//! The interface language at run time: one catalogue for the whole browser process.

use brisk_core::l10n::{lang_for_windows, Arg, Catalog, Lang};
use brisk_core::settings::Settings;
use std::sync::{LazyLock, OnceLock, RwLock};

/// The owner's review marks, built in (scripts/l10n_review.py writes them).
const MARKS: &str = include_str!("../../../data/l10n-reviewed.txt");
const SPANISH_FILES: [&str; 3] = ["ui/shared/l10n/es.ftl", "ui/shared/l10n/es-AR.ftl", "ui/shared/l10n/es-ES.ftl"];

static WINDOWS_LOCALE: OnceLock<String> = OnceLock::new();
static CATALOG: LazyLock<RwLock<Catalog>> = LazyLock::new(|| RwLock::new(Catalog::new(Lang::En)));

/// The Windows user's locale name, such as `es-AR`; `""` when Windows doesn't say.
pub fn windows_locale() -> String {
    WINDOWS_LOCALE
        .get_or_init(|| {
            let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
            // SAFETY: the buffer is valid for its whole length.
            let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) };
            if n <= 1 { String::new() } else { String::from_utf16_lossy(&buf[..n as usize - 1]) }
        })
        .clone()
}

/// Loads the language the settings choose (or Windows' one). Call once, before CEF starts.
pub fn start(settings: &Settings) {
    let lang = settings.lang(&windows_locale());
    swap(lang);
    crate::log(&format!("l10n: {} (Windows {:?}, chosen {:?})", lang.code(), windows_locale(), settings.language));
    if lang != Lang::En && !spanish_reviewed(MARKS) {
        crate::log("l10n: this build's Spanish is not reviewed yet");
    }
}

fn swap(lang: Lang) {
    *CATALOG.write().unwrap_or_else(|e| e.into_inner()) = Catalog::new(lang);
}

pub fn current() -> Lang {
    CATALOG.read().unwrap_or_else(|e| e.into_inner()).lang()
}

/// Switches the catalogue: `None` follows Windows. Returns the language now in use.
/// (The controller, which owns settings.json, saves the choice.)
pub fn set(lang: Option<Lang>) -> Lang {
    let lang = lang.unwrap_or_else(|| lang_for_windows(&windows_locale()));
    swap(lang);
    lang
}

/// The text of message `id` in the current language.
pub fn t(id: &str, args: &[(&str, Arg)]) -> String {
    CATALOG.read().unwrap_or_else(|e| e.into_inner()).t(id, args)
}

/// Runs `f` with the current catalogue (for core functions that take one).
pub fn with<R>(f: impl FnOnce(&Catalog) -> R) -> R {
    f(&CATALOG.read().unwrap_or_else(|e| e.into_inner()))
}

/// Whether the marks file has a line for each Spanish catalogue (the hashes are checked
/// at release, by scripts/l10n_review.py).
pub fn spanish_reviewed(marks: &str) -> bool {
    let marked: Vec<&str> = marks
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    SPANISH_FILES.iter().all(|f| marked.contains(f))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spanish_reviewed_needs_all_three_ftl_marks() {
        let two = "# reviewed files\nui/shared/l10n/es.ftl 2026-12-30 sha256:aa\nui/shared/l10n/es-AR.ftl 2026-12-30 sha256:bb\n";
        assert!(!spanish_reviewed(two));
        let three = format!("{two}ui/shared/l10n/es-ES.ftl 2026-12-30 sha256:cc\r\n");
        assert!(spanish_reviewed(&three));
        let commented = "# ui/shared/l10n/es.ftl\n# ui/shared/l10n/es-AR.ftl\n# ui/shared/l10n/es-ES.ftl\n";
        assert!(!spanish_reviewed(commented), "comments are ignored");
        assert!(!spanish_reviewed(include_str!("../../../data/l10n-reviewed.txt")), "nothing is reviewed yet");
    }
}
