//! What the Lens badge shows for a page.

use super::list::{Rating, Ratings};
use super::tags::Tag;
use serde::{Deserialize, Serialize};
use url::{Host, Url};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LensState {
    /// Not a web page: no badge.
    #[default]
    None,
    Rated,
    Caution,
    Mixed,
    Unknown,
}

/// The badge for one tab, sent to the top bar with the tab.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Lens {
    pub state: LensState,
    pub tags: Vec<Tag>,
    pub list_date: Option<String>,
    pub can_suggest: bool,
}

/// The Lens for a page address. Only http(s) pages get a badge; never a request.
pub fn lens_for_url(ratings: &Ratings, url: &str, can_suggest: bool) -> Lens {
    let Ok(u) = Url::parse(url) else { return Lens::default() };
    if !matches!(u.scheme(), "http" | "https") {
        return Lens::default();
    }
    let rating = match u.host() {
        Some(Host::Domain(d)) => ratings.lookup(d),
        Some(_) => Rating::Unknown,
        None => return Lens::default(),
    };
    let (state, tags) = match rating {
        Rating::Rated(t) => (LensState::Rated, t),
        Rating::Caution(t) => (LensState::Caution, t),
        Rating::Mixed => (LensState::Mixed, Vec::new()),
        Rating::Unknown => (LensState::Unknown, Vec::new()),
    };
    Lens { state, tags, list_date: ratings.updated.clone(), can_suggest }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratings() -> Ratings {
        Ratings::parse("# brisk-ratings 1\n# updated 2026-12-23\nnasa.gov educational\nexample.com educational ad-heavy\nyoutube.com mixed\n").unwrap()
    }

    #[test]
    fn lens_states_for_web_pages() {
        let r = ratings();
        let l = lens_for_url(&r, "https://www.nasa.gov/missions", true);
        assert_eq!((l.state, l.tags.clone(), l.list_date.as_deref(), l.can_suggest), (LensState::Rated, vec![Tag::Educational], Some("2026-12-23"), true));
        let c = lens_for_url(&r, "http://example.com/", false);
        assert_eq!((c.state, c.tags), (LensState::Caution, vec![Tag::Educational, Tag::AdHeavy]));
        assert_eq!(lens_for_url(&r, "https://youtube.com/watch?v=1", false).state, LensState::Mixed);
        assert_eq!(lens_for_url(&r, "https://other.org/", false).state, LensState::Unknown);
        assert_eq!(lens_for_url(&r, "https://user:pw@NASA.gov:8443/x", false).state, LensState::Rated);
        assert_eq!(lens_for_url(&r, "http://93.184.216.34/", false).state, LensState::Unknown);
    }

    #[test]
    fn no_lens_off_the_web() {
        let r = ratings();
        for url in ["brisk://blocked/?domain=nasa.gov&reason=parent", "brisk://newtab/", "file:///C:/a.pdf", "about:blank", "data:text/html,hi", "", "not a url"] {
            let l = lens_for_url(&r, url, true);
            assert_eq!(l, Lens::default(), "{url}");
        }
    }

    #[test]
    fn lens_json_shape() {
        let l = lens_for_url(&ratings(), "https://nasa.gov/", true);
        assert_eq!(serde_json::to_value(&l).unwrap(), serde_json::json!({"state":"rated","tags":["educational"],"listDate":"2026-12-23","canSuggest":true}));
    }
}
