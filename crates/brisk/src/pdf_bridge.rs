//! The PDF page's link to the PDF engine (Task 13): engine calls on a worker thread, the
//! Windows open and save dialogs, files written to Downloads, the page-render and upload API,
//! and Edit PDF (a PDF shown in a tab is downloaded to `tmp/` and opened in a new PDF tab).
//!
//! Each PDF page owns the documents it opened; messages naming another page's document are
//! ignored. A page reload (`PdfReady`) or closing its tab closes its documents.

use crate::api::{register, ApiBackend};
use crate::bridge_browser::send_to_ui;
use brisk_core::files::{safe_file_name, unique_path};
use brisk_core::pages::{ApiRoute, Page};
use brisk_core::protocol::{RustMessage, UiMessage};
use brisk_core::tabs::TabId;
use crate::l10n_runtime::{t, t_name};
use brisk_core::l10n::Arg;
use brisk_pdf::{split_ranges, DocId, PdfCommand, PdfEngine, PdfError, RangeError, MAX_FILE_BYTES};
use cef::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

/// A call running longer than this shows the page's busy note.
const BUSY_AFTER_MS: i64 = 300;
/// PDF to images: pictures at this resolution.
const IMAGE_DPI: u32 = 150;
/// Debug builds fall back to the PDFium that scripts/dev-env.ps1 fetched.
#[cfg(windows)]
const DEBUG_DLL: &str = "C:/brisk-build/pdfium/bin/pdfium.dll";
/// PDFium's library file beside the browser.
#[cfg(windows)]
const LIB_NAME: &str = "pdfium.dll";
#[cfg(not(windows))]
const LIB_NAME: &str = "libpdfium.so";

/// The development PDFium: on Linux the one scripts/linux/dev-env.sh points at.
#[cfg(windows)]
fn debug_lib() -> PathBuf {
    PathBuf::from(DEBUG_DLL)
}
#[cfg(not(windows))]
fn debug_lib() -> PathBuf {
    std::env::var_os("PDFIUM_DYNAMIC_LIB_PATH").map_or_else(|| PathBuf::from(LIB_NAME), PathBuf::from)
}

/// The Open dialogs' file-type lines, named in the interface language.
fn pdf_filter() -> String {
    format!("{}|.pdf", t("rust-pdf-filter-pdf", &[]))
}
fn picture_filter() -> String {
    format!("{}|.png;.jpg;.jpeg;.webp", t("rust-pdf-filter-pictures", &[]))
}

/// The page's words for an engine error.
fn error_text(e: &PdfError) -> String {
    let id = match e {
        PdfError::TooLarge => "rust-pdf-too-large",
        PdfError::TooManyPages => "rust-pdf-too-many-pages",
        PdfError::Password => "rust-pdf-locked",
        PdfError::NotPdf => "rust-pdf-not-pdf",
        PdfError::Damaged(_) => "rust-pdf-damaged",
        PdfError::NotFound => "rust-pdf-not-open",
        PdfError::Io(_) => "rust-pdf-io",
        PdfError::LastPage => "rust-pdf-last-page",
        PdfError::BadImage => "rust-pdf-bad-image",
        PdfError::BadCommand => "rust-pdf-bad-command",
    };
    t(id, &[])
}

/// The page's words for typed page ranges that were refused.
fn range_error_text(e: &RangeError) -> String {
    match e {
        RangeError::NotARange { part } => t("rust-pdf-range-not-a-range", &[("part", Arg::Str(part))]),
        RangeError::ZeroPage => t("rust-pdf-range-zero", &[]),
        RangeError::NoSuchPage { count, page } => {
            t("rust-pdf-range-no-such-page", &[("count", Arg::Num(f64::from(*count))), ("page", Arg::Num(f64::from(*page)))])
        }
        RangeError::Backwards { part } => t("rust-pdf-range-backwards", &[("part", Arg::Str(part))]),
        RangeError::Empty => t("rust-pdf-range-empty", &[]),
    }
}

// ---- File names (pure, tested) ----

