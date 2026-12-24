//! Brisk's PDF engine: open, render, edit, convert and save PDFs through PDFium.
//!
//! One worker thread owns every open document; the public calls send it a job and wait for
//! the answer, so callers must never be on the CEF UI thread. PDFium is the prebuilt build
//! without V8, so PDF JavaScript can't run.

mod convert;
mod edit;
mod ops;
mod secure;
mod worker;

use std::path::{Path, PathBuf};
use std::sync::mpsc;

pub use edit::{FieldKind, FormField, MAX_UPLOAD_BYTES};
pub use ops::{split_ranges, NumberPosition, PdfCommand, RangeError};

/// Files larger than this are refused before any byte is read.
pub const MAX_FILE_BYTES: u64 = 500 * 1024 * 1024;
/// Documents with more pages than this are refused (also after a merge).
pub const MAX_PAGES: usize = 2000;
/// Undo keeps at most this many steps per document...
pub const UNDO_STEPS: usize = 20;
/// ...and at most this many bytes of snapshots, oldest dropped first.
pub const UNDO_MAX_BYTES: usize = 500 * 1024 * 1024;

pub type DocId = u32;

/// An open document. Page sizes are in points, as displayed (after page rotation).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocInfo {
    pub id: DocId,
    pub name: String,
    pub pages: Vec<(f32, f32)>,
    /// Bumped by every change, so page images cached under an older rev are stale.
    pub rev: u32,
    /// The file was password protected (or carries other encryption) when opened.
    pub encrypted_input: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdfError {
    TooLarge,
    TooManyPages,
    Password,
    NotPdf,
    Damaged(String),
    NotFound,
    Io(String),
    /// Deleting would leave the document without pages.
    LastPage,
    /// A picture that isn't a PNG, JPEG or WebP file (or an upload over 20 MB).
    BadImage,
    /// A command with values Brisk can't use (empty text, a bad color, an empty password...).
    BadCommand,
}

impl PdfError {
    /// Plain text for the page.
    pub fn message(&self) -> &'static str {
        match self {
            PdfError::TooLarge => "This PDF is larger than 500 MB, more than Brisk can open.",
            PdfError::TooManyPages => "This PDF has more than 2,000 pages, more than Brisk can open.",
            PdfError::Password => "This PDF is locked. Type its password to open it.",
            PdfError::NotPdf => "This file isn't a PDF.",
            PdfError::Damaged(_) => "This PDF is damaged, so Brisk can't open it.",
            PdfError::NotFound => "That page or document isn't open any more.",
            PdfError::Io(_) => "Brisk couldn't read or save that file.",
            PdfError::LastPage => "A PDF needs at least one page, so Brisk can't delete them all.",
            PdfError::BadImage => "Use a PNG, JPEG or WebP picture of up to 20 MB.",
            PdfError::BadCommand => "Brisk couldn't make that change. Check what you typed and try again.",
        }
    }
}

impl std::fmt::Display for PdfError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PdfError::Damaged(detail) | PdfError::Io(detail) => write!(f, "{} ({detail})", self.message()),
            _ => f.write_str(self.message()),
        }
    }
}

impl std::error::Error for PdfError {}

/// The engine handle. Cheap to share behind an `Arc`; dropping it stops the worker and
/// closes every document.
pub struct PdfEngine {
    jobs: mpsc::Sender<worker::Job>,
}

impl PdfEngine {
    /// Loads PDFium from `dll_path` (once per process; later engines share it) and starts
    /// the worker thread.
    pub fn start(dll_path: &Path) -> Result<PdfEngine, PdfError> {
        let pdfium = worker::pdfium(dll_path)?;
        let (jobs, inbox) = mpsc::channel::<worker::Job>();
        std::thread::Builder::new()
            .name("brisk-pdf".into())
            .spawn(move || worker::run(pdfium, inbox))
            .map_err(|e| PdfError::Io(e.to_string()))?;
        Ok(PdfEngine { jobs })
    }

