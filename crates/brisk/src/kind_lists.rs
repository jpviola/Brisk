//! The lists behind each kind of harmful site, built at startup: the Brisk list and the
//! open lists (Block List Project drugs, four UT1 lists), minus faith sites.
//! A weekly download of the Brisk list or the drugs list applies at the next start.

use brisk_core::family::ages::CategoryLists;
use brisk_core::family::blocklist::update_due;
use brisk_core::family::kinds::Kind;
use brisk_core::family::matcher::DomainSet;
use brisk_core::family::sitelist::{accept_blocks_download, parse_blocks, BriskBlocks};
use brisk_core::trust::Ratings;
use std::path::Path;
use std::time::{Duration, Instant, UNIX_EPOCH};

pub const BLOCKS_URL: &str = "https://raw.githubusercontent.com/jpviola/Brisk/main/data/blocked-sites.txt";
pub const DRUGS_URL: &str = "https://raw.githubusercontent.com/blocklistproject/Lists/master/alt-version/drugs-nl.txt";
const BLOCKS_FILE: &str = "blocked-sites.txt";
const DRUGS_FILE: &str = "drugs.txt";
const DOWNLOAD_CAP: u64 = 5 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// Built into brisk.dll, so deleting a file can't remove them.
pub const BUILT_IN_BLOCKS: &str = include_str!("../../../data/blocked-sites.txt");
const DRUGS: &str = include_str!("../assets/lists/open/drugs.txt");
const UT1_SECT: &str = include_str!("../assets/lists/open/ut1-sect.txt");
const UT1_AGRESSIF: &str = include_str!("../assets/lists/open/ut1-agressif.txt");
const UT1_DANGEROUS: &str = include_str!("../assets/lists/open/ut1-dangerous_material.txt");
const UT1_ASTROLOGY: &str = include_str!("../assets/lists/open/ut1-astrology.txt");
/// Sites the open lists never block (medical references, recognised religions, study centres).
const EXCEPTIONS: &str = include_str!("../assets/lists/open/exceptions.txt");

/// A downloaded open list may replace the built-in copy if it has at least half as many domains.
pub fn accept_open_update(built_in_len: usize, new: &DomainSet) -> bool {
    !new.is_empty() && new.len() * 2 >= built_in_len
}

/// The faith sites of the ratings list built into brisk.dll (never the downloaded one, so a
/// ratings update can't unblock anything).
pub fn faith_exemption() -> DomainSet {
    Ratings::parse(crate::trust_runtime::BUILT_IN).map(|r| r.faith_domains()).unwrap_or_default()
}

/// What the open lists never block: the faith sites and the built-in exceptions.
fn open_list_exemption() -> DomainSet {
    let mut e = faith_exemption();
    e.extend(&DomainSet::parse(EXCEPTIONS));
    e
}

/// The open lists by kind: drugs (the built-in list plus an acceptable downloaded copy, so an
/// older download never drops a newer built-in entry) and the four UT1 lists.
pub fn open_lists(data_dir: &Path) -> Vec<(Kind, DomainSet)> {
    let mut drugs = DomainSet::parse(DRUGS);
    if let Ok(text) = std::fs::read_to_string(data_dir.join(DRUGS_FILE)) {
        let downloaded = DomainSet::parse(&text);
        if accept_open_update(drugs.len(), &downloaded) {
            drugs.extend(&downloaded);
        } else {
            crate::log(&format!("harmful lists: ignoring {DRUGS_FILE} in the data folder ({} domains)", downloaded.len()));
        }
    }
    vec![
        (Kind::Drugs, drugs),
        (Kind::Cults, DomainSet::parse(UT1_SECT)),
        (Kind::Hate, DomainSet::parse(UT1_AGRESSIF)),
        (Kind::Weapons, DomainSet::parse(UT1_DANGEROUS)),
        (Kind::Esoteric, DomainSet::parse(UT1_ASTROLOGY)),
    ]
}

fn built_in_blocks() -> BriskBlocks {
    parse_blocks(BUILT_IN_BLOCKS).expect("the built-in blocked-sites list has its format line")
}

/// The Brisk list: the downloaded copy when the acceptance rules pass and it is at least as
/// new as the built-in one (by its `# updated` date), else the built-in one.
fn brisk_blocks(data_dir: &Path) -> BriskBlocks {
    let built = built_in_blocks();
    let Ok(text) = std::fs::read_to_string(data_dir.join(BLOCKS_FILE)) else { return built };
    match accept_blocks_download(&text, built.len()) {
        Ok(b) if b.updated.as_deref().unwrap_or("") >= built.updated.as_deref().unwrap_or("") => b,
        Ok(b) => {
            crate::log(&format!("harmful lists: ignoring {BLOCKS_FILE} in the data folder (updated {:?}, older than the built-in list)", b.updated));
            built
        }
        Err(why) => {
            crate::log(&format!("harmful lists: ignoring {BLOCKS_FILE} in the data folder ({why:?})"));
            built
        }
    }
}

