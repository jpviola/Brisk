//! The ratings list at run time: built into brisk.dll, replaced by an accepted weekly
//! download, and read by every tab's Lens badge. Never consulted by the filter.

use brisk_core::family::blocklist::update_due;
use brisk_core::family::matcher::normalize_domain;
use brisk_core::trust::{accept_download, lens_for_url, Lens, Ratings, FORMAT_LINE};
use std::path::Path;
use std::sync::{Arc, LazyLock, RwLock};
use std::time::{Duration, UNIX_EPOCH};

pub const RATINGS_URL: &str = "https://raw.githubusercontent.com/jpviola/Brisk/main/data/ratings.txt";
const DOWNLOAD_CAP: u64 = 5 * 1024 * 1024;
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);
const FILE: &str = "ratings.txt";
/// The list built into brisk.dll, so deleting a file can't remove it.
pub const BUILT_IN: &str = include_str!("../../../data/ratings.txt");
/// The owner's "Suggest a change" form, with `{domain}` for the site. Empty hides the link.
pub const SUGGEST_URL_TEMPLATE: &str = "";

static CURRENT: LazyLock<RwLock<Arc<Ratings>>> = LazyLock::new(|| RwLock::new(Arc::new(parse_built_in(BUILT_IN))));

fn parse_built_in(text: &str) -> Ratings {
    Ratings::parse(text).unwrap_or_else(|_| Ratings::parse(FORMAT_LINE).expect("the format line parses"))
}

/// The downloaded list in `data_dir` if it passes the acceptance rule, else the built-in list.
pub fn load_from(data_dir: &Path, built_in: &str) -> Ratings {
    let built = parse_built_in(built_in);
    let Ok(text) = std::fs::read_to_string(data_dir.join(FILE)) else {
        crate::log("ratings: using the built-in list");
        return built;
    };
    match accept_download(&text, built.len()) {
        Ok(downloaded) => {
            crate::log("ratings: using the downloaded list");
            downloaded
        }
        Err(why) => {
            crate::log(&format!("ratings: ignoring {FILE} in the data folder ({why:?}); using the built-in list"));
            built
        }
    }
}

/// Loads the list for this process. Call on the UI thread at startup.
pub fn start(data_dir: &Path) {
    let t = std::time::Instant::now();
    let r = load_from(data_dir, BUILT_IN);
    crate::log(&format!("ratings: {} sites, loaded in {} ms", r.len(), t.elapsed().as_millis()));
    *CURRENT.write().unwrap() = Arc::new(r);
}

pub fn current() -> Arc<Ratings> {
    CURRENT.read().unwrap().clone()
}

/// The Lens badge for a tab's address. Never makes a request.
pub fn lens_for(url: &str) -> Lens {
    lens_for_url(&current(), url, suggest_enabled())
}

#[allow(clippy::const_is_empty)] // the owner fills the template in before release
fn suggest_enabled() -> bool {
    !SUGGEST_URL_TEMPLATE.is_empty()
}

/// Downloads the list when the copy in `data_dir` is missing or a week old.
/// Called from the family updater thread.
pub fn update_if_due(data_dir: &Path, now_ms: u64) {
    let path = data_dir.join(FILE);
    let modified_ms = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64);
    if !update_due(modified_ms, now_ms) {
        return;
    }
    let text = match download() {
        Ok(text) => text,
        Err(e) => return crate::log(&format!("ratings download failed: {e}")),
    };
    match accept_download(&text, parse_built_in(BUILT_IN).len()) {
        Ok(r) => {
            crate::family_runtime::write_atomic(&path, text.as_bytes());
            crate::log(&format!("ratings updated: {} sites", r.len()));
            *CURRENT.write().unwrap() = Arc::new(r);
        }
        Err(why) => crate::log(&format!("ratings download rejected: {why:?}")),
    }
}

fn download() -> Result<String, ureq::Error> {
    crate::net::agent(DOWNLOAD_TIMEOUT).get(RATINGS_URL).call()?.body_mut().with_config().limit(DOWNLOAD_CAP).read_to_string()
}

/// The "Suggest a change" address for a site, or `None` when there is no form or the
/// domain isn't one.
pub fn suggest_url(domain: &str) -> Option<String> {
    suggest_url_with(SUGGEST_URL_TEMPLATE, domain)
}

fn suggest_url_with(template: &str, domain: &str) -> Option<String> {
    if template.is_empty() {
        return None;
    }
    let domain = normalize_domain(domain)?;
    Some(template.replace("{domain}", &domain))
}

#[cfg(test)]
mod tests {
    use super::*;
    use brisk_core::trust::{Rating, Tag};

    const BUILT: &str = "# brisk-ratings 1\na.org educational\nb.org educational\nc.org educational\nd.org educational\n";

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("brisk-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn built_in_list_without_a_download() {
        let dir = temp_dir("rt-none");
        assert_eq!(load_from(&dir, BUILT).len(), 4);
    }

    #[test]
    fn an_accepted_download_replaces_the_built_in_list() {
        let dir = temp_dir("rt-ok");
        std::fs::write(dir.join("ratings.txt"), "# brisk-ratings 1\n# status: approved 2027-01-05\na.org positive\nb.org positive\nc.org positive\n").unwrap();
        let r = load_from(&dir, BUILT);
        assert_eq!(r.lookup("a.org"), Rating::Rated(vec![Tag::Positive]));
    }

    #[test]
    fn a_bad_file_in_the_data_folder_is_ignored() {
        let dir = temp_dir("rt-bad");
        let draft = "# brisk-ratings 1\n# status: draft\na.org positive\nb.org positive\nc.org positive\n";
        for bad in ["", "<html>error</html>", "# brisk-ratings 1\n# status: approved 2027-01-05\na.org positive\n", draft] {
            std::fs::write(dir.join("ratings.txt"), bad).unwrap();
            assert_eq!(load_from(&dir, BUILT).lookup("b.org"), Rating::Rated(vec![Tag::Educational]), "{bad:?}");
        }
    }

    #[test]
    fn the_built_in_list_parses() {
        assert!(Ratings::parse(BUILT_IN).unwrap().len() >= 300);
    }

    #[test]
    fn suggest_url_needs_a_template_and_a_domain() {
        assert_eq!(suggest_url_with("", "nasa.gov"), None);
        assert_eq!(suggest_url_with("https://form.test/?d={domain}", "nasa.gov").as_deref(), Some("https://form.test/?d=nasa.gov"));
        assert_eq!(suggest_url_with("https://form.test/?d={domain}", "javascript:alert(1)"), None);
        assert_eq!(suggest_url_with("https://form.test/?d={domain}", "NASA.gov.").as_deref(), Some("https://form.test/?d=nasa.gov"));
    }
}
