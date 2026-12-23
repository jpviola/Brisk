//! SQLite history and session storage.

use rusqlite::{params, Connection};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visit_count: u32,
    pub last_visit_ms: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionTab {
    pub url: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    pub tabs: Vec<SessionTab>,
    pub active_index: usize,
}

pub struct Store {
    pub(crate) conn: Connection,
}

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS history (
        url TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        visit_count INTEGER NOT NULL,
        last_visit_ms INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS history_rank ON history (visit_count DESC, last_visit_ms DESC);
    CREATE TABLE IF NOT EXISTS session (
        position INTEGER PRIMARY KEY,
        url TEXT NOT NULL,
        title TEXT NOT NULL,
        active INTEGER NOT NULL
    );
";

/// Trigram full-text index over history, kept in sync by triggers. Substring searches of
/// 3+ characters use it instead of scanning every row.
const FTS_SCHEMA: &str = "
    CREATE VIRTUAL TABLE history_fts USING fts5(
        url, title, content='history', content_rowid='rowid', tokenize='trigram'
    );
    CREATE TRIGGER history_ai AFTER INSERT ON history BEGIN
        INSERT INTO history_fts(rowid, url, title) VALUES (new.rowid, new.url, new.title);
    END;
    CREATE TRIGGER history_ad AFTER DELETE ON history BEGIN
        INSERT INTO history_fts(history_fts, rowid, url, title) VALUES ('delete', old.rowid, old.url, old.title);
    END;
    CREATE TRIGGER history_au AFTER UPDATE ON history BEGIN
        INSERT INTO history_fts(history_fts, rowid, url, title) VALUES ('delete', old.rowid, old.url, old.title);
        INSERT INTO history_fts(rowid, url, title) VALUES (new.rowid, new.url, new.title);
    END;
    INSERT INTO history_fts(history_fts) VALUES ('rebuild');
";

fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(SCHEMA)?;
    let has_fts: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'history_fts')",
        [],
        |r| r.get(0),
    )?;
    if !has_fts {
        conn.execute_batch(FTS_SCHEMA)?;
    }
    crate::migrate::migrate(conn)
}

impl Store {
    /// Opens (or creates) the database. An unreadable file is renamed to
    /// `<name>.corrupt-<ms>` and a fresh database is created in its place.
    pub fn open(path: &Path) -> rusqlite::Result<Store> {
        match Self::try_open(path) {
            Ok(store) => Ok(store),
            Err(_) => {
                let ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let backup = path.with_file_name(format!("{name}.corrupt-{ms}"));
                let _ = std::fs::rename(path, backup);
                for suffix in ["-wal", "-shm"] {
                    let _ = std::fs::remove_file(path.with_file_name(format!("{name}{suffix}")));
                }
                Self::try_open(path)
            }
        }
    }

    pub fn open_in_memory() -> rusqlite::Result<Store> {
        let conn = Connection::open_in_memory()?;
        init(&conn)?;
        Ok(Store { conn })
    }

    fn try_open(path: &Path) -> rusqlite::Result<Store> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        init(&conn)?;
        Ok(Store { conn })
    }

    /// Counts a visit. URLs that aren't http, https or file are ignored.
    pub fn record_visit(&self, url: &str, title: &str, now_ms: u64) -> rusqlite::Result<()> {
        if !is_recordable(url) {
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO history (url, title, visit_count, last_visit_ms) VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(url) DO UPDATE SET
                visit_count = visit_count + 1,
                last_visit_ms = excluded.last_visit_ms,
                title = CASE WHEN excluded.title <> '' THEN excluded.title ELSE title END",
            params![url, title, now_ms as i64],
        )?;
        Ok(())
    }

    pub fn update_title(&self, url: &str, title: &str) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE history SET title = ?2 WHERE url = ?1", params![url, title])?;
        Ok(())
    }

    /// Case-insensitive substring match on url or title, most visited first.
    pub fn search_history(&self, text: &str, limit: usize) -> rusqlite::Result<Vec<HistoryEntry>> {
        if text.chars().count() >= 3 {
            // Trigram index: the quoted phrase matches as a literal substring.
            let phrase = format!("\"{}\"", text.replace('"', "\"\""));
            let mut stmt = self.conn.prepare_cached(
                "SELECT h.url, h.title, h.visit_count, h.last_visit_ms
                 FROM history_fts f JOIN history h ON h.rowid = f.rowid
                 WHERE history_fts MATCH ?1
                 ORDER BY h.visit_count DESC, h.last_visit_ms DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![phrase, limit as i64], row_to_entry)?;
            return rows.collect();
        }
        // 1-2 characters match almost everything, so walking the rank index stops early.
        let pattern = format!("%{}%", escape_like(text));
        let mut stmt = self.conn.prepare_cached(
            "SELECT url, title, visit_count, last_visit_ms FROM history
             WHERE url LIKE ?1 ESCAPE '\\' OR title LIKE ?1 ESCAPE '\\'
             ORDER BY visit_count DESC, last_visit_ms DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![pattern, limit as i64], row_to_entry)?;
        rows.collect()
    }

    pub fn most_visited(&self, limit: usize) -> rusqlite::Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT url, title, visit_count, last_visit_ms FROM history
             ORDER BY visit_count DESC, last_visit_ms DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], row_to_entry)?;
        rows.collect()
    }

    /// Replaces the saved session in one transaction.
    pub fn save_session(&self, session: &Session) -> rusqlite::Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM session", [])?;
        let active = session.active_index.min(session.tabs.len().saturating_sub(1));
        for (i, tab) in session.tabs.iter().enumerate() {
            tx.execute(
                "INSERT INTO session (position, url, title, active) VALUES (?1, ?2, ?3, ?4)",
                params![i as i64, tab.url, tab.title, (i == active) as i64],
            )?;
        }
        tx.commit()
    }

    /// The saved session, or `None` when there is none or it has no tabs.
    pub fn load_session(&self) -> rusqlite::Result<Option<Session>> {
        let mut stmt = self.conn.prepare("SELECT url, title, active FROM session ORDER BY position")?;
        let rows: Vec<(String, String, bool)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0)))?
            .collect::<rusqlite::Result<_>>()?;
        if rows.is_empty() {
            return Ok(None);
        }
        let active_index = rows.iter().position(|r| r.2).unwrap_or(0);
        let tabs = rows.into_iter().map(|(url, title, _)| SessionTab { url, title }).collect();
        Ok(Some(Session { tabs, active_index }))
    }

    #[cfg(test)]
    fn insert_many_for_test(&self, count: usize) {
        let tx = self.conn.unchecked_transaction().unwrap();
        for i in 0..count {
            tx.execute(
                "INSERT INTO history (url, title, visit_count, last_visit_ms) VALUES (?1, ?2, ?3, ?4)",
                params![format!("https://site{i}.test/page"), format!("Page {i}"), (i % 50) as i64, i as i64],
            )
            .unwrap();
        }
        tx.execute(
            "INSERT INTO history (url, title, visit_count, last_visit_ms) VALUES ('https://example.com/', 'Example', 1, 1)",
            [],
        )
        .unwrap();
        tx.commit().unwrap();
    }
}