/// Social, strangers and dating as given; the open lists minus faith sites; then the Brisk list.
pub fn build(data_dir: &Path, social: &str, strangers: &str, dating: &str) -> CategoryLists {
    let t = Instant::now();
    let mut cats = CategoryLists::parse(social, strangers, dating);
    let exempt = open_list_exemption();
    let mut dropped = 0;
    for (kind, mut set) in open_lists(data_dir) {
        dropped += set.remove_exempt(&exempt);
        cats.kinds.add(kind, &set);
    }
    crate::log(&format!("harmful lists: dropped {dropped} faith and exception sites from open lists"));
    let brisk = brisk_blocks(data_dir);
    for kind in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
        cats.kinds.add(kind, brisk.kinds.get(kind));
    }
    let counts: Vec<String> =
        Kind::ALWAYS[1..].iter().chain(Kind::SWITCHES.iter()).map(|k| format!("{} {}", k.id(), cats.kinds.get(*k).len())).collect();
    crate::log(&format!("harmful lists: {} (built in {} ms)", counts.join(", "), t.elapsed().as_millis()));
    cats
}

/// Downloads the Brisk list and the drugs list when each copy is missing or a week old.
/// Called from the family updater thread; an accepted copy applies at the next start.
pub fn update_if_due(data_dir: &Path, now_ms: u64) {
    let built_blocks = built_in_blocks().len();
    update_one(data_dir, BLOCKS_FILE, BLOCKS_URL, now_ms, |text| accept_blocks_download(text, built_blocks).map(|_| ()).map_err(|w| format!("{w:?}")));
    let built_drugs = DomainSet::parse(DRUGS).len();
    update_one(data_dir, DRUGS_FILE, DRUGS_URL, now_ms, |text| {
        let set = DomainSet::parse(text);
        if accept_open_update(built_drugs, &set) { Ok(()) } else { Err(format!("{} domains", set.len())) }
    });
}

