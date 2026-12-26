//! Reminders on Linux: a desktop notification at the due time, while Brisk is open. Nothing
//! is scheduled with the system, so a reminder that comes due while Brisk is closed shows as
//! missed in the side panel at the next start, without a pop-up of its own.
//!
//! One worker thread keeps the upcoming reminders and sleeps until the next one is due.

use brisk_core::storage::Store;
use brisk_core::tools::reminders::Reminder;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::OnceLock;
use std::time::Duration;

enum Job {
    Schedule(Reminder),
    Unschedule(i64),
    Resync(Vec<Reminder>),
}

static JOBS: OnceLock<Sender<Job>> = OnceLock::new();

/// The reminders waiting to be shown, by id.
#[derive(Default)]
struct Timers {
    by_id: BTreeMap<i64, Reminder>,
}

impl Timers {
    fn apply(&mut self, job: Job) {
        match job {
            Job::Schedule(r) => {
                self.by_id.insert(r.id, r);
            }
            Job::Unschedule(id) => {
                self.by_id.remove(&id);
            }
            Job::Resync(upcoming) => self.by_id = upcoming.into_iter().map(|r| (r.id, r)).collect(),
        }
    }

    fn next_due(&self) -> Option<u64> {
        self.by_id.values().map(|r| r.due_ms).min()
    }

    /// Removes and returns the reminders due by `now_ms`, earliest first.
    fn take_due(&mut self, now_ms: u64) -> Vec<Reminder> {
        let due: Vec<i64> = self.by_id.values().filter(|r| r.due_ms <= now_ms).map(|r| r.id).collect();
        let mut out: Vec<Reminder> = due.iter().filter_map(|id| self.by_id.remove(id)).collect();
        out.sort_by_key(|r| r.due_ms);
        out
    }
}

/// Starts the worker. Call once at startup (`exe` is for Windows' identity; unused here).
pub fn start(_exe: PathBuf) {
    let (tx, rx) = channel::<Job>();
    if JOBS.set(tx).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new().name("brisk-notify".into()).spawn(move || {
        let mut timers = Timers::default();
        loop {
            let now = crate::controller::now_ms();
            for r in timers.take_due(now) {
                show(&r);
            }
            let job = match timers.next_due() {
                Some(due) => rx.recv_timeout(Duration::from_millis(due.saturating_sub(now).max(1))),
                None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match job {
                Ok(job) => timers.apply(job),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    });
    if let Err(e) = spawned {
        crate::log(&format!("notify: can't start the worker: {e}"));
    }
}

fn send(job: Job) {
    if let Some(tx) = JOBS.get() {
        let _ = tx.send(job);
    }
}

/// No desktop shortcut on Linux (the package adds the menu entry); the menu hides the item.
pub fn add_desktop_shortcut(_exe: PathBuf) {}

/// Shows `r` at its due time, if Brisk is still open then.
pub fn schedule(r: &Reminder) {
    send(Job::Schedule(r.clone()));
}

/// Forgets reminder `id`.
pub fn unschedule(id: i64) {
    send(Job::Unschedule(id));
}

/// Keeps the upcoming reminders only: ones already past due are left to the panel.
pub fn resync(store: &Store, now_ms: u64) {
    send(Job::Resync(store.upcoming(now_ms)));
}

/// "Reminder", the title, and the linked page if any.
fn show(r: &Reminder) {
    let heading = crate::l10n_runtime::t("rust-toast-reminder", &[]);
    let page = match (r.page_title.trim(), r.page_url.as_deref()) {
        ("", None) => String::new(),
        ("", Some(url)) => url.to_string(),
        (title, _) => title.to_string(),
    };
    let body = if page.is_empty() { r.title.clone() } else { format!("{}\n{page}", r.title) };
    if let Err(e) = notify_rust::Notification::new().appname("Brisk").summary(&heading).body(&body).show() {
        crate::log(&format!("notify: can't show reminder {}: {e}", r.id));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reminder(id: i64, due_ms: u64) -> Reminder {
        Reminder { id, title: format!("r{id}"), due_ms, page_url: None, page_title: String::new(), done: false, created_ms: 0 }
    }

    #[test]
    fn timers_show_due_reminders_once_in_order() {
        let mut t = Timers::default();
        t.apply(Job::Schedule(reminder(1, 300)));
        t.apply(Job::Schedule(reminder(2, 100)));
        t.apply(Job::Schedule(reminder(3, 200)));
        t.apply(Job::Unschedule(3));
        assert_eq!(t.next_due(), Some(100));
        assert_eq!(t.take_due(150).iter().map(|r| r.id).collect::<Vec<_>>(), vec![2]);
        assert!(t.take_due(150).is_empty());
        assert_eq!(t.take_due(1000).iter().map(|r| r.id).collect::<Vec<_>>(), vec![1]);
        assert_eq!(t.next_due(), None);
    }

    #[test]
    fn resync_replaces_and_schedule_moves() {
        let mut t = Timers::default();
        t.apply(Job::Schedule(reminder(1, 100)));
        t.apply(Job::Resync(vec![reminder(5, 500), reminder(6, 600)]));
        assert_eq!(t.next_due(), Some(500));
        t.apply(Job::Schedule(reminder(5, 700)));
        assert_eq!(t.next_due(), Some(600));
    }
}
