//! The browser window: a 76 DIP spacer above a horizontal body (the tab views,
//! then the side panel), with the top bar (brisk://ui/) as a full-width overlay on
//! top. The overlay grows over the page while suggestions are open (browser views
//! can't be transparent; see docs/cef-notes.md).

use crate::handlers::{BriskClient, PendingLoad, Role};
use crate::panel::SidePanel;
use brisk_core::protocol::PanelTool;
use brisk_core::tabs::TabId;
use cef::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Top bar height at rest, in DIP (CSS px at 100%).
pub const UI_HEIGHT: u32 = 76;
/// Largest the overlay may grow (open suggestions).
pub const UI_MAX_HEIGHT: u32 = 600;
const UI_URL: &str = "brisk://ui/";

thread_local! {
    static WINDOW: RefCell<Option<Rc<BriskWindow>>> = const { RefCell::new(None) };
}

/// The open window, if any. UI thread only.
pub fn current() -> Option<Rc<BriskWindow>> {
    WINDOW.with(|w| w.borrow().clone())
}

struct Content {
    id: TabId,
    view: BrowserView,
    pending: PendingLoad,
}

pub struct BriskWindow {
    window: Window,
    /// Below the spacer: tab views (flex 1) and the side panel (flex 0), side by side.
    body: Panel,
    body_layout: Option<BoxLayout>,
    panel: SidePanel,
    spacer: Panel,
    ui: BrowserView,
    overlay: Option<OverlayController>,
    contents: RefCell<Vec<Content>>,
    ui_height: Cell<u32>,
}

/// Speed-B window icons (made by scripts/make-icons.py), as (scale factor, PNG).
/// The small icon (title bar) is 16 DIP; the app icon (taskbar, Alt+Tab) is 32 DIP.
const WINDOW_ICON: &[(f32, &[u8])] = &[
    (1.0, include_bytes!("../assets/icon/brisk-16.png")),
    (1.5, include_bytes!("../assets/icon/brisk-24.png")),
    (2.0, include_bytes!("../assets/icon/brisk-32.png")),
];
const APP_ICON: &[(f32, &[u8])] = &[
    (1.0, include_bytes!("../assets/icon/brisk-32.png")),
    (1.5, include_bytes!("../assets/icon/brisk-48.png")),
    (2.0, include_bytes!("../assets/icon/brisk-64.png")),
];

fn icon_image(pngs: &[(f32, &[u8])]) -> Option<Image> {
    let image = image_create()?;
    for (scale, png) in pngs {
        if image.add_png(*scale, Some(png)) == 0 {
            crate::log(&format!("window icon: PNG at scale {scale} rejected"));
        }
    }
    Some(image)
}

fn alloy_settings() -> BrowserSettings {
    BrowserSettings::default()
}

impl BriskWindow {
    /// Creates and shows the window. Call once, on the UI thread, after `initialize`.
    pub fn create() {
        let mut client = BriskClient::new(Role::Ui, None, Rc::new(RefCell::new(None)));
        let mut delegate = BriskBrowserViewDelegate::new();
        let ui = browser_view_create(
            Some(&mut client),
            Some(&CefString::from(UI_URL)),
            Some(&alloy_settings()),
            None,
            None,
            Some(&mut delegate),
        );
        let mut window_delegate = BriskWindowDelegate::new(RefCell::new(ui));
        window_create_top_level(Some(&mut window_delegate));
    }

    /// The top bar's browser.
    pub fn ui_browser(&self) -> Option<Browser> {
        self.ui.browser()
    }

    /// Adds a tab view loading `url` (hidden until `show_content`). `url` counts as
    /// app-initiated, so internal pages like brisk://newtab/ are allowed.
    pub fn add_content(&self, id: TabId, url: &str) {
        let pending: PendingLoad = Rc::new(RefCell::new(Some(url.to_string())));
        let mut client = BriskClient::new(Role::Content, Some(id), pending.clone());
        let mut delegate = BriskBrowserViewDelegate::new();
        let Some(view) = browser_view_create(
            Some(&mut client),
            Some(&CefString::from(url)),
            Some(&alloy_settings()),
            None,
            None,
            Some(&mut delegate),
        ) else {
            crate::log("browser_view_create failed");
            return;
        };
        let mut v = View::from(&view);
        v.set_visible(0);
        // Before the side panel, which stays the body's last child.
        self.body.add_child_view_at(Some(&mut v), 0);
        if let Some(layout) = &self.body_layout {
            layout.set_flex_for_view(Some(&mut v), 1);
        }
        self.contents.borrow_mut().push(Content { id, view, pending });
    }

