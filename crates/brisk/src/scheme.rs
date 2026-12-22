//! The brisk:// scheme: serves the built interface (ui/dist) embedded in brisk.dll.

use brisk_core::pages::asset_path;
use cef::wrapper::stream_resource_handler::StreamResourceHandler;
use cef::*;
use include_dir::{include_dir, Dir};

pub static UI_DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../ui/dist");

pub const SCHEME: &str = "brisk";

/// Internal pages may load only their own files; favicons in the tab strip come from the web.
const CSP: &str = "default-src 'self'; img-src 'self' https: http: data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

/// Registers brisk:// as standard, secure and CORS-enabled. Call from
/// `App::on_register_custom_schemes`, which runs in every process.
pub fn register_scheme(registrar: &mut SchemeRegistrar) {
    let options = [SchemeOptions::STANDARD, SchemeOptions::SECURE, SchemeOptions::CORS_ENABLED]
        .iter()
        .fold(0, |acc, opt| acc | opt.get_raw());
    registrar.add_custom_scheme(Some(&CefString::from(SCHEME)), options);
}

/// Installs the handler factory. Call in the browser process after `initialize`.
pub fn register_factory() {
    let mut factory = BriskSchemeFactory::new();
    register_scheme_handler_factory(Some(&CefString::from(SCHEME)), None, Some(&mut factory));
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
            _frame: Option<&mut Frame>,
            _scheme_name: Option<&CefString>,
            request: Option<&mut Request>,
        ) -> Option<ResourceHandler> {
            let url = request.map(|r| CefString::from(&r.url()).to_string()).unwrap_or_default();
            let mut headers = CefStringMultimap::new();
            headers.append("Content-Security-Policy", CSP);
            headers.append("X-Content-Type-Options", "nosniff");
            headers.append("Cache-Control", "no-store");
            match lookup(&url) {
                Some((bytes, mime)) => {
                    // The data is 'static (embedded), so the stream may point at it.
                    let stream = stream_reader_create_for_data(bytes.as_ptr() as *mut u8, bytes.len())?;
                    Some(StreamResourceHandler::new(200, "OK".into(), mime.into(), Some(headers), Some(stream)))
                }
                None => Some(StreamResourceHandler::new(404, "Not Found".into(), "text/plain".into(), Some(headers), None)),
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
    fn rejects_unknown_and_escaping_paths() {
        assert!(lookup("brisk://ui/assets/missing.js").is_none());
        assert!(lookup("brisk://ui/../Cargo.toml").is_none());
        assert!(lookup("brisk://evil/").is_none());
    }
}