fn update_one(data_dir: &Path, file: &str, url: &str, now_ms: u64, accept: impl Fn(&str) -> Result<(), String>) {
    let path = data_dir.join(file);
    let modified_ms = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64);
    if !update_due(modified_ms, now_ms) {
        return;
    }
    let text = match crate::net::agent(DOWNLOAD_TIMEOUT).get(url).call().and_then(|mut r| r.body_mut().with_config().limit(DOWNLOAD_CAP).read_to_string()) {
        Ok(text) => text,
        Err(e) => return crate::log(&format!("harmful lists: {file} download failed: {e}")),
    };
    match accept(&text) {
        Ok(()) => {
            crate::family_runtime::write_atomic(&path, text.as_bytes());
            crate::log(&format!("harmful lists: {file} updated; applies at the next start"));
        }
        Err(why) => crate::log(&format!("harmful lists: {file} download rejected ({why})")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brisk_core::family::kinds::Kind;
    use brisk_core::family::matcher::DomainSet;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("brisk-kinds-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn builds_every_kind_from_built_ins() {
        let dir = temp_dir("builtins");
        let c = build(&dir, "", "", "");
        assert!(c.kinds.get(Kind::Terrorism).len() >= 3);
        assert!(c.kinds.get(Kind::Pseudoscience).len() >= 3);
        assert!(c.kinds.get(Kind::Drugs).len() > 10_000, "{}", c.kinds.get(Kind::Drugs).len());
        for k in [Kind::Cults, Kind::Hate, Kind::Weapons, Kind::Esoteric] {
            assert!(c.kinds.get(k).len() > 3, "{k:?}");
        }
        assert!(c.kinds.get(Kind::Cults).contains_host("scientology.org"), "the Brisk list is added");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_download_rules() {
        let set = |n: usize| DomainSet::parse(&(0..n).map(|i| format!("d{i}.example\n")).collect::<String>());
        assert!(!accept_open_update(26_000, &set(12_999)));
        assert!(accept_open_update(26_000, &set(13_000)));
        assert!(!accept_open_update(0, &DomainSet::default()));
    }

    #[test]
    fn a_good_drugs_download_is_used() {
        let dir = temp_dir("drugs");
        let mut text = DRUGS.to_string();
        text.push_str("\nfresh-drugs.example\n");
        std::fs::write(dir.join(DRUGS_FILE), text).unwrap();
        assert!(build(&dir, "", "", "").kinds.get(Kind::Drugs).contains_host("fresh-drugs.example"));
        std::fs::write(dir.join(DRUGS_FILE), "<html>404</html>").unwrap();
        let c = build(&dir, "", "", "");
        assert!(c.kinds.get(Kind::Drugs).len() > 10_000, "a bad download falls back to the built-in list");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn faith_sites_never_come_from_open_lists() {
        let dir = temp_dir("faith");
        let c = build(&dir, "", "", "");
        let faith = faith_exemption();
        assert!(faith.len() > 20, "{} faith sites", faith.len());
        for d in faith.domains() {
            for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
                assert!(!c.kinds.get(k).contains_host(d), "{d} in {k:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exemption_hollows_no_list() {
        let faith = faith_exemption();
        for (name, text) in [("drugs", DRUGS), ("sect", UT1_SECT), ("agressif", UT1_AGRESSIF), ("dangerous", UT1_DANGEROUS), ("astrology", UT1_ASTROLOGY)] {
            let mut set = DomainSet::parse(text);
            let len = set.len();
            assert!(len > 0, "{name} is empty");
            let removed = set.remove_exempt(&faith);
            assert!(removed * 100 <= len, "{name}: {removed} of {len} removed");
        }
    }

    #[test]
    fn the_brisk_list_is_built_in_and_parses() {
        let b = brisk_core::family::sitelist::parse_blocks(BUILT_IN_BLOCKS).unwrap();
        assert!(b.len() >= 21);
    }

    #[test]
    fn reference_sites_are_never_blocked_by_open_lists() {
        let dir = temp_dir("reference");
        let c = build(&dir, "", "", "");
        for d in ["drugs.com", "www.rxlist.com", "goaskalice.columbia.edu", "cesar.umd.edu", "nak.org", "antoinisme.com", "kagyuoffice.org"] {
            for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
                assert!(!c.kinds.get(k).contains_host(d), "{d} in {k:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rated_sites_are_not_in_open_lists() {
        use brisk_core::trust::Rating;
        let ratings = Ratings::parse(crate::trust_runtime::BUILT_IN).unwrap();
        let dir = temp_dir("rated");
        let c = build(&dir, "", "", "");
        for k in Kind::ALWAYS.into_iter().chain(Kind::SWITCHES) {
            for d in c.kinds.get(k).domains() {
                // One page host under a mixed platform (a blog on blogspot.com) may be blocked;
                // the platform itself, or any positively rated site, may not.
                let r = ratings.lookup(d);
                let parent_is_mixed = d.split_once('.').is_some_and(|(_, p)| ratings.lookup(p) == Rating::Mixed);
                let ok = match r {
                    Rating::Unknown | Rating::Caution(_) => true,
                    Rating::Mixed => parent_is_mixed,
                    Rating::Rated(_) => false,
                };
                assert!(ok, "{d} ({k:?}) is rated {r:?}");
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn brisk_download(updated: &str, drop: &str, add: &str) -> String {
        BUILT_IN_BLOCKS
            .lines()
            .filter(|l| !l.starts_with(drop))
            .map(|l| {
                if l.starts_with("# updated ") {
                    format!("# updated {updated}")
                } else if l.starts_with("# status:") {
                    "# status: approved 2026-12-30".to_string()
                } else {
                    l.to_string()
                }
            })
            .chain(std::iter::once(add.to_string()))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn a_stale_brisk_download_does_not_override_a_newer_built_in() {
        let dir = temp_dir("stale");
        std::fs::write(dir.join(BLOCKS_FILE), brisk_download("2000-01-01", "hamas.ps", "stale-only.example terrorism")).unwrap();
        let c = build(&dir, "", "", "");
        assert!(c.kinds.get(Kind::Terrorism).contains_host("hamas.ps"), "the newer built-in list wins");
        assert!(!c.kinds.get(Kind::Terrorism).contains_host("stale-only.example"));
        std::fs::write(dir.join(BLOCKS_FILE), brisk_download("2099-01-01", "zzz", "newer-only.example terrorism")).unwrap();
        assert!(build(&dir, "", "", "").kinds.get(Kind::Terrorism).contains_host("newer-only.example"), "a newer download is used");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drugs_download_keeps_built_in_entries() {
        let dir = temp_dir("drugs-union");
        let first = DRUGS.lines().find(|l| !l.starts_with('#') && !l.trim().is_empty()).unwrap().trim().to_string();
        let text: String = DRUGS.lines().filter(|l| l.trim() != first).map(|l| format!("{l}\n")).collect::<String>() + "fresh-drugs.example\n";
        std::fs::write(dir.join(DRUGS_FILE), text).unwrap();
        let c = build(&dir, "", "", "");
        assert!(c.kinds.get(Kind::Drugs).contains_host(&first), "{first} dropped by an older or shorter download");
        assert!(c.kinds.get(Kind::Drugs).contains_host("fresh-drugs.example"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
