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
    /// Brazilian Portuguese, the base for `PtPt`.
    PtBr,
    /// Portugal's Portuguese: only the words that differ from `PtBr`.
    PtPt,
    Fr,
    De,
    It,
    Ar,
    He,
    /// Simplified Chinese.
    ZhHans,
    Ja,
    Ko,
}

/// Whether this is a release build (`BRISK_RELEASE` set at compile time): it hides draft languages.
pub const RELEASE: bool = option_env!("BRISK_RELEASE").is_some();

/// Which languages have a current review (scripts/l10n_review.py --write-status writes it).
const STATUS: &str = include_str!("../../../ui/shared/l10n/status.txt");

/// The codes on `<code> shipped` lines of a status file; comments and blank lines are ignored.
pub fn shipped_in(status: &str) -> Vec<&str> {
    status
        .lines()
        .map(str::trim)
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| match l.split_whitespace().collect::<Vec<_>>()[..] {
            [code, "shipped"] => Some(code),
            _ => None,
        })
        .collect()
}

/// The languages the selector offers: all of them in a dev build; in a release, English and
/// only the languages the status file marks shipped (one it doesn't list stays hidden).
pub fn selectable_in(status: &str, release: bool) -> Vec<Lang> {
    let shipped = shipped_in(status);
    Lang::ALL
        .into_iter()
        .filter(|l| !release || *l == Lang::En || shipped.contains(&l.code()))
        .collect()
}

/// The languages this build offers.
pub fn selectable() -> Vec<Lang> {
    selectable_in(STATUS, RELEASE)
}

/// One of `among`'s exact codes, any letter case. Anything else is `None`.
pub fn from_code_in(s: &str, among: &[Lang]) -> Option<Lang> {
    among.iter().copied().find(|l| l.code().eq_ignore_ascii_case(s))
}

impl Lang {
    /// In the order the language selector lists them.
    pub const ALL: [Lang; 14] = [
        Lang::En,
        Lang::Es,
        Lang::EsAr,
        Lang::EsEs,
        Lang::PtBr,
        Lang::PtPt,
        Lang::Fr,
        Lang::De,
        Lang::It,
        Lang::Ar,
        Lang::He,
        Lang::ZhHans,
        Lang::Ja,
        Lang::Ko,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::EsAr => "es-AR",
            Lang::EsEs => "es-ES",
            Lang::PtBr => "pt-BR",
            Lang::PtPt => "pt-PT",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::It => "it",
            Lang::Ar => "ar",
            Lang::He => "he",
            Lang::ZhHans => "zh-Hans",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
        }
    }

    /// One of the selectable languages' exact codes, any letter case. Anything else
    /// (including a draft language in a release build) is `None`.
    pub fn from_code(s: &str) -> Option<Lang> {
        from_code_in(s, &selectable())
    }

    /// Whether no current review covers this language (the status file doesn't mark it
    /// shipped). English is never a draft.
    pub fn is_draft(self) -> bool {
        self != Lang::En && !shipped_in(STATUS).contains(&self.code())
    }

    /// The catalogues to look a message up in, most specific first.
    pub fn chain(self) -> &'static [&'static str] {
        match self {
            Lang::En => &["en"],
            Lang::Es => &["es", "en"],
            Lang::EsAr => &["es-AR", "es", "en"],
            Lang::EsEs => &["es-ES", "es", "en"],
            Lang::PtBr => &["pt-BR", "en"],
            Lang::PtPt => &["pt-PT", "pt-BR", "en"],
            Lang::Fr => &["fr", "en"],
            Lang::De => &["de", "en"],
            Lang::It => &["it", "en"],
            Lang::Ar => &["ar", "en"],
            Lang::He => &["he", "en"],
            Lang::ZhHans => &["zh-Hans", "en"],
            Lang::Ja => &["ja", "en"],
            Lang::Ko => &["ko", "en"],
        }
    }

    /// Whether the language is written right to left (its pages get `dir="rtl"`).
    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Ar | Lang::He)
    }

    /// The selector's name for the language, never translated.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español (Latinoamérica)",
            Lang::EsAr => "Español (Argentina)",
            Lang::EsEs => "Español (España)",
            Lang::PtBr => "Português (Brasil)",
            Lang::PtPt => "Português (Portugal)",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::It => "Italiano",
            Lang::Ar => "العربية",
            Lang::He => "עברית",
            Lang::ZhHans => "中文（简体）",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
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
        .rfind(|t| {
            (t.len() == 2 && t.chars().all(|c| c.is_ascii_alphabetic()))
                || (t.len() == 3 && t.chars().all(|c| c.is_ascii_digit()))
        })
        .unwrap_or("")
        .to_ascii_uppercase();
    (lang, region)
}

