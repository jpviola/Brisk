//! Owns the tab model, history store and settings on the CEF UI thread, and
//! applies interface commands to the window's browsers.

use crate::bridge_browser::{send_to_ui, set_sink, UiMessageSink};
use crate::handlers::keyboard::Shortcut;
use crate::handlers::Role;
use crate::window::{self, BriskWindow};
use crate::family_runtime::with_runtime;
use brisk_core::family::matcher::BlockReason;
use brisk_core::input::resolve;
use brisk_core::protocol::{open_url_allowed, PanelTool, RustMessage, Tool, UiMessage};
use brisk_core::settings::Settings;
use brisk_core::debounce::Debouncer;
use brisk_core::storage::{Session, SessionTab, Store};
use brisk_core::l10n::Lang;
use brisk_core::suggest::suggest;
use brisk_core::tabs::{CloseResult, Tab, TabId, TabModel};
use brisk_core::tools::notes::{export_file_name, export_notes};
use brisk_core::tools::reminders::ReminderError;
use brisk_core::tools::{page_key, PageRef};
use cef::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub const NEW_TAB_URL: &str = "brisk://newtab/";
pub const SETUP_URL: &str = "brisk://setup/";
pub const FAMILY_URL: &str = "brisk://family/";
pub const DRAW_URL: &str = "brisk://draw/";
pub const PDF_URL: &str = "brisk://pdf/";

thread_local! {
    static CONTROLLER: RefCell<Option<Rc<Controller>>> = const { RefCell::new(None) };
}

/// The controller, once the window exists. UI thread only.
pub fn current() -> Option<Rc<Controller>> {
    CONTROLLER.with(|c| c.borrow().clone())
}

/// Drops the controller (window gone); repeating ticks stop.
pub fn stop() {
    CONTROLLER.with(|c| *c.borrow_mut() = None);
}

/// Milliseconds since the Unix epoch.
/// The block screen's address: the blocked domain and why, for the page's wording.
pub fn block_page_url(domain: &str, reason: BlockReason) -> String {
    format!(
        "brisk://blocked/?domain={}&reason={}",
        url::form_urlencoded::byte_serialize(domain.as_bytes()).collect::<String>(),
        reason.as_str()
    )
}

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
    /// Session saves: at most once per second, only after a change.
    saver: RefCell<Debouncer>,
    /// Background tabs asked whether they play sound, awaiting the answer.
    sleep_probes: RefCell<HashSet<TabId>>,
    /// First-run setup is pending: only the setup page may show.
    setup: Cell<bool>,
    /// The URL each tab's block screen stands in for, reloaded after "Ask a parent".
    blocked_urls: RefCell<HashMap<TabId, String>>,
    /// The panel's reminders view has loaded (it stays loaded once it has).
    reminders_ready: Cell<bool>,
    /// A reminder to highlight once the reminders view is ready (opened from a toast).
    reminder_focus: Cell<Option<i64>>,
    /// The badge count last sent to the top bar.
    badge: Cell<Option<u32>>,
}

/// How often the session-save check runs.
const SAVE_TICK_MS: i64 = 1_000;
/// How often background tabs are checked for sleep.
const SLEEP_TICK_MS: i64 = 60_000;
/// How often reminders that became due move to "Missed or due" and the badge updates.
const REMINDER_TICK_MS: i64 = 30_000;
/// Most reminders in the panel's Done list.
const DONE_REMINDERS: usize = 50;

/// History rows fetched per suggestion request (the list shows at most 8 items).
const MOST_VISITED: usize = 8;
const SUGGEST_HISTORY: usize = 8;

