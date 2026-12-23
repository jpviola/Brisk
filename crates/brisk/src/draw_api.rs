//! The draw page's API backend: scenes, thumbnails and exports (Task 10). It has its own
//! connection to brisk.db (WAL), used on the API worker thread; the controller keeps its own.

use crate::api::{register, ApiBackend};
use brisk_core::files::{safe_file_name, unique_path};
use brisk_core::pages::{ApiRoute, ImageFormat, Page};
use brisk_core::storage::Store;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const OK: &[u8] = br#"{"ok":true}"#;

pub struct DrawBackend {
    store: Mutex<Store>,
    /// Where exports go; `None` when Windows has no Downloads folder.
    downloads: Option<PathBuf>,
}

/// Opens a second connection to `db` and serves the draw routes from it.
pub fn start(db: &Path) {
    match Store::open(db) {
        Ok(store) => register(Page::Draw, Arc::new(DrawBackend::new(store, dirs::download_dir()))),
        Err(e) => crate::log(&format!("draw: can't open {}: {e}; drawings are off", db.display())),
    }
}

fn is_svg(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]);
    let start = text.trim_start();
    start.starts_with("<svg") || (start.starts_with("<?xml") && text.contains("<svg"))
}

impl DrawBackend {
    pub fn new(store: Store, downloads: Option<PathBuf>) -> Self {
        DrawBackend { store: Mutex::new(store), downloads }
    }

    fn store(&self) -> std::sync::MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn export(&self, id: i64, format: ImageFormat, body: &[u8]) -> Result<Vec<u8>, u16> {
        let info = self.store().drawing_info(id).ok_or(404u16)?;
        let matches = match format {
            ImageFormat::Png => body.starts_with(PNG_SIGNATURE),
            ImageFormat::Svg => is_svg(body),
        };
        if !matches {
            return Err(400);
        }
        let dir = self.downloads.as_ref().ok_or(500u16)?;
        let path = unique_path(dir, &format!("{}.{}", safe_file_name(&info.name), format.extension()));
        std::fs::write(&path, body).map_err(|e| {
            crate::log(&format!("draw: export failed: {e}"));
            500u16
        })?;
        let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Ok(serde_json::json!({ "fileName": file_name }).to_string().into_bytes())
    }
}

impl ApiBackend for DrawBackend {
    fn get(&self, route: &ApiRoute) -> Result<(Vec<u8>, &'static str), u16> {
        match *route {
            ApiRoute::DrawScene { id } => self.store().drawing_scene(id).map(|s| (s, "application/json")).ok_or(404),
            ApiRoute::DrawThumb { id } => self.store().drawing_thumb(id).map(|p| (p, "image/png")).ok_or(404),
            _ => Err(404),
        }
    }

    fn post(&self, route: &ApiRoute, body: Vec<u8>) -> Result<Vec<u8>, u16> {
        match *route {
            ApiRoute::DrawSave { id } => {
                let store = self.store();
                if store.save_drawing_scene(id, &body, crate::controller::now_ms()) {
                    Ok(OK.to_vec())
                } else if store.drawing_info(id).is_none() {
                    Err(404)
                } else {
                    Err(400)
                }
            }
            ApiRoute::DrawThumbSave { id } => {
                if !body.starts_with(PNG_SIGNATURE) {
                    return Err(400);
                }
                if self.store().save_drawing_thumb(id, &body) { Ok(OK.to_vec()) } else { Err(404) }
            }
            ApiRoute::DrawExport { id, format } => self.export(id, format, &body),
            _ => Err(404),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brisk_core::pages::{ApiRoute, ImageFormat};
    use brisk_core::storage::Store;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

    fn backend(downloads: Option<std::path::PathBuf>) -> (DrawBackend, i64) {
        let store = Store::open_in_memory().unwrap();
        let id = store.create_drawing("Map: Spain/Portugal", 1).id;
        (DrawBackend::new(store, downloads), id)
    }

    #[test]
    fn scene_and_thumb_round_trip() {
        let (b, id) = backend(None);
        assert_eq!(b.get(&ApiRoute::DrawScene { id }), Err(404), "nothing saved yet");
        assert_eq!(b.post(&ApiRoute::DrawSave { id }, br#"{"elements":[]}"#.to_vec()).map(|_| ()), Ok(()));
        assert_eq!(b.get(&ApiRoute::DrawScene { id }), Ok((br#"{"elements":[]}"#.to_vec(), "application/json")));
        assert_eq!(b.post(&ApiRoute::DrawSave { id }, b"{broken".to_vec()), Err(400));
        assert_eq!(b.post(&ApiRoute::DrawThumbSave { id }, PNG.to_vec()).map(|_| ()), Ok(()));
        assert_eq!(b.get(&ApiRoute::DrawThumb { id }), Ok((PNG.to_vec(), "image/png")));
        assert_eq!(b.post(&ApiRoute::DrawThumbSave { id }, b"<svg/>".to_vec()), Err(400), "thumbnails are PNG");
    }

    #[test]
    fn unknown_drawing_is_404() {
        let (b, _) = backend(None);
        assert_eq!(b.get(&ApiRoute::DrawScene { id: 99 }), Err(404));
        assert_eq!(b.post(&ApiRoute::DrawSave { id: 99 }, b"{}".to_vec()), Err(404));
        assert_eq!(b.post(&ApiRoute::DrawThumbSave { id: 99 }, PNG.to_vec()), Err(404));
        assert_eq!(b.post(&ApiRoute::DrawExport { id: 99, format: ImageFormat::Png }, PNG.to_vec()), Err(404));
        assert_eq!(b.get(&ApiRoute::PdfRender { doc: 1, page: 0, width: 64, rev: 0 }), Err(404), "not a draw route");
    }

    #[test]
    fn export_writes_a_new_file_in_downloads() {
        let dir = tempfile::tempdir().unwrap();
        let (b, id) = backend(Some(dir.path().to_path_buf()));
        let png = ApiRoute::DrawExport { id, format: ImageFormat::Png };
        let reply = b.post(&png, PNG.to_vec()).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&reply).unwrap(), serde_json::json!({"fileName": "Map- Spain-Portugal.png"}));
        assert_eq!(std::fs::read(dir.path().join("Map- Spain-Portugal.png")).unwrap(), PNG);
        let again = b.post(&png, PNG.to_vec()).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&again).unwrap()["fileName"], "Map- Spain-Portugal (2).png", "never overwrites");
        let svg = ApiRoute::DrawExport { id, format: ImageFormat::Svg };
        let reply = b.post(&svg, b"  <svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_vec()).unwrap();
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&reply).unwrap()["fileName"], "Map- Spain-Portugal.svg");
    }

    #[test]
    fn export_checks_the_bytes_match_the_format() {
        let dir = tempfile::tempdir().unwrap();
        let (b, id) = backend(Some(dir.path().to_path_buf()));
        assert_eq!(b.post(&ApiRoute::DrawExport { id, format: ImageFormat::Png }, b"<svg/>".to_vec()), Err(400));
        assert_eq!(b.post(&ApiRoute::DrawExport { id, format: ImageFormat::Svg }, PNG.to_vec()), Err(400));
        assert_eq!(b.post(&ApiRoute::DrawExport { id, format: ImageFormat::Svg }, b"<html><script>".to_vec()), Err(400));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "nothing written");
        let (no_downloads, id) = backend(None);
        assert_eq!(no_downloads.post(&ApiRoute::DrawExport { id, format: ImageFormat::Png }, PNG.to_vec()), Err(500));
    }
}
