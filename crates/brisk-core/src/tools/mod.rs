//! Tools that keep data in Brisk's database: notes (and, later, reminders and drawings).

pub mod drawings;
pub mod notes;
pub mod reminders;

use serde::Serialize;

/// The page a note belongs to: its URL without the `#fragment`, its title and its host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRef {
    pub url: String,
    pub title: String,
    pub host: String,
}

/// The key notes are stored under: http, https and file pages only, without the
/// `#fragment` (the query is kept). The title is left empty; file pages have no host.
pub fn page_key(url: &str) -> Option<PageRef> {
    let mut u = url::Url::parse(url).ok()?;
    let host = match u.scheme() {
        "http" | "https" => u.host_str()?.to_string(),
        "file" => String::new(),
        _ => return None,
    };
    u.set_fragment(None);
    Some(PageRef { url: u.to_string(), title: String::new(), host })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_key_drops_fragment() {
        let a = page_key("https://a.test/x?q=1#top").unwrap();
        let b = page_key("https://a.test/x?q=1#end").unwrap();
        assert_eq!(a, b);
        assert_eq!(a.url, "https://a.test/x?q=1");
        assert_eq!(a.host, "a.test");
        assert_eq!(a.title, "");
        assert_ne!(page_key("https://a.test/x?q=2").unwrap(), a, "the query is kept");
    }

    #[test]
    fn page_key_refuses_internal() {
        for url in ["brisk://newtab/", "about:blank", "data:text/html,x", "chrome://settings", "javascript:x", "not a url", ""] {
            assert_eq!(page_key(url), None, "{url}");
        }
    }

    #[test]
    fn file_page_has_no_host() {
        let p = page_key("file:///C:/Users/x/doc.html#s2").unwrap();
        assert_eq!(p.host, "");
        assert_eq!(p.url, "file:///C:/Users/x/doc.html");
    }
}