/// The document's name without `.pdf`, safe for a Windows file name.
fn stem(name: &str) -> String {
    // The part after any folder (not `Path::file_name`, which reads "a:" as a drive).
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default().to_string();
    let base = match base.len().checked_sub(4) {
        Some(cut) if base.is_char_boundary(cut) && base[cut..].eq_ignore_ascii_case(".pdf") => base[..cut].to_string(),
        _ => base,
    };
    if base.trim().is_empty() {
        return t_name("rust-pdf-name-document", &[]);
    }
    safe_file_name(base.trim())
}

/// `<name> (edited).pdf`, `<name> (protected).pdf` and so on.
fn output_name(doc_name: &str, what: &str) -> String {
    format!("{} ({what}).pdf", stem(doc_name))
}

/// "page 5" or "pages 1-3" for one group of 0-based pages from `split_ranges`.
fn range_label(pages: &[u32]) -> String {
    match pages {
        [one] => t_name("rust-pdf-name-page", &[("page", Arg::Num(f64::from(one + 1)))]),
        [first, .., last] => t_name("rust-pdf-name-pages", &[("first", Arg::Num(f64::from(first + 1))), ("last", Arg::Num(f64::from(last + 1)))]),
        [] => t_name("rust-pdf-name-no-pages", &[]),
    }
}

/// A Save as path always ends in `.pdf`. When the extension is added here, the dialog never
/// asked about replacing that name, so an existing file keeps it and the save gets " (2)".
fn with_pdf_extension(path: PathBuf) -> PathBuf {
    let has = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
    if has {
        return path;
    }
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".pdf");
    match path.parent() {
        Some(dir) => unique_path(dir, &name.to_string_lossy()),
        None => PathBuf::from(name),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

// ---- The engine ----

static ENGINE: OnceLock<Result<Arc<PdfEngine>, String>> = OnceLock::new();

/// pdfium.dll (libpdfium.so on Linux) next to brisk.exe; debug builds fall back to the
/// development copy.
fn dll_path() -> PathBuf {
    let beside = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join(LIB_NAME)));
    match beside {
        Some(path) if path.exists() => path,
        _ if cfg!(debug_assertions) => debug_lib(),
        Some(path) => path,
        None => PathBuf::from(LIB_NAME),
    }
}

/// Starts the engine on first use (the first PDF page, not at startup). The error is the
/// id of the message to show.
fn engine() -> Result<Arc<PdfEngine>, String> {
    ENGINE
        .get_or_init(|| {
            let path = dll_path();
            PdfEngine::start(&path).map(Arc::new).map_err(|e| {
                crate::log(&format!("pdf: can't start the engine from {}: {e}", path.display()));
                "rust-pdf-missing-part".to_string()
            })
        })
        .clone()
}

/// The render and upload routes of `brisk://pdf/api/...`.
struct PdfBackend;

fn status(e: PdfError) -> u16 {
    match e {
        PdfError::NotFound => 404,
        PdfError::BadImage => 415,
        PdfError::TooLarge => 413,
        _ => 500,
    }
}

impl ApiBackend for PdfBackend {
    fn get(&self, route: &ApiRoute) -> Result<(Vec<u8>, &'static str), u16> {
        match *route {
            ApiRoute::PdfRender { doc, page, width, .. } => {
                let engine = engine().map_err(|_| 500u16)?;
                engine.render(doc, page, width).map(|png| (png, "image/png")).map_err(status)
            }
            _ => Err(404),
        }
    }

    fn post(&self, route: &ApiRoute, body: Vec<u8>) -> Result<Vec<u8>, u16> {
        match *route {
            ApiRoute::PdfUpload { doc, .. } => {
                let engine = engine().map_err(|_| 500u16)?;
                let id = engine.upload(doc, body).map_err(status)?;
                Ok(serde_json::json!({ "id": id }).to_string().into_bytes())
            }
            _ => Err(404),
        }
    }
}

/// At startup: the API routes (the engine itself starts later) and an empty `tmp/`.
pub fn start() {
    register(Page::Pdf, Arc::new(PdfBackend));
    let tmp = tmp_dir();
    if tmp.exists() {
        if let Err(e) = std::fs::remove_dir_all(&tmp) {
            crate::log(&format!("pdf: can't empty {}: {e}", tmp.display()));
        }
    }
}

