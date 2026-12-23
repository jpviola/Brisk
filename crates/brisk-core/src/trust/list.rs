//! The ratings list: parsing and lookup.

use super::tags::Tag;
use crate::family::matcher::{domain_candidates, normalize_domain};
use std::collections::HashMap;

/// The first non-blank line of every ratings list.
pub const FORMAT_LINE: &str = "# brisk-ratings 1";

#[derive(Debug, Clone, PartialEq)]
pub enum Rating {
    Rated(Vec<Tag>),
    Caution(Vec<Tag>),
    Mixed,
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ListStatus {
    Draft,
    Approved(String),
    Unmarked,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ListError {
    NoFormatLine,
}

#[derive(Debug, Clone)]
pub struct Ratings {
    pub updated: Option<String>,
    pub status: ListStatus,
    /// Entry lines that were not understood.
    pub skipped: usize,
    /// Non-comment, non-blank lines.
    pub lines: usize,
    map: HashMap<String, Vec<Tag>>,
}

impl Ratings {
    pub fn parse(text: &str) -> Result<Ratings, ListError> {
        let mut rows = text.lines().map(str::trim).filter(|l| !l.is_empty());
        if rows.next() != Some(FORMAT_LINE) {
            return Err(ListError::NoFormatLine);
        }
        let mut r = Ratings { updated: None, status: ListStatus::Unmarked, skipped: 0, lines: 0, map: HashMap::new() };
        for line in rows {
            if let Some(comment) = line.strip_prefix('#') {
                r.read_header(comment.trim());
                continue;
            }
            r.lines += 1;
            match parse_entry(line) {
                Some((domain, tags)) => {
                    r.map.insert(domain, tags);
                }
                None => r.skipped += 1,
            }
        }
        Ok(r)
    }

    fn read_header(&mut self, c: &str) {
        if let Some(date) = c.strip_prefix("updated ") {
            self.updated = Some(date.trim().to_string());
        } else if let Some(status) = c.strip_prefix("status:") {
            let status = status.trim();
            if status == "draft" {
                self.status = ListStatus::Draft;
            } else if let Some(date) = status.strip_prefix("approved ") {
                self.status = ListStatus::Approved(date.trim().to_string());
            }
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// The domains with a `faith:` tag: the family filter's open lists never block them.
    pub fn faith_domains(&self) -> crate::family::matcher::DomainSet {
        let faith: Vec<&str> =
            self.map.iter().filter(|(_, tags)| tags.iter().any(|t| matches!(t, Tag::Faith(_)))).map(|(d, _)| d.as_str()).collect();
        crate::family::matcher::DomainSet::parse(&faith.join("\n"))
    }

    /// The rating of `host`, or of its closest listed parent domain.
    pub fn lookup(&self, host: &str) -> Rating {
        let Some(host) = normalize_domain(host) else { return Rating::Unknown };
        let Some(tags) = domain_candidates(&host).find_map(|d| self.map.get(d)) else { return Rating::Unknown };
        if tags.iter().any(Tag::is_caution) {
            Rating::Caution(tags.clone())
        } else if tags == &[Tag::Mixed] {
            Rating::Mixed
        } else {
            Rating::Rated(tags.clone())
        }
    }
}

fn parse_entry(line: &str) -> Option<(String, Vec<Tag>)> {
    let mut parts = line.split_whitespace();
    let domain = normalize_domain(parts.next()?)?;
    let tags = parts.map(Tag::parse).collect::<Option<Vec<_>>>()?;
    let mixed_with_others = tags.contains(&Tag::Mixed) && tags.len() > 1;
    (!tags.is_empty() && !mixed_with_others).then_some((domain, tags))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trust::tags::Tradition;

    const LIST: &str = "# brisk-ratings 1\n# updated 2026-12-23\n# status: draft\n\
khanacademy.org educational family-friendly\nnasa.gov educational\nkids.example.com family-friendly\n\
example.com ad-heavy\nyoutube.com mixed\nscam.test untrusted educational\nchurch.test faith:christian\n";

    #[test]
    fn faith_domains_are_only_faith_tagged() {
        let f = Ratings::parse(LIST).unwrap().faith_domains();
        assert_eq!(f.len(), 1);
        assert!(f.contains_host("church.test"));
        assert!(!f.contains_host("nasa.gov"));
        assert_eq!(f.domains().collect::<Vec<_>>(), ["church.test"]);
    }

    #[test]
    fn needs_the_format_line_first() {
        assert_eq!(Ratings::parse("nasa.gov educational\n").unwrap_err(), ListError::NoFormatLine);
        assert_eq!(Ratings::parse("# brisk-ratings 2\nnasa.gov educational\n").unwrap_err(), ListError::NoFormatLine);
    }

    #[test]
    fn reads_header_lines() {
        let r = Ratings::parse(LIST).unwrap();
        assert_eq!(r.updated.as_deref(), Some("2026-12-23"));
        assert_eq!(r.status, ListStatus::Draft);
        assert_eq!(r.len(), 7);
        assert_eq!(Ratings::parse("# brisk-ratings 1\n# status: approved 2027-01-05\n").unwrap().status, ListStatus::Approved("2027-01-05".into()));
    }

    #[test]
    fn ratings_by_kind() {
        let r = Ratings::parse(LIST).unwrap();
        assert_eq!(r.lookup("khanacademy.org"), Rating::Rated(vec![Tag::Educational, Tag::FamilyFriendly]));
        assert_eq!(r.lookup("example.com"), Rating::Caution(vec![Tag::AdHeavy]));
        assert_eq!(r.lookup("scam.test"), Rating::Caution(vec![Tag::Untrusted, Tag::Educational]), "untrusted wins");
        assert_eq!(r.lookup("youtube.com"), Rating::Mixed);
        assert_eq!(r.lookup("church.test"), Rating::Rated(vec![Tag::Faith(Tradition::Christian)]));
        assert_eq!(r.lookup("unlisted.org"), Rating::Unknown);
    }

    #[test]
    fn subdomains_and_most_specific_wins() {
        let r = Ratings::parse(LIST).unwrap();
        assert_eq!(r.lookup("www.nasa.gov"), Rating::Rated(vec![Tag::Educational]));
        assert_eq!(r.lookup("a.b.nasa.gov"), Rating::Rated(vec![Tag::Educational]));
        assert_eq!(r.lookup("kids.example.com"), Rating::Rated(vec![Tag::FamilyFriendly]));
        assert_eq!(r.lookup("shop.example.com"), Rating::Caution(vec![Tag::AdHeavy]));
        assert_eq!(r.lookup("gov"), Rating::Unknown);
    }

    #[test]
    fn lookup_normalises_the_host() {
        let r = Ratings::parse(LIST).unwrap();
        for host in ["KhanAcademy.org", "khanacademy.org.", "WWW.KHANACADEMY.ORG"] {
            assert!(matches!(r.lookup(host), Rating::Rated(_)), "{host}");
        }
        let idn = Ratings::parse("# brisk-ratings 1\nmünchen.de educational\n").unwrap();
        assert!(matches!(idn.lookup("xn--mnchen-3ya.de"), Rating::Rated(_)));
        assert!(matches!(idn.lookup("münchen.de"), Rating::Rated(_)));
        assert_eq!(r.lookup("192.168.1.1"), Rating::Unknown);
    }

    #[test]
    fn bad_lines_are_skipped_and_counted() {
        let text = "# brisk-ratings 1\nnasa.gov educational\nbad..domain educational\nok.org unknown-tag\n\
both.org mixed educational\nnotags.org\nnasa.gov positive\n";
        let r = Ratings::parse(text).unwrap();
        assert_eq!(r.skipped, 4);
        assert_eq!(r.lines, 6, "non-comment, non-blank lines");
        assert_eq!(r.lookup("nasa.gov"), Rating::Rated(vec![Tag::Positive]), "a later line replaces an earlier one");
        assert_eq!(r.lookup("both.org"), Rating::Unknown);
    }

    const SHIPPED: &str = include_str!("../../../../data/ratings.txt");

    #[test]
    fn the_shipped_list_is_well_formed() {
        use crate::trust::tags::TRADITIONS;
        let text = SHIPPED;
        let r = Ratings::parse(text).unwrap();
        assert_eq!(r.skipped, 0, "no bad lines");
        assert!(r.len() >= 300, "at least 300 sites");
        assert!(r.updated.is_some());
        assert!(text.contains("CC BY 4.0"));
        for tag in ["educational", "positive", "family-friendly", "ad-heavy", "untrusted", "mixed"] {
            assert!(text.lines().any(|l| !l.starts_with('#') && l.split_whitespace().skip(1).any(|t| t == tag)), "{tag} used");
        }
        for t in TRADITIONS {
            assert!(text.contains(&format!("faith:{}", t.as_str())), "{} has sites", t.label());
        }
        for l in text.lines().filter(|l| !l.starts_with('#') && l.contains("faith:catholic")) {
            assert!(l.split_whitespace().any(|t| t == "faith:christian"), "catholic also christian: {l}");
        }
        for host in ["youtube.com", "reddit.com", "medium.com", "tumblr.com", "x.com", "facebook.com", "wordpress.com", "blogspot.com"] {
            assert_eq!(r.lookup(host), Rating::Mixed, "{host} is mixed");
        }
    }

    /// The filter's lists win: a site on a category list may only be `mixed`, and a site
    /// on the blocklist snapshot (or under a blocked parent) is never in the ratings list.
    #[test]
    fn no_listed_or_blocked_domain_is_rated() {
        use crate::family::matcher::DomainSet;
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../brisk/assets");
        let mut category = DomainSet::parse("");
        for name in ["social.txt", "dating.txt", "strangers-chat.txt"] {
            let text = std::fs::read_to_string(assets.join("lists").join(name)).unwrap();
            let domains: String = text
                .lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| l.split_once(':'))
                .flat_map(|(_, d)| d.split_whitespace())
                .map(|d| format!("{d}\n"))
                .collect();
            category.extend(&DomainSet::parse(&domains));
        }
        assert!(category.len() > 50);
        let blocked = DomainSet::parse(&std::fs::read_to_string(assets.join("blocklist-snapshot.txt")).unwrap());
        assert!(blocked.len() > 100_000);
        for line in SHIPPED.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
            let mut parts = line.split_whitespace();
            let domain = parts.next().unwrap();
            let tags: Vec<&str> = parts.collect();
            assert!(!blocked.contains_host(&normalize_domain(domain).unwrap()), "blocklisted: {line}");
            if category.contains_host(&normalize_domain(domain).unwrap()) {
                assert_eq!(tags, ["mixed"], "a category-list site may only be mixed: {line}");
            }
        }
    }

    /// Whole domains that host pages nobody at Brisk looked at (staff and student pages,
    /// forums, all of a broadcaster's news) are never rated; a curated subdomain may be.
    #[test]
    fn broad_domains_are_not_rated() {
        let r = Ratings::parse(SHIPPED).unwrap();
        for host in ["mit.edu", "web.mit.edu", "stanford.edu", "harvard.edu", "yale.edu", "princeton.edu", "berkeley.edu",
            "caltech.edu", "colorado.edu", "utah.edu", "purdue.edu", "ox.ac.uk", "cam.ac.uk", "ucl.ac.uk", "imperial.ac.uk",
            "ethz.ch", "utoronto.ca", "mozilla.org", "addons.mozilla.org", "bbc.co.uk", "pbs.org",
            "encyclopedia.com", "phys.org", "sparknotes.com"] {
            assert!(!matches!(r.lookup(host), Rating::Rated(_)), "{host} must not be rated as a whole");
        }
        for host in ["ocw.mit.edu", "scratch.mit.edu", "developer.mozilla.org", "plato.stanford.edu", "phet.colorado.edu"] {
            assert!(matches!(r.lookup(host), Rating::Rated(_)), "{host} is a curated subdomain");
        }
    }
}
