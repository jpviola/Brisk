//! Fires at most once per interval, and only when something changed.

#[derive(Debug, Clone)]
pub struct Debouncer {
    interval_ms: u64,
    last_ms: Option<u64>,
    dirty: bool,
}

impl Debouncer {
    pub fn new(interval_ms: u64) -> Self {
        Self { interval_ms, last_ms: None, dirty: false }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    /// True when there are changes and at least one interval has passed since the last fire.
    pub fn should_fire(&mut self, now_ms: u64) -> bool {
        let due = self.last_ms.is_none_or(|last| now_ms.saturating_sub(last) >= self.interval_ms);
        if self.dirty && due {
            self.dirty = false;
            self.last_ms = Some(now_ms);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debouncer_fires_at_most_once_per_interval() {
        let mut d = Debouncer::new(1000);
        d.mark_dirty();
        assert!(d.should_fire(0));
        d.mark_dirty();
        assert!(!d.should_fire(500));
        assert!(d.should_fire(1000));
        assert!(!d.should_fire(5000));
    }
}
