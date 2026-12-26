//! Address bar suggestions: open tabs, then history, then a search entry.

use crate::input::{classify, search_url, Input};
pub use crate::storage::HistoryEntry;
use crate::tabs::{Tab, TabId};
use serde::Serialize;

const MAX_ITEMS: usize = 8;
const MAX_TABS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SuggestionKind {
    Tab,
    History,
    Search,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub kind: SuggestionKind,
    pub title: String,
    pub url: String,
    pub tab_id: Option<TabId>,
}

/// Up to 8 suggestions: matching open tabs (at most 3), history not already listed,
/// then "Search for …" when the text is a search. The search entry is always kept.
pub fn suggest(text: &str, tabs: &[Tab], history: &[HistoryEntry], template: &str, words: &crate::l10n::Catalog) -> Vec<Suggestion> {
    let query = text.trim();
    let Some(input) = classify(query) else {
        return Vec::new();
    };
    let needle = query.to_lowercase();
    let matches = |s: &str| s.to_lowercase().contains(&needle);

    let search = match input {
        Input::Search(q) => Some(Suggestion {
            kind: SuggestionKind::Search,
            title: words.t("rust-search-for", &[("query", crate::l10n::Arg::Str(&q))]),
            url: search_url(template, &q),
            tab_id: None,
        }),
        Input::Url(_) => None,
    };
    let room = MAX_ITEMS - usize::from(search.is_some());

    let mut items: Vec<Suggestion> = tabs
        .iter()
        .filter(|t| matches(&t.title) || matches(&t.url))
        .take(MAX_TABS.min(room))
        .map(|t| Suggestion { kind: SuggestionKind::Tab, title: t.title.clone(), url: t.url.clone(), tab_id: Some(t.id) })
        .collect();
    for h in history {
        if items.len() >= room {
            break;
        }
        if items.iter().any(|s| s.url == h.url) {
            continue;
        }
        items.push(Suggestion { kind: SuggestionKind::History, title: h.title.clone(), url: h.url.clone(), tab_id: None });
    }
    items.extend(search);
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabs::TabModel;

    const T: &str = "https://s.test/?q={query}";

    fn entry(url: &str, title: &str) -> HistoryEntry {
        HistoryEntry { url: url.into(), title: title.into(), visit_count: 1, last_visit_ms: 0 }
    }

    #[test]
    fn suggest_orders_tabs_history_search() {
        let mut m = TabModel::new();
        let id = m.open("https://rust-lang.org/", true, 0);
        m.update(id, |t| t.title = "Rust".into());
        let hist = vec![entry("https://docs.rs/", "rust docs")];
        let items = suggest("rust", m.tabs(), &hist, T, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        let kinds: Vec<SuggestionKind> = items.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, vec![SuggestionKind::Tab, SuggestionKind::History, SuggestionKind::Search]);
        assert_eq!(items[0].tab_id, Some(id));
        assert_eq!(items[2].url, "https://s.test/?q=rust");
        assert_eq!(items[2].title, "Search for rust");
    }

    #[test]
    fn suggest_caps_at_8_keeping_search() {
        let mut m = TabModel::new();
        for i in 0..3 {
            m.open(&format!("https://rust{i}.test/"), true, 0);
        }
        let hist: Vec<HistoryEntry> = (0..10).map(|i| entry(&format!("https://h{i}.rust.test/"), "rust")).collect();
        let items = suggest("rust", m.tabs(), &hist, T, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        assert_eq!(items.len(), 8);
        assert_eq!(items.last().unwrap().kind, SuggestionKind::Search);
        assert_eq!(items.iter().filter(|s| s.kind == SuggestionKind::Tab).count(), 3);
    }

    #[test]
    fn suggest_dedupes_tab_urls() {
        let mut m = TabModel::new();
        m.open("https://rust-lang.org/", true, 0);
        let hist = vec![entry("https://rust-lang.org/", "Rust")];
        let items = suggest("rust", m.tabs(), &hist, T, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        assert_eq!(items.iter().filter(|s| s.url == "https://rust-lang.org/").count(), 1);
    }

    #[test]
    fn suggest_url_input_has_no_search_entry() {
        let items = suggest("example.com", &[], &[entry("https://example.com/", "Example")], T, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        assert!(items.iter().all(|s| s.kind != SuggestionKind::Search));
    }

    #[test]
    fn suggest_empty_text_is_empty() {
        assert!(suggest("  ", &[], &[entry("https://a.test/", "a")], T, &crate::l10n::Catalog::new(crate::l10n::Lang::En)).is_empty());
    }
}
