//! Notes, tied to a page or to none, with trigram full-text search.

use super::PageRef;
use crate::storage::{escape_like, Store};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};

/// The longest note, in characters.
pub const MAX_NOTE_CHARS: usize = 20_000;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: i64,
    pub page_url: Option<String>,
    pub page_title: String,
    pub host: String,
    pub text: String,
    pub created_ms: u64,
    pub updated_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportFormat {
    Txt,
    Md,
}

const COLUMNS: &str = "id, page_url, page_title, host, text, created_ms, updated_ms";

fn row_to_note(r: &rusqlite::Row) -> rusqlite::Result<Note> {
    Ok(Note {
        id: r.get(0)?,
        page_url: r.get(1)?,
        page_title: r.get(2)?,
        host: r.get(3)?,
        text: r.get(4)?,
        created_ms: r.get::<_, i64>(5)? as u64,
        updated_ms: r.get::<_, i64>(6)? as u64,
    })
}

impl Store {
    /// Creates (`id` = `None`) or updates a note. Returns `None` when the text is over
    /// `MAX_NOTE_CHARS` (nothing changes) or empty (an existing note is deleted; a new
    /// one isn't stored). An update keeps the note's page; an update of a note that no
    /// longer exists creates a new one on `page`.
    pub fn save_note(&self, id: Option<i64>, page: Option<&PageRef>, text: &str, now_ms: u64) -> rusqlite::Result<Option<Note>> {
        if text.chars().count() > MAX_NOTE_CHARS {
            return Ok(None);
        }
        if text.trim().is_empty() {
            if let Some(id) = id {
                self.conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
            }
            return Ok(None);
        }
        if let Some(id) = id {
            let n = self.conn.execute(
                "UPDATE notes SET text = ?2, updated_ms = ?3 WHERE id = ?1 AND deleted_ms IS NULL",
                params![id, text, now_ms as i64],
            )?;
            if n == 1 {
                return self.note(id);
            }
        }
        self.conn.execute(
            "INSERT INTO notes (page_url, page_title, host, text, created_ms, updated_ms) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![
                page.map(|p| p.url.as_str()),
                page.map(|p| p.title.as_str()).unwrap_or(""),
                page.map(|p| p.host.as_str()).unwrap_or(""),
                text,
                now_ms as i64
            ],
        )?;
        self.note(self.conn.last_insert_rowid())
    }

    fn note(&self, id: i64) -> rusqlite::Result<Option<Note>> {
        self.conn
            .query_row(&format!("SELECT {COLUMNS} FROM notes WHERE id = ?1 AND deleted_ms IS NULL"), params![id], row_to_note)
            .optional()
    }

    /// Notes matching `filter` (an SQL condition on `notes`), newest first; empty on error.
    fn notes_where(&self, filter: &str, args: impl rusqlite::Params, limit: usize) -> Vec<Note> {
        let sql = format!(
            "SELECT {COLUMNS} FROM notes WHERE deleted_ms IS NULL AND ({filter}) ORDER BY updated_ms DESC, id DESC LIMIT {limit}"
        );
        let result = self.conn.prepare_cached(&sql).and_then(|mut stmt| stmt.query_map(args, row_to_note)?.collect());
        result.unwrap_or_default()
    }

    /// Notes on this page (`url` as `page_key` gives it).
    pub fn notes_for_page(&self, url: &str) -> Vec<Note> {
        self.notes_where("page_url = ?1", params![url], usize::MAX >> 1)
    }

    /// Notes on other pages of the same host (none for an empty host).
    pub fn notes_for_host(&self, host: &str, except_url: &str) -> Vec<Note> {
        self.notes_where("host = ?1 AND host <> '' AND page_url <> ?2", params![host, except_url], usize::MAX >> 1)
    }

    /// Notes not tied to a page.
    pub fn unattached_notes(&self) -> Vec<Note> {
        self.notes_where("page_url IS NULL", [], usize::MAX >> 1)
    }

    /// Every note, newest first.
    pub fn all_notes(&self) -> Vec<Note> {
        self.notes_where("1", [], usize::MAX >> 1)
    }

    /// Case-insensitive substring search over text and page title, newest first.
    /// Empty text gives every note.
    pub fn search_notes(&self, text: &str, limit: usize) -> Vec<Note> {
        if text.is_empty() {
            return self.notes_where("1", [], limit);
        }
        if text.chars().count() >= 3 {
            let phrase = format!("\"{}\"", text.replace('"', "\"\""));
            return self.notes_where("id IN (SELECT rowid FROM notes_fts WHERE notes_fts MATCH ?1)", params![phrase], limit);
        }
        let pattern = format!("%{}%", escape_like(text));
        self.notes_where("text LIKE ?1 ESCAPE '\\' OR page_title LIKE ?1 ESCAPE '\\'", params![pattern], limit)
    }

    /// Hides a note; `undelete_note` brings it back until `purge_deleted` removes it.
    pub fn delete_note(&self, id: i64, now_ms: u64) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE notes SET deleted_ms = ?2 WHERE id = ?1 AND deleted_ms IS NULL", params![id, now_ms as i64])?;
        Ok(())
    }

    pub fn undelete_note(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE notes SET deleted_ms = NULL WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Removes notes deleted before `before_ms` for good.
    pub fn purge_deleted(&self, before_ms: u64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM notes WHERE deleted_ms < ?1", params![before_ms as i64])?;
        Ok(())
    }
}

