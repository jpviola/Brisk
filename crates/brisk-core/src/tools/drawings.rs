//! Drawings for the draw page: a name, the Excalidraw scene (JSON) and a thumbnail (PNG).

use crate::storage::Store;
use rusqlite::{params, OptionalExtension};
use serde::Serialize;

/// The longest drawing name, in characters (longer names are cut).
pub const MAX_NAME_CHARS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DrawingInfo {
    pub id: i64,
    pub name: String,
    pub updated_ms: u64,
}

/// Trimmed and cut to `MAX_NAME_CHARS`; `None` when blank.
fn clean_name(name: &str) -> Option<String> {
    let name: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}

fn row_to_info(r: &rusqlite::Row) -> rusqlite::Result<DrawingInfo> {
    Ok(DrawingInfo { id: r.get(0)?, name: r.get(1)?, updated_ms: r.get::<_, i64>(2)? as u64 })
}

impl Store {
    /// A new, empty drawing. `name` is the caller's (the page's local "Drawing <date> <time>").
    pub fn create_drawing(&self, name: &str, now_ms: u64) -> DrawingInfo {
        let name = clean_name(name).unwrap_or_else(|| "Drawing".to_string());
        let inserted = self
            .conn
            .execute("INSERT INTO drawings (name, created_ms, updated_ms) VALUES (?1, ?2, ?2)", params![name, now_ms as i64]);
        let id = match inserted {
            Ok(_) => self.conn.last_insert_rowid(),
            Err(_) => 0,
        };
        DrawingInfo { id, name, updated_ms: now_ms }
    }

    /// Every drawing, most recently changed first.
    pub fn list_drawings(&self) -> Vec<DrawingInfo> {
        let result = self
            .conn
            .prepare_cached("SELECT id, name, updated_ms FROM drawings ORDER BY updated_ms DESC, id DESC")
            .and_then(|mut stmt| stmt.query_map([], row_to_info)?.collect());
        result.unwrap_or_default()
    }

    pub fn drawing_info(&self, id: i64) -> Option<DrawingInfo> {
        self.conn
            .query_row("SELECT id, name, updated_ms FROM drawings WHERE id = ?1", params![id], row_to_info)
            .optional()
            .ok()
            .flatten()
    }

    /// Renames a drawing; a blank name changes nothing.
    pub fn rename_drawing(&self, id: i64, name: &str) {
        if let Some(name) = clean_name(name) {
            let _ = self.conn.execute("UPDATE drawings SET name = ?2 WHERE id = ?1", params![id, name]);
        }
    }

    /// Deletes a drawing with its scene and thumbnail.
    pub fn delete_drawing(&self, id: i64) {
        let delete = || -> rusqlite::Result<()> {
            let tx = self.conn.unchecked_transaction()?;
            tx.execute("DELETE FROM drawing_scenes WHERE id = ?1", params![id])?;
            tx.execute("DELETE FROM drawing_thumbs WHERE id = ?1", params![id])?;
            tx.execute("DELETE FROM drawings WHERE id = ?1", params![id])?;
            tx.commit()
        };
        let _ = delete();
    }

