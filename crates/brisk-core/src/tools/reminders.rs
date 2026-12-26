//! Reminders: a title, a due time and optionally a page. Windows shows them (Task 8's notify.rs).

use super::PageRef;
use crate::storage::Store;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

/// The longest reminder title, in characters.
pub const MAX_TITLE_CHARS: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: i64,
    pub title: String,
    pub due_ms: u64,
    pub page_url: Option<String>,
    pub page_title: String,
    pub done: bool,
    pub created_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReminderError {
    /// The due time is now or earlier.
    InPast,
    EmptyTitle,
    /// Over `MAX_TITLE_CHARS`.
    TooLong,
    /// No reminder has that id.
    NotFound,
    Db(String),
}

impl ReminderError {
    /// What the panel shows.
    pub fn message(&self, words: &crate::l10n::Catalog) -> String {
        let id = match self {
            ReminderError::InPast => "rust-reminder-in-past",
            ReminderError::EmptyTitle => "rust-reminder-empty",
            ReminderError::TooLong => "rust-reminder-too-long",
            ReminderError::NotFound => "rust-reminder-not-found",
            ReminderError::Db(_) => "rust-reminder-not-saved",
        };
        words.t(id, &[])
    }
}

impl From<rusqlite::Error> for ReminderError {
    fn from(e: rusqlite::Error) -> Self {
        ReminderError::Db(e.to_string())
    }
}

const COLUMNS: &str = "id, title, due_ms, page_url, page_title, done, created_ms";

fn row_to_reminder(r: &rusqlite::Row) -> rusqlite::Result<Reminder> {
    Ok(Reminder {
        id: r.get(0)?,
        title: r.get(1)?,
        due_ms: r.get::<_, i64>(2)? as u64,
        page_url: r.get(3)?,
        page_title: r.get(4)?,
        done: r.get::<_, i64>(5)? != 0,
        created_ms: r.get::<_, i64>(6)? as u64,
    })
}

/// The trimmed title, or why it can't be used.
fn check(title: &str, due_ms: u64, now_ms: u64) -> Result<&str, ReminderError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(ReminderError::EmptyTitle);
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(ReminderError::TooLong);
    }
    if due_ms <= now_ms {
        return Err(ReminderError::InPast);
    }
    Ok(title)
}

impl Store {
    pub fn add_reminder(&self, title: &str, due_ms: u64, page: Option<&PageRef>, now_ms: u64) -> Result<Reminder, ReminderError> {
        let title = check(title, due_ms, now_ms)?;
        self.conn.execute(
            "INSERT INTO reminders (title, due_ms, page_url, page_title, created_ms) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![title, due_ms as i64, page.map(|p| p.url.as_str()), page.map(|p| p.title.as_str()).unwrap_or(""), now_ms as i64],
        )?;
        self.reminder(self.conn.last_insert_rowid()).ok_or(ReminderError::NotFound)
    }

    /// New title and time; a done reminder becomes pending again.
    pub fn update_reminder(&self, id: i64, title: &str, due_ms: u64, now_ms: u64) -> Result<Reminder, ReminderError> {
        let title = check(title, due_ms, now_ms)?;
        let n = self.conn.execute("UPDATE reminders SET title = ?2, due_ms = ?3, done = 0 WHERE id = ?1", params![id, title, due_ms as i64])?;
        if n == 0 {
            return Err(ReminderError::NotFound);
        }
        self.reminder(id).ok_or(ReminderError::NotFound)
    }

