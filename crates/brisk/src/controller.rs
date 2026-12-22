//! Owns the tab model, history store and settings on the CEF UI thread, and
//! applies interface commands to the window's browsers.

use crate::bridge_browser::{send_to_ui, set_sink, UiMessageSink};
use crate::handlers::keyboard::Shortcut;
use crate::handlers::Role;
use crate::window::{self, BriskWindow};
use brisk_core::input::resolve;
use brisk_core::protocol::{RustMessage, UiMessage};
use brisk_core::settings::Settings;
use brisk_core::storage::Store;
use brisk_core::suggest::suggest;
use brisk_core::tabs::{CloseResult, Tab, TabId, TabModel};
use cef::*;
use std::cell::RefCell;
use std::rc::Rc;

pub const NEW_TAB_URL: &str = "brisk://newtab/";

thread_local! {
    static CONTROLLER: RefCell<Option<Rc<Controller>>> = const { RefCell::new(None) };
}

/// The controller, once the window exists. UI thread only.
pub fn current() -> Option<Rc<Controller>> {
    CONTROLLER.with(|c| c.borrow().clone())
}

/// Milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub struct Controller {
    model: RefCell<TabModel>,
    store: Store,
    settings: RefCell<Settings>,
    /// The last find-in-page text, so repeating it moves to the next match.
    find_text: RefCell<String>,
}

/// History rows fetched per suggestion request (the list shows at most 8 items).
const SUGGEST_HISTORY: usize = 8;

/// Zoom changes by this many Chromium zoom levels per keypress.
const ZOOM_STEP: f64 = 0.5;

/// Routes interface messages to the controller.
struct Sink;

impl UiMessageSink for Sink {
    fn on_ui_message(&self, from: &Browser, msg: UiMessage) {
        if let Some(c) = current() {
            c.handle(from, msg);
        }
    }
}

impl Controller {
    /// Creates the controller and opens the first tab. Call once the window exists.
    pub fn start(store: Store, settings: Settings, first_url: Option<&str>) {
        let c = Rc::new(Controller {
            model: RefCell::new(TabModel::new()),
            store,
            settings: RefCell::new(settings),
            find_text: RefCell::new(String::new()),
        });
        CONTROLLER.with(|slot| *slot.borrow_mut() = Some(c.clone()));
        set_sink(Rc::new(Sink));
        c.new_tab(first_url);
    }

    fn window(&self) -> Option<Rc<BriskWindow>> {
        window::current()
    }

    pub fn handle(&self, from: &Browser, msg: UiMessage) {
        match msg {
            UiMessage::Ready => self.push_state(),
            UiMessage::NewTab => self.new_tab(None),
            UiMessage::Navigate { input } => {
                // From a new-tab page, navigate that page's own tab.
                let target = self.tab_for_browser(from.identifier()).or_else(|| self.model.borrow().active());
                if let Some(id) = target {
                    self.navigate(id, &input);
                }
            }
            UiMessage::CloseTab { tab_id } => self.close_tab(tab_id),
            UiMessage::ActivateTab { tab_id } => self.activate(tab_id),
            UiMessage::MoveTab { tab_id, to_index } => {
                self.model.borrow_mut().move_tab(tab_id, to_index);
                self.push_state();
            }
            UiMessage::Back => self.with_active_browser(|b| b.go_back()),
            UiMessage::Forward => self.with_active_browser(|b| b.go_forward()),
            UiMessage::Reload => self.with_active_browser(|b| b.reload()),
            UiMessage::Stop => self.with_active_browser(|b| b.stop_load()),
            UiMessage::SetUiHeight { px } => {
                if let Some(w) = self.window() {
                    w.set_ui_height(px);
                }
            }
            UiMessage::Find { text, forward } => {
                let find_next = *self.find_text.borrow() == text;
                *self.find_text.borrow_mut() = text.clone();
                self.with_active_browser(|b| {
                    if let Some(host) = b.host() {
                        if !find_next {
                            // A new text would otherwise start from the old active
                            // match; start from the top of the page instead.
                            host.stop_finding(1);
                        }
                        host.find(Some(&CefString::from(text.as_str())), forward as i32, 0, find_next as i32);
                    }
                });
            }
            UiMessage::StopFind => {
                self.stop_find();
                let active = self.model.borrow().active();
                if let (Some(w), Some(id)) = (self.window(), active) {
                    w.focus_content(id);
                }
            }
            UiMessage::Suggest { text } => self.suggest(text),
            // The new-tab page (Task 12).
            UiMessage::NewtabReady => {}
        }
    }

