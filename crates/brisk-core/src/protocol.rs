//! Messages between the interface pages (TypeScript) and Rust, as JSON.

use crate::family::ages::{AgeGroup, CategoryLists};
use crate::family::config::{DnsChoice, FamilyConfig};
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
    /// First-run setup page.
    /// First run: the age group and the parent PIN together.
    SetPin { pin: String, age_group: AgeGroup },
    /// Family page: the PIN pad.
    UnlockFamily { pin: String },
    /// Family page: one change, with the token from `FamilyUnlocked`.
    UpdateFamily { token: String, change: FamilyChange },
    ChangePin { token: String, new_pin: String },
    /// Block screen: "Ask a parent".
    AllowDomain { pin: String, domain: String, duration: AllowFor },
    /// Top bar: open the family page in a new tab.
    OpenFamily,
    /// New-tab page: the tools hint was closed; don't show it again.
    HideToolsHint,
    /// Top bar: open the side panel on this tool, or close it if it is already open on it.
    TogglePanel { tool: PanelTool },
    /// Top bar: open a tool page (draw, PDF) in a new tab.
    OpenTool { tool: Tool },
    /// Side panel: loaded and ready for `PanelState` and `ActivePage`.
    PanelReady,
    /// Side panel: open a link in a new tab after the active one (http, https and file only).
    OpenUrl { url: String },
}

/// Tools shown in the side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PanelTool {
    Notes,
    Reminders,
}

/// Tools that open in their own tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tool {
    Draw,
    Pdf,
}

