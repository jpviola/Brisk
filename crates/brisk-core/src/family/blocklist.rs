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

/// A new list must have at least 1,000 domains and at least half as many as the
/// current one (a truncated download must not weaken the filter).
pub fn accept_update(current_len: usize, new: &DomainSet) -> bool {
    new.len() >= 1000 && new.len() * 2 >= current_len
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

    #[test]
    fn rejects_tiny_or_halved_list() {
        let list = |n: usize| DomainSet::parse(&(0..n).map(|i| format!("d{i}.example\n")).collect::<String>());
        assert!(!accept_update(0, &list(999)));
        assert!(accept_update(0, &list(1000)));
        assert!(accept_update(4000, &list(2000)));
        assert!(!accept_update(4002, &list(2000)));
    }
}