    fn call<T: Send + 'static>(
        &self,
        job: impl FnOnce(&mut worker::Worker) -> Result<T, PdfError> + Send + 'static,
    ) -> Result<T, PdfError> {
        let (reply, answer) = mpsc::sync_channel(1);
        self.jobs
            .send(Box::new(move |w: &mut worker::Worker| {
                let _ = reply.send(job(w));
            }))
            .map_err(|_| PdfError::Io("the PDF worker has stopped".into()))?;
        // A job that panicked drops `reply` without answering.
        answer.recv().unwrap_or_else(|_| Err(PdfError::Damaged("the PDF engine failed on this file".into())))
    }

    /// Opens a file. Over 500 MB is refused before reading; over 2,000 pages after opening.
    pub fn open(&self, path: &Path, password: Option<&str>) -> Result<DocInfo, PdfError> {
        let size = std::fs::metadata(path).map_err(|e| PdfError::Io(e.to_string()))?.len();
        if size > MAX_FILE_BYTES {
            return Err(PdfError::TooLarge);
        }
        let bytes = std::fs::read(path).map_err(|e| PdfError::Io(e.to_string()))?;
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.open_bytes(&name, bytes, password)
    }

    pub fn open_bytes(&self, name: &str, bytes: Vec<u8>, password: Option<&str>) -> Result<DocInfo, PdfError> {
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(PdfError::TooLarge);
        }
        let name = name.to_string();
        let password = password.map(str::to_string);
        self.call(move |w| w.open(name, bytes, password))
    }

    pub fn info(&self, id: DocId) -> Result<DocInfo, PdfError> {
        self.call(move |w| w.info(id))
    }

    /// Closes a document; closing one that isn't open does nothing.
    pub fn close(&self, id: DocId) {
        let _ = self.call(move |w| {
            w.docs.remove(&id);
            Ok(())
        });
    }

    /// Renders one page as a PNG `width_px` wide (smaller only for absurdly tall pages).
    pub fn render(&self, id: DocId, page_index: u32, width_px: u32) -> Result<Vec<u8>, PdfError> {
        self.call(move |w| w.render_png(id, page_index, width_px))
    }

    pub fn apply(&self, id: DocId, cmd: PdfCommand) -> Result<DocInfo, PdfError> {
        self.call(move |w| w.apply(id, cmd))
    }

    /// Goes back one step; with nothing to undo the document is returned unchanged.
    pub fn undo(&self, id: DocId) -> Result<DocInfo, PdfError> {
        self.call(move |w| w.undo(id))
    }

    /// Writes `<path>.part`, then renames it over `path`.
    pub fn save(&self, id: DocId, path: &Path) -> Result<(), PdfError> {
        let path = path.to_path_buf();
        self.call(move |w| w.save(id, &path))
    }

    /// A new document made of those pages, in the order given.
    pub fn extract(&self, id: DocId, pages: &[u32]) -> Result<DocInfo, PdfError> {
        let pages = pages.to_vec();
        self.call(move |w| w.extract(id, &pages))
    }

    /// A new document with one A4 page per picture.
    pub fn images_to_pdf(&self, images: &[PathBuf]) -> Result<DocId, PdfError> {
        let images = images.to_vec();
        self.call(move |w| w.images_to_pdf(&images))
    }

    /// Stores a picture for AddImage or Sign; PNG, JPEG or WebP, at most 20 MB.
    pub fn upload(&self, id: DocId, bytes: Vec<u8>) -> Result<u32, PdfError> {
        self.call(move |w| w.upload(id, bytes))
    }

    /// The document's form fields (text, checkbox and choice), in form order.
    pub fn fields(&self, id: DocId) -> Result<Vec<FormField>, PdfError> {
        self.call(move |w| w.fields(id))
    }

    /// The text PDFium extracts from one page.
    pub fn page_text(&self, id: DocId, page_index: u32) -> Result<String, PdfError> {
        self.call(move |w| w.page_text(id, page_index))
    }

    /// Writes a copy locked with `password` (AES-256), through `<path>.part`.
    pub fn protect(&self, id: DocId, password: &str, path: &Path) -> Result<(), PdfError> {
        let password = password.to_string();
        let path = path.to_path_buf();
        self.call(move |w| w.protect(id, &password, &path))
    }

    /// Writes a smaller copy (pictures above 150 dpi re-encoded as JPEG, streams compressed),
    /// or the document unchanged if that isn't smaller. Returns the sizes before and after.
    pub fn compress(&self, id: DocId, path: &Path) -> Result<(u64, u64), PdfError> {
        let path = path.to_path_buf();
        self.call(move |w| w.compress(id, &path))
    }

    /// Writes `page-001.png`, `page-002.png`, ... into `dir`, never overwriting a file.
    pub fn pdf_to_images(&self, id: DocId, dir: &Path, dpi: u32) -> Result<Vec<PathBuf>, PdfError> {
        let dir = dir.to_path_buf();
        self.call(move |w| w.pdf_to_images(id, &dir, dpi))
    }
}
