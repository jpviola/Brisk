//! Task 1 spike: a Views window with a 76 px top view (Alloy style) over a
//! page view (Chrome style), plus an overlay view whose height changes.

use crate::log;
use cef::*;
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering};

static OPEN_BROWSERS: AtomicUsize = AtomicUsize::new(0);
static READY_TO_CLOSE: AtomicUsize = AtomicUsize::new(0);
static CLOSING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
const TOP_HTML: &str = "data:text/html,<body style='margin:0;background:%23dde'><h3 style='margin:8px'>bar</h3></body>";
const OVERLAY_HTML: &str = "data:text/html,<body style='margin:0;background:rgba(0,160,0,.6)'>overlay</body>";

wrap_app! {
    pub struct SpikeApp;
    impl App {
        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(SpikeBrowserProcessHandler::new())
        }
    }
}

wrap_browser_process_handler! {
    struct SpikeBrowserProcessHandler;
    impl BrowserProcessHandler {
        fn on_context_initialized(&self) {
            let cmd0 = command_line_get_global().expect("command line");
            let doh = CefString::from(&cmd0.switch_value(Some(&CefString::from("doh")))).to_string();
            if !doh.is_empty() {
                set_doh(&doh);
                let mut retry = RetryDoh::new(doh.clone());
                post_delayed_task(ThreadId::UI, Some(&mut retry), 1500);
            }
            let mut client = SpikeClient::new();
            let settings = BrowserSettings::default();

            let mut top_delegate = SpikeBrowserViewDelegate::new(RuntimeStyle::ALLOY, 76);
            let top = browser_view_create(
                Some(&mut client), Some(&CefString::from(TOP_HTML)), Some(&settings),
                None, None, Some(&mut top_delegate),
            );
            let cmd = command_line_get_global().expect("command line");
            let page_style = CefString::from(&cmd.switch_value(Some(&CefString::from("page-style")))).to_string();
            let page_runtime = if page_style == "alloy" { RuntimeStyle::ALLOY } else { RuntimeStyle::CHROME };
            let window_style = CefString::from(&cmd.switch_value(Some(&CefString::from("window-style")))).to_string();
            let window_runtime = if window_style == "alloy" { RuntimeStyle::ALLOY } else { RuntimeStyle::CHROME };
            log(&format!("page style={page_style:?} window style={window_style:?}"));
            let page_url = CefString::from(&cmd.switch_value(Some(&CefString::from("page-url")))).to_string();
            let page_url = if page_url.is_empty() { "https://example.com".to_string() } else { page_url };
            let mut page_delegate = SpikeBrowserViewDelegate::new(page_runtime, 0);
            let page = browser_view_create(
                Some(&mut client), Some(&CefString::from(page_url.as_str())), Some(&settings),
                None, None, Some(&mut page_delegate),
            );
            let mut overlay_delegate = SpikeBrowserViewDelegate::new(RuntimeStyle::ALLOY, 0);
            let overlay = browser_view_create(
                Some(&mut client), Some(&CefString::from(OVERLAY_HTML)), Some(&settings),
                None, None, Some(&mut overlay_delegate),
            );
            log(&format!(
                "views created: top={} page={} overlay={}",
                top.is_some(), page.is_some(), overlay.is_some()
            ));

            let mut window_delegate = SpikeWindowDelegate::new(
                RefCell::new(top), RefCell::new(page), RefCell::new(overlay), window_runtime,
            );
            let window = window_create_top_level(Some(&mut window_delegate));
            log(&format!("window created: {}", window.is_some()));
        }
    }
}

/// Forces DNS-over-HTTPS in "secure" mode (no fallback) on the global context.
fn set_doh(template: &str) {
    log(&format!("on UI thread: {}", currently_on(ThreadId::UI)));
    let ctx = request_context_get_global_context();
    let global = preference_manager_get_global();
    for (name, value) in [("dns_over_https.mode", "secure"), ("dns_over_https.templates", template)] {
        let n = CefString::from(name);
        if let Some(c) = ctx.as_ref() {
            log(&format!("context: has {name}={} can_set={}", c.has_preference(Some(&n)), c.can_set_preference(Some(&n))));
        }
        let Some(g) = global.as_ref() else { log("no global preference manager"); return };
        log(&format!("global: has {name}={} can_set={}", g.has_preference(Some(&n)), g.can_set_preference(Some(&n))));
        if let Some(cur) = g.preference(Some(&n)) {
            log(&format!("current {name}: type={:?} value={}", sys::cef_value_type_t::from(cur.get_type()) as i32, CefString::from(&cur.string())));
        }
        let Some(mut v) = value_create() else { return };
        let set_ok = v.set_string(Some(&CefString::from(value)));
        log(&format!("new value type={:?} set_ok={set_ok}", sys::cef_value_type_t::from(v.get_type()) as i32));
        let mut err = CefString::from("-");
        let ok = g.set_preference(Some(&n), Some(&mut v), Some(&mut err));
        log(&format!("global set_preference {name}={value}: ok={ok} err={}", err));
        if let Some(cur) = g.preference(Some(&n)) {
            log(&format!("after {name}: value={}", CefString::from(&cur.string())));
        }
    }
}

