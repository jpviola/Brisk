//! Messages between the interface pages (TypeScript) and Rust, as JSON.

use crate::storage::HistoryEntry;
use crate::suggest::Suggestion;
use crate::tabs::{Tab, TabId};
use serde::{Deserialize, Serialize};

/// Messages larger than this are dropped unread.
pub const MAX_MESSAGE_BYTES: usize = 65_536;

/// Interface → Rust.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum UiMessage {
    Ready,
    Navigate { input: String },
    NewTab,
    CloseTab { tab_id: TabId },
    ActivateTab { tab_id: TabId },
    MoveTab { tab_id: TabId, to_index: usize },
    Back,
    Forward,
    Reload,
    Stop,
    Suggest { text: String },
    SetUiHeight { px: u32 },
    Find { text: String, forward: bool },
    StopFind,
    NewtabReady,
}

/// Rust → interface.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum RustMessage {
    State { tabs: Vec<Tab>, active_tab_id: Option<TabId> },
    TabUpdated { tab: Tab },
    /// `text` echoes the query so the interface can drop stale replies.
    Suggestions { text: String, items: Vec<Suggestion> },
    FocusAddressBar,
    ShowFind,
    FindResult { count: u32, active_index: u32 },
    MostVisited { items: Vec<HistoryEntry> },
}

/// Parses an interface message; `None` if oversized, malformed or of an unknown type.
pub fn parse_ui_message(json: &str) -> Option<UiMessage> {
    if json.len() > MAX_MESSAGE_BYTES {
        return None;
    }
    serde_json::from_str(json).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabs::TabModel;

    #[test]
    fn parse_navigate() {
        assert_eq!(parse_ui_message(r#"{"type":"navigate","input":"x"}"#), Some(UiMessage::Navigate { input: "x".into() }));
    }

    #[test]
    fn parse_move_tab_camel_case() {
        assert_eq!(
            parse_ui_message(r#"{"type":"moveTab","tabId":3,"toIndex":0}"#),
            Some(UiMessage::MoveTab { tab_id: 3, to_index: 0 })
        );
    }

    #[test]
    fn parse_rejects_unknown_and_malformed() {
        for bad in [r#"{"type":"evil"}"#, "not json", r#"{"type":"closeTab"}"#] {
            assert_eq!(parse_ui_message(bad), None, "{bad}");
        }
    }

    #[test]
    fn parse_rejects_oversized() {
        let big = format!(r#"{{"type":"navigate","input":"{}"}}"#, "a".repeat(70_000));
        assert_eq!(parse_ui_message(&big), None);
    }

    #[test]
    fn serialize_state_shape() {
        let mut m = TabModel::new();
        let id = m.open("https://a.test/", true, 0);
        let json = serde_json::to_value(RustMessage::State { tabs: m.tabs().to_vec(), active_tab_id: Some(id) }).unwrap();
        assert_eq!(json["type"], "state");
        assert_eq!(json["activeTabId"], id);
        assert!(json["tabs"][0].get("faviconUrl").is_some());
        let sug = serde_json::to_value(RustMessage::Suggestions { text: "a".into(), items: vec![] }).unwrap();
        assert_eq!(sug["type"], "suggestions");
        assert_eq!(sug["text"], "a");
    }
}