    /// Answers the address bar: open tabs, then history, then "Search for …".
    fn suggest(&self, text: String) {
        let history = self.store.search_history(&text, SUGGEST_HISTORY).unwrap_or_else(|e| {
            crate::log(&format!("search_history failed: {e}"));
            Vec::new()
        });
        let template = self.settings.borrow().search_template.clone();
        let items = {
            let m = self.model.borrow();
            suggest(&text, m.tabs(), &history, &template)
        };
        self.send(&RustMessage::Suggestions { text, items });
    }

    /// Runs a keyboard shortcut. Returns false when the key should go on to the
    /// page (Esc while nothing is loading, or Esc in the top bar).
    pub fn shortcut(&self, s: Shortcut, from: Role) -> bool {
        let active = self.model.borrow().active();
        match s {
            Shortcut::FocusAddress => self.focus_address_bar(),
            Shortcut::NewTab => self.new_tab(None),
            Shortcut::CloseTab => {
                if let Some(id) = active {
                    self.close_tab(id);
                }
            }
            Shortcut::NextTab | Shortcut::PrevTab | Shortcut::GoToTab(_) => {
                let target = {
                    let m = self.model.borrow();
                    match s {
                        Shortcut::NextTab => m.next(),
                        Shortcut::PrevTab => m.prev(),
                        Shortcut::GoToTab(n) => m.nth(n),
                        _ => None,
                    }
                };
                if let Some(id) = target {
                    self.activate(id);
                }
            }
            Shortcut::ReopenClosed => {
                let reopened = self.model.borrow_mut().reopen_closed(now_ms());
                if let Some(id) = reopened {
                    self.show(id);
                    self.push_state();
                }
            }
            Shortcut::Back => self.with_active_browser(|b| b.go_back()),
            Shortcut::Forward => self.with_active_browser(|b| b.go_forward()),
            Shortcut::Reload => self.with_active_browser(|b| b.reload()),
            Shortcut::StopOrEscape => {
                // Esc belongs to the top bar (closing suggestions) and to pages,
                // unless the page is still loading.
                let loading = active.and_then(|id| self.model.borrow().get(id).map(|t| t.loading)).unwrap_or(false);
                if from == Role::Ui || !loading {
                    return false;
                }
                self.with_active_browser(|b| b.stop_load());
            }
            Shortcut::Find => {
                if let Some(w) = self.window() {
                    w.focus_ui();
                }
                self.send(&RustMessage::ShowFind);
            }
            Shortcut::ZoomIn | Shortcut::ZoomOut | Shortcut::ZoomReset => self.with_active_browser(|b| {
                if let Some(host) = b.host() {
                    let level = match s {
                        Shortcut::ZoomIn => host.zoom_level() + ZOOM_STEP,
                        Shortcut::ZoomOut => host.zoom_level() - ZOOM_STEP,
                        _ => 0.0,
                    };
                    host.set_zoom_level(level);
                }
            }),
        }
        true
    }

    fn focus_address_bar(&self) {
        if let Some(w) = self.window() {
            w.focus_ui();
        }
        self.send(&RustMessage::FocusAddressBar);
    }

    /// A new search reports matches with no active one; step to the first match
    /// so it is selected as you type (as in Chrome).
    pub fn find_select_first(&self) {
        let text = self.find_text.borrow().clone();
        if text.is_empty() {
            return;
        }
        self.with_active_browser(|b| {
            if let Some(host) = b.host() {
                host.find(Some(&CefString::from(text.as_str())), 1, 0, 1);
            }
        });
    }

    fn stop_find(&self) {
        self.find_text.borrow_mut().clear();
        self.with_active_browser(|b| {
            if let Some(host) = b.host() {
                host.stop_finding(1);
            }
        });
    }

