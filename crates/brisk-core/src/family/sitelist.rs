//! The Brisk blocked-sites list: hand-picked sites per kind, owner-approved, updated weekly.

use crate::family::kinds::{Kind, KindLists};
use crate::family::matcher::{normalize_domain, DomainSet};
use crate::trust::{ListError, ListStatus, Rejected};

/// The first non-blank line of every Brisk blocked-sites list.
pub const BLOCKS_FORMAT_LINE: &str = "# brisk-blocks 1";

/// The kinds the Brisk list may name (pornography, dating and strangers have lists of their own).
const LISTED_KINDS: [Kind; 7] = [Kind::Drugs, Kind::Weapons, Kind::Terrorism, Kind::Hate, Kind::Cults, Kind::Esoteric, Kind::Pseudoscience];

#[derive(Debug, Clone)]
pub struct BriskBlocks {
    pub updated: Option<String>,
    pub status: ListStatus,
    /// Entry lines that were not understood.
    pub skipped: usize,
    /// Non-comment, non-blank lines.
    pub lines: usize,
    pub kinds: KindLists,
    count: usize,
}

impl BriskBlocks {
    /// Domains across all kinds.
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

/// Reads a Brisk blocked-sites list: the format line, then `domain kind` lines.
pub fn parse_blocks(text: &str) -> Result<BriskBlocks, ListError> {
    let mut rows = text.lines().map(str::trim).filter(|l| !l.is_empty());
    if rows.next() != Some(BLOCKS_FORMAT_LINE) {
        return Err(ListError::NoFormatLine);
    }
    let mut b = BriskBlocks { updated: None, status: ListStatus::Unmarked, skipped: 0, lines: 0, kinds: KindLists::default(), count: 0 };
    for line in rows {
        if let Some(c) = line.strip_prefix('#') {
            let c = c.trim();
            if let Some(date) = c.strip_prefix("updated ") {
                b.updated = Some(date.trim().to_string());
            } else if let Some(status) = c.strip_prefix("status:") {
                let status = status.trim();
                if status == "draft" {
                    b.status = ListStatus::Draft;
                } else if let Some(date) = status.strip_prefix("approved ") {
                    b.status = ListStatus::Approved(date.trim().to_string());
                }
            }
            continue;
        }
        b.lines += 1;
        let mut parts = line.split_whitespace();
        let entry = (parts.next().and_then(normalize_domain), parts.next().and_then(Kind::from_id), parts.next());
        match entry {
            (Some(domain), Some(kind), None) if LISTED_KINDS.contains(&kind) => {
                b.kinds.add(kind, &DomainSet::parse(&domain));
                b.count += 1;
            }
            _ => b.skipped += 1,
        }
    }
    Ok(b)
}

/// A downloaded list replaces the built-in one only if the owner approved it, it reads
/// cleanly (at most 1% bad lines), and it holds at least half as many sites.
pub fn accept_blocks_download(text: &str, built_in_len: usize) -> Result<BriskBlocks, Rejected> {
    let b = parse_blocks(text).map_err(|e| match e {
        ListError::NoFormatLine => Rejected::NoFormatLine,
    })?;
    if !matches!(b.status, ListStatus::Approved(_)) {
        return Err(Rejected::NotApproved);
    }
    if b.skipped * 100 > b.lines {
        return Err(Rejected::TooManyBadLines { skipped: b.skipped, lines: b.lines });
    }
    let need = built_in_len.div_ceil(2);
    if b.len() < need {
        return Err(Rejected::TooSmall { got: b.len(), need });
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::kinds::Kind;
    use crate::family::matcher::{normalize_domain, DomainSet};
    use crate::trust::{ListStatus, Rejected};

    const SHIPPED: &str = include_str!("../../../../data/blocked-sites.txt");
    const BRISK_KINDS: [Kind; 7] = [Kind::Drugs, Kind::Weapons, Kind::Terrorism, Kind::Hate, Kind::Cults, Kind::Esoteric, Kind::Pseudoscience];

    fn list(status: &str, good: usize, bad: usize) -> String {
        let mut s = format!("# brisk-blocks 1\n# updated 2026-12-30\n# status: {status}\n");
        for i in 0..good {
            s += &format!("site{i}.test drugs\n");
        }
        for i in 0..bad {
            s += &format!("bad{i}.test porn\n");
        }
        s
    }

    #[test]
    fn parses_kinds_and_counts_bad_lines() {
        let b = parse_blocks("# brisk-blocks 1\n# status: draft\na.test drugs\nb.test cults\nc.test porn\nd.test drugs hate\nnot_a_domain hate\ne.test\n").unwrap();
        assert_eq!(b.len(), 2);
        assert_eq!(b.lines, 6);
        assert_eq!(b.skipped, 4);
        assert_eq!(b.status, ListStatus::Draft);
        assert!(b.kinds.get(Kind::Drugs).contains_host("www.a.test"));
        assert!(b.kinds.get(Kind::Cults).contains_host("b.test"));
        assert!(parse_blocks("a.test drugs\n").is_err(), "needs the format line");
    }

    #[test]
    fn blocks_download_rules() {
        assert_eq!(accept_blocks_download("<html>404</html>", 10).unwrap_err(), Rejected::NoFormatLine);
        assert_eq!(accept_blocks_download(&list("draft", 100, 0), 10).unwrap_err(), Rejected::NotApproved);
        assert_eq!(
            accept_blocks_download(&list("approved 2026-12-30", 100, 2), 10).unwrap_err(),
            Rejected::TooManyBadLines { skipped: 2, lines: 102 }
        );
        assert_eq!(accept_blocks_download(&list("approved 2026-12-30", 49, 0), 100).unwrap_err(), Rejected::TooSmall { got: 49, need: 50 });
        assert_eq!(accept_blocks_download(&list("approved 2026-12-30", 50, 0), 100).unwrap().len(), 50);
    }

    #[test]
    fn the_shipped_list_is_well_formed() {
        let b = parse_blocks(SHIPPED).unwrap();
        assert_eq!(b.skipped, 0);
        assert!(b.updated.is_some());
        for k in BRISK_KINDS {
            assert!(b.kinds.get(k).len() >= 3, "{k:?} has {}", b.kinds.get(k).len());
        }
    }

    #[test]
    fn no_rated_or_already_blocked_site_is_listed() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
        let blocked = DomainSet::parse(&read("brisk/assets/blocklist-snapshot.txt"));
        let mut cats = DomainSet::parse(&read("brisk/assets/lists/strangers-chat.txt"));
        cats.extend(&DomainSet::parse(&read("brisk/assets/lists/dating.txt")));
        let social: String = read("brisk/assets/lists/social.txt")
            .lines()
            .filter_map(|l| l.split('#').next()?.split_once(':'))
            .flat_map(|(_, d)| d.split_whitespace())
            .map(|d| format!("{d}\n"))
            .collect();
        cats.extend(&DomainSet::parse(&social));
        let ratings = crate::trust::Ratings::parse(&read("../data/ratings.txt")).unwrap();
        for line in SHIPPED.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
            let d = normalize_domain(line.split_whitespace().next().unwrap()).unwrap();
            assert!(!blocked.contains_host(&d), "already on the pornography list: {line}");
            assert!(!cats.contains_host(&d), "already a social, dating or strangers site: {line}");
            // A site Lens already shows as "Be careful" may be listed; a positively rated or mixed one may not.
            let rating = ratings.lookup(&d);
            assert!(matches!(rating, crate::trust::Rating::Unknown | crate::trust::Rating::Caution(_)), "rated {rating:?} in data/ratings.txt: {line}");
        }
    }
}