fn tmp_dir() -> PathBuf {
    crate::data_dir().join("tmp")
}

// ---- Running engine calls off the UI thread ----

type Job = Box<dyn FnOnce() + Send>;

/// One thread runs the bridge's engine calls in order, so a page's changes apply in the
/// order it sent them.
fn jobs() -> &'static mpsc::Sender<Job> {
    static JOBS: OnceLock<mpsc::Sender<Job>> = OnceLock::new();
    JOBS.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<Job>();
        let spawned = std::thread::Builder::new().name("brisk-pdf-bridge".into()).spawn(move || {
            for job in rx {
                job();
            }
        });
        if let Err(e) = spawned {
            crate::log(&format!("pdf: no bridge thread: {e}"));
        }
        tx
    })
}

/// What a call gives back to the UI thread.
#[derive(Default)]
struct Outcome {
    messages: Vec<RustMessage>,
    /// A document the page now shows (its id and name); any other it had is closed.
    opened: Option<(DocId, String)>,
    /// A file waiting for its password.
    waiting: Option<Waiting>,
}

impl Outcome {
    fn message(msg: RustMessage) -> Outcome {
        Outcome { messages: vec![msg], ..Default::default() }
    }
    fn error(message: impl Into<String>) -> Outcome {
        Outcome::message(RustMessage::PdfError { message: message.into() })
    }
    fn failed(e: &PdfError) -> Outcome {
        Outcome::error(error_text(e))
    }
}

/// A file to open; `temp` files (from Edit PDF) are deleted once read or given up.
#[derive(Debug, Clone)]
struct Waiting {
    path: PathBuf,
    name: String,
    temp: bool,
}

impl Waiting {
    fn discard(&self) {
        if self.temp {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// What the UI thread knows about one PDF page (by browser id).
#[derive(Default)]
struct PageState {
    docs: HashMap<DocId, String>,
    waiting: Option<Waiting>,
}

thread_local! {
    static PAGES: RefCell<HashMap<i32, PageState>> = RefCell::new(HashMap::new());
    /// Running calls: whether each has shown the busy note.
    static BUSY: RefCell<HashMap<u64, bool>> = RefCell::new(HashMap::new());
    static NEXT_CALL: Cell<u64> = const { Cell::new(1) };
    /// URLs asked for by Edit PDF, until their download starts.
    static EDITS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Edit PDF downloads in progress: download id → (temp file, original name).
    static DOWNLOADS: RefCell<HashMap<u32, (PathBuf, String)>> = RefCell::new(HashMap::new());
    /// Files waiting for a new PDF tab's `PdfReady`.
    static HANDOFF: RefCell<HashMap<TabId, (PathBuf, String)>> = RefCell::new(HashMap::new());
}

use crate::ui_task::post_ui;

/// The PDF page's browser, while its tab is open.
fn page_browser(browser: i32) -> Option<Browser> {
    let w = crate::window::current()?;
    w.content_browser(w.tab_for_browser(browser)?)
}

/// Runs `work` on the bridge thread, then hands its outcome to page `browser` on the UI
/// thread. UI thread only.
fn run(browser: i32, label: &'static str, work: impl FnOnce(&PdfEngine) -> Outcome + Send + 'static) {
    let call = NEXT_CALL.with(|n| {
        let call = n.get();
        n.set(call + 1);
        call
    });
    BUSY.with(|b| b.borrow_mut().insert(call, false));
    post_ui(BUSY_AFTER_MS, move || show_busy(call, browser, label));
    let job: Job = Box::new(move || {
        let outcome = match engine() {
            Ok(engine) => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&engine)))
                .unwrap_or_else(|_| Outcome::error(t("rust-pdf-went-wrong", &[]))),
            Err(id) => Outcome::error(t(&id, &[])),
        };
        post_ui(0, move || finish(call, browser, outcome));
    });
    if jobs().send(job).is_err() {
        crate::log("pdf: the bridge thread has stopped");
    }
}

/// Engine work with no reply (closing documents).
fn run_quiet(work: impl FnOnce(&PdfEngine) + Send + 'static) {
    let _ = jobs().send(Box::new(move || {
        if let Ok(engine) = engine() {
            work(&engine);
        }
    }));
}