    pub fn set_done(&self, id: i64, done: bool) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE reminders SET done = ?2 WHERE id = ?1", params![id, done as i64])?;
        Ok(())
    }

    pub fn delete_reminder(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM reminders WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn reminder(&self, id: i64) -> Option<Reminder> {
        self.conn
            .query_row(&format!("SELECT {COLUMNS} FROM reminders WHERE id = ?1"), params![id], row_to_reminder)
            .optional()
            .ok()
            .flatten()
    }

    fn reminders_where(&self, filter_and_order: &str, args: impl rusqlite::Params) -> Vec<Reminder> {
        let sql = format!("SELECT {COLUMNS} FROM reminders WHERE {filter_and_order}");
        let result = self.conn.prepare_cached(&sql).and_then(|mut stmt| stmt.query_map(args, row_to_reminder)?.collect());
        result.unwrap_or_default()
    }

    /// Not done and due after `now_ms`, soonest first.
    pub fn upcoming(&self, now_ms: u64) -> Vec<Reminder> {
        self.reminders_where("done = 0 AND due_ms > ?1 ORDER BY due_ms, id", params![now_ms as i64])
    }

    /// Not done and due at or before `now_ms` ("Missed or due"; the badge counts these), oldest first.
    pub fn due_unfinished(&self, now_ms: u64) -> Vec<Reminder> {
        self.reminders_where("done = 0 AND due_ms <= ?1 ORDER BY due_ms, id", params![now_ms as i64])
    }

    /// Done reminders, latest due first.
    pub fn done_reminders(&self, limit: usize) -> Vec<Reminder> {
        self.reminders_where("done = 1 ORDER BY due_ms DESC, id DESC LIMIT ?1", params![limit as i64])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Store;
    use crate::tools::{page_key, PageRef};

    const MIN: u64 = 60_000;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    #[test]
    fn past_time_refused() {
        let s = store();
        assert_eq!(s.add_reminder("Test", 1_000, None, 1_000), Err(ReminderError::InPast));
        assert_eq!(s.add_reminder("Test", 999, None, 1_000), Err(ReminderError::InPast));
        let r = s.add_reminder("Test", 1_001, None, 1_000).unwrap();
        assert_eq!(s.update_reminder(r.id, "Test", 500, 1_000), Err(ReminderError::InPast));
        assert!(s.upcoming(0).len() == 1 && s.reminder(r.id).unwrap().due_ms == 1_001, "a refused update changes nothing");
    }

    #[test]
    fn empty_and_long_titles_refused() {
        let s = store();
        assert_eq!(s.add_reminder("  ", 10 * MIN, None, 0), Err(ReminderError::EmptyTitle));
        assert_eq!(s.add_reminder(&"a".repeat(MAX_TITLE_CHARS + 1), 10 * MIN, None, 0), Err(ReminderError::TooLong));
        let r = s.add_reminder(&"é".repeat(MAX_TITLE_CHARS), 10 * MIN, None, 0).unwrap();
        assert_eq!(r.title.chars().count(), MAX_TITLE_CHARS, "counts characters, not bytes");
        assert_eq!(s.add_reminder("  Trim me ", 10 * MIN, None, 0).unwrap().title, "Trim me");
        assert_eq!(s.update_reminder(r.id, "", 10 * MIN, 0), Err(ReminderError::EmptyTitle));
        assert_eq!(s.update_reminder(999, "x", 10 * MIN, 0), Err(ReminderError::NotFound));
    }

    #[test]
    fn upcoming_sorted_soonest_first() {
        let s = store();
        let page = PageRef { title: "Homework".into(), ..page_key("https://school.test/hw#q2").unwrap() };
        s.add_reminder("later", 30 * MIN, None, 0).unwrap();
        let soon = s.add_reminder("soon", 5 * MIN, Some(&page), 0).unwrap();
        s.add_reminder("middle", 10 * MIN, None, 0).unwrap();
        assert_eq!(soon.page_url.as_deref(), Some("https://school.test/hw"));
        assert_eq!(soon.page_title, "Homework");
        let titles: Vec<String> = s.upcoming(0).into_iter().map(|r| r.title).collect();
        assert_eq!(titles, vec!["soon", "middle", "later"]);
        assert_eq!(s.upcoming(10 * MIN).len(), 1, "due at or before now is not upcoming");
    }

    #[test]
    fn due_unfinished_drives_badge() {
        let s = store();
        let r = s.add_reminder("Call grandma", 10 * MIN, None, 0).unwrap();
        assert!(s.due_unfinished(9 * MIN).is_empty());
        let now = 11 * MIN; // due a minute ago
        assert_eq!(s.due_unfinished(now).iter().map(|r| r.id).collect::<Vec<_>>(), vec![r.id]);
        s.set_done(r.id, true).unwrap();
        assert!(s.due_unfinished(now).is_empty());
        assert_eq!(s.done_reminders(10).len(), 1);
        s.set_done(r.id, false).unwrap();
        assert_eq!(s.due_unfinished(now).len(), 1, "undone comes back");
        s.delete_reminder(r.id).unwrap();
        assert!(s.due_unfinished(now).is_empty() && s.reminder(r.id).is_none());
    }

    #[test]
    fn update_moves_between_lists() {
        let s = store();
        let r = s.add_reminder("Essay", 10 * MIN, None, 0).unwrap();
        let now = 20 * MIN;
        assert_eq!(s.due_unfinished(now).len(), 1);
        let u = s.update_reminder(r.id, "Essay draft", 60 * MIN, now).unwrap();
        assert_eq!((u.title.as_str(), u.due_ms), ("Essay draft", 60 * MIN));
        assert!(s.due_unfinished(now).is_empty());
        assert_eq!(s.upcoming(now).len(), 1);
        s.set_done(r.id, true).unwrap();
        let u = s.update_reminder(r.id, "Essay final", 90 * MIN, now).unwrap();
        assert!(!u.done, "rescheduling a done reminder makes it pending again");
    }

    #[test]
    fn done_list_is_newest_due_first_and_limited() {
        let s = store();
        for i in 1..=3 {
            let r = s.add_reminder(&format!("r{i}"), i * MIN, None, 0).unwrap();
            s.set_done(r.id, true).unwrap();
        }
        let titles: Vec<String> = s.done_reminders(2).into_iter().map(|r| r.title).collect();
        assert_eq!(titles, vec!["r3", "r2"]);
    }

    #[test]
    fn reminder_errors_follow_the_language() {
        use crate::l10n::{Catalog, Lang};
        let es_ar = Catalog::new(Lang::EsAr);
        let en = Catalog::new(Lang::En);
        assert_eq!(ReminderError::InPast.message(&en), "Pick a time later than now.");
        assert_eq!(ReminderError::InPast.message(&es_ar), es_ar.t("rust-reminder-in-past", &[]));
        assert_eq!(ReminderError::InPast.message(&es_ar), "Elegí una hora posterior a la actual.");
        assert_eq!(ReminderError::Db("x".into()).message(&Catalog::new(Lang::Es)), "No se pudo guardar el recordatorio. Inténtalo de nuevo.");
    }
}
