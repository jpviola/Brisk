//! The side panel: brisk://panel/ in its own browser view, 360 DIP wide, to the
//! right of the tab content (the content shrinks; it is never covered). The view
//! is created on first open and hidden, not destroyed, when closed.

use crate::handlers::{BriskClient, PendingLoad, Role};
use brisk_core::protocol::PanelTool;
use cef::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub const PANEL_URL: &str = "brisk://panel/";
/// The panel's width, in DIP.
pub const PANEL_WIDTH: i32 = 360;

/// The open tool after a click on `tool`'s button: the open tool's button closes the panel.
pub fn toggled(open: Option<PanelTool>, tool: PanelTool) -> Option<PanelTool> {
    if open == Some(tool) {
        None
    } else {
        Some(tool)
    }
}

pub struct SidePanel {
    /// The horizontal box holding the tab views and this panel's view.
    body: Panel,
    view: RefCell<Option<BrowserView>>,
    open: Cell<Option<PanelTool>>,
}

impl SidePanel {
    pub fn new(body: Panel) -> Self {
        SidePanel { body, view: RefCell::new(None), open: Cell::new(None) }
    }

    /// Opens the panel on `tool`, or closes it if it already shows `tool`.
    /// Returns the tool now open.
    pub fn toggle(&self, tool: PanelTool) -> Option<PanelTool> {
        match toggled(self.open.get(), tool) {
            None => self.close(),
            Some(t) => {
                self.show();
                self.open.set(Some(t));
            }
        }
        self.open.get()
    }

    /// Opens the panel on `tool` (keeps it open if it already shows `tool`).
    pub fn open(&self, tool: PanelTool) {
        self.show();
        self.open.set(Some(tool));
    }

    /// Hides the panel (its page stays loaded).
    pub fn close(&self) {
        self.open.set(None);
        if let Some(view) = self.view.borrow().as_ref() {
            View::from(view).set_visible(0);
        }
        self.body.layout();
    }

    pub fn is_open(&self) -> Option<PanelTool> {
        self.open.get()
    }

    /// The panel's browser, once it has been opened once.
    pub fn browser(&self) -> Option<Browser> {
        self.view.borrow().as_ref().and_then(|v| v.browser())
    }

    fn show(&self) {
        if self.view.borrow().is_none() {
            let pending: PendingLoad = Rc::new(RefCell::new(Some(PANEL_URL.to_string())));
            let mut client = BriskClient::new(Role::Panel, None, pending);
            let mut delegate = PanelViewDelegate::new();
            let Some(view) = browser_view_create(
                Some(&mut client),
                Some(&CefString::from(PANEL_URL)),
                Some(&BrowserSettings::default()),
                None,
                None,
                Some(&mut delegate),
            ) else {
                crate::log("panel: browser_view_create failed");
                return;
            };
            // Last child: tab views are inserted before it, so it stays on the right.
            self.body.add_child_view(Some(&mut View::from(&view)));
            *self.view.borrow_mut() = Some(view);
        }
        if let Some(view) = self.view.borrow().as_ref() {
            View::from(view).set_visible(1);
        }
        self.body.layout();
    }
}

wrap_browser_view_delegate! {
    struct PanelViewDelegate {}
    impl ViewDelegate {
        fn preferred_size(&self, _view: Option<&mut View>) -> Size {
            // Flex 0 in the body's box: the width is kept; the height stretches.
            Size { width: PANEL_WIDTH, height: 1 }
        }
    }
    impl BrowserViewDelegate {
        fn browser_runtime_style(&self) -> RuntimeStyle {
            RuntimeStyle::ALLOY
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_tools_button_closes_the_panel() {
        assert_eq!(toggled(None, PanelTool::Notes), Some(PanelTool::Notes));
        assert_eq!(toggled(Some(PanelTool::Notes), PanelTool::Notes), None);
        assert_eq!(toggled(Some(PanelTool::Notes), PanelTool::Reminders), Some(PanelTool::Reminders));
    }
}