fn row_to_entry(r: &rusqlite::Row) -> rusqlite::Result<HistoryEntry> {
    Ok(HistoryEntry {
        url: r.get(0)?,
        title: r.get(1)?,
        visit_count: r.get::<_, i64>(2)? as u32,
        last_visit_ms: r.get::<_, i64>(3)? as u64,
    })
}

fn is_recordable(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "file"))
}

pub(crate) fn escape_like(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    #[test]
    fn record_visit_increments_count() {
        let s = store();
        s.record_visit("https://a.test/", "A", 10).unwrap();
        s.record_visit("https://a.test/", "A", 20).unwrap();
        let rows = s.search_history("a.test", 8).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].visit_count, 2);
        assert_eq!(rows[0].last_visit_ms, 20);
    }

    #[test]
    fn record_visit_skips_internal_urls() {
        let s = store();
        for url in ["brisk://newtab/", "about:blank", "chrome://sandbox"] {
            s.record_visit(url, "x", 1).unwrap();
        }
        assert!(s.most_visited(10).unwrap().is_empty());
    }

    #[test]
    fn search_is_case_insensitive_and_ranked() {
        let s = store();
        for _ in 0..2 {
            s.record_visit("https://two.test/", "Rust two", 1).unwrap();
        }
        for _ in 0..5 {
            s.record_visit("https://five.test/", "Rust five", 1).unwrap();
        }
        let rows = s.search_history("rust", 8).unwrap();
        assert_eq!(rows[0].url, "https://five.test/");
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn search_escapes_wildcards() {
        let s = store();
        s.record_visit("https://x.test/1000", "1000", 1).unwrap();
        assert!(s.search_history("100%", 8).unwrap().is_empty());
        assert!(s.search_history("1_00", 8).unwrap().is_empty());
    }

    #[test]
    #[ignore]
    fn search_100k_under_30ms() {
        let s = store();
        s.insert_many_for_test(100_000);
        let start = std::time::Instant::now();
        let rows = s.search_history("exa", 8).unwrap();
        let elapsed = start.elapsed();
        assert!(!rows.is_empty());
        assert!(elapsed.as_millis() < 30, "took {elapsed:?}");
    }

    #[test]
    fn session_round_trip() {
        let s = store();
        let session = Session {
            tabs: vec![
                SessionTab { url: "https://a.test/".into(), title: "A".into() },
                SessionTab { url: "https://b.test/".into(), title: "B".into() },
            ],
            active_index: 1,
        };
        s.save_session(&session).unwrap();
        assert_eq!(s.load_session().unwrap(), Some(session));
    }

    #[test]
    fn empty_session_loads_as_none() {
        let s = store();
        assert_eq!(s.load_session().unwrap(), None);
        s.save_session(&Session { tabs: vec![], active_index: 0 }).unwrap();
        assert_eq!(s.load_session().unwrap(), None);
    }

    #[test]
    fn active_index_clamped() {
        let s = store();
        let session = Session {
            tabs: vec![SessionTab { url: "https://a.test/".into(), title: "A".into() }],
            active_index: 7,
        };
        s.save_session(&session).unwrap();
        assert_eq!(s.load_session().unwrap().unwrap().active_index, 0);
    }

    #[test]
    fn corrupt_db_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brisk.db");
        std::fs::write(&path, b"this is not a sqlite database, just garbage bytes......").unwrap();
        let s = Store::open(&path).unwrap();
        s.record_visit("https://a.test/", "A", 1).unwrap();
        let backups = std::fs::read_dir(dir.path())
            .unwrap()
            .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("brisk.db.corrupt-"))
            .count();
        assert_eq!(backups, 1);
    }
}
