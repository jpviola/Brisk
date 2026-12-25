//! The brisk:// scheme: serves the built interface (ui/dist) embedded in brisk.dll.

use crate::api;
use brisk_core::pages::{api_route, asset_path, csp_for, is_api_url};
use cef::wrapper::stream_resource_handler::StreamResourceHandler;
use cef::*;
use brisk_core::l10n::Lang;
use crate::family_runtime::Room;
use include_dir::{include_dir, Dir};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub static UI_DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../ui/dist");

pub const SCHEME: &str = "brisk";

/// Registers brisk:// as standard, secure, CORS- and fetch-enabled. Call from
/// `App::on_register_custom_schemes`, which runs in every process. Fetch is needed for the
/// API requests (docs/cef-notes.md, Lite section 2); it also lets web pages send requests
/// here, which is why every API request passes `api::frame_check`.
pub fn register_scheme(registrar: &mut SchemeRegistrar) {
    let options = [SchemeOptions::STANDARD, SchemeOptions::SECURE, SchemeOptions::CORS_ENABLED, SchemeOptions::FETCH_ENABLED]
        .iter()
        .fold(0, |acc, opt| acc | opt.get_raw());
    // The options' integer type differs between CEF's Windows (i32) and Linux (u32) bindings.
    #[allow(clippy::unnecessary_cast)]
    registrar.add_custom_scheme(Some(&CefString::from(SCHEME)), options as _);
}

/// Installs the handler factory. Call in the browser process after `initialize`.
pub fn register_factory() {
    let mut factory = BriskSchemeFactory::new();
    register_scheme_handler_factory(Some(&CefString::from(SCHEME)), None, Some(&mut factory));
}

/// The headers every brisk:// response for `url` carries (the CSP depends on the page).
pub fn response_headers(url: &str) -> CefStringMultimap {
    let mut headers = CefStringMultimap::new();
    headers.append("Content-Security-Policy", csp_for(url));
    headers.append("X-Content-Type-Options", "nosniff");
    headers.append("Cache-Control", "no-store");
    headers
}

fn empty(url: &str, status: i32, text: &str) -> Option<ResourceHandler> {
    Some(StreamResourceHandler::new(status, text.into(), "text/plain".into(), Some(response_headers(url)), None))
}

/// What the pages need to know about where Brisk runs: on Linux, and in a school room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageFlags {
    pub linux: bool,
    pub room: Room,
}

impl Default for PageFlags {
    /// Windows (or any non-Linux build) on a family computer: the pages add nothing.
    fn default() -> Self {
        PageFlags { linux: false, room: Room::Home }
    }
}

impl PageFlags {
    /// This build's platform and this computer's room.
    pub fn current() -> Self {
        // The room is read once at startup; before that (no runtime yet) pages are home pages.
        let room = crate::family_runtime::ROOM.get().copied().unwrap_or(Room::Home);
        PageFlags { linux: cfg!(target_os = "linux"), room }
    }
}

