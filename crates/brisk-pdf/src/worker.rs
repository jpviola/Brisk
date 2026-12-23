//! The worker thread: owns PDFium's documents and runs one job at a time.

use std::collections::{HashMap, VecDeque};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, OnceLock};

use pdfium_render::prelude::*;

use crate::{DocId, DocInfo, PdfError, MAX_PAGES};

pub(crate) type Job = Box<dyn FnOnce(&mut Worker) + Send>;

/// The process-wide PDFium. pdfium-render binds the library once per process, so every
/// engine shares one instance, leaked so documents can borrow it for `'static`.
struct SharedPdfium(&'static Pdfium);
// SAFETY: built with pdfium-render's `thread_safe` feature, every call into the library takes
// one global lock; `Pdfium` is only `!Send`/`!Sync` because of the raw font-provider pointer,
// which stays unset here. Each document is used only on the worker thread that opened it.
unsafe impl Send for SharedPdfium {}
unsafe impl Sync for SharedPdfium {}

static PDFIUM: OnceLock<Result<SharedPdfium, String>> = OnceLock::new();

pub(crate) fn pdfium(dll_path: &Path) -> Result<&'static Pdfium, PdfError> {
    let shared = PDFIUM.get_or_init(|| {
        Pdfium::bind_to_library(dll_path)
            .map(|bindings| SharedPdfium(Box::leak(Box::new(Pdfium::new(bindings)))))
            .map_err(|e| format!("PDFium could not be loaded from {}: {e:?}", dll_path.display()))
    });
    match shared {
        Ok(shared) => Ok(shared.0),
        Err(e) => Err(PdfError::Io(e.clone())),
    }
}

pub(crate) fn run(pdfium: &'static Pdfium, inbox: mpsc::Receiver<Job>) {
    let mut worker = Worker { pdfium, docs: HashMap::new(), next_id: 1 };
    for job in inbox {
        // A panic in one job answers that caller with an error and keeps the worker alive.
        let _ = catch_unwind(AssertUnwindSafe(|| job(&mut worker)));
    }
}

pub(crate) struct Doc {
    pub name: String,
    pub doc: PdfDocument<'static>,
    pub password: Option<String>,
    pub rev: u32,
    pub encrypted_input: bool,
    /// Set when the file was encrypted at opening: every output is locked again with it.
    pub relock: Option<crate::secure::Relock>,
    /// Saved bytes from before each command, newest last.
    pub undo: VecDeque<Vec<u8>>,
    /// Pictures uploaded for AddImage and Sign, by id (they outlive undo).
    pub uploads: HashMap<u32, Vec<u8>>,
    pub next_upload: u32,
    /// Fonts already embedded in `doc`, by file, so repeated text reuses them.
    pub fonts: HashMap<PathBuf, PdfFontToken>,
}

impl Doc {
    /// Swaps in a new PDFium document (after undo or a rebuild); its fonts start over.
    pub fn replace(&mut self, doc: PdfDocument<'static>) {
        self.doc = doc;
        self.fonts.clear();
    }

    /// The document as bytes, as PDFium saves it.
    pub fn bytes(&self) -> Result<Vec<u8>, PdfError> {
        self.doc.save_to_bytes().map_err(damaged)
    }

    /// The bytes to write for the user: a file that was encrypted at opening is written
    /// locked again, with the same open password and permissions, after any edit. PDFium's
    /// save can drop the encryption while the open document still reports it, so the bytes
    /// are always locked afresh rather than trusted (Brisk never removes a password).
    pub fn output_bytes(&self) -> Result<Vec<u8>, PdfError> {
        let bytes = self.bytes()?;
        match &self.relock {
            Some(r) => crate::secure::relock_bytes(&bytes, r),
            None => Ok(bytes),
        }
    }
}

pub(crate) struct Worker {
    pub pdfium: &'static Pdfium,
    pub docs: HashMap<DocId, Doc>,
    next_id: DocId,
}

/// An error from PDFium while working on an open document.
pub(crate) fn damaged(e: PdfiumError) -> PdfError {
    PdfError::Damaged(format!("{e:?}"))
}

fn open_error(e: PdfiumError) -> PdfError {
    match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => PdfError::Password,
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::FileError) => {
            PdfError::Io("PDFium could not read the file".into())
        }
        PdfiumError::IoError(e) => PdfError::Io(e.to_string()),
        other => damaged(other),
    }
}

/// PDFium accepts a header anywhere in the first 1 KB.
fn looks_like_pdf(bytes: &[u8]) -> bool {
    bytes[..bytes.len().min(1024)].windows(5).any(|w| w == b"%PDF-")
}

pub(crate) fn rotation_turns(rotation: PdfPageRenderRotation) -> i32 {
    match rotation {
        PdfPageRenderRotation::None => 0,
        PdfPageRenderRotation::Degrees90 => 1,
        PdfPageRenderRotation::Degrees180 => 2,
        PdfPageRenderRotation::Degrees270 => 3,
    }
}

pub(crate) fn turns_rotation(turns: i32) -> PdfPageRenderRotation {
    match turns.rem_euclid(4) {
        0 => PdfPageRenderRotation::None,
        1 => PdfPageRenderRotation::Degrees90,
        2 => PdfPageRenderRotation::Degrees180,
        _ => PdfPageRenderRotation::Degrees270,
    }
}