fn close_docs(docs: Vec<DocId>) {
    if !docs.is_empty() {
        run_quiet(move |e| docs.into_iter().for_each(|d| e.close(d)));
    }
}

fn show_busy(call: u64, browser: i32, label: &'static str) {
    let running = BUSY.with(|b| b.borrow_mut().get_mut(&call).map(|shown| std::mem::replace(shown, true)).is_some());
    if running {
        if let Some(page) = page_browser(browser) {
            send_to_ui(&page, &RustMessage::PdfBusy { label: Some(t(label, &[])) });
        }
    }
}

fn finish(call: u64, browser: i32, outcome: Outcome) {
    let shown = BUSY.with(|b| b.borrow_mut().remove(&call)).unwrap_or(false);
    let Some(page) = page_browser(browser) else {
        // The tab closed meanwhile: nothing will show what was opened.
        if let Some((doc, _)) = outcome.opened {
            close_docs(vec![doc]);
        }
        if let Some(w) = outcome.waiting {
            w.discard();
        }
        return;
    };
    PAGES.with(|pages| {
        let mut pages = pages.borrow_mut();
        let state = pages.entry(browser).or_default();
        if let Some((doc, name)) = outcome.opened {
            let old: Vec<DocId> = state.docs.drain().map(|(d, _)| d).filter(|d| *d != doc).collect();
            close_docs(old);
            state.docs.insert(doc, name);
        }
        if let Some(w) = outcome.waiting {
            if let Some(old) = state.waiting.replace(w) {
                old.discard();
            }
        }
    });
    if shown {
        send_to_ui(&page, &RustMessage::PdfBusy { label: None });
    }
    for msg in &outcome.messages {
        send_to_ui(&page, msg);
    }
}

// ---- Windows file dialogs ----

type Picked = Arc<Mutex<Option<Box<dyn FnOnce(Vec<PathBuf>) + Send>>>>;

wrap_run_file_dialog_callback! {
    struct DialogDone {
        then: Picked,
    }
    impl RunFileDialogCallback {
        fn on_file_dialog_dismissed(&self, file_paths: Option<&mut CefStringList>) {
            let paths: Vec<PathBuf> = file_paths.map(|list| list.clone().into_iter().map(PathBuf::from).collect()).unwrap_or_default();
            let then = self.then.lock().unwrap_or_else(|e| e.into_inner()).take();
            // Cancelled: nothing happens.
            if let (Some(then), false) = (then, paths.is_empty()) {
                then(paths);
            }
        }
    }
}

fn dialog(
    from: &Browser,
    mode: FileDialogMode,
    title: &str,
    default: Option<&Path>,
    filter: &str,
    then: impl FnOnce(Vec<PathBuf>) + Send + 'static,
) {
    let Some(host) = from.host() else { return };
    let mut filters = CefStringList::new();
    filters.append(filter);
    let default = default.map(|p| CefString::from(p.to_string_lossy().as_ref()));
    let mut done = DialogDone::new(Arc::new(Mutex::new(Some(Box::new(then)))));
    host.run_file_dialog(mode, Some(&CefString::from(title)), default.as_ref(), Some(&mut filters), Some(&mut done));
}

// ---- Page messages ----

/// The document a message acts on, if any.
fn doc_of(msg: &UiMessage) -> Option<DocId> {
    match msg {
        UiMessage::PdfMerge { doc } => *doc,
        UiMessage::PdfApply { doc, .. }
        | UiMessage::PdfUndo { doc }
        | UiMessage::PdfFields { doc }
        | UiMessage::PdfSave { doc, .. }
        | UiMessage::PdfSplit { doc, .. }
        | UiMessage::PdfToImages { doc }
        | UiMessage::PdfProtect { doc, .. }
        | UiMessage::PdfCompress { doc }
        | UiMessage::PdfClose { doc } => Some(*doc),
        _ => None,
    }
}

fn doc_name(browser: i32, doc: DocId) -> Option<String> {
    PAGES.with(|p| p.borrow().get(&browser).and_then(|s| s.docs.get(&doc).cloned()))
}