wrap_browser_view_delegate! {
    struct SpikeBrowserViewDelegate {
        style: RuntimeStyle,
        height: i32,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 800, height: self.height }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            self.style
        }
    }
}

wrap_window_delegate! {
    struct SpikeWindowDelegate {
        top: RefCell<Option<BrowserView>>,
        page: RefCell<Option<BrowserView>>,
        overlay: RefCell<Option<BrowserView>>,
        window_style: RuntimeStyle,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 1100, height: 750 }
        }
    }
    impl PanelDelegate {}
    impl WindowDelegate {
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else { return };
            let layout_settings = BoxLayoutSettings {
                horizontal: 0,
                cross_axis_alignment: AxisAlignment::STRETCH,
                ..Default::default()
            };
            let layout = window.set_to_box_layout(Some(&layout_settings));
            if let (Some(top), Some(page)) = (self.top.borrow().as_ref(), self.page.borrow().as_ref()) {
                let mut top_view = View::from(top);
                let mut page_view = View::from(page);
                window.add_child_view(Some(&mut top_view));
                window.add_child_view(Some(&mut page_view));
                if let Some(layout) = layout.as_ref() {
                    layout.set_flex_for_view(Some(&mut page_view), 1);
                }
            }
            window.show();
            if let Some(overlay) = self.overlay.borrow().as_ref() {
                let mut overlay_view = View::from(overlay);
                let controller = window.add_overlay_view(Some(&mut overlay_view), DockingMode::CUSTOM, 0);
                log(&format!("overlay controller: {} valid={}", controller.is_some(), controller.as_ref().map(|c| c.is_valid()).unwrap_or(0)));
                if let Some(controller) = controller {
                    controller.set_bounds(Some(&Rect { x: 300, y: 76, width: 400, height: 60 }));
                    controller.set_visible(1);
                    let mut task = GrowOverlay::new(controller);
                    post_delayed_task(ThreadId::UI, Some(&mut task), 3000);
                }
            }
        }

        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            // Let the window close; destroying it closes the hosted browsers,
            // and the last on_before_close quits the message loop.
            log(&format!("window closing with {} browsers", OPEN_BROWSERS.load(Ordering::SeqCst)));
            1
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            *self.top.borrow_mut() = None;
            *self.page.borrow_mut() = None;
            *self.overlay.borrow_mut() = None;
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            self.window_style
        }
    }
}

wrap_task! {
    struct RetryDoh {
        template: String,
    }
    impl Task {
        fn execute(&self) {
            log("retrying DoH after startup");
            set_doh(&self.template);
        }
    }
}

wrap_task! {
    struct GrowOverlay {
        controller: OverlayController,
    }
    impl Task {
        fn execute(&self) {
            self.controller.set_size(Some(&Size { width: 400, height: 300 }));
            let b = self.controller.bounds();
            log(&format!("overlay resized to {}x{} at {},{}", b.width, b.height, b.x, b.y));
        }
    }
}

wrap_client! {
    struct SpikeClient;
    impl Client {
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(SpikeLifeSpan::new())
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(SpikeLoad::new())
        }
    }
}

wrap_load_handler! {
    struct SpikeLoad;
    impl LoadHandler {
        fn on_load_end(&self, _browser: Option<&mut Browser>, frame: Option<&mut Frame>, status: i32) {
            if let Some(frame) = frame {
                if frame.is_main() != 0 {
                    let url = CefString::from(&frame.url()).to_string();
                    let ms = crate::START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
                    log(&format!("load end {status} after {ms} ms: {}", &url[..url.len().min(60)]));
                }
            }
        }
        fn on_load_error(&self, _browser: Option<&mut Browser>, _frame: Option<&mut Frame>, code: Errorcode, text: Option<&CefString>, url: Option<&CefString>) {
            log(&format!("load error {:?} {} {}", sys::cef_errorcode_t::from(code) as i32,
                text.map(|t| t.to_string()).unwrap_or_default(), url.map(|t| t.to_string()).unwrap_or_default()));
        }
    }
}

wrap_life_span_handler! {
    struct SpikeLifeSpan;
    impl LifeSpanHandler {
        fn on_after_created(&self, browser: Option<&mut Browser>) {
            OPEN_BROWSERS.fetch_add(1, Ordering::SeqCst);
            if let Some(host) = browser.and_then(|b| b.host()) {
                let style = if host.runtime_style() == RuntimeStyle::CHROME { "chrome" } else { "alloy" };
                log(&format!("browser created, style={style}"));
            }
        }
        fn do_close(&self, _browser: Option<&mut Browser>) -> i32 {
            READY_TO_CLOSE.fetch_add(1, Ordering::SeqCst);
            0
        }
        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            if OPEN_BROWSERS.fetch_sub(1, Ordering::SeqCst) == 1 {
                log("last browser closed, quitting");
                quit_message_loop();
            }
        }
    }
}
