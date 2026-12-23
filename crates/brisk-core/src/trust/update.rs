//! When a downloaded ratings list may replace the one in use.

use super::list::{ListError, Ratings};

#[derive(Debug, Clone, PartialEq)]
pub enum Rejected {
    NoFormatLine,
    /// More than 1% of the entry lines were not understood.
    TooManyBadLines { skipped: usize, lines: usize },
    /// Fewer than half as many sites as the built-in list.
    TooSmall { got: usize, need: usize },
}

/// A downloaded list replaces the one in use only if it reads cleanly
/// and holds at least half as many sites as the built-in list.
pub fn accept_download(text: &str, built_in_len: usize) -> Result<Ratings, Rejected> {
    let r = Ratings::parse(text).map_err(|e| match e {
        ListError::NoFormatLine => Rejected::NoFormatLine,
    })?;
    if r.skipped * 100 > r.lines {
        return Err(Rejected::TooManyBadLines { skipped: r.skipped, lines: r.lines });
    }
    let need = built_in_len.div_ceil(2);
    if r.len() < need {
        return Err(Rejected::TooSmall { got: r.len(), need });
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(n: usize, bad: usize) -> String {
        let mut s = String::from("# brisk-ratings 1\n");
        for i in 0..n {
            s += &format!("site{i}.org educational\n");
        }
        for i in 0..bad {
            s += &format!("bad{i}.org nonsense\n");
        }
        s
    }

    #[test]
    fn accepts_a_good_list() {
        assert_eq!(accept_download(&list(400, 0), 600).unwrap().len(), 400);
        assert_eq!(accept_download(&list(1000, 10), 600).unwrap().len(), 1000, "1% bad lines is allowed");
    }

    #[test]
    fn rejects_bad_downloads() {
        assert_eq!(accept_download("<html><body>404</body></html>", 300).unwrap_err(), Rejected::NoFormatLine);
        assert_eq!(accept_download(&list(1000, 11), 300).unwrap_err(), Rejected::TooManyBadLines { skipped: 11, lines: 1011 });
        assert_eq!(accept_download(&list(149, 0), 300).unwrap_err(), Rejected::TooSmall { got: 149, need: 150 });
        assert!(accept_download("", 300).is_err());
    }
}