/// Deleted notes can be brought back for a day, then go for good (at the next start).
const NOTE_UNDO_MS: u64 = 86_400_000;
/// Most notes in one "All notes" search result.
const NOTE_RESULTS: usize = 500;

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
    /// Creates the controller and restores the last session (or opens a new tab).
    /// `first_url` (debug --start-url) skips the restore. Call once the window exists.
    /// While setup is pending (see `FamilyRuntime::needs_setup`) the session isn't restored
    /// and the only tab shows the setup page. `reminder` (from a toast click) opens the
    /// reminders panel on that reminder.
    pub fn start(store: Store, settings: Settings, first_url: Option<&str>, reminder: Option<i64>) {
        // Fail closed: no runtime means setup can't finish, so nothing else opens either.
        let setup = with_runtime(|rt| rt.needs_setup()).unwrap_or(true);
        let first_url = if setup { Some(crate::portable::setup_url()) } else { first_url };
        let session = if first_url.is_none() { store.load_session().unwrap_or(None) } else { None };
        if let Err(e) = store.purge_deleted(now_ms().saturating_sub(NOTE_UNDO_MS)) {
            crate::log(&format!("purge_deleted failed: {e}"));
        }
        let c = Rc::new(Controller {
            model: RefCell::new(TabModel::new()),
            store,
            settings: RefCell::new(settings),
            find_text: RefCell::new(String::new()),
            saver: RefCell::new(Debouncer::new(SAVE_TICK_MS as u64)),
            sleep_probes: RefCell::new(HashSet::new()),
            setup: Cell::new(setup),
            blocked_urls: RefCell::new(HashMap::new()),
            reminders_ready: Cell::new(false),
            reminder_focus: Cell::new(None),
            badge: Cell::new(None),
        });
        CONTROLLER.with(|slot| *slot.borrow_mut() = Some(c.clone()));
        set_sink(Rc::new(Sink));
        match session {
            Some(session) => {
                let tabs = session.tabs.into_iter().map(|t| (t.url, t.title)).collect();
                *c.model.borrow_mut() = TabModel::restore(tabs, session.active_index, now_ms());
                // Only the active tab gets a page; the rest wake when clicked.
                let active = c.model.borrow().active();
                if let Some(id) = active {
                    c.show(id);
                }
                c.push_state();
            }
            None => c.new_tab(first_url),
        }
        if let Some(id) = reminder {
            c.open_reminder(id);
        }
        post_tick(Tick::Save, SAVE_TICK_MS);
        post_tick(Tick::Sleep, SLEEP_TICK_MS);
        post_tick(Tick::Reminders, REMINDER_TICK_MS);
    }

    /// Brisk was started again while running: come to the front, and open a reminder if
    /// the start came from a toast. A repeated activation shows the same thing again.
    pub fn on_relaunch(&self, reminder: Option<i64>) {
        if let Some(w) = self.window() {
            w.bring_to_front();
        }
        if let Some(id) = reminder {
            self.open_reminder(id);
        }
    }

    /// Opens the reminders panel with reminder `id` highlighted. Not while setup is pending.
    pub fn open_reminder(&self, id: i64) {
        if self.setup.get() {
            return;
        }
        let Some(w) = self.window() else { return };
        w.show_panel(PanelTool::Reminders);
        self.push_panel_state();
        self.send_active_page();
        if self.reminders_ready.get() {
            self.send_reminders(Some(id));
        } else {
            self.reminder_focus.set(Some(id));
        }
    }

    /// Sends the three reminder lists to the panel, once its reminders view is ready.
    fn send_reminders(&self, focus: Option<i64>) {
        if !self.reminders_ready.get() {
            return;
        }
        let Some(panel) = self.window().and_then(|w| w.panel_browser()) else { return };
        let now = now_ms();
        let msg = RustMessage::Reminders {
            due: self.store.due_unfinished(now),
            upcoming: self.store.upcoming(now),
            done: self.store.done_reminders(DONE_REMINDERS),
            focus,
        };
        send_to_ui(&panel, &msg);
    }

    /// Sends the missed-or-due count to the top bar if it changed (or `force`).
    fn send_badge(&self, force: bool) {
        let count = self.store.due_unfinished(now_ms()).len().min(u32::MAX as usize) as u32;
        if force || self.badge.get() != Some(count) {
            self.badge.set(Some(count));
            self.send(&RustMessage::ReminderBadge { count });
        }
    }

    /// After any reminder change: the panel's lists and the badge.
    fn reminders_changed(&self) {
        self.send_reminders(None);
        self.send_badge(false);
    }

    /// Tells the panel why an add or edit was refused (and logs database errors).
    fn refuse_reminder(&self, from: &Browser, e: ReminderError) {
        if let ReminderError::Db(detail) = &e {
            crate::log(&format!("reminder not saved: {detail}"));
        }
        send_to_ui(from, &RustMessage::ReminderRefused { reason: crate::l10n_runtime::with(|w| e.message(w)) });
    }

    /// Writes the session now (window closing).
    pub fn save_session(&self) {
        let session = {
            let m = self.model.borrow();
            let tabs: Vec<SessionTab> = m.tabs().iter().map(|t| SessionTab { url: t.url.clone(), title: t.title.clone() }).collect();
            let active_index = m.active().and_then(|id| m.tabs().iter().position(|t| t.id == id)).unwrap_or(0);
            Session { tabs, active_index }
        };
        if let Err(e) = self.store.save_session(&session) {
            crate::log(&format!("save_session failed: {e}"));
        }
    }

    fn on_tick(&self, tick: Tick) {
        match tick {
            Tick::Save => {
                if self.saver.borrow_mut().should_fire(now_ms()) {
                    self.save_session();
                }
            }
            Tick::Sleep => self.check_sleep(),
            Tick::Reminders => {
                // A reminder that just became due moves lists and changes the count.
                let before = self.badge.get();
                self.send_badge(false);
                if self.badge.get() != before {
                    self.send_reminders(None);
                }
            }
        }
    }

    /// Asks each background tab that has been idle long enough whether it plays
    /// sound; `on_media_reply` puts the silent ones to sleep.
    fn check_sleep(&self) {
        let timeout = self.settings.borrow().sleep_timeout_minutes as u64 * 60_000;
        // `audible` is only as fresh as the last probe: ask again every tick.
        let ids: Vec<TabId> = self.model.borrow().tabs().iter().filter(|t| t.audible).map(|t| t.id).collect();
        for id in ids {
            self.model.borrow_mut().update(id, |t| t.audible = false);
        }
        // A PDF page holds its open document only in memory: it never sleeps.
        let candidates: Vec<TabId> = {
            let m = self.model.borrow();
            m.tabs_to_sleep(now_ms(), timeout).into_iter().filter(|id| m.get(*id).is_some_and(|t| !t.url.starts_with(PDF_URL))).collect()
        };
        let Some(w) = self.window() else { return };
        for id in candidates {
            if let Some(b) = w.content_browser(id) {
                self.sleep_probes.borrow_mut().insert(id);
                crate::media::send_probe(&b);
            }
        }
    }

    /// A tab answered the sleep probe.
    pub fn on_media_reply(&self, id: TabId, playing: bool) {
        if !self.sleep_probes.borrow_mut().remove(&id) {
            return;
        }
        self.update_tab(id, |t| t.audible = playing);
        // Still a candidate? (It may have been activated meanwhile.)
        let timeout = self.settings.borrow().sleep_timeout_minutes as u64 * 60_000;
        let still = self.model.borrow().tabs_to_sleep(now_ms(), timeout).contains(&id);
        if playing || !still {
            return;
        }
        if let Some(w) = self.window() {
            w.remove_content(id);
        }
        self.model.borrow_mut().set_asleep(id, true);
        self.update_tab(id, |_| {});
        crate::log(&format!("tab {id} asleep"));
    }

    fn window(&self) -> Option<Rc<BriskWindow>> {
        window::current()
    }

    pub fn handle(&self, from: &Browser, msg: UiMessage) {
        match msg {
            UiMessage::Ready => {
                let ms = crate::START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
                crate::log(&format!("ui ready after {ms} ms"));
                self.push_state();
                self.push_panel_state();
                self.send(&self.language_message());
                self.send_badge(true);
                crate::updater::offer();
            }
            UiMessage::NewTab
            | UiMessage::Navigate { .. }
            | UiMessage::OpenFamily
            | UiMessage::SuggestRating { .. }
            | UiMessage::AddDesktopShortcut
            | UiMessage::TogglePanel { .. }
            | UiMessage::OpenTool { .. }
            | UiMessage::OpenUrl { .. }
            | UiMessage::EditPdf
            | UiMessage::UpdateDownload
            | UiMessage::AllowAdsWithPin { .. }
                if self.setup.get() => {}
            UiMessage::TogglePanel { tool } => {
                let Some(w) = self.window() else { return };
                if w.toggle_panel(tool).is_none() {
                    // The panel may have had keyboard focus.
                    if let Some(id) = self.model.borrow().active() {
                        w.focus_content(id);
                    }
                }
                self.push_panel_state();
                self.send_active_page();
            }
            UiMessage::OpenTool { tool } => self.new_tab(Some(match tool {
                Tool::Draw => DRAW_URL,
                Tool::Pdf => PDF_URL,
            })),
            UiMessage::PanelReady => {
                self.push_panel_state();
                self.send_active_page();
            }
            UiMessage::EditPdf => {
                let active = self.model.borrow().active();
                let Some(id) = active else { return };
                let url = match self.model.borrow().get(id) {
                    Some(tab) if tab.is_pdf => tab.url.clone(),
                    _ => return,
                };
                if let Some(b) = self.window().and_then(|w| w.content_browser(id)) {
                    crate::pdf_bridge::edit_pdf(&b, &url);
                }
            }
            msg @ (UiMessage::PdfReady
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
            | UiMessage::PdfClose { .. }) => crate::pdf_bridge::handle(from, msg),
            UiMessage::SaveNote { key, id, attach, text, url, title } => {
                let page = if !attach || id.is_some() {
                    None
                } else if let Some(url) = url {
                    page_key(&url).map(|p| PageRef { title, ..p })
                } else {
                    self.active_page_ref()
                };
                let empty = text.trim().is_empty();
                match self.store.save_note(id, page.as_ref(), &text, now_ms()) {
                    // Empty text deleted the note (or stored nothing): no "too long" reply.
                    Ok(None) if empty => {}
                    Ok(note) => send_to_ui(from, &RustMessage::NoteSaved { key, note }),
                    Err(e) => crate::log(&format!("save_note failed: {e}")),
                }
                self.send_page_notes();
            }
            UiMessage::DeleteNote { id } => {
                if let Err(e) = self.store.delete_note(id, now_ms()) {
                    crate::log(&format!("delete_note failed: {e}"));
                }
                self.send_page_notes();
            }
            UiMessage::UndeleteNote { id } => {
                if let Err(e) = self.store.undelete_note(id) {
                    crate::log(&format!("undelete_note failed: {e}"));
                }
                self.send_page_notes();
            }
            UiMessage::SearchNotes { text } => {
                let items = self.store.search_notes(&text, NOTE_RESULTS);
                send_to_ui(from, &RustMessage::NoteResults { text, items });
            }
            UiMessage::ExportNotes { format } => {
                let now = now_ms();
                let body = crate::l10n_runtime::with(|w| export_notes(&self.store.all_notes(), format, w));
                let Some(dir) = dirs::download_dir() else {
                    crate::log("export: no Downloads folder");
                    return;
                };
                let path = brisk_core::files::unique_path(&dir, &crate::l10n_runtime::with(|w| export_file_name(format, now, w)));
                match std::fs::write(&path, body) {
                    Ok(()) => {
                        let file_name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        send_to_ui(from, &RustMessage::Exported { file_name });
                    }
                    Err(e) => crate::log(&format!("export failed: {e}")),
                }
            }
            UiMessage::DrawReady => send_to_ui(from, &RustMessage::Drawings { items: self.store.list_drawings() }),
            UiMessage::CreateDrawing { name } => {
                let info = self.store.create_drawing(&name, now_ms());
                if info.id == 0 {
                    crate::log("create_drawing failed");
                    return;
                }
                send_to_ui(from, &RustMessage::DrawingCreated { info });
            }
            UiMessage::RenameDrawing { id, name } => {
                self.store.rename_drawing(id, &name);
                send_to_ui(from, &RustMessage::Drawings { items: self.store.list_drawings() });
            }
            UiMessage::DeleteDrawing { id } => {
                self.store.delete_drawing(id);
                send_to_ui(from, &RustMessage::Drawings { items: self.store.list_drawings() });
            }
            UiMessage::RemindersReady => {
                self.reminders_ready.set(true);
                self.send_reminders(self.reminder_focus.take());
            }
            UiMessage::AddReminder { title, due_ms, attach, url, page_title } => {
                let page = if !attach {
                    None
                } else if let Some(url) = url {
                    page_key(&url).map(|p| PageRef { title: page_title, ..p })
                } else {
                    self.active_page_ref()
                };
                match self.store.add_reminder(&title, due_ms, page.as_ref(), now_ms()) {
                    Ok(r) => {
                        crate::notify::schedule(&r);
                        self.reminders_changed();
                    }
                    Err(e) => self.refuse_reminder(from, e),
                }
            }
            UiMessage::UpdateReminder { id, title, due_ms } => match self.store.update_reminder(id, &title, due_ms, now_ms()) {
                // Rescheduling replaces the old toast (same tag).
                Ok(r) => {
                    crate::notify::schedule(&r);
                    self.reminders_changed();
                }
                Err(e) => {
                    self.refuse_reminder(from, e);
                    self.reminders_changed();
                }
            },
            UiMessage::SetReminderDone { id, done } => {
                if let Err(e) = self.store.set_done(id, done) {
                    crate::log(&format!("set_done failed: {e}"));
                }
                match self.store.reminder(id) {
                    // Not done again and still ahead: it gets its toast back.
                    Some(r) if !r.done && r.due_ms > now_ms() => crate::notify::schedule(&r),
                    _ => crate::notify::unschedule(id),
                }
                self.reminders_changed();
            }
            UiMessage::DeleteReminder { id } => {
                if let Err(e) = self.store.delete_reminder(id) {
                    crate::log(&format!("delete_reminder failed: {e}"));
                }
                crate::notify::unschedule(id);
                self.reminders_changed();
            }
            UiMessage::OpenUrl { url } => {
                if !open_url_allowed(&url) {
                    crate::log("panel: openUrl ignored (not http, https or file)");
                    return;
                }
                let active = self.model.borrow().active();
                match active {
                    Some(id) => self.open_after(id, &url, true),
                    None => self.new_tab(Some(&url)),
                }
            }
            UiMessage::NewTab => self.new_tab(None),
            UiMessage::UpdateNow => crate::updater::install(),
            UiMessage::UpdateLater => crate::updater::later(&crate::data_dir()),
            UiMessage::UpdateDownload => {
                if let Some(url) = crate::updater::release_page_url() {
                    self.new_tab(Some(&url));
                }
            }
            UiMessage::OpenFamily => self.new_tab(Some(FAMILY_URL)),
            UiMessage::AddDesktopShortcut => match std::env::current_exe() {
                Ok(exe) => crate::notify::add_desktop_shortcut(exe),
                Err(e) => crate::log(&format!("desktop shortcut: can't find brisk.exe: {e}")),
            },
            UiMessage::SuggestRating { domain } => {
                if let Some(url) = crate::trust_runtime::suggest_url(&domain) {
                    self.new_tab(Some(&url));
                }
            }
            UiMessage::SetLanguage { lang } => {
                // An unknown code counts as "follow Windows".
                let choice = lang.as_deref().and_then(Lang::from_code);
                let now = crate::l10n_runtime::set(choice);
                self.settings.borrow_mut().language = choice.map(|l| l.code().to_string());
                self.save_settings();
                crate::log(&format!("l10n: switched to {} (chosen {:?})", now.code(), choice.map(Lang::code)));
                let msg = self.language_message();
                self.send(&msg);
                // Also the page that asked, the side panel (never reloaded) and, during first run,
                // the setup tab: the pages that relabel at once.
                let w = self.window();
                let ui = w.as_ref().and_then(|w| w.ui_browser()).map(|b| b.identifier());
                let panel = w.as_ref().and_then(|w| w.panel_browser());
                let active = self.model.borrow().active();
                let setup_tab = if self.setup.get() { active.and_then(|id| w.as_ref().and_then(|w| w.content_browser(id))) } else { None };
                let candidates: Vec<Browser> = [Some(from.clone()), panel.clone(), setup_tab.clone()].into_iter().flatten().collect();
                for id in language_recipients(ui, from.identifier(), panel.map(|b| b.identifier()), setup_tab.map(|b| b.identifier())) {
                    if let Some(b) = candidates.iter().find(|b| b.identifier() == id) {
                        send_to_ui(b, &msg);
                    }
                }
                self.push_state();
            }
            UiMessage::HideToolsHint => {
                self.settings.borrow_mut().tools_hint_shown = true;
                self.save_settings();
            }
            UiMessage::Navigate { input } => {
                // From a new-tab page, navigate that page's own tab.
                let target = self.tab_for_browser(from.identifier()).or_else(|| self.model.borrow().active());
                if let Some(id) = target {
                    self.navigate(id, &input);
                }
            }
            UiMessage::CloseTab { tab_id } => self.close_tab(tab_id),
            UiMessage::ActivateTab { tab_id } => {
                let t = std::time::Instant::now();
                let awake = self.window().is_some_and(|w| w.has_content(tab_id));
                self.activate(tab_id);
                crate::log(&format!("tab switch ({}) took {} us", if awake { "awake" } else { "asleep" }, t.elapsed().as_micros()));
            }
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
            // The new-tab page asks for its tiles; answer that page, not the top bar.
            UiMessage::NewtabReady => {
                let items = self.store.most_visited(MOST_VISITED).unwrap_or_else(|e| {
                    crate::log(&format!("most_visited failed: {e}"));
                    Vec::new()
                });
                let show_tools_hint = !self.settings.borrow().tools_hint_shown;
                send_to_ui(from, &RustMessage::MostVisited { items, show_tools_hint });
            }
            UiMessage::SetPin { pin, age_group } => {
                match with_runtime(|rt| rt.complete_setup(&pin, age_group, now_ms())) {
                    Some(Ok(())) => {
                        send_to_ui(from, &RustMessage::PinSet);
                        self.setup.set(false);
                        if let (Some(w), Some(tab)) = (self.window(), self.tab_for_browser(from.identifier())) {
                            w.load(tab, NEW_TAB_URL);
                        }
                    }
                    other => {
                        crate::log(&format!("setup refused: {other:?}"));
                        send_to_ui(from, &RustMessage::PinRejected { retry_at_ms: None });
                    }
                }
            }
            UiMessage::UnlockFamily { pin } => {
                let result = with_runtime(|rt| rt.unlock(&pin, from.identifier(), now_ms()).map(|t| (t, rt.view())));
                send_to_ui(from, &match result.unwrap_or(Err(None)) {
                    Ok((token, view)) => RustMessage::FamilyUnlocked { token, view },
                    Err(retry_at_ms) => RustMessage::PinRejected { retry_at_ms },
                });
            }
            UiMessage::UpdateFamily { token, change } => {
                let view = with_runtime(|rt| rt.apply_with_token(&token, from.identifier(), change, now_ms()).then(|| rt.view())).flatten();
                if view.is_some() {
                    self.refresh_shield();
                }
                send_to_ui(from, &match view {
                    Some(view) => RustMessage::FamilyUnlocked { token, view },
                    // Expired or unknown token: the page goes back to the PIN pad.
                    None => RustMessage::PinRejected { retry_at_ms: None },
                });
            }
            UiMessage::ChangePin { token, new_pin } => {
                let ok = with_runtime(|rt| rt.change_pin(&token, from.identifier(), &new_pin, now_ms())).unwrap_or(false);
                send_to_ui(from, &if ok { RustMessage::PinSet } else { RustMessage::PinRejected { retry_at_ms: None } });
            }
            UiMessage::AllowDomain { pin, domain, duration } => {
                match with_runtime(|rt| rt.allow_with_pin(&pin, &domain, duration, now_ms())).unwrap_or(Err(None)) {
                    Ok(()) => {
                        send_to_ui(from, &RustMessage::DomainAllowed);
                        if let Some(tab) = self.tab_for_browser(from.identifier()) {
                            let url = self.blocked_urls.borrow_mut().remove(&tab);
                            if let (Some(w), Some(url)) = (self.window(), url) {
                                w.load(tab, &url);
                            }
                        }
                    }
                    Err(retry_at_ms) => send_to_ui(from, &RustMessage::PinRejected { retry_at_ms }),
                }
            }
            UiMessage::AllowAdsWithPin { pin, domain } => {
                match with_runtime(|rt| rt.allow_ads_with_pin(&pin, &domain, now_ms())).unwrap_or(Err(None)) {
                    Ok(()) => {
                        send_to_ui(from, &RustMessage::AdsAllowed);
                        self.refresh_shield();
                        self.with_active_browser(|b| b.reload());
                    }
                    Err(retry_at_ms) => send_to_ui(from, &RustMessage::PinRejected { retry_at_ms }),
                }
            }
        }
    }

    /// Recomputes every tab's Shield state after the Shield settings changed.
    fn refresh_shield(&self) {
        let ids: Vec<(TabId, String)> = self.model.borrow().tabs().iter().map(|t| (t.id, t.url.clone())).collect();
        for (id, url) in ids {
            let state = crate::shield_runtime::tab_state(&url);
            if self.model.borrow().get(id).is_some_and(|t| t.shield != state) {
                self.update_tab(id, |t| t.shield = state);
            }
        }
    }

    /// First-run setup is pending (content may show only the setup page).
    pub fn setup_pending(&self) -> bool {
        self.setup.get()
    }

    /// Answers the address bar: open tabs, then history, then "Search for …".
    fn suggest(&self, text: String) {
        let history = self.store.search_history(&text, SUGGEST_HISTORY).unwrap_or_else(|e| {
            crate::log(&format!("search_history failed: {e}"));
            Vec::new()
        });
        let template = self.search_template();
        let items = {
            let m = self.model.borrow();
            crate::l10n_runtime::with(|w| suggest(&text, m.tabs(), &history, &template, w))
        };
        self.send(&RustMessage::Suggestions { text, items });
    }

    /// Runs a keyboard shortcut. Returns false when the key should go on to the
    /// page (Esc while nothing is loading, or Esc in the top bar).
    pub fn shortcut(&self, s: Shortcut, from: Role) -> bool {
        let active = self.model.borrow().active();
        match s {
            Shortcut::FocusAddress => self.focus_address_bar(),
            Shortcut::DevTools => {}
            Shortcut::NewTab | Shortcut::ReopenClosed | Shortcut::Family if self.setup.get() => {}
            Shortcut::NewTab => self.new_tab(None),
            Shortcut::Family => self.new_tab(Some(FAMILY_URL)),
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
                if from != Role::Content || !loading {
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
        self.open_tab(url.unwrap_or(NEW_TAB_URL));
        if url.is_none() {
            self.focus_address_bar();
        }
    }

    /// Opens `url` in a new active tab at the end and returns the tab.
    pub fn open_tab(&self, url: &str) -> TabId {
        let id = self.model.borrow_mut().open(url, true, now_ms());
        if let Some(w) = self.window() {
            w.add_content(id, url);
            w.show_content(id);
        }
        self.push_state();
        id
    }

    /// Opens a tab right after `opener` (popups, `target=_blank`).
    pub fn open_after(&self, opener: TabId, url: &str, activate: bool) {
        if self.setup.get() {
            return;
        }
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
        self.blocked_urls.borrow_mut().remove(&id);
        crate::log(&format!("close tab {id}: {result:?}"));
        let Some(w) = self.window() else { return };
        match result {
            CloseResult::NotFound => return,
            CloseResult::WasLast => {
                self.save_session();
                // Closing the window closes every browser and quits.
                w.close();
                crate::log("window close requested");
                return;
            }
            CloseResult::Activated(next) => {
                if let Some(b) = w.content_browser(id) {
                    crate::pdf_bridge::page_gone(b.identifier());
                }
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
            // It has a page again (a reopened or restored tab starts asleep).
            self.model.borrow_mut().set_asleep(id, false);
        }
        w.show_content(id);
        // The previous page may have had keyboard focus (and may be gone).
        w.focus_content(id);
    }

    pub fn navigate_active(&self, input: &str) {
        let active = self.model.borrow().active();
        if let Some(id) = active {
            self.navigate(id, input);
        }
    }

    fn navigate(&self, id: TabId, input: &str) {
        let template = self.search_template();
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

    /// Sends the whole tab list to the top bar (and the active page to the panel).
    pub fn push_state(&self) {
        let (tabs, active_tab_id) = {
            let m = self.model.borrow();
            (m.tabs().to_vec(), m.active())
        };
        self.send(&RustMessage::State { tabs, active_tab_id });
        self.saver.borrow_mut().mark_dirty();
        self.send_active_page();
    }

    /// Tells the top bar and the panel which panel tool is open.
    fn push_panel_state(&self) {
        let Some(w) = self.window() else { return };
        let msg = RustMessage::PanelState { open: w.panel_open() };
        self.send(&msg);
        if let Some(panel) = w.panel_browser() {
            send_to_ui(&panel, &msg);
        }
    }

    /// Tells the panel (once it exists) the active tab's URL and title.
    fn send_active_page(&self) {
        let Some(panel) = self.window().and_then(|w| w.panel_browser()) else { return };
        let msg = {
            let m = self.model.borrow();
            match m.active().and_then(|id| m.get(id)) {
                Some(t) => RustMessage::ActivePage { url: Some(t.url.clone()), title: t.title.clone() },
                None => RustMessage::ActivePage { url: None, title: String::new() },
            }
        };
        send_to_ui(&panel, &msg);
        self.send_page_notes();
    }

    /// The active tab's page as notes key it (with the tab's title), if it can have notes.
    fn active_page_ref(&self) -> Option<PageRef> {
        let m = self.model.borrow();
        let t = m.active().and_then(|id| m.get(id))?;
        page_key(&t.url).map(|p| PageRef { title: t.title.clone(), ..p })
    }

    /// Tells the panel (once it exists) the notes for the active page.
    fn send_page_notes(&self) {
        let Some(panel) = self.window().and_then(|w| w.panel_browser()) else { return };
        let page = self.active_page_ref();
        let msg = match &page {
            Some(p) => RustMessage::PageNotes {
                this_page: self.store.notes_for_page(&p.url),
                this_site: self.store.notes_for_host(&p.host, &p.url),
                unattached: Vec::new(),
                page,
            },
            None => RustMessage::PageNotes { page: None, this_page: Vec::new(), this_site: Vec::new(), unattached: self.store.unattached_notes() },
        };
        send_to_ui(&panel, &msg);
    }

    /// A tab finished loading its main frame: the panel follows the active tab's page.
    pub fn on_main_load_end(&self, id: TabId) {
        if self.model.borrow().active() == Some(id) {
            self.send_active_page();
        }
    }

    /// A tab's main frame got a response: whether it shows a PDF (for Edit PDF).
    pub fn on_main_frame_response(&self, id: TabId, mime: &str) {
        let before = self.model.borrow().get(id).map(|t| t.is_pdf);
        self.model.borrow_mut().main_frame_response(id, mime);
        let after = self.model.borrow().get(id).map(|t| t.is_pdf);
        if before != after {
            self.update_tab(id, |_| {});
        }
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
        self.saver.borrow_mut().mark_dirty();
    }

    /// Records a finished main-frame load in history.
    pub fn record_visit(&self, id: TabId, url: &str) {
        let title = self.model.borrow().get(id).map(|t| t.title.clone()).unwrap_or_default();
        if let Err(e) = self.store.record_visit(url, &title, now_ms()) {
            crate::log(&format!("record_visit failed: {e}"));
        }
    }

    /// Shows the block screen in `tab` and counts the block for the family page.
    pub fn show_block_page(&self, tab: TabId, blocked_url: &str, domain: &str, reason: BlockReason) {
        self.blocked_urls.borrow_mut().insert(tab, blocked_url.to_string());
        let url = block_page_url(domain, reason);
        if let Some(w) = self.window() {
            if w.has_content(tab) {
                w.load(tab, &url);
            }
        }
        let today = brisk_core::family::config::day_string(now_ms());
        crate::family_runtime::with_runtime(|rt| rt.record_block(&today));
    }

    /// Keeps the history title in step once the page reports it.
    pub fn record_title(&self, url: &str, title: &str) {
        let _ = self.store.update_title(url, title);
    }

    fn save_settings(&self) {
        let path = crate::data_dir().join("settings.json");
        if let Err(e) = self.settings.borrow().save(&path) {
            crate::log(&format!("can't save settings: {e}"));
        }
    }

    /// The search template, with the Windows region on the default one.
    fn search_template(&self) -> String {
        self.settings.borrow().search_template_for(&crate::l10n_runtime::windows_locale())
    }

    /// The language in use and the stored choice, for the top bar and setup.
    fn language_message(&self) -> RustMessage {
        let choice = self.settings.borrow().language.as_deref().and_then(Lang::from_code).map(|l| l.code().to_string());
        RustMessage::Language { lang: crate::l10n_runtime::current().code().to_string(), choice }
    }

    pub fn send(&self, msg: &RustMessage) {
        if let Some(ui) = self.window().and_then(|w| w.ui_browser()) {
            send_to_ui(&ui, msg);
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Tick {
    Save,
    Sleep,
    Reminders,
}

fn post_tick(tick: Tick, delay_ms: i64) {
    let mut task = TickTask::new(tick, delay_ms);
    post_delayed_task(ThreadId::UI, Some(&mut task), delay_ms);
}

wrap_task! {
    struct TickTask {
        tick: Tick,
        delay_ms: i64,
    }
    impl Task {
        fn execute(&self) {
            // Stops repeating once the controller is gone (window closed).
            if let Some(c) = current() {
                c.on_tick(self.tick);
                post_tick(self.tick, self.delay_ms);
            }
        }
    }
}

/// Who gets a Language message besides the top bar (which `send` reaches): the page that asked,
/// the side panel and the setup tab. Browser ids in that order, without the top bar's and
/// without repeats.
fn language_recipients(ui: Option<i32>, from: i32, panel: Option<i32>, setup_tab: Option<i32>) -> Vec<i32> {
    let mut ids = Vec::new();
    for id in [Some(from), setup_tab, panel].into_iter().flatten() {
        if Some(id) != ui && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_reaches_the_panel_and_setup() {
        // Top bar 1 asks: the panel 5 relabels; no setup tab.
        assert_eq!(language_recipients(Some(1), 1, Some(5), None), vec![5]);
        // Setup tab 9 asks during first run: it gets the answer once, and so does the panel.
        assert_eq!(language_recipients(Some(1), 9, Some(5), Some(9)), vec![9, 5]);
        // The top bar asks during first run: setup relabels too.
        assert_eq!(language_recipients(Some(1), 1, None, Some(9)), vec![9]);
        // No window yet: the page that asked still gets its answer.
        assert_eq!(language_recipients(None, 9, None, None), vec![9]);
    }

    #[test]
    fn block_page_url_carries_domain_and_reason() {
        assert_eq!(block_page_url("tiktok.com", BlockReason::Social), "brisk://blocked/?domain=tiktok.com&reason=social");
        assert_eq!(block_page_url("a b&c", BlockReason::Harmful(brisk_core::family::kinds::Kind::Porn)), "brisk://blocked/?domain=a+b%26c&reason=porn");
    }
}