/// Sets the page's language: `<html lang="en">` becomes `<html lang="<code>" dir="ltr">`, plus
/// ` data-os="linux"` on Linux and ` data-room="managed|unreadable"` in a school room.
/// HTML without that exact tag is returned unchanged.
pub fn localize_html(html: &str, lang: Lang, flags: PageFlags) -> String {
    let dir = if lang.is_rtl() { "rtl" } else { "ltr" };
    let os = if flags.linux { r#" data-os="linux""# } else { "" };
    let room = match flags.room {
        Room::Home => "",
        Room::Managed => r#" data-room="managed""#,
        Room::Unreadable => r#" data-room="unreadable""#,
    };
    html.replacen(r#"<html lang="en">"#, &format!(r#"<html lang="{}" dir="{dir}"{os}{room}>"#, lang.code()), 1)
}

/// What brisk:// serves for `url`: the embedded file, with HTML pages carrying `lang` and
/// `flags`. Each page's copy is made once per language and flags and kept (a few pages).
pub fn serve(url: &str, lang: Lang, flags: PageFlags) -> Option<(&'static [u8], &'static str)> {
    let (bytes, mime) = lookup(url)?;
    if mime != "text/html" {
        return Some((bytes, mime));
    }
    /// (embedded file's address, language code, flags) → its localized copy.
    type Copies = HashMap<(usize, &'static str, PageFlags), &'static [u8]>;
    static COPIES: LazyLock<Mutex<Copies>> = LazyLock::new(Default::default);
    let mut copies = COPIES.lock().unwrap_or_else(|e| e.into_inner());
    let copy = copies.entry((bytes.as_ptr() as usize, lang.code(), flags)).or_insert_with(|| {
        let html = localize_html(&String::from_utf8_lossy(bytes), lang, flags);
        Box::leak(html.into_bytes().into_boxed_slice())
    });
    Some((*copy, mime))
}

/// Looks up the embedded file for a brisk:// URL.
pub fn lookup(url: &str) -> Option<(&'static [u8], &'static str)> {
    let (path, mime) = asset_path(url)?;
    let file = UI_DIST.get_file(&path)?;
    Some((file.contents(), mime))
}

wrap_scheme_handler_factory! {
    struct BriskSchemeFactory;
    impl SchemeHandlerFactory {
        fn create(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _scheme_name: Option<&CefString>,
            request: Option<&mut Request>,
        ) -> Option<ResourceHandler> {
            let (url, method) = request
                .map(|r| (CefString::from(&r.url()).to_string(), CefString::from(&r.method()).to_string()))
                .unwrap_or_default();
            if is_api_url(&url) {
                let Some(route) = api_route(&url, &method) else { return empty(&url, 404, "Not Found") };
                // Only the main frame of the route's own page; no frame (e.g. a beacon) is refused.
                let frame_url = frame.filter(|f| f.is_main() == 1).map(|f| CefString::from(&f.url()).to_string());
                if !frame_url.as_deref().is_some_and(|u| api::frame_check(u, &route)) {
                    crate::log(&format!("api: refused {method} {} from {:?}", url.chars().take(80).collect::<String>(), frame_url.as_deref().map(|u| u.chars().take(80).collect::<String>())));
                    return empty(&url, 403, "Forbidden");
                }
                return Some(api::handler(route, url));
            }
            match serve(&url, crate::l10n_runtime::current(), PageFlags::current()) {
                Some((bytes, mime)) => {
                    // The data is 'static (embedded), so the stream may point at it.
                    let stream = stream_reader_create_for_data(bytes.as_ptr() as *mut u8, bytes.len())?;
                    Some(StreamResourceHandler::new(200, "OK".into(), mime.into(), Some(response_headers(&url)), Some(stream)))
                }
                None => empty(&url, 404, "Not Found"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_top_bar_and_its_assets() {
        let (html, mime) = lookup("brisk://ui/").expect("index");
        assert_eq!(mime, "text/html");
        let html = std::str::from_utf8(html).unwrap();
        let asset = html.split("src=\"").nth(1).unwrap().split('"').next().unwrap();
        assert!(lookup(&format!("brisk://ui{asset}")).is_some(), "{asset}");
    }

    #[test]
    fn serves_draw_page_and_excalidraw_fonts() {
        assert!(lookup("brisk://draw/").is_some());
        let family = UI_DIST.get_dir("fonts/Excalifont").expect("fonts copied by the build");
        let font = family.files().next().expect("a font file");
        let name = font.path().file_name().unwrap().to_string_lossy();
        let (bytes, mime) = lookup(&format!("brisk://draw/fonts/Excalifont/{name}")).expect("served on draw");
        assert_eq!((bytes.len(), mime), (font.contents().len(), "font/woff2"));
        assert!(lookup(&format!("brisk://newtab/fonts/Excalifont/{name}")).is_none(), "only the draw page");
    }

    #[test]
    fn rejects_unknown_and_escaping_paths() {
        assert!(lookup("brisk://ui/assets/missing.js").is_none());
        assert!(lookup("brisk://ui/../Cargo.toml").is_none());
        assert!(lookup("brisk://evil/").is_none());
    }

    #[test]
    fn localize_html_sets_lang_and_dir() {
        let html = "<!doctype html>\n<html lang=\"en\">\n<head></head></html>";
        assert_eq!(
            localize_html(html, brisk_core::l10n::Lang::EsAr, PageFlags::default()),
            "<!doctype html>\n<html lang=\"es-AR\" dir=\"ltr\">\n<head></head></html>"
        );
        let bare = "<html><body>x</body></html>";
        assert_eq!(localize_html(bare, brisk_core::l10n::Lang::EsAr, PageFlags::default()), bare);
        let doc = "<html lang=\"en\"><body></body></html>";
        assert!(localize_html(doc, brisk_core::l10n::Lang::He, PageFlags::default()).starts_with("<html lang=\"he\" dir=\"rtl\">"));
        assert!(localize_html(doc, brisk_core::l10n::Lang::Ar, PageFlags::default()).starts_with("<html lang=\"ar\" dir=\"rtl\">"));
        assert!(localize_html(doc, brisk_core::l10n::Lang::ZhHans, PageFlags::default()).starts_with("<html lang=\"zh-Hans\" dir=\"ltr\">"));
    }

    #[test]
    fn localize_html_writes_page_flags() {
        let doc = "<html lang=\"en\"><body></body></html>";
        let en = brisk_core::l10n::Lang::En;
        let plain = PageFlags { linux: false, room: Room::Home };
        assert_eq!(localize_html(doc, en, plain), "<html lang=\"en\" dir=\"ltr\"><body></body></html>");
        let linux_room = PageFlags { linux: true, room: Room::Managed };
        assert_eq!(
            localize_html(doc, en, linux_room),
            "<html lang=\"en\" dir=\"ltr\" data-os=\"linux\" data-room=\"managed\"><body></body></html>"
        );
        let unreadable = PageFlags { linux: false, room: Room::Unreadable };
        assert_eq!(localize_html(doc, en, unreadable), "<html lang=\"en\" dir=\"ltr\" data-room=\"unreadable\"><body></body></html>");
        let linux_home = PageFlags { linux: true, room: Room::Home };
        assert_eq!(localize_html(doc, en, linux_home), "<html lang=\"en\" dir=\"ltr\" data-os=\"linux\"><body></body></html>");
        // A room's copy of a page is kept apart from a home copy.
        let (home, _) = serve("brisk://family/", en, plain).expect("family page");
        let (room, _) = serve("brisk://family/", en, linux_room).unwrap();
        assert!(!std::str::from_utf8(home).unwrap().contains("data-room"));
        assert!(std::str::from_utf8(room).unwrap().contains(r#"data-room="managed""#));
    }

    #[test]
    fn served_pages_carry_the_language() {
        let (html, mime) = serve("brisk://ui/", brisk_core::l10n::Lang::EsAr, PageFlags::default()).expect("index");
        assert_eq!(mime, "text/html");
        assert!(std::str::from_utf8(html).unwrap().contains(r#"<html lang="es-AR" dir="ltr">"#));
        let (again, _) = serve("brisk://ui/", brisk_core::l10n::Lang::EsAr, PageFlags::default()).unwrap();
        assert_eq!(html.as_ptr(), again.as_ptr(), "one copy per page and language");
        let (ar, _) = serve("brisk://ui/", brisk_core::l10n::Lang::Ar, PageFlags::default()).unwrap();
        assert!(std::str::from_utf8(ar).unwrap().contains(r#"<html lang="ar" dir="rtl">"#));
        let (en, _) = serve("brisk://ui/", brisk_core::l10n::Lang::En, PageFlags::default()).unwrap();
        assert!(std::str::from_utf8(en).unwrap().contains(r#"<html lang="en" dir="ltr">"#));
        let (asset, _) = lookup("brisk://ui/").unwrap();
        let script = std::str::from_utf8(asset).unwrap().split("src=\"").nth(1).unwrap().split('"').next().unwrap();
        let url = format!("brisk://ui{script}");
        assert_eq!(serve(&url, brisk_core::l10n::Lang::EsAr, PageFlags::default()).unwrap().0.as_ptr(), lookup(&url).unwrap().0.as_ptr(), "only HTML is rewritten");
    }
}
