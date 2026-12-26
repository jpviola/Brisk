//! The interface language at run time: one catalogue for the whole browser process.

use brisk_core::l10n::{lang_for_windows, Arg, Catalog, Lang};
use brisk_core::settings::Settings;
use std::sync::{LazyLock, OnceLock, RwLock};

static WINDOWS_LOCALE: OnceLock<String> = OnceLock::new();
static CATALOG: LazyLock<RwLock<Catalog>> = LazyLock::new(|| RwLock::new(Catalog::new(Lang::En)));

/// The Windows user's locale name, such as `es-AR`; `""` when Windows doesn't say. On Linux,
/// the system locale from `LC_ALL`, `LC_MESSAGES` and `LANG` (`brisk_core::l10n::locale_from_env`).
pub fn windows_locale() -> String {
    WINDOWS_LOCALE
        .get_or_init(|| {
            #[cfg(windows)]
            {
                let mut buf = [0u16; 85]; // LOCALE_NAME_MAX_LENGTH
                // SAFETY: the buffer is valid for its whole length.
                let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) };
                if n <= 1 { String::new() } else { String::from_utf16_lossy(&buf[..n as usize - 1]) }
            }
            #[cfg(not(windows))]
            {
                let var = |k: &str| std::env::var(k).ok();
                brisk_core::l10n::locale_from_env(var("LC_ALL").as_deref(), var("LC_MESSAGES").as_deref(), var("LANG").as_deref())
            }
        })
        .clone()
}

/// Loads the language the settings choose (or Windows' one). Call once, before CEF starts.
pub fn start(settings: &Settings) {
    let lang = settings.lang(&windows_locale());
    swap(lang);
    crate::log(&format!("l10n: {} (Windows {:?}, chosen {:?})", lang.code(), windows_locale(), settings.language));
    if lang.is_draft() {
        crate::log(&format!("l10n: {} is a draft (no current review)", lang.code()));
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

/// `t` without isolation marks, for file names.
pub fn t_name(id: &str, args: &[(&str, Arg)]) -> String {
    CATALOG.read().unwrap_or_else(|e| e.into_inner()).t_name(id, args)
}

/// Runs `f` with the current catalogue (for core functions that take one).
pub fn with<R>(f: impl FnOnce(&Catalog) -> R) -> R {
    f(&CATALOG.read().unwrap_or_else(|e| e.into_inner()))
}