/// Handles a message from a PDF page (the page rules already allowed it). UI thread.
pub fn handle(from: &Browser, msg: UiMessage) {
    let browser = from.identifier();
    let name = match doc_of(&msg) {
        Some(doc) => match doc_name(browser, doc) {
            Some(name) => name,
            None => {
                crate::log(&format!("pdf: page {browser} named document {doc}, which isn't its own"));
                return;
            }
        },
        None => String::new(),
    };
    match msg {
        UiMessage::PdfReady => {
            // A reload: what the page had open is gone from its view.
            page_gone(browser);
            let tab = crate::window::current().and_then(|w| w.tab_for_browser(browser));
            if let Some((path, name)) = tab.and_then(|t| HANDOFF.with(|h| h.borrow_mut().remove(&t))) {
                open_file(browser, Waiting { path, name, temp: true }, None);
            }
        }
        UiMessage::PdfOpen => dialog(from, FileDialogMode::OPEN, &t("rust-pdf-dialog-open", &[]), None, &pdf_filter(), move |paths| {
            let path = paths[0].clone();
            open_file(browser, Waiting { name: file_name(&path), path, temp: false }, None);
        }),
        UiMessage::PdfMerge { doc } => {
            let title = t(if doc.is_some() { "rust-pdf-dialog-add" } else { "rust-pdf-dialog-merge" }, &[]);
            dialog(from, FileDialogMode::OPEN_MULTIPLE, &title, None, &pdf_filter(), move |paths| merge(browser, doc, paths));
        }
        UiMessage::PdfOpenImages => {
            dialog(from, FileDialogMode::OPEN_MULTIPLE, &t("rust-pdf-dialog-pictures", &[]), None, &picture_filter(), move |paths| {
                run(browser, "rust-pdf-busy-making-pdf", move |e| match e.images_to_pdf(&paths).and_then(|id| e.info(id)) {
                    Ok(info) => Outcome {
                        opened: Some((info.id, info.name.clone())),
                        messages: vec![RustMessage::PdfOpened { info }],
                        ..Default::default()
                    },
                    Err(err) => Outcome::failed(&err),
                });
            });
        }
        UiMessage::PdfPassword { password } => {
            let waiting = PAGES.with(|p| p.borrow_mut().get_mut(&browser).and_then(|s| s.waiting.take()));
            match (waiting, password) {
                (Some(w), Some(password)) => open_file(browser, w, Some(password)),
                (Some(w), None) => w.discard(),
                (None, _) => {}
            }
        }
        UiMessage::PdfApply { doc, cmd } => {
            let label = if matches!(cmd, PdfCommand::Merge { .. }) { "rust-pdf-busy-merging" } else { "rust-pdf-busy-working" };
            run(browser, label, move |e| changed(e.apply(doc, cmd)));
        }
        UiMessage::PdfUndo { doc } => run(browser, "rust-pdf-busy-undoing", move |e| changed(e.undo(doc))),
        UiMessage::PdfFields { doc } => run(browser, "rust-pdf-busy-reading-form", move |e| match e.fields(doc) {
            Ok(fields) => Outcome::message(RustMessage::PdfFieldsList { doc, fields }),
            Err(err) => Outcome::failed(&err),
        }),
        UiMessage::PdfSave { doc, save_as: false } => {
            let file = output_name(&name, &t_name("rust-pdf-name-edited", &[]));
            run(browser, "rust-pdf-busy-saving", move |e| attempt(|| {
                let path = downloads_path(&file)?;
                e.save(doc, &path).map_err(|err| Outcome::failed(&err))?;
                Ok(Outcome::message(RustMessage::PdfSaved { file_names: vec![file_name(&path)] }))
            }));
        }
        UiMessage::PdfSave { doc, save_as: true } => {
            let default = dirs::download_dir().map(|d| d.join(output_name(&name, &t_name("rust-pdf-name-edited", &[]))));
            dialog(from, FileDialogMode::SAVE, &t("rust-pdf-dialog-save-as", &[]), default.as_deref(), &pdf_filter(), move |paths| {
                let path = with_pdf_extension(paths[0].clone());
                run(browser, "rust-pdf-busy-saving", move |e| match e.save(doc, &path) {
                    Ok(()) => Outcome::message(RustMessage::PdfSaved { file_names: vec![file_name(&path)] }),
                    Err(err) => Outcome::failed(&err),
                });
            });
        }
        UiMessage::PdfSplit { doc, ranges } => run(browser, "rust-pdf-busy-splitting", move |e| split(e, doc, &name, &ranges)),
        UiMessage::PdfToImages { doc } => run(browser, "rust-pdf-busy-making-pictures", move |e| attempt(|| {
            let folder = downloads_path(&format!("{} ({})", stem(&name), t_name("rust-pdf-name-images", &[])))?;
            std::fs::create_dir(&folder).map_err(|err| Outcome::failed(&PdfError::Io(err.to_string())))?;
            e.pdf_to_images(doc, &folder, IMAGE_DPI).map_err(|err| Outcome::failed(&err))?;
            Ok(Outcome::message(RustMessage::PdfSaved { file_names: vec![file_name(&folder)] }))
        })),
        UiMessage::PdfProtect { doc, password } => {
            let file = output_name(&name, &t_name("rust-pdf-name-protected", &[]));
            run(browser, "rust-pdf-busy-protecting", move |e| attempt(|| {
                let path = downloads_path(&file)?;
                e.protect(doc, &password, &path).map_err(|err| Outcome::failed(&err))?;
                Ok(Outcome::message(RustMessage::PdfSaved { file_names: vec![file_name(&path)] }))
            }));
        }
        UiMessage::PdfCompress { doc } => {
            let file = output_name(&name, &t_name("rust-pdf-name-compressed", &[]));
            run(browser, "rust-pdf-busy-compressing", move |e| attempt(|| {
                let path = downloads_path(&file)?;
                let (before, after) = e.compress(doc, &path).map_err(|err| Outcome::failed(&err))?;
                Ok(Outcome::message(RustMessage::PdfCompressed { before, after, file_name: file_name(&path) }))
            }));
        }
        UiMessage::PdfClose { doc } => {
            PAGES.with(|p| p.borrow_mut().get_mut(&browser).map(|s| s.docs.remove(&doc)));
            close_docs(vec![doc]);
        }
        _ => {}
    }
}

