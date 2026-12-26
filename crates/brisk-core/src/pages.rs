//! Rules for brisk:// internal pages: which files they serve, which may use the
//! bridge, what each may send, and where web content may navigate.

use crate::protocol::UiMessage;
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Page {
    TopBar,
    NewTab,
    Blocked,
    Family,
    Setup,
    Panel,
    Draw,
    Pdf,
}

/// brisk:// host → (page, folder in ui/dist).
const PAGES: &[(&str, Page, &str)] = &[
    ("ui", Page::TopBar, "topbar"),
    ("newtab", Page::NewTab, "newtab"),
    ("blocked", Page::Blocked, "blocked"),
    ("family", Page::Family, "family"),
    ("setup", Page::Setup, "setup"),
    ("panel", Page::Panel, "panel"),
    ("draw", Page::Draw, "draw"),
    ("pdf", Page::Pdf, "pdf"),
];

fn brisk_host(url: &str) -> Option<(Url, &'static (&'static str, Page, &'static str))> {
    let parsed = Url::parse(url).ok()?;
    if parsed.scheme() != "brisk" {
        return None;
    }
    let host = parsed.host_str()?.to_string();
    let entry = PAGES.iter().find(|(h, _, _)| *h == host)?;
    Some((parsed, entry))
}

/// The internal page a frame shows, if it may use the bridge.
pub fn bridge_page(url: &str) -> Option<Page> {
    brisk_host(url).map(|(_, (_, page, _))| *page)
}

/// Whether `page` may send `msg`.
pub fn message_allowed(page: Page, msg: &UiMessage) -> bool {
    match page {
        Page::TopBar => {
            !is_family_message(msg)
                && !is_panel_message(msg)
                && !is_draw_message(msg)
                && !is_pdf_message(msg)
                && !matches!(msg, UiMessage::HideToolsHint)
        }
        _ if matches!(msg, UiMessage::OpenFamily | UiMessage::SuggestRating { .. } | UiMessage::AddDesktopShortcut | UiMessage::TogglePanel { .. } | UiMessage::OpenTool { .. } | UiMessage::EditPdf | UiMessage::UpdateNow | UiMessage::UpdateLater | UiMessage::UpdateDownload | UiMessage::AllowAdsWithPin { .. }) => false,
        Page::Panel => is_panel_message(msg),
        Page::Draw => is_draw_message(msg),
        Page::Pdf => is_pdf_message(msg),
        Page::NewTab => matches!(msg, UiMessage::NewtabReady | UiMessage::Navigate { .. } | UiMessage::HideToolsHint),
        Page::Setup => matches!(msg, UiMessage::SetPin { .. } | UiMessage::SetLanguage { .. }),
        Page::Family => matches!(msg, UiMessage::UnlockFamily { .. } | UiMessage::UpdateFamily { .. } | UiMessage::ChangePin { .. }),
        Page::Blocked => matches!(msg, UiMessage::AllowDomain { .. }),
    }
}

fn is_panel_message(msg: &UiMessage) -> bool {
    matches!(
        msg,
        UiMessage::PanelReady
            | UiMessage::OpenUrl { .. }
            | UiMessage::SaveNote { .. }
            | UiMessage::DeleteNote { .. }
            | UiMessage::UndeleteNote { .. }
            | UiMessage::SearchNotes { .. }
            | UiMessage::ExportNotes { .. }
            | UiMessage::AddReminder { .. }
            | UiMessage::UpdateReminder { .. }
            | UiMessage::SetReminderDone { .. }
            | UiMessage::DeleteReminder { .. }
            | UiMessage::RemindersReady
    )
}

fn is_draw_message(msg: &UiMessage) -> bool {
    matches!(msg, UiMessage::DrawReady | UiMessage::CreateDrawing { .. } | UiMessage::RenameDrawing { .. } | UiMessage::DeleteDrawing { .. })
}

fn is_pdf_message(msg: &UiMessage) -> bool {
    matches!(
        msg,
        UiMessage::PdfReady
            | UiMessage::PdfOpen
            | UiMessage::PdfMerge { .. }
            | UiMessage::PdfOpenImages
            | UiMessage::PdfPassword { .. }
            | UiMessage::PdfApply { .. }
            | UiMessage::PdfUndo { .. }
            | UiMessage::PdfFields { .. }
            | UiMessage::PdfSave { .. }
            | UiMessage::PdfSplit { .. }
            | UiMessage::PdfToImages { .. }
            | UiMessage::PdfProtect { .. }
            | UiMessage::PdfCompress { .. }
            | UiMessage::PdfClose { .. }
    )
}

