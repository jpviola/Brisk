//! `brisk://<page>/api/...` requests: drawings and PDF pages are too big for the bridge, so
//! the draw and PDF pages fetch them. Only a main frame showing that same page gets an
//! answer (web pages can send requests here too, since brisk:// is fetch-enabled; they get
//! 403). Backends (Tasks 10 and 11) run on one worker thread, never on CEF's IO thread: the
//! handler answers through its callback when the work is done.

use crate::scheme::response_headers;
use brisk_core::pages::{api_page, bridge_page, ApiRoute, Page};
use cef::*;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

/// Largest POST body accepted (a drawing with pasted images); bigger gets 413.
pub const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;

/// Answers one page's API routes. Errors are HTTP status codes.
pub trait ApiBackend: Send + Sync {
    /// The bytes and their MIME type.
    fn get(&self, route: &ApiRoute) -> Result<(Vec<u8>, &'static str), u16>;
    /// The reply body (JSON).
    fn post(&self, route: &ApiRoute, body: Vec<u8>) -> Result<Vec<u8>, u16>;
}

static BACKENDS: OnceLock<RwLock<HashMap<Page, Arc<dyn ApiBackend>>>> = OnceLock::new();

fn backends() -> &'static RwLock<HashMap<Page, Arc<dyn ApiBackend>>> {
    BACKENDS.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Makes `backend` answer `page`'s routes (replacing any earlier one).
pub fn register(page: Page, backend: Arc<dyn ApiBackend>) {
    backends().write().unwrap_or_else(|e| e.into_inner()).insert(page, backend);
}

fn backend_for(page: Page) -> Option<Arc<dyn ApiBackend>> {
    backends().read().unwrap_or_else(|e| e.into_inner()).get(&page).cloned()
}

/// Whether a frame showing `frame_url` may make `route`'s request: only its own page may.
pub fn frame_check(frame_url: &str, route: &ApiRoute) -> bool {
    bridge_page(frame_url) == Some(api_page(route))
}

/// One HTTP answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub mime: &'static str,
    pub body: Vec<u8>,
}

impl Reply {
    pub fn error(status: u16) -> Reply {
        Reply { status, mime: "text/plain", body: Vec::new() }
    }
}

pub fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        422 => "Unprocessable Content",
        _ => "Error",
    }
}

/// Runs `route` on `backend`: GET routes have no body, POST routes have one.
pub fn answer(backend: Option<&dyn ApiBackend>, route: &ApiRoute, body: Option<Vec<u8>>) -> Reply {
    let Some(backend) = backend else { return Reply::error(404) };
    let result = match body {
        None => backend.get(route).map(|(body, mime)| Reply { status: 200, mime, body }),
        Some(body) => backend.post(route, body).map(|body| Reply { status: 200, mime: "application/json", body }),
    };
    result.unwrap_or_else(Reply::error)
}

/// A POST body's parts, in order: `Some(bytes)` for a bytes part, `None` for anything else
/// (a file or a part CEF couldn't hand over).
pub fn join_body(parts: impl IntoIterator<Item = Option<Vec<u8>>>, excluded: bool) -> Result<Vec<u8>, u16> {
    if excluded {
        return Err(400);
    }
    let mut body = Vec::new();
    for part in parts {
        let bytes = part.ok_or(400u16)?;
        if body.len() + bytes.len() > MAX_BODY_BYTES {
            return Err(413);
        }
        body.extend_from_slice(&bytes);
    }
    Ok(body)
}