/// Whether the side panel may open `url` in a tab: http, https and file only.
pub fn open_url_allowed(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https" | "file"))
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FamilyChange {
    SetDns { dns: DnsChoice },
    SetLocalBlocking { on: bool },
    Allow { domain: String },
    Block { domain: String },
    Remove { domain: String },
    /// Also resets every social switch to the new group's default.
    SetAgeGroup { age_group: AgeGroup },
    SetSocial { site_id: String, on: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AllowFor {
    Hour,
    Always,
}

/// What the family page shows: the settings without the PIN hash.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FamilyView {
    pub dns: DnsChoice,
    pub local_blocking: bool,
    pub allowed: Vec<String>,
    pub blocked: Vec<String>,
    pub blocks_per_day: Vec<(String, u32)>,
    pub last_reset_ms: Option<u64>,
    pub list_updated_ms: Option<u64>,
    pub age_group: Option<AgeGroup>,
    pub social: Vec<SocialView>,
}

/// One social switch on the family page.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SocialView {
    pub id: String,
    pub label: String,
    pub on: bool,
}

impl FamilyView {
    pub fn new(c: &FamilyConfig, cats: &CategoryLists) -> Self {
        FamilyView {
            age_group: c.age_group,
            social: cats
                .social
                .iter()
                .map(|site| SocialView { id: site.id.clone(), label: site.label.clone(), on: c.social_on(site) })
                .collect(),
            dns: c.dns,
            local_blocking: c.local_blocking,
            allowed: c.allowed.clone(),
            blocked: c.blocked.clone(),
            blocks_per_day: c.blocks_per_day.clone(),
            last_reset_ms: c.last_reset_ms,
            list_updated_ms: c.list_updated_ms,
        }
    }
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
    /// The new-tab page's tiles, and whether to show the one-time tools hint.
    MostVisited { items: Vec<HistoryEntry>, show_tools_hint: bool },
    FamilyUnlocked { token: String, view: FamilyView },
    /// Wrong PIN or locked out; `retry_at_ms` is set while locked.
    PinRejected { retry_at_ms: Option<u64> },
    PinSet,
    DomainAllowed,
    /// To the top bar and the panel: which panel tool is open, if any.
    PanelState { open: Option<PanelTool> },
    /// To the panel: the active tab's URL and title (`url` is `None` with no tab).
    ActivePage { url: Option<String>, title: String },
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
    fn most_visited_carries_tools_hint() {
        let json = serde_json::to_string(&RustMessage::MostVisited { items: vec![], show_tools_hint: true }).unwrap();
        assert_eq!(json, r#"{"type":"mostVisited","items":[],"showToolsHint":true}"#);
    }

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
    fn parse_family_messages() {
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setDns","dns":"cloudflare"}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetDns { dns: DnsChoice::Cloudflare } })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"allowDomain","pin":"1234","domain":"x.test","duration":"always"}"#),
            Some(UiMessage::AllowDomain { pin: "1234".into(), domain: "x.test".into(), duration: AllowFor::Always })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"changePin","token":"t","newPin":"5678"}"#),
            Some(UiMessage::ChangePin { token: "t".into(), new_pin: "5678".into() })
        );
    }

    #[test]
    fn family_view_has_no_pin_hash() {
        let mut cfg = crate::family::config::FamilyConfig::default();
        cfg.pin = Some(crate::family::pin::hash_pin("1234", [0; 16]));
        let json = serde_json::to_value(RustMessage::FamilyUnlocked {
            token: "t".into(),
            view: FamilyView::new(&cfg, &crate::family::ages::CategoryLists::default()),
        })
        .unwrap();
        assert_eq!(json["type"], "familyUnlocked");
        assert_eq!(json["view"]["dns"], "cleanBrowsing");
        assert_eq!(json["view"]["localBlocking"], true);
        assert!(!json.to_string().contains("salt") && !json.to_string().contains("hash"));
        let rej = serde_json::to_value(RustMessage::PinRejected { retry_at_ms: Some(5) }).unwrap();
        assert_eq!(rej["retryAtMs"], 5);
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

    #[test]
    fn parse_toggle_panel() {
        assert_eq!(
            parse_ui_message(r#"{"type":"togglePanel","tool":"reminders"}"#),
            Some(UiMessage::TogglePanel { tool: PanelTool::Reminders })
        );
        assert_eq!(parse_ui_message(r#"{"type":"openTool","tool":"pdf"}"#), Some(UiMessage::OpenTool { tool: Tool::Pdf }));
        assert_eq!(parse_ui_message(r#"{"type":"panelReady"}"#), Some(UiMessage::PanelReady));
        assert_eq!(parse_ui_message(r#"{"type":"togglePanel","tool":"draw"}"#), None);
        let state = serde_json::to_string(&RustMessage::PanelState { open: Some(PanelTool::Notes) }).unwrap();
        assert_eq!(state, r#"{"type":"panelState","open":"notes"}"#);
        let page = serde_json::to_string(&RustMessage::ActivePage { url: None, title: "New tab".into() }).unwrap();
        assert_eq!(page, r#"{"type":"activePage","url":null,"title":"New tab"}"#);
    }

    #[test]
    fn parse_open_url() {
        assert_eq!(
            parse_ui_message(r#"{"type":"openUrl","url":"https://a.test/x"}"#),
            Some(UiMessage::OpenUrl { url: "https://a.test/x".into() })
        );
        assert_eq!(parse_ui_message(r#"{"type":"openUrl"}"#), None);
        assert!(open_url_allowed("https://a.test/"));
        assert!(open_url_allowed("http://a.test/"));
        assert!(open_url_allowed("file:///C:/x.pdf"));
        for bad in ["brisk://family/", "javascript:alert(1)", "chrome://settings", "brisk-app:reminder/1", "not a url", "data:text/html,x"] {
            assert!(!open_url_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn parse_set_pin_with_age() {
        use crate::family::ages::AgeGroup;
        assert_eq!(
            parse_ui_message(r#"{"type":"setPin","pin":"1234","ageGroup":"teen"}"#),
            Some(UiMessage::SetPin { pin: "1234".into(), age_group: AgeGroup::Teen })
        );
        assert_eq!(parse_ui_message(r#"{"type":"setPin","pin":"1234"}"#), None, "age group required");
    }

    #[test]
    fn parse_family_changes() {
        use crate::family::ages::AgeGroup;
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setAgeGroup","ageGroup":"child"}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetAgeGroup { age_group: AgeGroup::Child } })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setSocial","siteId":"tiktok.com","on":false}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetSocial { site_id: "tiktok.com".into(), on: false } })
        );
    }

    #[test]
    fn family_view_lists_social() {
        use crate::family::ages::{AgeGroup, CategoryLists};
        let mut cfg = crate::family::config::FamilyConfig::default();
        cfg.pin = Some(crate::family::pin::hash_pin("1234", [0; 16]));
        cfg.set_age_group(AgeGroup::Child);
        cfg.set_social("instagram.com", true);
        let cats = CategoryLists::parse("TikTok: tiktok.com\nInstagram: instagram.com\n", "", "");
        let json = serde_json::to_value(FamilyView::new(&cfg, &cats)).unwrap();
        assert_eq!(json["ageGroup"], "child");
        assert_eq!(json["social"][0]["id"], "tiktok.com");
        assert_eq!(json["social"][0]["label"], "TikTok");
        assert_eq!(json["social"][0]["on"], false);
        assert_eq!(json["social"][1]["on"], true);
        assert!(!json.to_string().contains("salt") && !json.to_string().contains("hash"));
    }
}