fn is_family_message(msg: &UiMessage) -> bool {
    matches!(
        msg,
        UiMessage::SetPin { .. } | UiMessage::UnlockFamily { .. } | UiMessage::UpdateFamily { .. } | UiMessage::ChangePin { .. } | UiMessage::AllowDomain { .. }
    )
}

/// `brisk-app:` links belong to Windows (reminder toasts); a page that links to one gets nothing.
pub fn blocked_external_scheme(url: &str) -> bool {
    url.trim_start()
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("brisk-app"))
}

/// While first-run setup is pending, content may show only the setup page.
pub fn setup_navigation_allowed(url: &str) -> bool {
    brisk_host(url).is_some_and(|(_, (_, page, _))| *page == Page::Setup)
}

/// The policy every internal page gets: only its own files; favicons in the tab strip come
/// from the web.
pub const STRICT_CSP: &str = "default-src 'self'; img-src 'self' https: http: data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// The draw page's policy: the strict one, except that images are only its own, `data:` and
/// `blob:` (pasted pictures), never the web. Recorded in docs/cef-notes.md.
pub const DRAW_CSP: &str = "default-src 'self'; img-src 'self' data: blob:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// The Content-Security-Policy for a brisk:// response.
pub fn csp_for(url: &str) -> &'static str {
    match bridge_page(url) {
        Some(Page::Draw) => DRAW_CSP,
        _ => STRICT_CSP,
    }
}

/// A file or folder name made only of letters, digits, `.`, `_` and `-`, not starting with `.`.
fn safe_name(name: &str) -> bool {
    !name.is_empty() && !name.starts_with('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The file inside ui/dist for a brisk:// URL, and its MIME type.
pub fn asset_path(url: &str) -> Option<(String, &'static str)> {
    let (parsed, (_, page, folder)) = brisk_host(url)?;
    let path = parsed.path();
    if path == "/" || path.is_empty() {
        return Some((format!("{folder}/index.html"), "text/html"));
    }
    // Excalidraw loads its fonts from /fonts/<Family>/<file>.woff2 (docs/cef-notes.md).
    if *page == Page::Draw {
        if let Some(rest) = path.strip_prefix("/fonts/") {
            let (family, file) = rest.split_once('/')?;
            if safe_name(family) && safe_name(file) && file.ends_with(".woff2") {
                return Some((format!("fonts/{family}/{file}"), "font/woff2"));
            }
            return None;
        }
    }
    let file = path.strip_prefix("/assets/")?;
    if !safe_name(file) {
        return None;
    }
    let mime = match file.rsplit_once('.').map(|(_, ext)| ext) {
        Some("html") => "text/html",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => return None,
    };
    Some((format!("assets/{file}"), mime))
}

/// Whether a content (tab) browser may navigate to `to_url`.
pub fn content_navigation_allowed(to_url: &str, app_initiated: bool, debug_build: bool) -> bool {
    let lower = to_url.trim().to_ascii_lowercase();
    if lower.starts_with("devtools:") || lower.starts_with("view-source:") {
        return false;
    }
    if lower.starts_with("chrome:") {
        let is_sandbox = lower.trim_end_matches('/') == "chrome://sandbox";
        return is_sandbox && debug_build;
    }
    if lower.starts_with("brisk:") {
        return match bridge_page(to_url) {
            Some(Page::TopBar | Page::Panel) => false,
            Some(_) => app_initiated,
            None => false,
        };
    }
    true
}

/// The format of a drawing exported to Downloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Svg,
}

impl ImageFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Svg => "svg",
        }
    }
}

/// What a picture uploaded to a PDF is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadKind {
    Image,
    Signature,
}

/// A `brisk://<page>/api/...` request: large data for one page, never over the bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiRoute {
    /// GET brisk://draw/api/scene?id=N
    DrawScene { id: i64 },
    /// POST brisk://draw/api/save?id=N
    DrawSave { id: i64 },
    /// GET brisk://draw/api/thumb?id=N
    DrawThumb { id: i64 },
    /// POST brisk://draw/api/thumb?id=N
    DrawThumbSave { id: i64 },
    /// POST brisk://draw/api/export?id=N&format=png|svg: the page's export, written to Downloads
    DrawExport { id: i64, format: ImageFormat },
    /// GET brisk://pdf/api/render?doc=D&page=P&width=W&rev=R (`width` clamped to 64â€“4096)
    PdfRender { doc: u32, page: u32, width: u32, rev: u32 },
    /// POST brisk://pdf/api/upload?doc=D&kind=image|signature
    PdfUpload { doc: u32, kind: UploadKind },
}