/// Render size for a page `width_pt` × `height_pt` at `width_px`, scaled down so no image
/// is larger than 64 million pixels (an absurd page shape can't exhaust memory).
pub(crate) fn render_size(width_pt: f32, height_pt: f32, width_px: u32) -> (i32, i32) {
    const MAX_PIXELS: f64 = 64_000_000.0;
    let width = f64::from(width_px.max(1));
    let height = (width * f64::from(height_pt) / f64::from(width_pt.max(1.0))).max(1.0);
    let scale = (MAX_PIXELS / (width * height)).sqrt().min(1.0);
    (((width * scale).floor() as i32).max(1), ((height * scale).floor() as i32).max(1))
}

impl Worker {
    pub fn doc(&self, id: DocId) -> Result<&Doc, PdfError> {
        self.docs.get(&id).ok_or(PdfError::NotFound)
    }

    pub fn doc_mut(&mut self, id: DocId) -> Result<&mut Doc, PdfError> {
        self.docs.get_mut(&id).ok_or(PdfError::NotFound)
    }

    pub fn load(&self, bytes: Vec<u8>, password: Option<&str>) -> Result<PdfDocument<'static>, PdfError> {
        if !looks_like_pdf(&bytes) {
            return Err(PdfError::NotPdf);
        }
        self.pdfium.load_pdf_from_byte_vec(bytes, password).map_err(open_error)
    }

    /// Registers a document after checking its page count.
    pub fn insert(
        &mut self,
        name: String,
        doc: PdfDocument<'static>,
        password: Option<String>,
        inherited: Option<crate::secure::Relock>,
    ) -> Result<DocInfo, PdfError> {
        let pages = doc.pages().len() as usize;
        if pages == 0 {
            return Err(PdfError::Damaged("the PDF has no pages".into()));
        }
        if pages > MAX_PAGES {
            return Err(PdfError::TooManyPages);
        }
        let encrypted_input = !matches!(
            doc.permissions().security_handler_revision(),
            Ok(PdfSecurityHandlerRevision::Unprotected)
        );
        let relock = crate::secure::Relock::of(&doc, password.as_deref()).or(inherited);
        let id = self.next_id;
        self.next_id += 1;
        self.docs.insert(
            id,
            Doc {
                name,
                doc,
                password,
                rev: 0,
                encrypted_input: encrypted_input || relock.is_some(),
                relock,
                undo: VecDeque::new(),
                uploads: HashMap::new(),
                next_upload: 1,
                fonts: HashMap::new(),
            },
        );
        self.info(id)
    }

    pub fn open(&mut self, name: String, bytes: Vec<u8>, password: Option<String>) -> Result<DocInfo, PdfError> {
        let doc = self.load(bytes, password.as_deref())?;
        self.insert(name, doc, password, None)
    }

    pub fn info(&self, id: DocId) -> Result<DocInfo, PdfError> {
        let d = self.doc(id)?;
        let pages = d.doc.pages();
        let mut sizes = Vec::with_capacity(pages.len() as usize);
        for i in 0..pages.len() {
            let rect = pages.page_size(i).map_err(damaged)?;
            sizes.push((rect.width().value, rect.height().value));
        }
        Ok(DocInfo { id, name: d.name.clone(), pages: sizes, rev: d.rev, encrypted_input: d.encrypted_input })
    }

    pub fn page_image(&self, id: DocId, page_index: u32, width_px: u32) -> Result<image::DynamicImage, PdfError> {
        let d = self.doc(id)?;
        let pages = d.doc.pages();
        if page_index >= pages.len() as u32 {
            return Err(PdfError::NotFound);
        }
        let page = pages.get(page_index as PdfPageIndex).map_err(damaged)?;
        let (width, height) = render_size(page.width().value, page.height().value, width_px);
        let config = PdfRenderConfig::new().set_target_size(width, height);
        let bitmap = page.render_with_config(&config).map_err(damaged)?;
        // Bound to a local so the bitmap's borrow of `page` ends before `page` drops.
        #[allow(clippy::let_and_return)]
        let image = bitmap.as_image().map_err(damaged);
        image
    }

    pub fn render_png(&self, id: DocId, page_index: u32, width_px: u32) -> Result<Vec<u8>, PdfError> {
        let image = self.page_image(id, page_index, width_px)?;
        let mut png = Vec::new();
        image
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .map_err(|e| PdfError::Damaged(e.to_string()))?;
        Ok(png)
    }

    pub fn save(&self, id: DocId, path: &Path) -> Result<(), PdfError> {
        let bytes = self.doc(id)?.output_bytes()?;
        write_atomic(path, &bytes)
    }
}

/// Writes `<path>.part`, then renames it over `path`; a failure leaves `path` untouched.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), PdfError> {
    let mut part_name = path.file_name().ok_or_else(|| PdfError::Io("no file name".into()))?.to_os_string();
    part_name.push(".part");
    let part = path.with_file_name(part_name);
    let written = (|| {
        let mut file = std::fs::File::create(&part)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&part, path)
    })();
    written.map_err(|e| {
        if part.is_file() {
            let _ = std::fs::remove_file(&part);
        }
        PdfError::Io(e.to_string())
    })
}