/// Runs steps that stop at the first error to show.
fn attempt(steps: impl FnOnce() -> Result<Outcome, Outcome>) -> Outcome {
    steps().unwrap_or_else(|error| error)
}

/// A new free path in Downloads, or the error to show.
fn downloads_path(file: &str) -> Result<PathBuf, Outcome> {
    let dir = dirs::download_dir().ok_or_else(|| Outcome::error(t("rust-pdf-no-downloads", &[])))?;
    Ok(unique_path(&dir, file))
}

fn changed(result: Result<brisk_pdf::DocInfo, PdfError>) -> Outcome {
    match result {
        Ok(info) => Outcome::message(RustMessage::PdfChanged { info }),
        Err(e) => Outcome::failed(&e),
    }
}

/// Reads a file (refusing one over 500 MB before reading) and opens it.
fn read_and_open(e: &PdfEngine, w: &Waiting, password: Option<&str>) -> Result<brisk_pdf::DocInfo, PdfError> {
    let size = std::fs::metadata(&w.path).map_err(|err| PdfError::Io(err.to_string()))?.len();
    if size > MAX_FILE_BYTES {
        return Err(PdfError::TooLarge);
    }
    let bytes = std::fs::read(&w.path).map_err(|err| PdfError::Io(err.to_string()))?;
    e.open_bytes(&w.name, bytes, password)
}

/// Opens a file for the page, asking for a password when it needs one.
fn open_file(browser: i32, w: Waiting, password: Option<String>) {
    run(browser, "rust-pdf-busy-opening", move |e| match read_and_open(e, &w, password.as_deref()) {
        Ok(info) => {
            w.discard();
            Outcome { opened: Some((info.id, info.name.clone())), messages: vec![RustMessage::PdfOpened { info }], ..Default::default() }
        }
        Err(PdfError::Password) => Outcome {
            messages: vec![RustMessage::PdfPasswordNeeded { name: w.name.clone(), retry: password.is_some() }],
            waiting: Some(w),
            ..Default::default()
        },
        Err(err) => {
            w.discard();
            Outcome::failed(&err)
        }
    });
}

