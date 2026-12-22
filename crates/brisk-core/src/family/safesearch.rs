//! Forces strict SafeSearch on search pages, and the YouTube restricted-mode header.

use url::Url;

/// The rewritten URL, or `None` if it is already strict or not a search page.
pub fn enforce_safe_search(url: &str) -> Option<String> {
    let mut parsed = Url::parse(url).ok()?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return None;
    }
    let host = parsed.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    let path = parsed.path().trim_end_matches('/').to_string();
    let (key, value) = if is_google(&host) && (path == "/search" || path == "/images") {
        ("safe", "active")
    } else if (host == "www.bing.com" || host == "bing.com") && matches!(path.as_str(), "/search" | "/images/search" | "/videos/search") {
        ("adlt", "strict")
    } else if matches!(host.as_str(), "duckduckgo.com" | "www.duckduckgo.com" | "html.duckduckgo.com") && parsed.query_pairs().any(|(k, _)| k == "q") {
        ("kp", "1")
    } else {
        return None;
    };
    let pairs: Vec<(String, String)> = parsed.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let existing: Vec<&String> = pairs.iter().filter(|(k, _)| k == key).map(|(_, v)| v).collect();
    if existing.len() == 1 && existing[0] == value {
        return None;
    }
    parsed
        .query_pairs_mut()
        .clear()
        .extend_pairs(pairs.iter().filter(|(k, _)| k != key))
        .append_pair(key, value);
    Some(parsed.into())
}

/// `google.<tld>` or `www.google.<tld>`, where the TLD is one or two short alphabetic
/// labels (`com`, `de`, `co.uk`, `com.mx`).
fn is_google(host: &str) -> bool {
    let rest = host.strip_prefix("www.").unwrap_or(host);
    let Some(tld) = rest.strip_prefix("google.") else { return false };
    let labels: Vec<&str> = tld.split('.').collect();
    (1..=2).contains(&labels.len()) && labels.iter().all(|l| (2..=3).contains(&l.len()) && l.chars().all(|c| c.is_ascii_lowercase()))
}

const YOUTUBE_HOSTS: &[&str] = &[
    "www.youtube.com",
    "m.youtube.com",
    "youtubei.googleapis.com",
    "youtube.googleapis.com",
    "www.youtube-nocookie.com",
];

/// The header that puts YouTube in Strict Restricted Mode, for YouTube's hosts.
pub fn youtube_restrict_header(url: &str) -> Option<(&'static str, &'static str)> {
    let parsed = Url::parse(url).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.');
    YOUTUBE_HOSTS.contains(&host).then_some(("YouTube-Restrict", "Strict"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_forced() {
        let out = enforce_safe_search("https://www.google.com/search?q=x&safe=off").unwrap();
        assert!(out.contains("safe=active"), "{out}");
        assert!(!out.contains("safe=off"), "{out}");
        assert!(out.contains("q=x"), "{out}");
        assert!(enforce_safe_search("https://www.google.com/images?q=x").unwrap().contains("safe=active"));
    }

    #[test]
    fn google_cctld() {
        assert!(enforce_safe_search("https://www.google.co.uk/search?q=x").unwrap().contains("safe=active"));
        assert!(enforce_safe_search("https://google.com.mx/search?q=x").unwrap().contains("safe=active"));
        assert!(enforce_safe_search("https://www.google.de/search?q=x").unwrap().contains("safe=active"));
        assert_eq!(enforce_safe_search("https://google.evil.example/search?q=x"), None);
    }

    #[test]
    fn bing_forced() {
        for url in ["https://www.bing.com/search?q=x", "https://bing.com/images/search?q=x&adlt=off", "https://www.bing.com/videos/search?q=x"] {
            let out = enforce_safe_search(url).unwrap();
            assert!(out.contains("adlt=strict"), "{out}");
            assert!(!out.contains("adlt=off"), "{out}");
        }
    }

    #[test]
    fn ddg_forced() {
        let out = enforce_safe_search("https://duckduckgo.com/?q=x&kp=-2").unwrap();
        assert!(out.contains("kp=1"), "{out}");
        assert!(!out.contains("kp=-2"), "{out}");
        assert!(enforce_safe_search("https://html.duckduckgo.com/html/?q=x").unwrap().contains("kp=1"));
        assert_eq!(enforce_safe_search("https://duckduckgo.com/about"), None);
    }

    #[test]
    fn already_strict_is_none() {
        for url in [
            "https://www.google.com/search?q=x&safe=active",
            "https://www.bing.com/search?q=x&adlt=strict",
            "https://duckduckgo.com/?q=x&kp=1",
        ] {
            assert_eq!(enforce_safe_search(url), None, "{url}");
        }
    }

    #[test]
    fn duplicate_weak_value_replaced() {
        let out = enforce_safe_search("https://duckduckgo.com/?q=x&kp=1&kp=-2").unwrap();
        assert_eq!(out.matches("kp=").count(), 1, "{out}");
    }

    #[test]
    fn non_search_untouched() {
        for url in ["https://www.google.com/maps", "https://example.com/search?q=x", "https://mail.google.com/search?q=x", "brisk://newtab/"] {
            assert_eq!(enforce_safe_search(url), None, "{url}");
        }
    }

    #[test]
    fn youtube_header_hosts() {
        for url in [
            "https://www.youtube.com/watch?v=1",
            "https://m.youtube.com/",
            "https://youtubei.googleapis.com/youtubei/v1/search",
            "https://youtube.googleapis.com/",
            "https://www.youtube-nocookie.com/embed/1",
        ] {
            assert_eq!(youtube_restrict_header(url), Some(("YouTube-Restrict", "Strict")), "{url}");
        }
        assert_eq!(youtube_restrict_header("https://www.google.com/"), None);
        assert_eq!(youtube_restrict_header("https://notyoutube.com/"), None);
    }
}
