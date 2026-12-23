//! The ordered list of tabs, the active tab, recently closed tabs and sleep state.

use serde::Serialize;
use std::collections::VecDeque;

pub type TabId = u64;

/// How many closed tabs Ctrl+Shift+T can bring back.
const CLOSED_STACK_LIMIT: usize = 25;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    pub id: TabId,
    pub url: String,
    pub title: String,
    pub favicon_url: Option<String>,
    pub loading: bool,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub asleep: bool,
    pub audible: bool,
    pub last_viewed_ms: u64,
    /// The page is a PDF shown by the browser's viewer: the top bar offers Edit PDF.
    pub is_pdf: bool,
    /// The Lens badge for the page, from the ratings list.
    pub lens: crate::trust::Lens,
    /// Shield's state for the page, for the menu's "Allow ads here" item.
    pub shield: ShieldTab,
}

/// Shield's state for one tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ShieldTab {
    /// Not a web page (brisk:, file: and the like).
    #[default]
    None,
    /// A parent switched Shield off.
    Off,
    /// Blocking ads on this page.
    On,
    /// A parent allowed ads on this site.
    Allowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseResult {
    /// The tab closed. `Some(id)` is the newly active tab when the active one closed.
    Activated(Option<TabId>),
    /// It was the only tab: the window should close.
    WasLast,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Activation {
    pub id: TabId,
    /// The tab was asleep: its page must be created again.
    pub needs_wake: bool,
}

#[derive(Debug, Clone)]
struct ClosedTab {
    url: String,
    title: String,
    index: usize,
}

#[derive(Debug, Default)]
pub struct TabModel {
    tabs: Vec<Tab>,
    active: Option<TabId>,
    closed: VecDeque<ClosedTab>,
    next_id: TabId,
}

impl TabModel {
    pub fn new() -> Self {
        Self { next_id: 1, ..Default::default() }
    }

    /// Rebuilds a session: every tab is asleep except the active one.
    pub fn restore(tabs: Vec<(String, String)>, active_index: usize, now_ms: u64) -> Self {
        let mut model = Self::new();
        for (url, title) in tabs {
            let id = model.insert(model.tabs.len(), &url, now_ms);
            model.update(id, |t| {
                t.title = title;
                t.asleep = true;
            });
        }
        if !model.tabs.is_empty() {
            let index = active_index.min(model.tabs.len() - 1);
            let id = model.tabs[index].id;
            model.tabs[index].asleep = false;
            model.active = Some(id);
        }
        model
    }

    /// Appends a tab at the end.
    pub fn open(&mut self, url: &str, activate: bool, now_ms: u64) -> TabId {
        let id = self.insert(self.tabs.len(), url, now_ms);
        self.after_open(id, activate, now_ms);
        id
    }

    /// Inserts a tab right after `opener` (popups and `target=_blank` links).
    pub fn open_after(&mut self, opener: TabId, url: &str, activate: bool, now_ms: u64) -> TabId {
        let index = self.index_of(opener).map_or(self.tabs.len(), |i| i + 1);
        let id = self.insert(index, url, now_ms);
        self.after_open(id, activate, now_ms);
        id
    }

    pub fn close(&mut self, id: TabId) -> CloseResult {
        let Some(index) = self.index_of(id) else {
            return CloseResult::NotFound;
        };
        let tab = self.tabs.remove(index);
        self.closed.push_back(ClosedTab { url: tab.url, title: tab.title, index });
        if self.closed.len() > CLOSED_STACK_LIMIT {
            self.closed.pop_front();
        }
        if self.tabs.is_empty() {
            self.active = None;
            return CloseResult::WasLast;
        }
        if self.active != Some(id) {
            return CloseResult::Activated(None);
        }
        let next = self.tabs[index.min(self.tabs.len() - 1)].id;
        self.active = Some(next);
        if let Some(t) = self.get_mut(next) {
            t.asleep = false;
        }
        CloseResult::Activated(Some(next))
    }

    /// Reopens the most recently closed tab at its old position, active and asleep
    /// (the caller loads it).
    pub fn reopen_closed(&mut self, now_ms: u64) -> Option<TabId> {
        let closed = self.closed.pop_back()?;
        let id = self.insert(closed.index.min(self.tabs.len()), &closed.url, now_ms);
        self.update(id, |t| {
            t.title = closed.title;
            t.asleep = true;
        });
        self.mark_viewed(now_ms);
        self.active = Some(id);
        Some(id)
    }

    pub fn activate(&mut self, id: TabId, now_ms: u64) -> Option<Activation> {
        self.index_of(id)?;
        self.mark_viewed(now_ms);
        self.active = Some(id);
        let tab = self.get_mut(id)?;
        let needs_wake = tab.asleep;
        tab.asleep = false;
        tab.last_viewed_ms = now_ms;
        Some(Activation { id, needs_wake })
    }

    pub fn move_tab(&mut self, id: TabId, to_index: usize) {
        if let Some(from) = self.index_of(id) {
            let tab = self.tabs.remove(from);
            let to = to_index.min(self.tabs.len());
            self.tabs.insert(to, tab);
        }
    }

    pub fn next(&self) -> Option<TabId> {
        self.offset_from_active(1)
    }

    pub fn prev(&self) -> Option<TabId> {
        self.offset_from_active(self.tabs.len().checked_sub(1)?)
    }

    /// 1-based tab index for Ctrl+1..8; 9 or more means the last tab.
    pub fn nth(&self, n: usize) -> Option<TabId> {
        if n >= 9 {
            return self.tabs.last().map(|t| t.id);
        }
        self.tabs.get(n.checked_sub(1)?).map(|t| t.id)
    }

    pub fn tabs_to_sleep(&self, now_ms: u64, timeout_ms: u64) -> Vec<TabId> {
        self.tabs
            .iter()
            .filter(|t| Some(t.id) != self.active && !t.asleep && !t.audible)
            .filter(|t| now_ms.saturating_sub(t.last_viewed_ms) >= timeout_ms)
            .map(|t| t.id)
            .collect()
    }

    pub fn set_asleep(&mut self, id: TabId, asleep: bool) {
        if let Some(t) = self.get_mut(id) {
            t.asleep = asleep;
        }
    }

    pub fn update(&mut self, id: TabId, f: impl FnOnce(&mut Tab)) {
        if let Some(t) = self.get_mut(id) {
            f(t);
        }
    }

    /// Every main-frame response says whether the tab now shows a PDF, so the next page
    /// clears the mark.
    pub fn main_frame_response(&mut self, id: TabId, mime: &str) {
        self.update(id, |t| t.is_pdf = mime.trim().eq_ignore_ascii_case("application/pdf"));
    }

    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.tabs.iter().find(|t| t.id == id)
    }

    pub fn active(&self) -> Option<TabId> {
        self.active
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    fn insert(&mut self, index: usize, url: &str, now_ms: u64) -> TabId {
        let id = self.next_id;
        self.next_id += 1;
        let tab = Tab {
            id,
            url: url.to_string(),
            title: String::new(),
            favicon_url: None,
            loading: false,
            can_go_back: false,
            can_go_forward: false,
            asleep: false,
            audible: false,
            last_viewed_ms: now_ms,
            is_pdf: false,
            lens: Default::default(),
            shield: ShieldTab::None,
        };
        self.tabs.insert(index.min(self.tabs.len()), tab);
        id
    }

    fn after_open(&mut self, id: TabId, activate: bool, now_ms: u64) {
        if activate || self.active.is_none() {
            self.activate(id, now_ms);
        }
    }

    /// Records that the currently active tab was on screen until `now_ms`.
    fn mark_viewed(&mut self, now_ms: u64) {
        if let Some(active) = self.active {
            if let Some(t) = self.get_mut(active) {
                t.last_viewed_ms = now_ms;
            }
        }
    }

    fn offset_from_active(&self, offset: usize) -> Option<TabId> {
        let len = self.tabs.len();
        let current = self.index_of(self.active?)?;
        Some(self.tabs[(current + offset) % len].id)
    }

    fn index_of(&self, id: TabId) -> Option<usize> {
        self.tabs.iter().position(|t| t.id == id)
    }

    fn get_mut(&mut self, id: TabId) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN30: u64 = 1_800_000;

    /// Opens tabs "a", "b", "c" at time 0 and returns their ids.
    fn abc() -> (TabModel, TabId, TabId, TabId) {
        let mut m = TabModel::new();
        let a = m.open("https://a.test/", true, 0);
        let b = m.open("https://b.test/", false, 0);
        let c = m.open("https://c.test/", false, 0);
        (m, a, b, c)
    }

    #[test]
    fn close_active_activates_right_neighbour() {
        let (mut m, _a, b, c) = abc();
        m.activate(b, 1);
        assert_eq!(m.close(b), CloseResult::Activated(Some(c)));
        assert_eq!(m.active(), Some(c));
    }

    #[test]
    fn close_rightmost_active_activates_left() {
        let (mut m, _a, b, c) = abc();
        m.activate(c, 1);
        assert_eq!(m.close(c), CloseResult::Activated(Some(b)));
    }

    #[test]
    fn close_background_keeps_active() {
        let (mut m, a, _b, c) = abc();
        assert_eq!(m.close(c), CloseResult::Activated(None));
        assert_eq!(m.active(), Some(a));
    }

    #[test]
    fn close_last_tab_reports_was_last() {
        let mut m = TabModel::new();
        let a = m.open("https://a.test/", true, 0);
        assert_eq!(m.close(a), CloseResult::WasLast);
        assert_eq!(m.len(), 0);
        assert_eq!(m.active(), None);
    }

    #[test]
    fn close_unknown_is_not_found() {
        let (mut m, ..) = abc();
        assert_eq!(m.close(999), CloseResult::NotFound);
    }

    #[test]
    fn reopen_restores_index_and_url() {
        let (mut m, _a, b, _c) = abc();
        m.close(b);
        let id = m.reopen_closed(5).expect("reopened");
        assert_eq!(m.tabs()[1].id, id);
        assert_eq!(m.tabs()[1].url, "https://b.test/");
        assert_eq!(m.active(), Some(id));
        assert!(m.get(id).unwrap().asleep);
    }

    #[test]
    fn reopen_with_empty_stack_is_none() {
        let (mut m, ..) = abc();
        assert_eq!(m.reopen_closed(1), None);
    }

    #[test]
    fn closed_stack_capped_at_25() {
        let mut m = TabModel::new();
        m.open("https://keep.test/", true, 0);
        for i in 0..30 {
            let id = m.open(&format!("https://t{i}.test/"), false, 0);
            m.close(id);
        }
        for _ in 0..25 {
            assert!(m.reopen_closed(1).is_some());
        }
        assert_eq!(m.reopen_closed(1), None);
    }

    #[test]
    fn nth_9_is_last_even_with_one_tab() {
        let mut m = TabModel::new();
        let a = m.open("https://a.test/", true, 0);
        assert_eq!(m.nth(9), Some(a));
        assert_eq!(m.nth(2), None);
        assert_eq!(m.nth(1), Some(a));
    }

    #[test]
    fn next_and_prev_wrap() {
        let (mut m, a, _b, c) = abc();
        m.activate(c, 1);
        assert_eq!(m.next(), Some(a));
        m.activate(a, 2);
        assert_eq!(m.prev(), Some(c));
    }

    #[test]
    fn move_tab_clamps_out_of_range() {
        let (mut m, a, b, c) = abc();
        m.move_tab(a, 99);
        let order: Vec<TabId> = m.tabs().iter().map(|t| t.id).collect();
        assert_eq!(order, vec![b, c, a]);
    }

    #[test]
    fn open_after_inserts_next_to_opener() {
        let (mut m, a, b, _c) = abc();
        let d = m.open_after(a, "https://d.test/", false, 0);
        let order: Vec<TabId> = m.tabs().iter().map(|t| t.id).collect();
        assert_eq!(order[1], d);
        assert_eq!(order[2], b);
    }

    #[test]
    fn activate_sleeping_tab_needs_wake() {
        let (mut m, _a, b, _c) = abc();
        m.set_asleep(b, true);
        let act = m.activate(b, 1).expect("activated");
        assert_eq!(act, Activation { id: b, needs_wake: true });
        assert!(!m.get(b).unwrap().asleep);
    }

    #[test]
    fn sleep_candidates_respect_rules() {
        let mut m = TabModel::new();
        let active = m.open("https://active.test/", true, 0);
        let old = m.open("https://old.test/", false, 0);
        let audible = m.open("https://audio.test/", false, 0);
        let recent = m.open("https://recent.test/", false, 0);
        m.update(audible, |t| t.audible = true);
        m.update(recent, |t| t.last_viewed_ms = MIN30);
        let now = MIN30 + 1;
        assert_eq!(m.tabs_to_sleep(now, MIN30), vec![old]);
        assert!(!m.tabs_to_sleep(now, MIN30).contains(&active));
    }

    #[test]
    fn is_pdf_serialized_and_cleared() {
        let mut m = TabModel::new();
        let id = m.open("https://a.test/doc.pdf", true, 0);
        assert!(!m.get(id).unwrap().is_pdf);
        m.main_frame_response(id, "application/pdf");
        assert!(m.get(id).unwrap().is_pdf);
        let json = serde_json::to_value(m.get(id).unwrap()).unwrap();
        assert_eq!(json["isPdf"], true);
        m.main_frame_response(id, "text/html");
        assert!(!m.get(id).unwrap().is_pdf, "the next page clears it");
        m.main_frame_response(id, "Application/PDF");
        assert!(m.get(id).unwrap().is_pdf);
    }

    #[test]
    fn restore_marks_inactive_tabs_asleep() {
        let m = TabModel::restore(
            vec![("https://a.test/".into(), "A".into()), ("https://b.test/".into(), "B".into())],
            1,
            0,
        );
        assert!(m.tabs()[0].asleep);
        assert!(!m.tabs()[1].asleep);
        assert_eq!(m.active(), Some(m.tabs()[1].id));
        assert_eq!(m.tabs()[0].title, "A");
    }

    #[test]
    fn lens_defaults_to_none_and_serializes() {
        let mut m = TabModel::new();
        let id = m.open("https://a.test/", true, 0);
        let t = m.tabs().iter().find(|t| t.id == id).unwrap();
        assert_eq!(t.lens, crate::trust::Lens::default());
        let json = serde_json::to_value(t).unwrap();
        assert_eq!(json["lens"], serde_json::json!({"state":"none","tags":[],"listDate":null,"canSuggest":false}));
    }

    #[test]
    fn shield_defaults_to_none_and_serializes() {
        let mut m = TabModel::new();
        let id = m.open("https://a.test/", true, 0);
        let t = m.tabs().iter().find(|t| t.id == id).unwrap();
        assert_eq!(t.shield, ShieldTab::None);
        assert_eq!(serde_json::to_value(t).unwrap()["shield"], "none");
        let mut t2 = t.clone();
        t2.shield = ShieldTab::Allowed;
        assert_eq!(serde_json::to_value(&t2).unwrap()["shield"], "allowed");
    }
}
