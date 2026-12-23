//! Database schema versions, tracked in `PRAGMA user_version`.

use rusqlite::Connection;

/// Schema steps; step `i` takes the database from version `i` to `i + 1`.
/// Version 0 is history and session (created by `storage::init`).
const STEPS: &[&str] = &[
    // 1: notes, with a trigram full-text index over text and page title.
    "CREATE TABLE notes (
        id INTEGER PRIMARY KEY,
        page_url TEXT,
        page_title TEXT NOT NULL,
        host TEXT NOT NULL,
        text TEXT NOT NULL,
        created_ms INTEGER NOT NULL,
        updated_ms INTEGER NOT NULL,
        deleted_ms INTEGER
    );
    CREATE INDEX notes_page ON notes (page_url);
    CREATE INDEX notes_host ON notes (host);
    CREATE VIRTUAL TABLE notes_fts USING fts5(
        text, page_title, content='notes', content_rowid='id', tokenize='trigram'
    );
    CREATE TRIGGER notes_ai AFTER INSERT ON notes BEGIN
        INSERT INTO notes_fts(rowid, text, page_title) VALUES (new.id, new.text, new.page_title);
    END;
    CREATE TRIGGER notes_ad AFTER DELETE ON notes BEGIN
        INSERT INTO notes_fts(notes_fts, rowid, text, page_title) VALUES ('delete', old.id, old.text, old.page_title);
    END;
    CREATE TRIGGER notes_au AFTER UPDATE ON notes BEGIN
        INSERT INTO notes_fts(notes_fts, rowid, text, page_title) VALUES ('delete', old.id, old.text, old.page_title);
        INSERT INTO notes_fts(rowid, text, page_title) VALUES (new.id, new.text, new.page_title);
    END;",
    // 2: reminders.
    "CREATE TABLE reminders (
        id INTEGER PRIMARY KEY,
        title TEXT NOT NULL,
        due_ms INTEGER NOT NULL,
        page_url TEXT,
        page_title TEXT NOT NULL,
        done INTEGER NOT NULL DEFAULT 0,
        created_ms INTEGER NOT NULL
    );
    CREATE INDEX reminders_due ON reminders (done, due_ms);",
    // 3: drawings; the scene and thumbnail live in their own tables so listing stays light.
    "CREATE TABLE drawings (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        created_ms INTEGER NOT NULL,
        updated_ms INTEGER NOT NULL
    );
    CREATE TABLE drawing_scenes (id INTEGER PRIMARY KEY, scene BLOB NOT NULL);
    CREATE TABLE drawing_thumbs (id INTEGER PRIMARY KEY, png BLOB NOT NULL);",
];

/// Runs every step above the database's `user_version`, each in one transaction.
pub(crate) fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let current: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    for (i, step) in STEPS.iter().enumerate().skip(current.max(0) as usize) {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(step)?;
        tx.pragma_update(None, "user_version", (i + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn version(conn: &Connection) -> i64 {
        conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn migration_keeps_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brisk.db");
        {
            // A database from before notes (version 0): history only.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE history (url TEXT PRIMARY KEY, title TEXT NOT NULL, visit_count INTEGER NOT NULL, last_visit_ms INTEGER NOT NULL);
                 INSERT INTO history VALUES ('https://kept.test/', 'Kept', 3, 7);",
            )
            .unwrap();
            assert_eq!(version(&conn), 0);
        }
        let store = crate::storage::Store::open(&path).unwrap();
        assert_eq!(store.most_visited(5).unwrap()[0].url, "https://kept.test/");
        assert_eq!(version(&store.conn), STEPS.len() as i64);
        assert!(store.save_note(None, None, "works", 1).unwrap().is_some());
    }

    #[test]
    fn migration_v2_keeps_notes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brisk.db");
        {
            // A version 1 database: notes, no reminders.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(STEPS[0]).unwrap();
            conn.pragma_update(None, "user_version", 1).unwrap();
            conn.execute("INSERT INTO notes (page_url, page_title, host, text, created_ms, updated_ms) VALUES (NULL, '', '', 'kept note', 1, 1)", []).unwrap();
        }
        let store = crate::storage::Store::open(&path).unwrap();
        assert_eq!(version(&store.conn), STEPS.len() as i64);
        assert_eq!(store.all_notes()[0].text, "kept note");
        assert_eq!(store.search_notes("kept", 5).len(), 1, "the notes index still works");
        assert!(store.add_reminder("works", 10, None, 1).is_ok());
    }

    #[test]
    fn migration_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        migrate(&conn).unwrap();
        conn.execute("INSERT INTO notes (page_url, page_title, host, text, created_ms, updated_ms) VALUES (NULL, '', '', 'x', 1, 1)", []).unwrap();
        migrate(&conn).unwrap();
        assert_eq!(version(&conn), STEPS.len() as i64);
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn migration_v3_keeps_notes_and_reminders() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("brisk.db");
        {
            // A version 2 database: notes and reminders, no drawings.
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(STEPS[0]).unwrap();
            conn.execute_batch(STEPS[1]).unwrap();
            conn.pragma_update(None, "user_version", 2).unwrap();
            conn.execute("INSERT INTO notes (page_url, page_title, host, text, created_ms, updated_ms) VALUES (NULL, '', '', 'kept note', 1, 1)", []).unwrap();
            conn.execute("INSERT INTO reminders (title, due_ms, page_url, page_title, created_ms) VALUES ('kept reminder', 100, NULL, '', 1)", []).unwrap();
        }
        let store = crate::storage::Store::open(&path).unwrap();
        assert_eq!(version(&store.conn), 3);
        assert_eq!(store.all_notes()[0].text, "kept note");
        assert_eq!(store.upcoming(0)[0].title, "kept reminder");
        let d = store.create_drawing("works", 1);
        assert!(store.save_drawing_scene(d.id, b"{}", 2));
    }
}
