//! settings.json: search engine and sleep timeout, with safe defaults.

use crate::l10n::{lang_for_windows, search_region, with_search_region, Lang};
use serde::{Deserialize, Serialize};
use std::path::Path;

const DEFAULT_TEMPLATE: &str = "https://duckduckgo.com/?q={query}&kp=1";
const DEFAULT_SLEEP_MINUTES: u64 = 30;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub search_template: String,
    pub sleep_timeout_minutes: u64,
    /// The one-time "your tools are here" hint has been shown.
    pub tools_hint_shown: bool,
    /// The chosen interface language code; `None` follows Windows.
    pub language: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { search_template: DEFAULT_TEMPLATE.into(), sleep_timeout_minutes: DEFAULT_SLEEP_MINUTES, tools_hint_shown: false, language: None }
    }
}

impl Settings {
    /// Reads settings. A missing or invalid file, or invalid values, fall back to defaults.
    pub fn load(path: &Path) -> Settings {
        let mut s: Settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        if !s.search_template.starts_with("https://") || !s.search_template.contains("{query}") {
            s.search_template = DEFAULT_TEMPLATE.into();
        }
        if s.sleep_timeout_minutes == 0 {
            s.sleep_timeout_minutes = DEFAULT_SLEEP_MINUTES;
        }
        s
    }

    /// The interface language: the stored code if it is one Brisk knows,
    /// otherwise the one that follows the Windows locale.
    pub fn lang(&self, windows_locale: &str) -> Lang {
        self.language.as_deref().and_then(Lang::from_code).unwrap_or_else(|| lang_for_windows(windows_locale))
    }

    /// The search template in use: the default one gets the Windows locale's region.
    pub fn search_template_for(&self, windows_locale: &str) -> String {
        with_search_region(&self.search_template, DEFAULT_TEMPLATE, search_region(windows_locale))
    }

    /// Writes atomically: a temporary file, then a rename.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&tmp, json)?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tools_hint_defaults_off_and_old_files_load() {
        assert!(!Settings::default().tools_hint_shown);
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, r#"{"searchTemplate":"https://duckduckgo.com/?q={query}","sleepTimeoutMinutes":30}"#).unwrap();
        let s = Settings::load(&p);
        assert!(!s.tools_hint_shown);
        assert_eq!(s.sleep_timeout_minutes, 30, "an old file keeps its values");
    }

    #[test]
    fn settings_missing_file_is_default() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(Settings::load(&dir.path().join("settings.json")), Settings::default());
        assert_eq!(Settings::default().search_template, "https://duckduckgo.com/?q={query}&kp=1");
        assert_eq!(Settings::default().sleep_timeout_minutes, 30);
    }

    #[test]
    fn settings_invalid_json_is_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, "{not json").unwrap();
        assert_eq!(Settings::load(&path), Settings::default());
    }

    #[test]
    fn settings_bad_template_falls_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        for bad in ["http://x/?q={query}", "https://x/"] {
            std::fs::write(&path, format!(r#"{{"searchTemplate":"{bad}","sleepTimeoutMinutes":0}}"#)).unwrap();
            let s = Settings::load(&path);
            assert_eq!(s.search_template, Settings::default().search_template);
            assert_eq!(s.sleep_timeout_minutes, 30);
        }
    }

    #[test]
    fn settings_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let s = Settings { search_template: "https://s.test/?q={query}".into(), sleep_timeout_minutes: 5, tools_hint_shown: true, language: Some("es-AR".into()) };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
    }

    #[test]
    fn language_defaults_to_following_windows() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, r#"{"searchTemplate":"https://duckduckgo.com/?q={query}","sleepTimeoutMinutes":30}"#).unwrap();
        let s = Settings::load(&p);
        assert_eq!(s.language, None);
        assert_eq!(s.lang("es-AR"), Lang::EsAr);
        assert_eq!(Settings::default().lang("en-US"), Lang::En);
    }

    #[test]
    fn unknown_language_in_settings_follows_windows() {
        let s = Settings { language: Some("fr".into()), ..Settings::default() };
        assert_eq!(s.lang("es-AR"), Lang::EsAr);
        let s = Settings { language: Some("ES-ar".into()), ..Settings::default() };
        assert_eq!(s.lang("en-US"), Lang::EsAr);
    }

    #[test]
    fn chosen_language_wins() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("settings.json");
        std::fs::write(&p, r#"{"language":"es-ES"}"#).unwrap();
        assert_eq!(Settings::load(&p).lang("es-AR"), Lang::EsEs);
    }

    #[test]
    fn search_uses_the_windows_region() {
        let s = Settings::default();
        assert_eq!(s.search_template_for("es-AR"), "https://duckduckgo.com/?q={query}&kp=1&kl=ar-es");
        assert_eq!(s.search_template_for(""), "https://duckduckgo.com/?q={query}&kp=1&kl=wt-wt");
        let custom = Settings { search_template: "https://s.test/?q={query}".into(), ..Settings::default() };
        assert_eq!(custom.search_template_for("es-AR"), "https://s.test/?q={query}");
    }
}