/// Reads a request's whole POST body; an empty body if it has none.
fn read_body(request: &Request) -> Result<Vec<u8>, u16> {
    let Some(post) = request.post_data() else { return Ok(Vec::new()) };
    let mut elements = Vec::with_capacity(post.element_count());
    post.elements(Some(&mut elements));
    let parts = elements.into_iter().flatten().filter_map(|e| {
        let t = e.get_type();
        if t == PostdataelementType::EMPTY {
            None
        } else if t == PostdataelementType::BYTES {
            let n = e.bytes_count();
            if n > MAX_BODY_BYTES {
                // Too big to copy; join_body turns any part over the limit into 413.
                return Some(Some(vec![0; MAX_BODY_BYTES + 1]));
            }
            let mut buf = vec![0u8; n];
            let got = e.bytes(n, buf.as_mut_ptr());
            buf.truncate(got);
            Some(Some(buf))
        } else {
            Some(None)
        }
    });
    join_body(parts, post.has_excluded_elements() == 1)
}

struct Job {
    route: ApiRoute,
    body: Option<Vec<u8>>,
    done: Box<dyn FnOnce(Reply) + Send>,
}

static JOBS: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();

/// Runs `job` on the API worker thread (started on first use), in arrival order.
fn submit(job: Job) {
    let jobs = JOBS.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        let spawned = std::thread::Builder::new().name("brisk-api".into()).spawn(move || {
            for job in rx {
                let backend = backend_for(api_page(&job.route));
                let reply = answer(backend.as_deref(), &job.route, job.body);
                (job.done)(reply);
            }
        });
        if let Err(e) = spawned {
            crate::log(&format!("api: can't start the worker: {e}"));
        }
        Mutex::new(tx)
    });
    let sent = jobs.lock().unwrap_or_else(|e| e.into_inner()).send(job);
    if let Err(std::sync::mpsc::SendError(job)) = sent {
        (job.done)(Reply::error(500));
    }
}

/// CEF's callback, moved to the worker thread. CEF callbacks are reference-counted and
/// may be continued from any thread.
struct SendCallback(Callback);
// SAFETY: see above; the worker only calls `cont`.
unsafe impl Send for SendCallback {}

#[derive(Default)]
struct State {
    reply: Option<Reply>,
    offset: usize,
}

/// The handler for one API request that passed the frame check, created by the scheme factory.
pub fn handler(route: ApiRoute, url: String) -> ResourceHandler {
    ApiHandler::new(route, url, Arc::new(Mutex::new(State::default())))
}