/// Appends `paths` to `into`, or makes them one new document in the order picked.
/// Protected files can't be merged: open one on its own, then add the others to it.
fn merge(browser: i32, into: Option<DocId>, paths: Vec<PathBuf>) {
    run(browser, "rust-pdf-busy-merging", move |e| {
        let mut target = into;
        let mut merged_any = false;
        let mut failure = None;
        for path in &paths {
            let w = Waiting { name: file_name(path), path: path.clone(), temp: false };
            let other = match read_and_open(e, &w, None) {
                Ok(info) => info,
                Err(PdfError::Password) => {
                    failure = Some(t("rust-pdf-merge-protected", &[("name", Arg::Str(&w.name))]));
                    break;
                }
                Err(err) => {
                    failure = Some(format!("{}: {}", w.name, error_text(&err)));
                    break;
                }
            };
            match target {
                None => target = Some(other.id),
                Some(doc) => {
                    let result = e.apply(doc, PdfCommand::Merge { other: other.id });
                    e.close(other.id);
                    match result {
                        Ok(_) => merged_any = true,
                        Err(err) => {
                            failure = Some(format!("{}: {}", w.name, error_text(&err)));
                            break;
                        }
                    }
                }
            }
        }
        let mut outcome = Outcome::default();
        match (into, target) {
            (Some(doc), _) if merged_any => {
                if let Ok(info) = e.info(doc) {
                    outcome.messages.push(RustMessage::PdfChanged { info });
                }
            }
            (None, Some(doc)) if failure.is_none() => {
                if let Ok(info) = e.info(doc) {
                    outcome.opened = Some((doc, info.name.clone()));
                    outcome.messages.push(RustMessage::PdfOpened { info });
                }
            }
            // A new merge that failed part way: drop what it built.
            (None, Some(doc)) => e.close(doc),
            _ => {}
        }
        if let Some(message) = failure {
            outcome.messages.push(RustMessage::PdfError { message });
        }
        outcome
    });
}

/// One PDF per range in Downloads. Pages of a protected file stay protected.
fn split(e: &PdfEngine, doc: DocId, name: &str, ranges: &str) -> Outcome {
    let count = match e.info(doc) {
        Ok(info) => info.pages.len() as u32,
        Err(err) => return Outcome::failed(&err),
    };
    let groups = match split_ranges(ranges, count) {
        Ok(groups) => groups,
        Err(err) => return Outcome::error(range_error_text(&err)),
    };
    let mut written = Vec::new();
    for group in groups {
        let path = match downloads_path(&output_name(name, &range_label(&group))) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let part = match e.extract(doc, &group) {
            Ok(part) => part,
            Err(err) => return Outcome::failed(&err),
        };
        let saved = e.save(part.id, &path);
        e.close(part.id);
        if let Err(err) = saved {
            return Outcome::failed(&err);
        }
        written.push(file_name(&path));
    }
    Outcome::message(RustMessage::PdfSaved { file_names: written })
}

/// The page's tab closed or the page reloaded: close its documents and forget its state.
pub fn page_gone(browser: i32) {
    let state = PAGES.with(|p| p.borrow_mut().remove(&browser));
    if let Some(state) = state {
        if let Some(w) = state.waiting {
            w.discard();
        }
        close_docs(state.docs.into_keys().collect());
    }
}

// ---- Edit PDF ----

/// Top bar's Edit PDF: downloads the PDF the tab shows (with the tab's cookies) to `tmp/`,
/// then opens it in a new PDF tab.
pub fn edit_pdf(browser: &Browser, url: &str) {
    let Some(host) = browser.host() else { return };
    EDITS.with(|e| e.borrow_mut().push(url.to_string()));
    host.start_download(Some(&CefString::from(url)));
}