    /// Shows one tab view and hides the others.
    pub fn show_content(&self, id: TabId) {
        for c in self.contents.borrow().iter() {
            View::from(&c.view).set_visible((c.id == id) as i32);
        }
        self.window.layout();
    }

    /// Removes a tab view; its browser closes with it.
    pub fn remove_content(&self, id: TabId) {
        let removed = {
            let mut contents = self.contents.borrow_mut();
            let Some(i) = contents.iter().position(|c| c.id == id) else { return };
            contents.remove(i)
        };
        self.body.remove_child_view(Some(&mut View::from(&removed.view)));
        self.window.layout();
    }

    /// Whether a tab has a view (it doesn't while asleep).
    pub fn has_content(&self, id: TabId) -> bool {
        self.contents.borrow().iter().any(|c| c.id == id)
    }

    /// The tab whose view hosts the browser with this identifier.
    pub fn tab_for_browser(&self, browser_id: i32) -> Option<TabId> {
        self.contents
            .borrow()
            .iter()
            .find(|c| c.view.browser().is_some_and(|b| b.identifier() == browser_id))
            .map(|c| c.id)
    }

    /// Gives keyboard focus to the top bar (before focusing the address bar).
    pub fn focus_ui(&self) {
        View::from(&self.ui).request_focus();
    }

    /// Gives keyboard focus to a tab's page.
    pub fn focus_content(&self, id: TabId) {
        if let Some(c) = self.contents.borrow().iter().find(|c| c.id == id) {
            View::from(&c.view).request_focus();
        }
    }

    /// Closes the window; its browsers close and the app quits.
    pub fn close(&self) {
        self.window.close();
    }

    /// The browser of a tab view.
    pub fn content_browser(&self, id: TabId) -> Option<Browser> {
        self.contents.borrow().iter().find(|c| c.id == id).and_then(|c| c.view.browser())
    }

    /// Loads `url` in a tab as an app-initiated navigation.
    pub fn load(&self, id: TabId, url: &str) {
        let contents = self.contents.borrow();
        let Some(c) = contents.iter().find(|c| c.id == id) else { return };
        *c.pending.borrow_mut() = Some(url.to_string());
        if let Some(frame) = c.view.browser().and_then(|b| b.main_frame()) {
            frame.load_url(Some(&CefString::from(url)));
        }
    }

    /// Opens the side panel on `tool`, or closes it if it shows `tool`; returns the open tool.
    pub fn toggle_panel(&self, tool: PanelTool) -> Option<PanelTool> {
        self.panel.toggle(tool)
    }

    /// Opens the side panel on `tool`, whatever it showed before.
    pub fn show_panel(&self, tool: PanelTool) {
        self.panel.open(tool);
    }

    /// Restores the window if minimized and brings it to the front.
    pub fn bring_to_front(&self) {
        if self.window.is_minimized() == 1 {
            self.window.restore();
        }
        self.window.activate();
    }

    pub fn panel_open(&self) -> Option<PanelTool> {
        self.panel.is_open()
    }

    /// The side panel's browser, once it has been opened.
    pub fn panel_browser(&self) -> Option<Browser> {
        self.panel.browser()
    }

    /// Sets the top bar overlay's height (76 at rest, taller while suggestions are open).
    pub fn set_ui_height(&self, px: u32) {
        self.ui_height.set(px.clamp(UI_HEIGHT, UI_MAX_HEIGHT));
        self.place_overlay();
    }

    /// Keeps the overlay over the spacer's full width.
    fn place_overlay(&self) {
        let Some(overlay) = &self.overlay else { return };
        let width = self.spacer.bounds().width.max(1);
        overlay.set_bounds(Some(&Rect { x: 0, y: 0, width, height: self.ui_height.get() as i32 }));
    }
}

wrap_browser_view_delegate! {
    struct BriskBrowserViewDelegate {}
    impl ViewDelegate {}
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

wrap_panel_delegate! {
    struct SpacerDelegate {}
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            // Non-zero width: CEF ignores an "empty" size (either side 0).
            Size { width: 1, height: UI_HEIGHT as i32 }
        }
        fn on_layout_changed(&self, _view: Option<&mut View>, _new_bounds: Option<&Rect>) {
            if let Some(w) = current() {
                w.place_overlay();
            }
        }
    }
    impl PanelDelegate {}
}

/// A string for a CEF struct that CEF fills in for us (an out-parameter). The binding writes
/// back only strings it borrows, and drops owned ones (`CefString::from(&str)`) as empty, so
/// this makes the string with CEF's own allocator and hands it over borrowed: CEF frees it
/// with the struct.
fn cef_owned_string(text: &str) -> CefString {
    // SAFETY: a zeroed cef_string_utf16_t is CEF's empty string; the conversion fills it
    // (allocating with CEF's allocator and setting its dtor) or leaves it empty.
    let mut raw: sys::_cef_string_utf16_t = unsafe { std::mem::zeroed() };
    unsafe { sys::cef_string_utf8_to_utf16(text.as_ptr().cast(), text.len(), &mut raw) };
    CefString::from(raw)
}