wrap_resource_handler! {
    struct ApiHandler {
        route: ApiRoute,
        url: String,
        state: Arc<Mutex<State>>,
    }
    impl ResourceHandler {
        fn open(&self, request: Option<&mut Request>, handle_request: Option<&mut i32>, callback: Option<&mut Callback>) -> i32 {
            let Some(handle_request) = handle_request else { return 0 };
            let post = matches!(self.route, ApiRoute::DrawSave { .. } | ApiRoute::DrawThumbSave { .. } | ApiRoute::DrawExport { .. } | ApiRoute::PdfUpload { .. });
            let body = match (post, request) {
                (false, _) => None,
                (true, Some(r)) => match read_body(r) {
                    Ok(body) => Some(body),
                    Err(status) => {
                        self.state.lock().unwrap_or_else(|e| e.into_inner()).reply = Some(Reply::error(status));
                        *handle_request = 1;
                        return 1;
                    }
                },
                (true, None) => Some(Vec::new()),
            };
            let Some(callback) = callback else { return 0 };
            let state = self.state.clone();
            let callback = SendCallback(callback.clone());
            submit(Job {
                route: self.route,
                body,
                done: Box::new(move |reply| {
                    state.lock().unwrap_or_else(|e| e.into_inner()).reply = Some(reply);
                    let SendCallback(callback) = callback;
                    callback.cont();
                }),
            });
            // Answered later, through the callback.
            *handle_request = 0;
            1
        }

        fn response_headers(&self, response: Option<&mut Response>, response_length: Option<&mut i64>, _redirect_url: Option<&mut CefString>) {
            let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let reply = state.reply.clone().unwrap_or_else(|| Reply::error(500));
            if let Some(response) = response {
                response.set_status(reply.status as i32);
                response.set_status_text(Some(&CefString::from(status_text(reply.status))));
                response.set_mime_type(Some(&CefString::from(reply.mime)));
                let mut headers = response_headers(&self.url);
                response.set_header_map(Some(&mut headers));
            }
            if let Some(len) = response_length {
                *len = reply.body.len() as i64;
            }
        }

        #[allow(clippy::not_unsafe_ptr_arg_deref)]
        fn read(&self, data_out: *mut u8, bytes_to_read: i32, bytes_read: Option<&mut i32>, _callback: Option<&mut ResourceReadCallback>) -> i32 {
            let Some(bytes_read) = bytes_read else { return 0 };
            *bytes_read = 0;
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            let offset = state.offset;
            let Some(reply) = state.reply.as_ref() else { return 0 };
            let left = reply.body.len().saturating_sub(offset);
            let n = left.min(bytes_to_read.max(0) as usize);
            if n == 0 {
                return 0;
            }
            // SAFETY: CEF gives a buffer of at least `bytes_to_read` bytes; n <= bytes_to_read.
            unsafe { std::ptr::copy_nonoverlapping(reply.body.as_ptr().add(offset), data_out, n) };
            state.offset += n;
            *bytes_read = n as i32;
            1
        }

        fn cancel(&self) {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_check_wants_the_same_page() {
        let draw = ApiRoute::DrawScene { id: 1 };
        let pdf = ApiRoute::PdfRender { doc: 1, page: 0, width: 64, rev: 0 };
        assert!(!frame_check("https://evil.test/", &draw));
        assert!(!frame_check("brisk://pdf/", &draw));
        assert!(frame_check("brisk://draw/", &draw));
        assert!(frame_check("brisk://draw/?id=4", &draw));
        assert!(frame_check("brisk://pdf/", &pdf));
        assert!(!frame_check("brisk://newtab/", &pdf));
        assert!(!frame_check("", &pdf));
    }

    struct Fake;
    impl ApiBackend for Fake {
        fn get(&self, route: &ApiRoute) -> Result<(Vec<u8>, &'static str), u16> {
            match route {
                ApiRoute::DrawScene { id: 1 } => Ok((b"{}".to_vec(), "application/json")),
                _ => Err(404),
            }
        }
        fn post(&self, _route: &ApiRoute, body: Vec<u8>) -> Result<Vec<u8>, u16> {
            if body.is_empty() { Err(400) } else { Ok(br#"{"ok":true}"#.to_vec()) }
        }
    }

    #[test]
    fn answer_uses_the_backend_and_its_status() {
        let scene = ApiRoute::DrawScene { id: 1 };
        assert_eq!(answer(None, &scene, None), Reply::error(404));
        assert_eq!(answer(Some(&Fake), &scene, None), Reply { status: 200, mime: "application/json", body: b"{}".to_vec() });
        assert_eq!(answer(Some(&Fake), &ApiRoute::DrawScene { id: 2 }, None).status, 404);
        let save = ApiRoute::DrawSave { id: 1 };
        assert_eq!(answer(Some(&Fake), &save, Some(b"x".to_vec())).status, 200);
        assert_eq!(answer(Some(&Fake), &save, Some(Vec::new())).status, 400);
    }

    #[test]
    fn body_joins_bytes_and_refuses_files_and_oversize() {
        assert_eq!(join_body([Some(b"ab".to_vec()), Some(b"c".to_vec())], false), Ok(b"abc".to_vec()));
        assert_eq!(join_body(Vec::<Option<Vec<u8>>>::new(), false), Ok(Vec::new()));
        assert_eq!(join_body([Some(b"a".to_vec()), None], false), Err(400));
        assert_eq!(join_body([Some(b"a".to_vec())], true), Err(400));
        let half = vec![0u8; MAX_BODY_BYTES / 2];
        assert_eq!(join_body([Some(half.clone()), Some(half.clone())], false).map(|b| b.len()), Ok(MAX_BODY_BYTES));
        assert_eq!(join_body([Some(half.clone()), Some(half), Some(vec![0])], false), Err(413));
    }
}
