//! The interface language: which one to use, and what it means for Chromium,
//! websites (Accept-Language) and the default search region.

/// A language Brisk's own screens can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    /// Latin American Spanish, the base for the other Spanish variants.
    Es,
    /// Rioplatense Spanish (voseo): only the lines that differ from `Es`.
    EsAr,
    /// Spain's Spanish: only the words that differ from `Es`.
    EsEs,
}

impl Lang {
    /// In the order the language selector lists them.
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Es, Lang::EsAr, Lang::EsEs];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::EsAr => "es-AR",
            Lang::EsEs => "es-ES",
        }
    }

    /// One of the four exact codes, any letter case. Anything else is `None`.
    pub fn from_code(s: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(s))
    }

    /// The catalogues to look a message up in, most specific first.
    pub fn chain(self) -> &'static [&'static str] {
        match self {
            Lang::En => &["en"],
            Lang::Es => &["es", "en"],
            Lang::EsAr => &["es-AR", "es", "en"],
            Lang::EsEs => &["es-ES", "es", "en"],
        }
    }

    /// The selector's name for the language, never translated.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español (Latinoamérica)",
            Lang::EsAr => "Español (Argentina)",
            Lang::EsEs => "Español (España)",
        }
    }
}

/// A Windows locale split into a lowercase language and an uppercase region
/// (the last subtag of two letters or three digits, if any).
fn parts(locale: &str) -> (String, String) {
    let norm = locale.trim().replace('_', "-");
    let mut tags = norm.split('-').filter(|t| !t.is_empty());
    let lang = tags.next().unwrap_or("").to_ascii_lowercase();
    let region = tags
        .filter(|t| {
            (t.len() == 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
                || (t.len() == 3 && t.chars().all(|c| c.is_ascii_digit()))
        })
        .next_back()
        .unwrap_or("")
        .to_ascii_uppercase();
    (lang, region)
}

/// The language Brisk follows when the user has not chosen one.
pub fn lang_for_windows(locale: &str) -> Lang {
    match parts(locale) {
        (l, r) if l == "es" && matches!(r.as_str(), "AR" | "UY" | "PY") => Lang::EsAr,
        (l, r) if l == "es" && r == "ES" => Lang::EsEs,
        (l, _) if l == "es" => Lang::Es,
        _ => Lang::En,
    }
}

/// The locale Chromium's own menus and dialogs use.
pub fn chromium_locale(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en-US",
        Lang::Es | Lang::EsAr => "es-419",
        Lang::EsEs => "es",
    }
}

/// The languages websites are asked for. With English chosen on a Windows in
/// another language, websites are asked for the Windows language first.
pub fn accept_languages(lang: Lang, windows_locale: &str) -> String {
    match lang {
        Lang::EsAr => "es-AR,es,en".into(),
        Lang::Es => "es-419,es,en".into(),
        Lang::EsEs => "es-ES,es,en".into(),
        Lang::En => {
            let (l, r) = parts(windows_locale);
            let real_language = (2..=3).contains(&l.len()) && l.chars().all(|c| c.is_ascii_alphabetic());
            if l == "en" || !real_language {
                "en-US,en".into()
            } else if r.is_empty() {
                format!("{l},en-US,en")
            } else {
                format!("{l}-{r},{l},en-US,en")
            }
        }
    }
}

/// DuckDuckGo's region for the Windows locale.
pub fn search_region(windows_locale: &str) -> &'static str {
    let (l, r) = parts(windows_locale);
    match (l.as_str(), r.as_str()) {
        ("es", "AR") => "ar-es",
        ("es", "MX") => "mx-es",
        ("es", "CL") => "cl-es",
        ("es", "CO") => "co-es",
        ("es", "PE") => "pe-es",
        ("es", "ES") => "es-es",
        ("es", _) => "xl-es",
        ("en", "US") => "us-en",
        ("en", "GB") => "uk-en",
        ("pt", "BR") => "br-pt",
        ("pt", "PT") => "pt-pt",
        ("fr", "FR") => "fr-fr",
        ("de", "DE") => "de-de",
        ("it", "IT") => "it-it",
        _ => "wt-wt",
    }
}