    /// Opens a tab at the end and activates it. `None` opens the new-tab page and
    /// focuses the address bar.
    pub fn new_tab(&self, url: Option<&str>) {
        let target = url.unwrap_or(NEW_TAB_URL);
        let id = self.model.borrow_mut().open(target, true, now_ms());
        if let Some(w) = self.window() {
            w.add_content(id, target);
            w.show_content(id);
        }
        self.push_state();
        if url.is_none() {
            self.focus_address_bar();
        }
    }

    /// Opens a tab right after `opener` (popups, `target=_blank`).
    pub fn open_after(&self, opener: TabId, url: &str, activate: bool) {
        let id = self.model.borrow_mut().open_after(opener, url, activate, now_ms());
        if let Some(w) = self.window() {
            w.add_content(id, url);
            if activate {
                w.show_content(id);
            }
        }
        self.push_state();
    }

    pub fn close_tab(&self, id: TabId) {
        let result = self.model.borrow_mut().close(id);
        crate::log(&format!("close tab {id}: {result:?}"));
        let Some(w) = self.window() else { return };
        match result {
            CloseResult::NotFound => return,
            CloseResult::WasLast => {
                // Closing the window closes every browser and quits.
                w.close();
                crate::log("window close requested");
                return;
            }
            CloseResult::Activated(next) => {
                w.remove_content(id);
                if let Some(next) = next {
                    self.show(next);
                }
            }
        }
        self.push_state();
    }

    pub fn activate(&self, id: TabId) {
        if self.model.borrow().active() != Some(id) {
            self.stop_find();
        }
        if self.model.borrow_mut().activate(id, now_ms()).is_none() {
            return;
        }
        self.show(id);
        self.push_state();
    }

    /// Shows a tab, creating its page first if it has none (asleep or new).
    fn show(&self, id: TabId) {
        let Some(w) = self.window() else { return };
        if !w.has_content(id) {
            let url = self.model.borrow().get(id).map(|t| t.url.clone()).unwrap_or_else(|| NEW_TAB_URL.into());
            w.add_content(id, &url);
        }
        w.show_content(id);
    }

    pub fn navigate_active(&self, input: &str) {
        let active = self.model.borrow().active();
        if let Some(id) = active {
            self.navigate(id, input);
        }
    }

    fn navigate(&self, id: TabId, input: &str) {
        let template = self.settings.borrow().search_template.clone();
        let Some(url) = resolve(input, &template) else { return };
        if let Some(w) = self.window() {
            w.load(id, &url);
            w.focus_content(id);
        }
    }

    pub fn tab_for_browser(&self, browser_id: i32) -> Option<TabId> {
        self.window()?.tab_for_browser(browser_id)
    }

    fn with_active_browser(&self, f: impl FnOnce(&Browser)) {
        let active = self.model.borrow().active();
        if let Some(b) = active.and_then(|id| self.window()?.content_browser(id)) {
            f(&b);
        }
    }

    /// Sends the whole tab list to the top bar.
    pub fn push_state(&self) {
        let (tabs, active_tab_id) = {
            let m = self.model.borrow();
            (m.tabs().to_vec(), m.active())
        };
        self.send(&RustMessage::State { tabs, active_tab_id });
    }

    /// Changes one tab and tells the top bar.
    pub fn update_tab(&self, id: TabId, f: impl FnOnce(&mut Tab)) {
        let tab = {
            let mut m = self.model.borrow_mut();
            m.update(id, f);
            m.get(id).cloned()
        };
        if let Some(tab) = tab {
            self.send(&RustMessage::TabUpdated { tab });
        }
    }

    /// Records a finished main-frame load in history.
    pub fn record_visit(&self, id: TabId, url: &str) {
        let title = self.model.borrow().get(id).map(|t| t.title.clone()).unwrap_or_default();
        if let Err(e) = self.store.record_visit(url, &title, now_ms()) {
            crate::log(&format!("record_visit failed: {e}"));
        }
    }

    /// Keeps the history title in step once the page reports it.
    pub fn record_title(&self, url: &str, title: &str) {
        let _ = self.store.update_title(url, title);
    }

    pub fn send(&self, msg: &RustMessage) {
        if let Some(ui) = self.window().and_then(|w| w.ui_browser()) {
            send_to_ui(&ui, msg);
        }
    }
}
