//! Local time: today's date and the next local midnight (the end of a teacher's "Allow today").

use chrono::{Duration, Local, LocalResult, NaiveTime, TimeZone};

/// The local date at `unix_ms`, `YYYY-MM-DD`.
#[cfg(test)]
pub fn date_at_ms(unix_ms: u64) -> String {
    Local.timestamp_millis_opt(unix_ms as i64).earliest().map(|t| t.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

/// Today's local date, `YYYY-MM-DD`.
pub fn local_today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

/// The first instant of the next local day after `now_ms`. Where a time-zone change skips
/// midnight, the day starts at the first local time that exists after it.
pub fn next_local_midnight_ms(now_ms: u64) -> u64 {
    let now = Local.timestamp_millis_opt(now_ms as i64).earliest().expect("a valid time");
    let next_day = now.date_naive() + Duration::days(1);
    let mut start = next_day.and_time(NaiveTime::MIN);
    loop {
        match Local.from_local_datetime(&start) {
            LocalResult::Single(t) | LocalResult::Ambiguous(t, _) => return t.timestamp_millis() as u64,
            LocalResult::None => start += Duration::minutes(15),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_local_midnight_is_after_now_and_within_a_day() {
        const HOUR: u64 = 3_600_000;
        let start = 1_767_225_600_000; // 2026-01-01 UTC
        for step in 0..(366 * 4) {
            let now = start + step * 6 * HOUR;
            let m = next_local_midnight_ms(now);
            assert!(now < m && m <= now + 25 * HOUR, "now {now}, midnight {m}");
            assert_ne!(date_at_ms(m - 1), date_at_ms(m), "midnight starts a new local day ({now})");
        }
        assert_eq!(local_today().len(), 10);
    }
}
