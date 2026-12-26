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
    next_midnight_in(&Local, now_ms)
}

/// [`next_local_midnight_ms`] in any time zone, so the daylight-saving cases can be tested
/// wherever the tests run.
fn next_midnight_in<Tz: TimeZone>(tz: &Tz, now_ms: u64) -> u64 {
    let now = tz.timestamp_millis_opt(now_ms as i64).earliest().expect("a valid time");
    let next_day = now.date_naive() + Duration::days(1);
    let mut start = next_day.and_time(NaiveTime::MIN);
    loop {
        match tz.from_local_datetime(&start) {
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

    #[test]
    fn next_midnight_across_daylight_saving_changes() {
        const HOUR: u64 = 3_600_000;
        // Santiago skips midnight when its clocks go forward (2026-09-06); Madrid has a 23 h
        // day (2026-03-29) and a 25 h day (2026-10-25).
        let zones = [chrono_tz::America::Santiago, chrono_tz::Europe::Madrid];
        let start = 1_767_225_600_000; // 2026-01-01 UTC
        for tz in zones {
            let date = |ms: u64| tz.timestamp_millis_opt(ms as i64).unwrap().date_naive();
            for step in 0..(365 * 24) {
                let now = start + step * HOUR;
                let m = next_midnight_in(&tz, now);
                assert!(now < m && m <= now + 25 * HOUR, "{tz}: now {now}, midnight {m}");
                assert_eq!(date(m), date(now) + Duration::days(1), "{tz}: ends the next day, never later ({now})");
                assert_eq!(date(m - 1), date(now), "{tz}: the first instant of that day ({now})");
            }
        }
        // Santiago's spring-forward day starts at 01:00, the first local time that exists.
        let m = next_midnight_in(&chrono_tz::America::Santiago, 1_788_624_000_000); // 2026-09-05 12:00 local
        assert_eq!(chrono_tz::America::Santiago.timestamp_millis_opt(m as i64).unwrap().format("%Y-%m-%d %H:%M").to_string(), "2026-09-06 01:00");
    }
}