wrap_window_delegate! {
    struct BriskWindowDelegate {
        ui: RefCell<Option<BrowserView>>,
    }
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 1280, height: 860 }
        }
        fn minimum_size(&self, _view: Option<&mut View>) -> Size {
            Size { width: 480, height: 320 }
        }
    }
    impl PanelDelegate {}
    impl WindowDelegate {
        /// Linux only (CEF never asks on Windows): the window class and Wayland app id that
        /// match brisk.desktop's StartupWMClass, so the desktop shows Brisk's own icon.
        fn linux_window_properties(
            &self,
            _window: Option<&mut Window>,
            properties: Option<&mut LinuxWindowProperties>,
        ) -> std::os::raw::c_int {
            let Some(p) = properties else { return 0 };
            p.wayland_app_id = cef_owned_string("brisk");
            p.wm_class_name = cef_owned_string("brisk");
            p.wm_class_class = cef_owned_string("Brisk");
            1
        }
        fn on_window_created(&self, window: Option<&mut Window>) {
            let Some(window) = window else { return };
            let Some(ui) = self.ui.borrow_mut().take() else { return };
            window.set_title(Some(&CefString::from("Brisk")));
            if let Some(mut icon) = icon_image(WINDOW_ICON) {
                window.set_window_icon(Some(&mut icon));
            }
            if let Some(mut icon) = icon_image(APP_ICON) {
                window.set_window_app_icon(Some(&mut icon));
            }
            let layout = window.set_to_box_layout(Some(&BoxLayoutSettings {
                horizontal: 0,
                cross_axis_alignment: AxisAlignment::STRETCH,
                ..Default::default()
            }));
            let mut spacer_delegate = SpacerDelegate::new();
            let Some(spacer) = panel_create(Some(&mut spacer_delegate)) else { return };
            window.add_child_view(Some(&mut View::from(&spacer)));
            let Some(body) = panel_create(None) else { return };
            let body_layout = body.set_to_box_layout(Some(&BoxLayoutSettings {
                horizontal: 1,
                cross_axis_alignment: AxisAlignment::STRETCH,
                ..Default::default()
            }));
            window.add_child_view(Some(&mut View::from(&body)));
            if let Some(layout) = &layout {
                layout.set_flex_for_view(Some(&mut View::from(&body)), 1);
            }
            window.show();
            // The overlay goes on after the child views; it can take focus (typing).
            let overlay = window.add_overlay_view(Some(&mut View::from(&ui)), DockingMode::CUSTOM, 1);
            if let Some(o) = &overlay {
                o.set_visible(1);
            }
            let bw = Rc::new(BriskWindow {
                window: window.clone(),
                panel: SidePanel::new(body.clone()),
                body,
                body_layout,
                spacer,
                ui,
                overlay,
                contents: RefCell::new(Vec::new()),
                ui_height: Cell::new(UI_HEIGHT),
            });
            bw.place_overlay();
            WINDOW.with(|w| *w.borrow_mut() = Some(bw));
            crate::app::on_window_ready();
        }

        // The crate's defaults answer "no", which hides the minimize and maximize buttons
        // and stops resizing.
        fn can_resize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }
        fn can_maximize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }
        fn can_minimize(&self, _window: Option<&mut Window>) -> i32 {
            1
        }
        fn can_close(&self, _window: Option<&mut Window>) -> i32 {
            if let Some(c) = crate::controller::current() {
                c.save_session();
            }
            // Destroying the window closes its browsers; the last
            // on_before_close quits the message loop (docs/cef-notes.md).
            1
        }

        fn on_window_destroyed(&self, _window: Option<&mut Window>) {
            WINDOW.with(|w| *w.borrow_mut() = None);
            crate::controller::stop();
        }

        fn window_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Width and height from a PNG's IHDR chunk.
    fn png_size(png: &[u8]) -> Option<(u32, u32)> {
        if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" || &png[12..16] != b"IHDR" {
            return None;
        }
        let w = u32::from_be_bytes(png[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(png[20..24].try_into().ok()?);
        Some((w, h))
    }

    #[test]
    fn icons_are_pngs_of_the_right_size() {
        for (base, set) in [(16.0, WINDOW_ICON), (32.0, APP_ICON)] {
            for (scale, png) in set {
                let px = (base * scale) as u32;
                assert_eq!(png_size(png), Some((px, px)), "scale {scale} of the {base} DIP icon");
            }
        }
    }
}
