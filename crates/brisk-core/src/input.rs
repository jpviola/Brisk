//! Address bar input: is it a URL to open or text to search for?

use percent_encoding::{utf8_percent_encode, AsciiSet, NON_ALPHANUMERIC};
use url::Url;

/// What the user typed, once classified.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// A normalized URL to load.
    Url(String),
    /// Text to send to the search engine.
    Search(String),
}

/// Schemes that may be typed directly. Anything else (javascript:, data:, ...) is searched.
const ALLOWED_SCHEMES: &[&str] = &["http", "https", "file", "about", "chrome", "brisk", "view-source"];

/// Characters kept as-is in a URL component (RFC 3986 unreserved).
const COMPONENT: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');

/// Classifies address bar input. `None` for empty or whitespace-only input.
pub fn classify(raw: &str) -> Option<Input> {
    let text = raw.trim();
    if text.is_empty() {
        return None;
    }
    if let Some(scheme) = scheme_of(text) {
        if ALLOWED_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) {
            return Some(match Url::parse(text) {
                Ok(url) => Input::Url(url.to_string()),
                Err(_) => Input::Search(text.to_string()),
            });
        }
    }
    Some(match bare_host_url(text) {
        Some(url) => Input::Url(url),
        None => Input::Search(text.to_string()),
    })
}

/// Fills `{query}` in a search template with the percent-encoded query.
pub fn search_url(template: &str, query: &str) -> String {
    template.replace("{query}", &utf8_percent_encode(query, COMPONENT).to_string())
}

/// The URL to load for address bar input, or `None` for empty input.
pub fn resolve(raw: &str, template: &str) -> Option<String> {
    classify(raw).map(|input| match input {
        Input::Url(url) => url,
        Input::Search(query) => search_url(template, &query),
    })
}

/// The scheme part of `text` if it starts like `scheme:`.
fn scheme_of(text: &str) -> Option<&str> {
    let (scheme, _) = text.split_once(':')?;
    let mut chars = scheme.chars();
    let first_ok = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    let rest_ok = chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    (first_ok && rest_ok).then_some(scheme)
}

/// A URL for input like `example.com/path`, `localhost:3000` or `192.168.1.1`.
fn bare_host_url(text: &str) -> Option<String> {
    if text.chars().any(char::is_whitespace) || text.contains('@') {
        return None;
    }
    let host_port = text.split(['/', '?', '#']).next().unwrap_or("");
    let host = match host_port.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => host,
        Some(_) => return None,
        None => host_port,
    };
    let scheme = if host.eq_ignore_ascii_case("localhost") || is_ipv4(host) {
        "http"
    } else if looks_like_domain(host) {
        "https"
    } else {
        return None;
    };
    Url::parse(&format!("{scheme}://{text}")).ok().map(|url| url.to_string())
}

fn is_ipv4(host: &str) -> bool {
    let parts: Vec<&str> = host.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.parse::<u8>().is_ok())
}

/// `label.tld` with non-empty labels and a TLD of 2+ letters (or punycode).
fn looks_like_domain(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|l| l.is_empty()) {
        return false;
    }
    let tld = labels[labels.len() - 1];
    tld.to_ascii_lowercase().starts_with("xn--")
        || (tld.chars().count() >= 2 && tld.chars().all(char::is_alphabetic))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DDG: &str = "https://duckduckgo.com/?q={query}";

    #[test] fn bare_domain() { assert_eq!(classify("example.com"), Some(Input::Url("https://example.com/".into()))); }
    #[test] fn domain_with_path_and_query() { assert_eq!(classify("example.com/a?b=1"), Some(Input::Url("https://example.com/a?b=1".into()))); }
    #[test] fn keeps_explicit_scheme() { assert_eq!(classify("http://foo.dev/x"), Some(Input::Url("http://foo.dev/x".into()))); }
    #[test] fn localhost_port_gets_http() { assert_eq!(classify("localhost:3000"), Some(Input::Url("http://localhost:3000/".into()))); }
    #[test] fn ip_gets_http() { assert_eq!(classify("192.168.1.1/admin"), Some(Input::Url("http://192.168.1.1/admin".into()))); }
    #[test] fn internal_schemes() {
        assert!(matches!(classify("chrome://sandbox"), Some(Input::Url(_))));
        assert!(matches!(classify("about:blank"), Some(Input::Url(_))));
    }
    #[test] fn idn_domain() { assert_eq!(classify("münchen.de"), Some(Input::Url("https://xn--mnchen-3ya.de/".into()))); }
    #[test] fn words_are_search() { assert_eq!(classify("rust lang"), Some(Input::Search("rust lang".into()))); }
    #[test] fn decimal_is_search() { assert_eq!(classify("3.14"), Some(Input::Search("3.14".into()))); }
    #[test] fn javascript_is_search() { assert_eq!(classify("javascript:alert(1)"), Some(Input::Search("javascript:alert(1)".into()))); }
    #[test] fn data_is_search() { assert!(matches!(classify("data:text/html,<b>x</b>"), Some(Input::Search(_)))); }
    #[test] fn empty_is_none() { assert_eq!(classify("   "), None); }
    #[test] fn trims() { assert_eq!(classify("  example.com  "), Some(Input::Url("https://example.com/".into()))); }
    #[test] fn long_input_no_panic() { let s = "a ".repeat(1000); assert!(matches!(classify(&s), Some(Input::Search(_)))); }
    #[test] fn search_encoding() { assert_eq!(search_url(DDG, "c++ & ñ"), "https://duckduckgo.com/?q=c%2B%2B%20%26%20%C3%B1"); }
    #[test] fn resolve_search() { assert_eq!(resolve("hello world", "https://s.test/?q={query}"), Some("https://s.test/?q=hello%20world".into())); }
}
