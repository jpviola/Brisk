//! When to download the blocklist again, and whether to accept what came back.

use crate::family::matcher::DomainSet;

const WEEK_MS: u64 = 7 * 86_400_000;

/// True when the list was never downloaded or is at least 7 days old.
pub fn update_due(last_ms: Option<u64>, now_ms: u64) -> bool {
    match last_ms {
        None => true,
        Some(last) => now_ms.saturating_sub(last) >= WEEK_MS,
    }
}

/// The fewest domains a blocklist may have to replace another (the HaGeZi NSFW list has
/// about 315,000). It holds even when there is no current list to compare with.
pub const MIN_ENTRIES: usize = 100_000;

/// A new list must have at least `MIN_ENTRIES` domains and at least half as many as the
/// current one (a truncated download or a hand-made file must not weaken the filter).
pub fn accept_update(current_len: usize, new: &DomainSet) -> bool {
    new.len() >= MIN_ENTRIES && new.len() * 2 >= current_len
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::family::matcher::DomainSet;

    #[test]
    fn due_after_7_days() {
        assert!(update_due(None, 0));
        assert!(!update_due(Some(0), 7 * 86_400_000 - 1));
        assert!(update_due(Some(0), 7 * 86_400_000));
        assert!(!update_due(Some(10_000), 5_000), "a clock that went backwards is not a reason to download");
    }

    fn list(n: usize) -> DomainSet {
        DomainSet::parse(&(0..n).map(|i| format!("d{i}.example\n")).collect::<String>())
    }

    #[test]
    fn rejects_tiny_or_halved_list() {
        assert!(accept_update(0, &list(MIN_ENTRIES)));
        assert!(accept_update(2 * MIN_ENTRIES, &list(MIN_ENTRIES)));
        assert!(!accept_update(2 * MIN_ENTRIES + 2, &list(MIN_ENTRIES)));
    }

    #[test]
    fn floor_holds_without_a_current_list() {
        // A missing snapshot (current 0) must not let a small list replace the pornography list.
        assert_eq!(MIN_ENTRIES, 100_000);
        assert!(!accept_update(0, &list(MIN_ENTRIES - 1)));
        assert!(!accept_update(0, &list(2000)));
    }
}