    /// The saved Excalidraw scene (JSON); `None` before the first save.
    pub fn drawing_scene(&self, id: i64) -> Option<Vec<u8>> {
        self.conn
            .query_row("SELECT scene FROM drawing_scenes WHERE id = ?1", params![id], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    /// Replaces the scene in one transaction. False, with nothing changed, if the drawing
    /// doesn't exist or `scene` isn't valid JSON.
    pub fn save_drawing_scene(&self, id: i64, scene: &[u8], now_ms: u64) -> bool {
        if serde_json::from_slice::<serde::de::IgnoredAny>(scene).is_err() {
            return false;
        }
        let save = || -> rusqlite::Result<bool> {
            let tx = self.conn.unchecked_transaction()?;
            if tx.execute("UPDATE drawings SET updated_ms = ?2 WHERE id = ?1", params![id, now_ms as i64])? == 0 {
                return Ok(false);
            }
            tx.execute("INSERT OR REPLACE INTO drawing_scenes (id, scene) VALUES (?1, ?2)", params![id, scene])?;
            tx.commit()?;
            Ok(true)
        };
        save().unwrap_or(false)
    }

    pub fn drawing_thumb(&self, id: i64) -> Option<Vec<u8>> {
        self.conn
            .query_row("SELECT png FROM drawing_thumbs WHERE id = ?1", params![id], |r| r.get(0))
            .optional()
            .ok()
            .flatten()
    }

    /// Replaces the thumbnail; false if the drawing doesn't exist.
    pub fn save_drawing_thumb(&self, id: i64, png: &[u8]) -> bool {
        self.conn
            .execute("INSERT OR REPLACE INTO drawing_thumbs (id, png) SELECT id, ?2 FROM drawings WHERE id = ?1", params![id, png])
            .is_ok_and(|n| n == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::Store;

    fn store() -> Store {
        Store::open_in_memory().unwrap()
    }

    const SCENE: &[u8] = br#"{"type":"excalidraw","elements":[]}"#;

    #[test]
    fn create_list_rename_delete() {
        let s = store();
        let a = s.create_drawing("  Maths  ", 1);
        assert_eq!(a.name, "Maths", "trimmed");
        let b = s.create_drawing("Map", 2);
        let names = |s: &Store| s.list_drawings().into_iter().map(|d| d.name).collect::<Vec<_>>();
        assert_eq!(names(&s), ["Map", "Maths"], "newest first");
        s.rename_drawing(a.id, "Fractions");
        s.rename_drawing(b.id, "   ");
        assert_eq!(names(&s), ["Map", "Fractions"], "an empty name is ignored");
        s.rename_drawing(a.id, &"x".repeat(MAX_NAME_CHARS + 50));
        assert_eq!(s.list_drawings()[1].name.chars().count(), MAX_NAME_CHARS);
        assert!(s.save_drawing_scene(b.id, SCENE, 3));
        assert!(s.save_drawing_thumb(b.id, b"png"));
        s.delete_drawing(b.id);
        assert_eq!(s.list_drawings().len(), 1);
        assert_eq!(s.drawing_scene(b.id), None);
        assert_eq!(s.drawing_thumb(b.id), None);
        assert_eq!(s.create_drawing("", 4).name, "Drawing", "a blank name gets a plain one");
    }

    #[test]
    fn save_and_load_scene() {
        let s = store();
        let a = s.create_drawing("A", 1);
        let b = s.create_drawing("B", 2);
        assert_eq!(s.drawing_scene(a.id), None, "nothing drawn yet");
        assert!(s.save_drawing_scene(a.id, SCENE, 5));
        assert_eq!(s.drawing_scene(a.id).as_deref(), Some(SCENE));
        let list = s.list_drawings();
        assert_eq!(list[0].id, a.id, "the saved drawing moves to the top");
        assert_eq!(list[0].updated_ms, 5);
        assert_eq!(list[1].id, b.id);
        assert!(s.save_drawing_thumb(a.id, b"\x89PNG"));
        assert_eq!(s.drawing_thumb(a.id).as_deref(), Some(&b"\x89PNG"[..]));
        assert!(s.save_drawing_thumb(a.id, b"newer"));
        assert_eq!(s.drawing_thumb(a.id).as_deref(), Some(&b"newer"[..]));
    }

    #[test]
    fn invalid_json_keeps_previous() {
        let s = store();
        let a = s.create_drawing("A", 1);
        assert!(s.save_drawing_scene(a.id, SCENE, 5));
        for bad in [&b"{not json"[..], b"", b"{\"a\":1} trailing"] {
            assert!(!s.save_drawing_scene(a.id, bad, 9));
        }
        assert_eq!(s.drawing_scene(a.id).as_deref(), Some(SCENE));
        assert_eq!(s.list_drawings()[0].updated_ms, 5);
    }

    #[test]
    fn unknown_id_refused() {
        let s = store();
        assert!(!s.save_drawing_scene(999, SCENE, 1));
        assert!(!s.save_drawing_thumb(999, b"png"));
        assert_eq!(s.drawing_scene(999), None);
        assert_eq!(s.drawing_info(999), None);
        assert!(s.list_drawings().is_empty(), "no row appears for an unknown id");
    }

    #[test]
    fn large_scene_round_trip() {
        let s = store();
        let a = s.create_drawing("Big", 1);
        let scene = format!("{{\"type\":\"excalidraw\",\"files\":{{\"f\":\"{}\"}}}}", "A".repeat(30 * 1024 * 1024));
        assert!(s.save_drawing_scene(a.id, scene.as_bytes(), 2));
        assert_eq!(s.drawing_scene(a.id).map(|b| b.len()), Some(scene.len()));
    }
}