/// A Windows locale's script subtag (four letters, as "Hans"), title-cased; empty if none.
fn script(locale: &str) -> String {
    let norm = locale.trim().replace('_', "-");
    norm.split('-')
        .skip(1)
        .find(|t| t.len() == 4 && t.chars().all(|c| c.is_ascii_alphabetic()))
        .map(|t| t[..1].to_ascii_uppercase() + &t[1..].to_ascii_lowercase())
        .unwrap_or_default()
}

/// The system locale on Linux, from `LC_ALL`, `LC_MESSAGES` and `LANG` (the first that is
/// set and not empty), as a BCP 47 tag like Windows gives ("es_AR.UTF-8" → "es-AR"). The
/// encoding and any `@modifier` are dropped; `C`, `POSIX` or nothing means "en-US".
pub fn locale_from_env(lc_all: Option<&str>, lc_messages: Option<&str>, lang: Option<&str>) -> String {
    let value = [lc_all, lc_messages, lang].into_iter().flatten().map(str::trim).find(|v| !v.is_empty()).unwrap_or("");
    let tag = value.split(['.', '@']).next().unwrap_or("").replace('_', "-");
    if tag.is_empty() || tag.eq_ignore_ascii_case("C") || tag.eq_ignore_ascii_case("POSIX") {
        "en-US".to_string()
    } else {
        tag
    }
}

/// The language Brisk follows when the user has not chosen one. `locale` is the Windows or
/// system locale.
pub fn lang_for_windows(locale: &str) -> Lang {
    lang_for_windows_in(locale, &selectable())
}

/// As `lang_for_windows`, among `among`: a pick not in it gives English.
pub fn lang_for_windows_in(locale: &str, among: &[Lang]) -> Lang {
    let pick = match parts(locale) {
        (l, r) if l == "es" && matches!(r.as_str(), "AR" | "UY" | "PY") => Lang::EsAr,
        (l, r) if l == "es" && r == "ES" => Lang::EsEs,
        (l, _) if l == "es" => Lang::Es,
        (l, r) if l == "pt" && matches!(r.as_str(), "PT" | "AO" | "MZ" | "CV" | "GW" | "ST" | "TL") => Lang::PtPt,
        (l, _) if l == "pt" => Lang::PtBr,
        (l, _) if l == "fr" => Lang::Fr,
        (l, _) if l == "de" => Lang::De,
        (l, _) if l == "it" => Lang::It,
        (l, _) if l == "ar" => Lang::Ar,
        (l, _) if l == "he" || l == "iw" => Lang::He,
        (l, r) if l == "zh" => match (script(locale).as_str(), r.as_str()) {
            // Traditional Chinese stays English until zh-Hant exists.
            ("Hant", _) => Lang::En,
            ("Hans", _) => Lang::ZhHans,
            (_, "TW" | "HK" | "MO") => Lang::En,
            (_, "CN" | "SG") => Lang::ZhHans,
            _ => Lang::En,
        },
        (l, _) if l == "ja" => Lang::Ja,
        (l, _) if l == "ko" => Lang::Ko,
        _ => Lang::En,
    };
    if among.contains(&pick) { pick } else { Lang::En }
}

/// The locale Chromium's own menus and dialogs use.
pub fn chromium_locale(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en-US",
        Lang::Es | Lang::EsAr => "es-419",
        Lang::EsEs => "es",
        Lang::PtBr => "pt-BR",
        Lang::PtPt => "pt-PT",
        Lang::Fr => "fr",
        Lang::De => "de",
        Lang::It => "it",
        Lang::Ar => "ar",
        Lang::He => "he",
        Lang::ZhHans => "zh-CN",
        Lang::Ja => "ja",
        Lang::Ko => "ko",
    }
}