/// Adds the region to the default search template only; a custom template is
/// returned unchanged.
pub fn with_search_region(template: &str, default_template: &str, region: &str) -> String {
    if template == default_template {
        format!("{template}&kl={region}")
    } else {
        template.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_locale_maps_to_language() {
        for loc in ["es-AR", "es-UY", "es-PY"] {
            assert_eq!(lang_for_windows(loc), Lang::EsAr, "{loc}");
        }
        assert_eq!(lang_for_windows("es-ES"), Lang::EsEs);
        assert_eq!(lang_for_windows("es-MX"), Lang::Es);
        assert_eq!(lang_for_windows("en-US"), Lang::En);
        assert_eq!(lang_for_windows("pt-BR"), Lang::En);
    }

    #[test]
    fn windows_locale_variants() {
        assert_eq!(lang_for_windows("es_AR"), Lang::EsAr);
        assert_eq!(lang_for_windows("ES-ar"), Lang::EsAr);
        assert_eq!(lang_for_windows("es-419"), Lang::Es);
        for loc in ["", "x-iv", "zh-Hans-CN"] {
            assert_eq!(lang_for_windows(loc), Lang::En, "{loc:?}");
        }
        assert_eq!(search_region("es_AR"), "ar-es");
        assert_eq!(search_region(""), "wt-wt");
    }

    #[test]
    fn chromium_locales() {
        assert_eq!(chromium_locale(Lang::En), "en-US");
        assert_eq!(chromium_locale(Lang::Es), "es-419");
        assert_eq!(chromium_locale(Lang::EsAr), "es-419");
        assert_eq!(chromium_locale(Lang::EsEs), "es");
    }

    #[test]
    fn accept_language_lists() {
        assert_eq!(accept_languages(Lang::EsAr, "es-AR"), "es-AR,es,en");
        assert_eq!(accept_languages(Lang::Es, "es-MX"), "es-419,es,en");
        assert_eq!(accept_languages(Lang::EsEs, "es-ES"), "es-ES,es,en");
        assert_eq!(accept_languages(Lang::En, "en-US"), "en-US,en");
        assert_eq!(accept_languages(Lang::En, "en-GB"), "en-US,en");
        assert_eq!(accept_languages(Lang::En, "pt-BR"), "pt-BR,pt,en-US,en");
        assert_eq!(accept_languages(Lang::En, "pt_br"), "pt-BR,pt,en-US,en");
        assert_eq!(accept_languages(Lang::En, ""), "en-US,en");
    }

    #[test]
    fn search_regions_from_the_table() {
        let rows = [
            ("es-AR", "ar-es"), ("es-MX", "mx-es"), ("es-CL", "cl-es"), ("es-CO", "co-es"),
            ("es-PE", "pe-es"), ("es-ES", "es-es"), ("es-UY", "xl-es"), ("es-419", "xl-es"),
            ("en-US", "us-en"), ("en-GB", "uk-en"), ("pt-BR", "br-pt"), ("pt-PT", "pt-pt"),
            ("fr-FR", "fr-fr"), ("de-DE", "de-de"), ("it-IT", "it-it"),
            ("en-AU", "wt-wt"), ("ja-JP", "wt-wt"), ("fr-CA", "wt-wt"),
        ];
        for (loc, region) in rows {
            assert_eq!(search_region(loc), region, "{loc}");
        }
    }

    #[test]
    fn region_only_on_the_default_template() {
        let default = "https://duckduckgo.com/?q={query}&kp=1";
        assert_eq!(with_search_region(default, default, "ar-es"), "https://duckduckgo.com/?q={query}&kp=1&kl=ar-es");
        let custom = "https://search.test/?q={query}";
        assert_eq!(with_search_region(custom, default, "ar-es"), custom);
    }

    #[test]
    fn fallback_chains() {
        assert_eq!(Lang::En.chain(), ["en"]);
        assert_eq!(Lang::Es.chain(), ["es", "en"]);
        assert_eq!(Lang::EsAr.chain(), ["es-AR", "es", "en"]);
        assert_eq!(Lang::EsEs.chain(), ["es-ES", "es", "en"]);
    }

    #[test]
    fn codes_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(Lang::from_code(lang.code()), Some(lang));
        }
        assert_eq!(Lang::from_code("ES-ar"), Some(Lang::EsAr));
        assert_eq!(Lang::from_code("es-MX"), None);
        assert_eq!(Lang::from_code("fr"), None);
        let names: Vec<_> = Lang::ALL.iter().map(|l| l.native_name()).collect();
        assert_eq!(names, ["English", "Español (Latinoamérica)", "Español (Argentina)", "Español (España)"]);
    }
}