/// Narrowest and widest rendered PDF page, in pixels.
pub const RENDER_WIDTH: (u32, u32) = (64, 4096);

/// Whether a URL is a brisk:// API request (any page, any path under `/api/`).
pub fn is_api_url(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| u.scheme() == "brisk" && u.path().starts_with("/api/"))
}

/// The route for an API URL and HTTP method; `None` for anything malformed, on the wrong
/// page or with the wrong method.
pub fn api_route(url: &str, method: &str) -> Option<ApiRoute> {
    let (parsed, (_, page, _)) = brisk_host(url)?;
    let name = parsed.path().strip_prefix("/api/")?;
    let get = method.eq_ignore_ascii_case("GET");
    let post = method.eq_ignore_ascii_case("POST");
    let params: Vec<(String, String)> = parsed.query_pairs().map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    let param = |key: &str| params.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
    let id = || param("id")?.parse::<i64>().ok().filter(|id| *id > 0);
    let num = |key: &str| param(key)?.parse::<u32>().ok();
    match (page, name) {
        (Page::Draw, "scene") if get => Some(ApiRoute::DrawScene { id: id()? }),
        (Page::Draw, "save") if post => Some(ApiRoute::DrawSave { id: id()? }),
        (Page::Draw, "thumb") if get => Some(ApiRoute::DrawThumb { id: id()? }),
        (Page::Draw, "thumb") if post => Some(ApiRoute::DrawThumbSave { id: id()? }),
        (Page::Draw, "export") if post => Some(ApiRoute::DrawExport {
            id: id()?,
            format: match param("format")? {
                "png" => ImageFormat::Png,
                "svg" => ImageFormat::Svg,
                _ => return None,
            },
        }),
        (Page::Pdf, "render") if get => Some(ApiRoute::PdfRender {
            doc: num("doc")?,
            page: num("page")?,
            width: num("width")?.clamp(RENDER_WIDTH.0, RENDER_WIDTH.1),
            rev: num("rev")?,
        }),
        (Page::Pdf, "upload") if post => Some(ApiRoute::PdfUpload {
            doc: num("doc")?,
            kind: match param("kind")? {
                "image" => UploadKind::Image,
                "signature" => UploadKind::Signature,
                _ => return None,
            },
        }),
        _ => None,
    }
}