/// The export file's name: `Brisk notes YYYY-MM-DD.md` (or `.txt`), dated in UTC.
pub fn export_file_name(format: ExportFormat, now_ms: u64, words: &crate::l10n::Catalog) -> String {
    let ext = match format {
        ExportFormat::Md => "md",
        ExportFormat::Txt => "txt",
    };
    let date = crate::family::config::day_string(now_ms);
    let name = words.t_name("rust-notes-export-file", &[("date", crate::l10n::Arg::Str(&date))]);
    format!("{}.{ext}", crate::files::safe_file_name(&name))
}

/// Every note as one document, grouped under its page in the order given.
pub fn export_notes(notes: &[Note], format: ExportFormat, words: &crate::l10n::Catalog) -> String {
    let md = format == ExportFormat::Md;
    let title = words.t_name("rust-notes-export-title", &[]);
    let unattached = words.t("rust-notes-unattached", &[]);
    let mut out = if md { format!("# {title}\n") } else { format!("{title}\n") };
    for n in notes {
        out.push('\n');
        match (&n.page_url, md) {
            (Some(url), true) => {
                let title = if n.page_title.is_empty() { url.as_str() } else { n.page_title.as_str() };
                out.push_str(&format!("## [{}]({url})\n", title.replace(['[', ']'], "")));
            }
            (Some(url), false) => {
                if !n.page_title.is_empty() {
                    out.push_str(&format!("{}\n", n.page_title));
                }
                out.push_str(&format!("{url}\n"));
            }
            (None, true) => out.push_str(&format!("## {unattached}\n")),
            (None, false) => out.push_str(&format!("{unattached}\n")),
        }
        if !md {
            out.push_str("----\n");
        }
        out.push_str(n.text.trim_end());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Store;
    use crate::tools::page_key;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    fn page(url: &str, title: &str) -> PageRef {
        PageRef { title: title.into(), ..page_key(url).unwrap() }
    }

    #[test]
    fn save_update_and_list_by_page() {
        let s = store();
        let p = page("https://a.test/x#top", "Page X");
        let n = s.save_note(None, Some(&p), "first", 10).unwrap().unwrap();
        assert_eq!(n.page_url.as_deref(), Some("https://a.test/x"));
        assert_eq!(n.page_title, "Page X");
        assert_eq!(n.host, "a.test");
        assert_eq!((n.created_ms, n.updated_ms), (10, 10));
        let u = s.save_note(Some(n.id), None, "second", 20).unwrap().unwrap();
        assert_eq!(u.id, n.id);
        assert_eq!(u.text, "second");
        assert_eq!((u.created_ms, u.updated_ms), (10, 20));
        assert_eq!(u.page_url.as_deref(), Some("https://a.test/x"), "an update keeps the page");
        let again = page_key("https://a.test/x#end").unwrap();
        let listed = s.notes_for_page(&again.url);
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].text, "second");
        let loose = s.save_note(None, None, "no page", 30).unwrap().unwrap();
        assert_eq!(loose.page_url, None);
        assert_eq!(s.unattached_notes().iter().map(|n| n.id).collect::<Vec<_>>(), vec![loose.id]);
    }

    #[test]
    fn site_list_excludes_this_page() {
        let s = store();
        s.save_note(None, Some(&page("https://a.test/1", "")), "one", 1).unwrap();
        s.save_note(None, Some(&page("https://a.test/2", "")), "two", 2).unwrap();
        s.save_note(None, Some(&page("https://b.test/1", "")), "other site", 3).unwrap();
        s.save_note(None, Some(&page("file:///C:/x.html", "")), "file", 4).unwrap();
        let site: Vec<String> = s.notes_for_host("a.test", "https://a.test/1").into_iter().map(|n| n.text).collect();
        assert_eq!(site, vec!["two"]);
        assert!(s.notes_for_host("", "file:///C:/y.html").is_empty(), "file pages have no site");
    }

    #[test]
    fn too_long_is_refused() {
        let s = store();
        let long = "a".repeat(MAX_NOTE_CHARS + 1);
        assert_eq!(s.save_note(None, None, &long, 1).unwrap(), None);
        assert!(s.all_notes().is_empty());
        let n = s.save_note(None, None, "short", 1).unwrap().unwrap();
        assert_eq!(s.save_note(Some(n.id), None, &long, 2).unwrap(), None);
        assert_eq!(s.all_notes()[0].text, "short", "the old text stays");
        let max = "é".repeat(MAX_NOTE_CHARS);
        assert!(s.save_note(None, None, &max, 3).unwrap().is_some(), "the limit counts characters, not bytes");
    }

    #[test]
    fn empty_text_deletes() {
        let s = store();
        let n = s.save_note(None, None, "x", 1).unwrap().unwrap();
        assert_eq!(s.save_note(Some(n.id), None, "  \n", 2).unwrap(), None);
        assert!(s.all_notes().is_empty());
        assert_eq!(s.save_note(None, None, "", 3).unwrap(), None);
        assert!(s.all_notes().is_empty(), "an empty new note isn't stored");
    }

    #[test]
    fn update_of_missing_note_creates_one() {
        let s = store();
        let n = s.save_note(Some(999), Some(&page("https://a.test/", "")), "back", 5).unwrap().unwrap();
        assert_ne!(n.id, 999);
        assert_eq!(s.notes_for_page("https://a.test/").len(), 1);
    }

    #[test]
    fn search_finds_substring_in_text_and_title() {
        let s = store();
        s.save_note(None, Some(&page("https://a.test/", "Photosynthesis basics")), "chlorophyll notes", 1).unwrap();
        s.save_note(None, None, "Remember the MITOCHONDRIA", 2).unwrap();
        s.save_note(None, None, "50% off", 3).unwrap();
        let texts = |q: &str| s.search_notes(q, 10).into_iter().map(|n| n.text).collect::<Vec<_>>();
        assert_eq!(texts("rophy"), vec!["chlorophyll notes"]);
        assert_eq!(texts("synth"), vec!["chlorophyll notes"], "title matches");
        assert_eq!(texts("mitochondria"), vec!["Remember the MITOCHONDRIA"], "case-insensitive");
        assert_eq!(texts("0%"), vec!["50% off"], "short text uses LIKE, wildcards escaped");
        assert_eq!(texts("%"), vec!["50% off"]);
        assert_eq!(texts(""), vec!["50% off", "Remember the MITOCHONDRIA", "chlorophyll notes"], "empty = all, newest first");
        assert_eq!(texts("\"quoted"), Vec::<String>::new());
    }

    #[test]
    fn soft_delete_undo_and_purge() {
        let s = store();
        let p = page("https://a.test/", "");
        let n = s.save_note(None, Some(&p), "x", 1).unwrap().unwrap();
        s.delete_note(n.id, 100).unwrap();
        assert!(s.notes_for_page(&p.url).is_empty());
        assert!(s.search_notes("", 10).is_empty());
        s.undelete_note(n.id).unwrap();
        assert_eq!(s.notes_for_page(&p.url).len(), 1);
        s.delete_note(n.id, 100).unwrap();
        s.purge_deleted(100).unwrap();
        s.undelete_note(n.id).unwrap();
        assert_eq!(s.all_notes().len(), 1, "deleted at 100 is not before 100: kept, so undo still works");
        s.delete_note(n.id, 100).unwrap();
        s.purge_deleted(101).unwrap();
        s.undelete_note(n.id).unwrap();
        assert!(s.all_notes().is_empty(), "purged notes can't come back");
    }

    #[test]
    fn export_lists_notes_with_their_pages() {
        let s = store();
        s.save_note(None, Some(&page("https://a.test/", "Page A")), "line one\nline two", 1).unwrap();
        s.save_note(None, None, "loose", 2).unwrap();
        let notes = s.all_notes();
        let md = export_notes(&notes, ExportFormat::Md, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        assert!(md.starts_with("# Brisk notes\n"), "{md}");
        assert!(md.contains("## [Page A](https://a.test/)\n"), "{md}");
        assert!(md.contains("## Not tied to a page\n"), "{md}");
        assert!(md.contains("line one\nline two"), "{md}");
        let txt = export_notes(&notes, ExportFormat::Txt, &crate::l10n::Catalog::new(crate::l10n::Lang::En));
        assert!(txt.contains("Page A\nhttps://a.test/\n"), "{txt}");
        assert!(!txt.contains("##"), "{txt}");
        assert_eq!(export_file_name(ExportFormat::Md, 0, &crate::l10n::Catalog::new(crate::l10n::Lang::En)), "Brisk notes 1970-01-01.md");
        assert_eq!(export_file_name(ExportFormat::Txt, 86_400_000, &crate::l10n::Catalog::new(crate::l10n::Lang::En)), "Brisk notes 1970-01-02.txt");
        assert_eq!(export_file_name(ExportFormat::Md, 0, &crate::l10n::Catalog::new(crate::l10n::Lang::EsAr)), "Notas de Brisk 1970-01-01.md");
    }
}