/// The languages websites are asked for. With English chosen on a Windows in
/// another language, websites are asked for the Windows language first. `windows_locale`
/// is the Windows or system locale.
pub fn accept_languages(lang: Lang, windows_locale: &str) -> String {
    let regional = |l: &str, default_region: &str| {
        let (wl, wr) = parts(windows_locale);
        let region = if wl == l && wr.len() == 2 { wr } else { default_region.to_string() };
        format!("{l}-{region},{l},en")
    };
    match lang {
        Lang::EsAr => "es-AR,es,en".into(),
        Lang::Es => "es-419,es,en".into(),
        Lang::EsEs => "es-ES,es,en".into(),
        Lang::PtBr => "pt-BR,pt,en".into(),
        Lang::PtPt => "pt-PT,pt,en".into(),
        Lang::Fr => regional("fr", "FR"),
        Lang::De => regional("de", "DE"),
        Lang::It => regional("it", "IT"),
        Lang::Ar => regional("ar", "SA"),
        Lang::He => regional("he", "IL"),
        Lang::ZhHans => "zh-CN,zh,en".into(),
        Lang::Ja => regional("ja", "JP"),
        Lang::Ko => regional("ko", "KR"),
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

/// DuckDuckGo's region for the Windows or system locale.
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
        ("fr", "CA") => "ca-fr",
        ("fr", "BE") => "be-fr",
        ("fr", "CH") => "ch-fr",
        ("de", "DE") => "de-de",
        ("de", "AT") => "at-de",
        ("de", "CH") => "ch-de",
        ("it", "IT") => "it-it",
        ("ar", _) => "xa-ar",
        ("he", "IL") => "il-he",
        ("zh", "CN") => "cn-zh",
        ("zh", "TW") => "tw-tzh",
        ("zh", "HK") => "hk-tzh",
        ("ja", "JP") => "jp-jp",
        ("ko", "KR") => "kr-kr",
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

const EN_FTL: &str = include_str!("../../../ui/shared/l10n/en.ftl");
const ES_FTL: &str = include_str!("../../../ui/shared/l10n/es.ftl");
const ES_AR_FTL: &str = include_str!("../../../ui/shared/l10n/es-AR.ftl");
const ES_ES_FTL: &str = include_str!("../../../ui/shared/l10n/es-ES.ftl");
const PT_BR_FTL: &str = include_str!("../../../ui/shared/l10n/pt-BR.ftl");
const PT_PT_FTL: &str = include_str!("../../../ui/shared/l10n/pt-PT.ftl");
const FR_FTL: &str = include_str!("../../../ui/shared/l10n/fr.ftl");
const DE_FTL: &str = include_str!("../../../ui/shared/l10n/de.ftl");
const IT_FTL: &str = include_str!("../../../ui/shared/l10n/it.ftl");
const AR_FTL: &str = include_str!("../../../ui/shared/l10n/ar.ftl");
const HE_FTL: &str = include_str!("../../../ui/shared/l10n/he.ftl");
const ZH_HANS_FTL: &str = include_str!("../../../ui/shared/l10n/zh-Hans.ftl");
const JA_FTL: &str = include_str!("../../../ui/shared/l10n/ja.ftl");
const KO_FTL: &str = include_str!("../../../ui/shared/l10n/ko.ftl");

fn built_in(code: &str) -> &'static str {
    match code {
        "es" => ES_FTL,
        "es-AR" => ES_AR_FTL,
        "es-ES" => ES_ES_FTL,
        "pt-BR" => PT_BR_FTL,
        "pt-PT" => PT_PT_FTL,
        "fr" => FR_FTL,
        "de" => DE_FTL,
        "it" => IT_FTL,
        "ar" => AR_FTL,
        "he" => HE_FTL,
        "zh-Hans" => ZH_HANS_FTL,
        "ja" => JA_FTL,
        "ko" => KO_FTL,
        _ => EN_FTL,
    }
}

/// A message argument.
#[derive(Debug, Clone, Copy)]
pub enum Arg<'a> {
    Str(&'a str),
    Num(f64),
}

type Bundle = fluent_bundle::concurrent::FluentBundle<fluent_bundle::FluentResource>;

/// Brisk's words in one language, with its fallback chain. Shareable across threads.
pub struct Catalog {
    lang: Lang,
    bundles: Vec<Bundle>,
}

impl Catalog {
    /// The built-in catalogues for `lang`.
    pub fn new(lang: Lang) -> Catalog {
        let texts: Vec<&str> = lang.chain().iter().map(|c| built_in(c)).collect();
        Catalog::from_texts(lang, &texts)
    }

    /// Fluent sources in fallback order (most specific first), one per code in
    /// `lang.chain()`. A source with errors keeps the messages that parsed.
    pub fn from_texts(lang: Lang, texts: &[&str]) -> Catalog {
        let bundles = texts
            .iter()
            .enumerate()
            .map(|(i, text)| {
                let code = lang.chain().get(i).copied().unwrap_or("en");
                let id: unic_langid::LanguageIdentifier = code.parse().unwrap_or_default();
                let mut bundle = Bundle::new_concurrent(vec![id]);
                // Isolation marks keep an address or name whole inside right-to-left text.
                bundle.set_use_isolating(lang.is_rtl());
                let resource = fluent_bundle::FluentResource::try_new(text.to_string()).unwrap_or_else(|(res, _)| res);
                let _ = bundle.add_resource(resource);
                bundle
            })
            .collect();
        Catalog { lang, bundles }
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// The text of message `id`, following the fallback chain. Never empty: an
    /// unknown id returns the id itself.
    pub fn t(&self, id: &str, args: &[(&str, Arg)]) -> String {
        let mut fluent_args = fluent_bundle::FluentArgs::new();
        for (name, value) in args {
            match value {
                Arg::Str(s) => fluent_args.set(*name, *s),
                Arg::Num(n) => fluent_args.set(*name, *n),
            }
        }
        for bundle in &self.bundles {
            let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else { continue };
            let mut errors = Vec::new();
            let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
            if !text.is_empty() {
                return text.into_owned();
            }
        }
        id.to_string()
    }

    /// `t` without the isolation marks (U+2066–U+2069), for file names and other plain text.
    pub fn t_name(&self, id: &str, args: &[(&str, Arg)]) -> String {
        self.t(id, args).chars().filter(|c| !('\u{2066}'..='\u{2069}').contains(c)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_from_env_cases() {
        type Env<'a> = (Option<&'a str>, Option<&'a str>, Option<&'a str>);
        let cases: &[(Env, &str)] = &[
            ((None, None, Some("es_AR.UTF-8")), "es-AR"),
            ((Some("pt_BR.UTF-8@euro"), None, Some("en_US")), "pt-BR"),
            ((Some(""), Some("fr_CA"), None), "fr-CA"),
            ((None, None, Some("C.UTF-8")), "en-US"),
            ((None, None, Some("POSIX")), "en-US"),
            ((None, None, Some("c")), "en-US"),
            ((None, None, None), "en-US"),
            ((None, None, Some("zh_TW.UTF-8")), "zh-TW"),
            ((None, None, Some("sr_RS@latin")), "sr-RS"),
        ];
        for ((all, messages, lang), want) in cases {
            assert_eq!(locale_from_env(*all, *messages, *lang), *want, "{all:?} {messages:?} {lang:?}");
        }
        assert_eq!(lang_for_windows(&locale_from_env(None, None, Some("zh_TW.UTF-8"))), Lang::En);
        assert_eq!(lang_for_windows(&locale_from_env(None, None, Some("he_IL.UTF-8"))), Lang::He);
    }

    #[test]
    fn windows_locale_maps_to_language() {
        for loc in ["es-AR", "es-UY", "es-PY"] {
            assert_eq!(lang_for_windows(loc), Lang::EsAr, "{loc}");
        }
        assert_eq!(lang_for_windows("es-ES"), Lang::EsEs);
        assert_eq!(lang_for_windows("es-MX"), Lang::Es);
        assert_eq!(lang_for_windows("en-US"), Lang::En);
        assert_eq!(lang_for_windows("pt-BR"), Lang::PtBr);
    }

    #[test]
    fn windows_locale_variants() {
        assert_eq!(lang_for_windows("es_AR"), Lang::EsAr);
        assert_eq!(lang_for_windows("ES-ar"), Lang::EsAr);
        assert_eq!(lang_for_windows("es-419"), Lang::Es);
        for loc in ["", "x-iv"] {
            assert_eq!(lang_for_windows(loc), Lang::En, "{loc:?}");
        }
        assert_eq!(lang_for_windows_in("zh-Hans-CN", &Lang::ALL), Lang::ZhHans);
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
            ("fr-CA", "ca-fr"), ("fr-BE", "be-fr"), ("fr-CH", "ch-fr"), ("de-AT", "at-de"), ("de-CH", "ch-de"),
            ("en-AU", "wt-wt"), ("ja-JP", "jp-jp"), ("it-CH", "wt-wt"),
            ("ar-EG", "xa-ar"), ("ar-SA", "xa-ar"), ("he-IL", "il-he"), ("zh-CN", "cn-zh"), ("zh-TW", "tw-tzh"),
            ("zh-HK", "hk-tzh"), ("ko-KR", "kr-kr"), ("zh-SG", "wt-wt"),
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
        assert_eq!(Lang::PtBr.chain(), ["pt-BR", "en"]);
        assert_eq!(Lang::PtPt.chain(), ["pt-PT", "pt-BR", "en"]);
        assert_eq!(Lang::Fr.chain(), ["fr", "en"]);
        assert_eq!(Lang::De.chain(), ["de", "en"]);
        assert_eq!(Lang::It.chain(), ["it", "en"]);
        assert_eq!(Lang::Ar.chain(), ["ar", "en"]);
        assert_eq!(Lang::He.chain(), ["he", "en"]);
        assert_eq!(Lang::ZhHans.chain(), ["zh-Hans", "en"]);
        assert_eq!(Lang::Ja.chain(), ["ja", "en"]);
        assert_eq!(Lang::Ko.chain(), ["ko", "en"]);
    }

    #[test]
    fn codes_round_trip() {
        for lang in Lang::ALL {
            assert_eq!(from_code_in(lang.code(), &Lang::ALL), Some(lang));
        }
        assert_eq!(from_code_in("ES-ar", &Lang::ALL), Some(Lang::EsAr));
        assert_eq!(from_code_in("pt-br", &Lang::ALL), Some(Lang::PtBr));
        assert_eq!(from_code_in("es-MX", &Lang::ALL), None);
        assert_eq!(from_code_in("pt", &Lang::ALL), None);
        let names: Vec<_> = Lang::ALL.iter().map(|l| l.native_name()).collect();
        assert_eq!(
            names,
            [
                "English", "Español (Latinoamérica)", "Español (Argentina)", "Español (España)",
                "Português (Brasil)", "Português (Portugal)", "Français", "Deutsch", "Italiano",
                "العربية", "עברית", "中文（简体）", "日本語", "한국어",
            ]
        );
    }

    #[test]
    fn windows_locale_new_languages() {
        let all = Lang::ALL;
        for (loc, want) in [
            ("pt-BR", Lang::PtBr), ("pt-PT", Lang::PtPt), ("pt-AO", Lang::PtPt), ("pt-MZ", Lang::PtPt),
            ("pt-CV", Lang::PtPt), ("pt", Lang::PtBr), ("fr-CA", Lang::Fr), ("fr-FR", Lang::Fr),
            ("de-AT", Lang::De), ("it-CH", Lang::It), ("zh-TW", Lang::En),
        ] {
            assert_eq!(lang_for_windows_in(loc, &all), want, "{loc}");
        }
        assert_eq!(lang_for_windows_in("fr-FR", &[Lang::En, Lang::Es]), Lang::En, "a hidden language counts as unknown");
    }

    #[test]
    fn release_hides_drafts() {
        let status = "# x\nes shipped\nes-AR shipped\nes-ES shipped\npt-BR draft\npt-PT draft\nfr shipped\nde draft\nit draft\n";
        assert_eq!(selectable_in(status, true), vec![Lang::En, Lang::Es, Lang::EsAr, Lang::EsEs, Lang::Fr]);
        assert_eq!(selectable_in(status, false), Lang::ALL.to_vec());
        assert_eq!(shipped_in("# de shipped\n\n  it shipped \r\nfr draft\n"), vec!["it"]);
    }

    #[test]
    fn release_fails_closed_on_a_language_without_a_status_line() {
        // A language Brisk knows but the status file doesn't list is not reviewed: a release hides it.
        assert_eq!(selectable_in("es shipped\n", true), vec![Lang::En, Lang::Es]);
        assert_eq!(selectable_in("", true), vec![Lang::En]);
        assert_eq!(selectable_in("", false), Lang::ALL.to_vec());
    }

    #[test]
    fn status_file_lists_every_language() {
        // scripts/l10n_review.py writes one line per language in its table; Lang must agree.
        let listed: Vec<&str> = STATUS
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split_whitespace().next())
            .collect();
        let known: Vec<&str> = Lang::ALL.iter().filter(|l| **l != Lang::En).map(|l| l.code()).collect();
        assert_eq!(listed, known, "status.txt and Lang::ALL disagree: add the language to scripts/l10n_review.py and run --write-status");
    }

    #[test]
    fn release_ignores_a_draft_language_in_settings() {
        let shown = selectable_in("de draft\n", true);
        assert_eq!(from_code_in("de", &shown), None);
        assert_eq!(from_code_in("DE", &Lang::ALL), Some(Lang::De));
    }

    #[test]
    fn english_is_never_a_draft() {
        assert!(!Lang::En.is_draft());
        assert!(selectable_in("en draft\n", true).contains(&Lang::En));
    }

    #[test]
    fn new_chains_and_locales() {
        assert_eq!(Lang::PtPt.chain(), &["pt-PT", "pt-BR", "en"]);
        assert_eq!(chromium_locale(Lang::PtPt), "pt-PT");
        assert_eq!(chromium_locale(Lang::PtBr), "pt-BR");
        assert_eq!(chromium_locale(Lang::Fr), "fr");
        assert_eq!(chromium_locale(Lang::De), "de");
        assert_eq!(chromium_locale(Lang::It), "it");
        assert_eq!(accept_languages(Lang::Fr, "fr-CA"), "fr-CA,fr,en");
        assert_eq!(accept_languages(Lang::Fr, "en-US"), "fr-FR,fr,en");
        assert_eq!(accept_languages(Lang::De, "de-AT"), "de-AT,de,en");
        assert_eq!(accept_languages(Lang::It, "it"), "it-IT,it,en");
        assert_eq!(accept_languages(Lang::PtBr, "pt-PT"), "pt-BR,pt,en");
        assert_eq!(accept_languages(Lang::PtPt, "pt-BR"), "pt-PT,pt,en");
        assert_eq!(search_region("de-AT"), "at-de");
    }

    #[test]
    fn windows_locale_eastern_languages() {
        let all = Lang::ALL;
        for (loc, want) in [
            ("ar-EG", Lang::Ar), ("ar", Lang::Ar), ("he-IL", Lang::He), ("iw-IL", Lang::He),
            ("zh-CN", Lang::ZhHans), ("zh-SG", Lang::ZhHans), ("zh-Hans", Lang::ZhHans),
            ("zh-Hans-HK", Lang::ZhHans), ("zh-TW", Lang::En), ("zh-HK", Lang::En), ("zh-MO", Lang::En),
            ("zh-Hant-SG", Lang::En), ("ja-JP", Lang::Ja), ("ko-KR", Lang::Ko),
        ] {
            assert_eq!(lang_for_windows_in(loc, &all), want, "{loc}");
        }
    }

    #[test]
    fn eastern_chains_and_locales() {
        assert_eq!(chromium_locale(Lang::ZhHans), "zh-CN");
        assert_eq!(chromium_locale(Lang::Ar), "ar");
        assert_eq!(chromium_locale(Lang::He), "he");
        assert_eq!(chromium_locale(Lang::Ja), "ja");
        assert_eq!(chromium_locale(Lang::Ko), "ko");
        assert_eq!(accept_languages(Lang::ZhHans, "zh-SG"), "zh-CN,zh,en");
        assert_eq!(accept_languages(Lang::Ar, "ar-EG"), "ar-EG,ar,en");
        assert_eq!(accept_languages(Lang::Ar, "en-US"), "ar-SA,ar,en");
        assert_eq!(accept_languages(Lang::He, "iw-IL"), "he-IL,he,en");
        assert_eq!(accept_languages(Lang::Ja, "ja"), "ja-JP,ja,en");
        assert_eq!(accept_languages(Lang::Ko, "ko-KR"), "ko-KR,ko,en");
        assert_eq!(search_region("ar-EG"), "xa-ar");
        assert_eq!(search_region("zh-TW"), "tw-tzh");
    }

    #[test]
    fn isolation_only_in_rtl() {
        let he = Catalog::new(Lang::He).t("rust-search-for", &[("query", Arg::Str("example.com"))]);
        assert!(he.contains("\u{2068}example.com\u{2069}"), "{he:?}");
        let es = Catalog::new(Lang::Es).t("rust-search-for", &[("query", Arg::Str("example.com"))]);
        assert!(!es.contains('\u{2068}'), "{es:?}");
        assert!(Lang::Ar.is_rtl() && Lang::He.is_rtl());
        assert!(Lang::ALL.iter().filter(|l| l.is_rtl()).count() == 2);
    }

    #[test]
    fn names_have_no_isolation_marks() {
        let c = Catalog::new(Lang::Ar);
        let marks = |s: &str| s.chars().any(|ch| ('\u{2066}'..='\u{2069}').contains(&ch));
        let file = c.t_name("rust-notes-export-file", &[("date", Arg::Str("2026-12-24"))]);
        let pages = c.t_name("rust-pdf-name-pages", &[("first", Arg::Num(1.0)), ("last", Arg::Num(3.0))]);
        assert!(!marks(&file) && !marks(&pages), "{file:?} {pages:?}");
        assert!(file.contains("2026-12-24") && pages.contains('3'));
        assert!(marks(&c.t("rust-notes-export-file", &[("date", Arg::Str("2026-12-24"))])), "t keeps the marks");
    }

    #[test]
    fn arabic_plurals_pick_six_forms() {
        let c = Catalog::new(Lang::Ar);
        let forms: std::collections::BTreeSet<String> =
            // Six wordings, not six numbers: the digits are taken out before counting.
            [0.0, 1.0, 2.0, 3.0, 11.0, 100.0]
                .iter()
                .map(|n| c.t("pin-locked", &[("minutes", Arg::Num(*n))]).replace(|ch: char| ch.is_ascii_digit(), "#"))
                .collect();
        assert_eq!(forms.len(), 6, "{forms:?}");
    }
}

#[cfg(test)]
mod catalog_tests {
    use super::*;
    use fluent_bundle::FluentResource;
    use fluent_syntax::ast;
    use std::collections::{BTreeMap, BTreeSet};

    fn messages(text: &str) -> BTreeMap<String, BTreeSet<String>> {
        let res = FluentResource::try_new(text.to_string()).unwrap_or_else(|(_, e)| panic!("{e:?}"));
        let mut out = BTreeMap::new();
        for entry in res.entries() {
            if let ast::Entry::Message(m) = entry {
                let mut vars = BTreeSet::new();
                let mut texts = Vec::new();
                if let Some(v) = &m.value {
                    walk_pattern(v, &mut vars, &mut texts);
                }
                for a in &m.attributes {
                    walk_pattern(&a.value, &mut vars, &mut texts);
                }
                for t in texts {
                    assert!(!t.contains("(s)") && !t.contains("(es)"), "{}: parenthesised plural in {t:?}", m.id.name);
                }
                out.insert(m.id.name.to_string(), vars);
            }
        }
        out
    }

    fn walk_pattern(p: &ast::Pattern<&str>, vars: &mut BTreeSet<String>, texts: &mut Vec<String>) {
        for el in &p.elements {
            match el {
                ast::PatternElement::TextElement { value } => texts.push(value.to_string()),
                ast::PatternElement::Placeable { expression } => walk_expr(expression, vars, texts),
            }
        }
    }

    fn walk_expr(e: &ast::Expression<&str>, vars: &mut BTreeSet<String>, texts: &mut Vec<String>) {
        match e {
            ast::Expression::Inline(i) => walk_inline(i, vars, texts),
            ast::Expression::Select { selector, variants } => {
                walk_inline(selector, vars, texts);
                for v in variants {
                    walk_pattern(&v.value, vars, texts);
                }
            }
        }
    }

    fn walk_inline(i: &ast::InlineExpression<&str>, vars: &mut BTreeSet<String>, texts: &mut Vec<String>) {
        match i {
            ast::InlineExpression::VariableReference { id } => {
                vars.insert(id.name.to_string());
            }
            ast::InlineExpression::FunctionReference { arguments, .. } => {
                for a in &arguments.positional {
                    walk_inline(a, vars, texts);
                }
                for n in &arguments.named {
                    walk_inline(&n.value, vars, texts);
                }
            }
            ast::InlineExpression::Placeable { expression } => walk_expr(expression, vars, texts),
            _ => {}
        }
    }

    /// Variant catalogues and the catalogue they hold differences from; every other file is complete.
    const VARIANT_BASE: [(&str, &str); 3] = [("es-AR", "es"), ("es-ES", "es"), ("pt-PT", "pt-BR")];
    /// Catalogues whose language `Lang` doesn't have yet.
    const PENDING: &[&str] = &[];

    /// Every `*.ftl` in ui/shared/l10n, as (code, text), read at test time so a new file is covered.
    fn catalogue_files() -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/shared/l10n");
        let mut found: Vec<(String, String)> = std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                (path.extension()? == "ftl").then(|| {
                    let code = path.file_stem().unwrap().to_string_lossy().into_owned();
                    let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
                    (code, text)
                })
            })
            .collect();
        found.sort();
        assert!(found.len() >= 4, "found only {found:?}");
        found
    }

    fn base_of(code: &str) -> Option<&'static str> {
        VARIANT_BASE.iter().find(|(v, _)| *v == code).map(|(_, b)| *b)
    }

    #[test]
    fn every_file_parses() {
        for (code, text) in catalogue_files() {
            assert!(FluentResource::try_new(text).is_ok(), "{code}.ftl has Fluent errors");
        }
    }

    #[test]
    fn every_complete_catalogue_has_every_english_message() {
        let en = messages(EN_FTL);
        assert!(en.contains_key("lang-menu") && en.contains_key("restart-chromium"));
        for (code, text) in catalogue_files().iter().filter(|(c, _)| base_of(c).is_none()) {
            let have = messages(text);
            let missing: Vec<_> = en.keys().filter(|k| !have.contains_key(*k)).collect();
            assert!(missing.is_empty(), "{code}.ftl lacks {missing:?}");
        }
    }

    #[test]
    fn complete_catalogues_have_no_extra_messages() {
        let en = messages(EN_FTL);
        for (code, text) in catalogue_files().iter().filter(|(c, _)| base_of(c).is_none()) {
            let extra: Vec<_> = messages(text).into_keys().filter(|k| !en.contains_key(k)).collect();
            assert!(extra.is_empty(), "{code}.ftl has {extra:?}, which en.ftl lacks");
        }
    }

    #[test]
    fn variants_only_override_their_base() {
        let files = catalogue_files();
        for (code, text) in &files {
            let Some(base) = base_of(code) else { continue };
            let base_text = &files.iter().find(|(c, _)| c == base).unwrap_or_else(|| panic!("{code}.ftl without {base}.ftl")).1;
            let base_ids = messages(base_text);
            for id in messages(text).keys() {
                assert!(base_ids.contains_key(id), "{code}.ftl has {id}, which {base}.ftl lacks");
            }
        }
    }

    #[test]
    fn every_catalogue_file_is_a_known_language() {
        for (code, _) in catalogue_files() {
            let known = code == "en" || Lang::ALL.iter().any(|l| l.code() == code) || PENDING.contains(&code.as_str());
            assert!(known, "{code}.ftl is not a language Brisk knows");
        }
    }

    #[test]
    fn translations_use_the_english_variables() {
        let en = messages(EN_FTL);
        for (code, text) in catalogue_files() {
            for (id, vars) in messages(&text) {
                if let Some(en_vars) = en.get(&id) {
                    assert_eq!(&vars, en_vars, "{code}.ftl {id} variables");
                }
            }
        }
    }

    #[test]
    fn no_parenthesised_plurals() {
        for (_, text) in catalogue_files() {
            messages(&text); // asserts inside
        }
        let r = std::panic::catch_unwind(|| messages("x = file(s)"));
        assert!(r.is_err(), "the check itself catches (s)");
    }

    #[test]
    fn catalog_falls_back_along_the_chain() {
        let c = Catalog::from_texts(Lang::EsAr, &["a = Vos", "a = Tú\nb = Base", "a = You\nb = Base en\nc = Only English"]);
        assert_eq!(c.lang(), Lang::EsAr);
        assert_eq!(c.t("a", &[]), "Vos");
        assert_eq!(c.t("b", &[]), "Base");
        assert_eq!(c.t("c", &[]), "Only English");
    }

    #[test]
    fn t_formats_arguments() {
        let c = Catalog::from_texts(Lang::Es, &["hi = Hola { $name }, { $n }", "hi = Hi { $name }"]);
        assert_eq!(c.t("hi", &[("name", Arg::Str("Ana")), ("n", Arg::Num(3.0))]), "Hola Ana, 3");
    }

    #[test]
    fn t_falls_back_when_a_variable_is_missing() {
        let c = Catalog::from_texts(Lang::Es, &["hi = Hola { $name }", "hi = Hi { $name }"]);
        let out = c.t("hi", &[]);
        assert!(!out.is_empty());
        assert!(out.starts_with("Hola"), "{out}");
    }

    #[test]
    fn unknown_id_returns_the_id() {
        assert_eq!(Catalog::new(Lang::EsAr).t("no-such-message", &[]), "no-such-message");
        assert_eq!(Catalog::new(Lang::EsAr).t("lang-menu", &[]), "Idioma…");
        assert_eq!(Catalog::new(Lang::En).t("lang-menu", &[]), "Language…");
    }

    #[test]
    fn catalog_pt_pt_falls_back_to_brazil() {
        // an id pt-PT.ftl lacks comes from pt-BR, not English
        let pt_pt = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/shared/l10n/pt-PT.ftl")).unwrap();
        assert!(!messages(&pt_pt).contains_key("lang-menu"), "pick an id pt-PT.ftl does not override");
        let c = Catalog::new(Lang::PtPt);
        assert_ne!(c.t("lang-menu", &[]), Catalog::new(Lang::En).t("lang-menu", &[]));
        assert_eq!(c.t("lang-menu", &[]), Catalog::new(Lang::PtBr).t("lang-menu", &[]));
    }

    #[test]
    fn every_language_has_its_built_in_catalogue() {
        for lang in Lang::ALL {
            for code in lang.chain() {
                assert!(built_in(code).contains("lang-menu") || base_of(code).is_some(), "{code}");
                assert!(code == &"en" || built_in(code) != EN_FTL, "{code} falls back to English");
            }
        }
    }
}