/// The page whose frames may make `route`'s request.
pub fn api_page(route: &ApiRoute) -> Page {
    match route {
        ApiRoute::DrawScene { .. }
        | ApiRoute::DrawSave { .. }
        | ApiRoute::DrawThumb { .. }
        | ApiRoute::DrawThumbSave { .. }
        | ApiRoute::DrawExport { .. } => Page::Draw,
        ApiRoute::PdfRender { .. } | ApiRoute::PdfUpload { .. } => Page::Pdf,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::UiMessage;

    #[test]
    fn bridge_only_on_brisk_pages() {
        assert_eq!(bridge_page("brisk://ui/"), Some(Page::TopBar));
        assert_eq!(bridge_page("brisk://newtab/"), Some(Page::NewTab));
        assert_eq!(bridge_page("brisk://blocked/?domain=x"), Some(Page::Blocked));
        for url in ["https://ui/", "brisk://evil/", "https://example.com"] {
            assert_eq!(bridge_page(url), None, "{url}");
        }
    }

    #[test]
    fn newtab_cannot_send_tab_commands() {
        assert!(!message_allowed(Page::NewTab, &UiMessage::CloseTab { tab_id: 1 }));
        assert!(message_allowed(Page::NewTab, &UiMessage::Navigate { input: "x".into() }));
        assert!(message_allowed(Page::TopBar, &UiMessage::Navigate { input: "x".into() }));
        assert!(!message_allowed(Page::Setup, &UiMessage::NewTab));
    }

    #[test]
    fn open_family_only_from_top_bar() {
        let m = crate::protocol::parse_ui_message(r#"{"type":"openFamily"}"#).unwrap();
        assert!(message_allowed(Page::TopBar, &m));
        for p in [Page::NewTab, Page::Blocked, Page::Family, Page::Setup] {
            assert!(!message_allowed(p, &m), "{p:?}");
        }
    }

    #[test]
    fn hide_tools_hint_only_from_new_tab() {
        let m = crate::protocol::parse_ui_message(r#"{"type":"hideToolsHint"}"#).unwrap();
        assert!(message_allowed(Page::NewTab, &m));
        for p in [Page::TopBar, Page::Blocked, Page::Family, Page::Setup] {
            assert!(!message_allowed(p, &m), "{p:?}");
        }
    }

    #[test]
    fn only_setup_during_setup() {
        assert!(setup_navigation_allowed("brisk://setup/"));
        assert!(setup_navigation_allowed("brisk://setup/?x=1"));
        assert!(!setup_navigation_allowed("brisk://newtab/"));
        assert!(!setup_navigation_allowed("brisk://family/"));
        assert!(!setup_navigation_allowed("https://example.com/"));
        assert!(!setup_navigation_allowed("brisk://setup.evil/"));
    }

    #[test]
    fn family_messages_only_on_family_pages() {
        use crate::protocol::{AllowFor, FamilyChange};
        let unlock = UiMessage::UnlockFamily { pin: "1234".into() };
        let set_pin = UiMessage::SetPin { pin: "1234".into(), age_group: crate::family::ages::AgeGroup::Child };
        let update = UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetLocalBlocking { on: false } };
        let change_pin = UiMessage::ChangePin { token: "t".into(), new_pin: "5678".into() };
        let allow = UiMessage::AllowDomain { pin: "1234".into(), domain: "x.test".into(), duration: AllowFor::Hour };
        for m in [&unlock, &set_pin, &update, &change_pin, &allow] {
            assert!(!message_allowed(Page::TopBar, m), "{m:?}");
            assert!(!message_allowed(Page::NewTab, m), "{m:?}");
        }
        assert!(message_allowed(Page::Setup, &set_pin));
        assert!(!message_allowed(Page::Setup, &unlock));
        assert!(message_allowed(Page::Family, &unlock));
        assert!(message_allowed(Page::Family, &update));
        assert!(message_allowed(Page::Family, &change_pin));
        assert!(!message_allowed(Page::Family, &set_pin));
        assert!(message_allowed(Page::Blocked, &allow));
        assert!(!message_allowed(Page::Blocked, &update));
        assert!(!message_allowed(Page::Blocked, &UiMessage::Navigate { input: "x".into() }));
    }

    #[test]
    fn asset_paths() {
        assert_eq!(asset_path("brisk://ui/"), Some(("topbar/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://newtab/"), Some(("newtab/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://blocked/?domain=x.test"), Some(("blocked/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://ui/assets/main-1a2b.js"), Some(("assets/main-1a2b.js".into(), "text/javascript")));
        assert_eq!(asset_path("brisk://newtab/assets/style.css"), Some(("assets/style.css".into(), "text/css")));
        assert_eq!(asset_path("brisk://evil/"), None);
    }

    #[test]
    fn asset_rejects_traversal() {
        for url in ["brisk://ui/assets/../../secret", "brisk://ui/assets/..%5Cx", "brisk://ui/assets/a/b.js", "brisk://ui/secret.txt"] {
            assert_eq!(asset_path(url), None, "{url}");
        }
    }

    #[test]
    fn content_cannot_open_ui() {
        assert!(!content_navigation_allowed("brisk://ui/", true, true));
    }

    #[test]
    fn web_cannot_link_to_newtab() {
        assert!(!content_navigation_allowed("brisk://newtab/", false, false));
    }

    #[test]
    fn app_can_open_newtab() {
        assert!(content_navigation_allowed("brisk://newtab/", true, false));
    }

    #[test]
    fn normal_urls_allowed() {
        assert!(content_navigation_allowed("https://example.com/", false, false));
    }

    #[test]
    fn view_source_never() {
        assert!(!content_navigation_allowed("view-source:https://example.com/", true, true));
        assert!(!content_navigation_allowed("VIEW-SOURCE:https://example.com/", false, false));
    }

    #[test]
    fn devtools_never() {
        assert!(!content_navigation_allowed("devtools://devtools/inspector.html", true, true));
    }

    #[test]
    fn panel_never_in_tab() {
        assert!(!content_navigation_allowed("brisk://panel/", true, false));
        assert!(!content_navigation_allowed("brisk://panel/", false, false));
        assert_eq!(bridge_page("brisk://panel/"), Some(Page::Panel));
    }

    #[test]
    fn draw_and_pdf_app_initiated_only() {
        for url in ["brisk://draw/", "brisk://pdf/?file=1"] {
            assert!(content_navigation_allowed(url, true, false), "{url}");
            assert!(!content_navigation_allowed(url, false, false), "{url}");
        }
        assert_eq!(bridge_page("brisk://draw/"), Some(Page::Draw));
        assert_eq!(bridge_page("brisk://pdf/"), Some(Page::Pdf));
    }

    #[test]
    fn panel_messages_only_from_panel() {
        use crate::protocol::{PanelTool, Tool};
        let open_url = UiMessage::OpenUrl { url: "https://a.test/".into() };
        let toggle = UiMessage::TogglePanel { tool: PanelTool::Notes };
        let open_tool = UiMessage::OpenTool { tool: Tool::Draw };
        assert!(message_allowed(Page::Panel, &open_url));
        assert!(message_allowed(Page::Panel, &UiMessage::PanelReady));
        for p in [Page::TopBar, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Draw, Page::Pdf] {
            assert!(!message_allowed(p, &open_url), "{p:?}");
            assert!(!message_allowed(p, &UiMessage::PanelReady), "{p:?}");
        }
        assert!(message_allowed(Page::TopBar, &toggle));
        assert!(message_allowed(Page::TopBar, &open_tool));
        for p in [Page::Panel, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Draw, Page::Pdf] {
            assert!(!message_allowed(p, &toggle), "{p:?}");
            assert!(!message_allowed(p, &open_tool), "{p:?}");
        }
        for m in [UiMessage::NewTab, UiMessage::Navigate { input: "x".into() }, UiMessage::OpenFamily] {
            assert!(!message_allowed(Page::Panel, &m), "{m:?}");
        }
    }

    #[test]
    fn note_messages_only_from_panel() {
        use crate::tools::notes::ExportFormat;
        let msgs = [
            UiMessage::SaveNote { key: "k".into(), id: None, attach: true, text: "x".into(), url: None, title: String::new() },
            UiMessage::DeleteNote { id: 1 },
            UiMessage::UndeleteNote { id: 1 },
            UiMessage::SearchNotes { text: "x".into() },
            UiMessage::ExportNotes { format: ExportFormat::Txt },
        ];
        for m in &msgs {
            assert!(message_allowed(Page::Panel, m), "{m:?}");
            for p in [Page::TopBar, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Draw, Page::Pdf] {
                assert!(!message_allowed(p, m), "{p:?} {m:?}");
            }
        }
    }

    #[test]
    fn brisk_app_links_cancelled() {
        for url in ["brisk-app:reminder/1", "BRISK-APP:reminder/1", " brisk-app:x", "brisk-app://reminder/1"] {
            assert!(blocked_external_scheme(url), "{url}");
        }
        for url in ["https://brisk-app.test/", "brisk://newtab/", "mailto:a@b.test", "https://x/?brisk-app:1"] {
            assert!(!blocked_external_scheme(url), "{url}");
        }
    }

    #[test]
    fn reminder_messages_only_from_panel() {
        let msgs = [
            UiMessage::AddReminder { title: "x".into(), due_ms: 1, attach: false, url: None, page_title: String::new() },
            UiMessage::UpdateReminder { id: 1, title: "x".into(), due_ms: 1 },
            UiMessage::SetReminderDone { id: 1, done: true },
            UiMessage::DeleteReminder { id: 1 },
            UiMessage::RemindersReady,
        ];
        for m in &msgs {
            assert!(message_allowed(Page::Panel, m), "{m:?}");
            for p in [Page::TopBar, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Draw, Page::Pdf] {
                assert!(!message_allowed(p, m), "{p:?} {m:?}");
            }
        }
    }

    #[test]
    fn asset_path_never_serves_api() {
        assert_eq!(asset_path("brisk://draw/api/scene?id=1"), None);
        assert_eq!(asset_path("brisk://pdf/api/render"), None);
        assert_eq!(asset_path("brisk://panel/"), Some(("panel/index.html".into(), "text/html")));
        assert_eq!(asset_path("brisk://draw/"), Some(("draw/index.html".into(), "text/html")));
    }

    #[test]
    fn chrome_pages_blocked_in_release() {
        assert!(!content_navigation_allowed("chrome://settings", true, false));
        assert!(!content_navigation_allowed("chrome://settings", true, true));
        assert!(content_navigation_allowed("chrome://sandbox", true, true));
        assert!(!content_navigation_allowed("chrome://sandbox", true, false));
    }

    #[test]
    fn api_routes_parse() {
        let r = |url: &str, method: &str| api_route(url, method);
        assert_eq!(r("brisk://draw/api/scene?id=1", "GET"), Some(ApiRoute::DrawScene { id: 1 }));
        assert_eq!(r("brisk://draw/api/save?id=2", "POST"), Some(ApiRoute::DrawSave { id: 2 }));
        assert_eq!(r("brisk://draw/api/thumb?id=3", "GET"), Some(ApiRoute::DrawThumb { id: 3 }));
        assert_eq!(r("brisk://draw/api/thumb?id=4", "POST"), Some(ApiRoute::DrawThumbSave { id: 4 }));
        assert_eq!(
            r("brisk://pdf/api/render?doc=1&page=0&width=800&rev=2", "GET"),
            Some(ApiRoute::PdfRender { doc: 1, page: 0, width: 800, rev: 2 })
        );
        assert_eq!(r("brisk://pdf/api/upload?doc=5&kind=image", "POST"), Some(ApiRoute::PdfUpload { doc: 5, kind: UploadKind::Image }));
        assert_eq!(r("brisk://pdf/api/upload?doc=5&kind=signature", "POST"), Some(ApiRoute::PdfUpload { doc: 5, kind: UploadKind::Signature }));
        // Parameter order doesn't matter; unknown extra parameters are ignored.
        assert_eq!(r("brisk://pdf/api/render?rev=2&width=800&page=3&doc=1&x=y", "GET"), Some(ApiRoute::PdfRender { doc: 1, page: 3, width: 800, rev: 2 }));
    }

    #[test]
    fn api_wrong_method_refused() {
        assert_eq!(api_route("brisk://draw/api/scene?id=1", "POST"), None);
        assert_eq!(api_route("brisk://draw/api/save?id=1", "GET"), None);
        assert_eq!(api_route("brisk://pdf/api/render?doc=1&page=0&width=800&rev=0", "POST"), None);
        assert_eq!(api_route("brisk://pdf/api/upload?doc=1&kind=image", "GET"), None);
        assert_eq!(api_route("brisk://draw/api/scene?id=1", "PUT"), None);
    }

    #[test]
    fn api_bad_params_refused() {
        for url in [
            "brisk://draw/api/scene",
            "brisk://draw/api/scene?id=",
            "brisk://draw/api/scene?id=abc",
            "brisk://draw/api/scene?id=-1",
            "brisk://draw/api/scene?id=0",
            "brisk://draw/api/scene?id=99999999999999999999",
            "brisk://pdf/api/render?doc=1&page=0&width=800",
            "brisk://pdf/api/render?doc=-1&page=0&width=800&rev=0",
            "brisk://pdf/api/upload?doc=1",
            "brisk://pdf/api/upload?doc=1&kind=script",
        ] {
            let method = if url.contains("upload") { "POST" } else { "GET" };
            assert_eq!(api_route(url, method), None, "{url}");
        }
    }

    #[test]
    fn api_routes_stay_on_their_page() {
        assert_eq!(api_route("brisk://pdf/api/scene?id=1", "GET"), None);
        assert_eq!(api_route("brisk://draw/api/render?doc=1&page=0&width=800&rev=0", "GET"), None);
        assert_eq!(api_route("brisk://newtab/api/scene?id=1", "GET"), None);
        assert_eq!(api_route("https://draw/api/scene?id=1", "GET"), None);
        assert_eq!(api_route("brisk://draw/api/scene/x?id=1", "GET"), None);
        assert_eq!(api_route("brisk://draw/assets/scene?id=1", "GET"), None);
    }

    #[test]
    fn api_width_clamped() {
        let width = |w: &str| match api_route(&format!("brisk://pdf/api/render?doc=1&page=0&width={w}&rev=0"), "GET") {
            Some(ApiRoute::PdfRender { width, .. }) => width,
            other => panic!("{other:?}"),
        };
        assert_eq!(width("1"), 64);
        assert_eq!(width("64"), 64);
        assert_eq!(width("4096"), 4096);
        assert_eq!(width("100000"), 4096);
    }

    #[test]
    fn api_page_mapping() {
        assert_eq!(api_page(&ApiRoute::DrawScene { id: 1 }), Page::Draw);
        assert_eq!(api_page(&ApiRoute::DrawSave { id: 1 }), Page::Draw);
        assert_eq!(api_page(&ApiRoute::DrawThumb { id: 1 }), Page::Draw);
        assert_eq!(api_page(&ApiRoute::DrawThumbSave { id: 1 }), Page::Draw);
        assert_eq!(api_page(&ApiRoute::PdfRender { doc: 1, page: 0, width: 64, rev: 0 }), Page::Pdf);
        assert_eq!(api_page(&ApiRoute::PdfUpload { doc: 1, kind: UploadKind::Signature }), Page::Pdf);
    }

    #[test]
    fn api_path_detected() {
        assert!(is_api_url("brisk://draw/api/scene?id=1"));
        assert!(is_api_url("brisk://pdf/api/whatever"));
        assert!(!is_api_url("brisk://draw/"));
        assert!(!is_api_url("brisk://draw/assets/api.js"));
        assert!(!is_api_url("https://example.com/api/x"));
    }

    #[test]
    fn draw_csp_only_on_draw() {
        let draw = csp_for("brisk://draw/");
        assert_ne!(draw, STRICT_CSP);
        assert!(draw.contains("img-src 'self' data: blob:"), "{draw}");
        assert!(draw.contains("default-src 'self'") && draw.contains("frame-ancestors 'none'"), "{draw}");
        assert!(!draw.contains("unsafe"), "{draw}");
        assert_eq!(csp_for("brisk://draw/assets/index.js"), draw);
        for url in ["brisk://ui/", "brisk://newtab/", "brisk://panel/", "brisk://pdf/", "brisk://family/", "brisk://setup/", "brisk://blocked/", "https://draw/", ""] {
            assert_eq!(csp_for(url), STRICT_CSP, "{url}");
        }
    }

    #[test]
    fn draw_fonts_served_only_on_draw() {
        let font = "brisk://draw/fonts/Excalifont/Excalifont-Regular-a88b72a24fb54c9f94e3b5fdaa7481c9.woff2";
        assert_eq!(
            asset_path(font),
            Some(("fonts/Excalifont/Excalifont-Regular-a88b72a24fb54c9f94e3b5fdaa7481c9.woff2".into(), "font/woff2"))
        );
        assert_eq!(asset_path("brisk://newtab/fonts/Excalifont/a.woff2"), None);
        assert_eq!(asset_path("brisk://draw/fonts/Excalifont/a.js"), None);
        assert_eq!(asset_path("brisk://draw/fonts/a.woff2"), None);
        assert_eq!(asset_path("brisk://draw/fonts/A/B/c.woff2"), None);
        assert_eq!(asset_path("brisk://draw/fonts/.hidden/a.woff2"), None);
        assert_eq!(asset_path("brisk://draw/fonts/A/../../Cargo.toml"), None);
    }

    #[test]
    fn draw_export_route_parses() {
        assert_eq!(api_route("brisk://draw/api/export?id=3&format=png", "POST"), Some(ApiRoute::DrawExport { id: 3, format: ImageFormat::Png }));
        assert_eq!(api_route("brisk://draw/api/export?id=3&format=svg", "POST"), Some(ApiRoute::DrawExport { id: 3, format: ImageFormat::Svg }));
        assert_eq!(api_route("brisk://draw/api/export?id=3&format=gif", "POST"), None);
        assert_eq!(api_route("brisk://draw/api/export?id=3&format=png", "GET"), None);
        assert_eq!(api_route("brisk://pdf/api/export?id=3&format=png", "POST"), None);
        assert_eq!(api_page(&ApiRoute::DrawExport { id: 1, format: ImageFormat::Svg }), Page::Draw);
    }

    #[test]
    fn draw_messages_only_from_draw() {
        let msgs = [
            UiMessage::DrawReady,
            UiMessage::CreateDrawing { name: "x".into() },
            UiMessage::RenameDrawing { id: 1, name: "x".into() },
            UiMessage::DeleteDrawing { id: 1 },
        ];
        for m in &msgs {
            assert!(message_allowed(Page::Draw, m), "{m:?}");
            for p in [Page::TopBar, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Panel, Page::Pdf] {
                assert!(!message_allowed(p, m), "{p:?} {m:?}");
            }
        }
        assert!(!message_allowed(Page::Draw, &UiMessage::NewTab));
        assert!(!message_allowed(Page::Draw, &UiMessage::SaveNote { key: "k".into(), id: None, attach: false, text: "x".into(), url: None, title: String::new() }));
    }

    #[test]
    fn pdf_messages_only_on_pdf_page() {
        let msgs = [
            r#"{"type":"pdfReady"}"#,
            r#"{"type":"pdfOpen"}"#,
            r#"{"type":"pdfMerge","doc":null}"#,
            r#"{"type":"pdfOpenImages"}"#,
            r#"{"type":"pdfPassword","password":"x"}"#,
            r#"{"type":"pdfApply","doc":1,"cmd":{"type":"rotate","pages":[0],"quarterTurns":1}}"#,
            r#"{"type":"pdfUndo","doc":1}"#,
            r#"{"type":"pdfFields","doc":1}"#,
            r#"{"type":"pdfSave","doc":1,"saveAs":false}"#,
            r#"{"type":"pdfSplit","doc":1,"ranges":"1-2"}"#,
            r#"{"type":"pdfToImages","doc":1}"#,
            r#"{"type":"pdfProtect","doc":1,"password":"pw"}"#,
            r#"{"type":"pdfCompress","doc":1}"#,
            r#"{"type":"pdfClose","doc":1}"#,
        ];
        for json in msgs {
            let m = crate::protocol::parse_ui_message(json).unwrap_or_else(|| panic!("{json}"));
            assert!(message_allowed(Page::Pdf, &m), "{json}");
            for p in [Page::TopBar, Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Panel, Page::Draw] {
                assert!(!message_allowed(p, &m), "{p:?} {json}");
            }
        }
        assert!(!message_allowed(Page::Pdf, &UiMessage::NewTab));
        assert!(!message_allowed(Page::Pdf, &UiMessage::DrawReady));
        assert!(!message_allowed(Page::Pdf, &UiMessage::Navigate { input: "x".into() }));
    }

    #[test]
    fn edit_pdf_only_from_topbar() {
        let m = crate::protocol::parse_ui_message(r#"{"type":"editPdf"}"#).unwrap();
        assert!(message_allowed(Page::TopBar, &m));
        for p in [Page::NewTab, Page::Blocked, Page::Family, Page::Setup, Page::Panel, Page::Draw, Page::Pdf] {
            assert!(!message_allowed(p, &m), "{p:?}");
        }
    }

    #[test]
    fn suggest_rating_only_from_topbar() {
        let m = crate::protocol::parse_ui_message(r#"{"type":"suggestRating","domain":"nasa.gov"}"#).unwrap();
        assert!(message_allowed(Page::TopBar, &m));
        for p in [Page::Panel, Page::NewTab, Page::Pdf, Page::Blocked, Page::Family, Page::Setup, Page::Draw] {
            assert!(!message_allowed(p, &m), "{p:?}");
        }
    }

    #[test]
    fn desktop_shortcut_only_from_topbar() {
        let m = crate::protocol::parse_ui_message(r#"{"type":"addDesktopShortcut"}"#).unwrap();
        assert!(message_allowed(Page::TopBar, &m));
        for p in [Page::Panel, Page::NewTab, Page::Pdf, Page::Blocked, Page::Family, Page::Setup, Page::Draw] {
            assert!(!message_allowed(p, &m), "{p:?}");
        }
    }

    #[test]
    fn update_messages_come_only_from_the_top_bar() {
        for m in [UiMessage::UpdateNow, UiMessage::UpdateLater, UiMessage::UpdateDownload] {
            assert!(message_allowed(Page::TopBar, &m), "{m:?}");
            for page in [Page::NewTab, Page::Panel, Page::Draw, Page::Pdf, Page::Setup, Page::Family, Page::Blocked] {
                assert!(!message_allowed(page, &m), "{page:?} {m:?}");
            }
        }
    }

    #[test]
    fn allow_ads_with_pin_only_from_top_bar() {
        let m = UiMessage::AllowAdsWithPin { pin: "1".into(), domain: "a.example".into() };
        assert!(message_allowed(Page::TopBar, &m));
        for page in [Page::NewTab, Page::Panel, Page::Draw, Page::Pdf, Page::Setup, Page::Family, Page::Blocked] {
            assert!(!message_allowed(page, &m), "{page:?}");
        }
    }

    #[test]
    fn set_language_only_from_top_bar_and_setup() {
        let msg = UiMessage::SetLanguage { lang: Some("es".into()) };
        for page in [Page::TopBar, Page::Setup] {
            assert!(message_allowed(page, &msg), "{page:?}");
        }
        for page in [Page::NewTab, Page::Blocked, Page::Family, Page::Panel, Page::Draw, Page::Pdf] {
            assert!(!message_allowed(page, &msg), "{page:?}");
        }
    }
}