/// The download handler asks whether a download is an Edit PDF one; if so, where it goes
/// (no dialog).
pub fn claim_download(id: u32, urls: &[String], suggested: &str) -> Option<PathBuf> {
    let claimed = EDITS.with(|e| {
        let mut edits = e.borrow_mut();
        let at = edits.iter().position(|u| urls.contains(u))?;
        Some(edits.remove(at))
    });
    claimed?;
    let dir = tmp_dir();
    if let Err(e) = std::fs::create_dir_all(&dir) {
        crate::log(&format!("pdf: can't create {}: {e}", dir.display()));
        return None;
    }
    static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = dir.join(format!("edit-{}-{n}.pdf", crate::controller::now_ms()));
    let name = if suggested.trim().is_empty() { format!("{}.pdf", t_name("rust-pdf-name-document", &[])) } else { suggested.to_string() };
    DOWNLOADS.with(|d| d.borrow_mut().insert(id, (path.clone(), name)));
    Some(path)
}

/// A download changed: a finished Edit PDF download opens in a new PDF tab.
pub fn download_updated(id: u32, complete: bool, canceled: bool) {
    if !complete && !canceled {
        return;
    }
    let Some((path, name)) = DOWNLOADS.with(|d| d.borrow_mut().remove(&id)) else { return };
    if canceled {
        crate::log("pdf: the Edit PDF download was cancelled");
        let _ = std::fs::remove_file(&path);
        return;
    }
    let Some(c) = crate::controller::current() else {
        let _ = std::fs::remove_file(&path);
        return;
    };
    let tab = c.open_tab(crate::controller::PDF_URL);
    HANDOFF.with(|h| h.borrow_mut().insert(tab, (path, name)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_names() {
        assert_eq!(output_name("Worksheet.pdf", "edited"), "Worksheet (edited).pdf");
        assert_eq!(output_name("Worksheet.PDF", "protected"), "Worksheet (protected).pdf");
        assert_eq!(output_name("notes", "compressed"), "notes (compressed).pdf");
        assert_eq!(output_name("a:b?.pdf", "edited"), "a-b- (edited).pdf");
        assert_eq!(output_name(".pdf", "edited"), "Document (edited).pdf");
        assert_eq!(output_name("..\\..\\evil.pdf", "edited"), "evil (edited).pdf");
        assert_eq!(stem("Pictures.pdf"), "Pictures");
        assert_eq!(stem("ñandú.pdf"), "ñandú");
    }

    #[test]
    fn range_labels() {
        assert_eq!(range_label(&[4]), "page 5");
        assert_eq!(range_label(&[0, 1, 2]), "pages 1-3");
        assert_eq!(output_name("Book.pdf", &range_label(&[0, 1, 2])), "Book (pages 1-3).pdf");
    }

    #[test]
    fn save_as_adds_pdf_extension() {
        assert_eq!(with_pdf_extension(PathBuf::from("C:/x/report")), PathBuf::from("C:/x/report.pdf"));
        assert_eq!(with_pdf_extension(PathBuf::from("C:/x/report.PDF")), PathBuf::from("C:/x/report.PDF"));
        assert_eq!(with_pdf_extension(PathBuf::from("C:/x/v1.2")), PathBuf::from("C:/x/v1.2.pdf"));
    }

    #[test]
    fn save_as_never_replaces_a_file_the_dialog_did_not_name() {
        // Typing "report" in the dialog: the dialog checked "report", not "report.pdf",
        // so an existing report.pdf is kept and the save gets " (2)".
        let dir = std::env::temp_dir().join(format!("brisk-saveas-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("report.pdf"), b"keep me").unwrap();
        assert_eq!(with_pdf_extension(dir.join("report")), dir.join("report (2).pdf"));
        // A name the dialog showed with .pdf was confirmed there, so it is used as chosen.
        assert_eq!(with_pdf_extension(dir.join("report.pdf")), dir.join("report.pdf"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn messages_name_their_document() {
        assert_eq!(doc_of(&UiMessage::PdfUndo { doc: 3 }), Some(3));
        assert_eq!(doc_of(&UiMessage::PdfMerge { doc: None }), None);
        assert_eq!(doc_of(&UiMessage::PdfMerge { doc: Some(2) }), Some(2));
        assert_eq!(doc_of(&UiMessage::PdfReady), None);
    }
}
