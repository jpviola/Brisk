//! Messages between the interface pages (TypeScript) and Rust, as JSON.

use crate::l10n::Catalog;
use crate::family::ages::{AgeGroup, CategoryLists};
use crate::family::config::{DnsChoice, FamilyConfig};
use crate::family::kinds::Kind;
use crate::storage::HistoryEntry;
use crate::suggest::Suggestion;
use crate::tabs::{Tab, TabId};
use crate::tools::notes::{ExportFormat, Note};
use crate::tools::drawings::DrawingInfo;
use crate::tools::reminders::Reminder;
use crate::tools::PageRef;
use brisk_pdf::{DocId, DocInfo, FormField, PdfCommand};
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
    /// Top bar ⋯ menu, "Allow ads here": allows ads on `domain` with a parent's PIN.
    AllowAdsWithPin { pin: String, domain: String },
    /// Top bar: open the family page in a new tab.
    OpenFamily,
    /// Top bar: "Suggest a change" for the rating of this site.
    SuggestRating { domain: String },
    /// Top bar menu: put a Brisk shortcut on the desktop.
    AddDesktopShortcut,
    /// New-tab page: the tools hint was closed; don't show it again.
    HideToolsHint,
    /// Top bar: open the side panel on this tool, or close it if it is already open on it.
    TogglePanel { tool: PanelTool },
    /// Top bar: open a tool page (draw, PDF) in a new tab.
    OpenTool { tool: Tool },
    /// Side panel: loaded and ready for `PanelState` and `ActivePage`.
    PanelReady,
    /// Top bar update bar: download and install the offered version.
    UpdateNow,
    /// Top bar update bar: hide it for the rest of today.
    UpdateLater,
    /// Top bar update bar (portable copies): open the release page in a tab.
    UpdateDownload,
    /// Side panel: open a link in a new tab after the active one (http, https and file only).
    OpenUrl { url: String },
    /// Side panel: create (`id` = `None`) or update a note. `key` is the panel's own name
    /// for a new note until `NoteSaved` gives its id. With `attach`, a new note is tied to
    /// the page `url` (the page the panel showed when typing started), or, without `url`,
    /// to the active tab's page. Empty text deletes the note.
    SaveNote {
        key: String,
        id: Option<i64>,
        attach: bool,
        text: String,
        #[serde(default)]
        url: Option<String>,
        #[serde(default)]
        title: String,
    },
    DeleteNote { id: i64 },
    UndeleteNote { id: i64 },
    SearchNotes { text: String },
    /// Writes every note to Downloads as one file.
    ExportNotes { format: ExportFormat },
    /// Side panel: a new reminder at `due_ms` (UTC). With `attach`, it links the page `url`
    /// (the page the panel showed), or without `url`, the active tab's page.
    AddReminder {
        title: String,
        due_ms: u64,
        attach: bool,
        #[serde(default)]
        url: Option<String>,
        #[serde(default)]
        page_title: String,
    },
    UpdateReminder { id: i64, title: String, due_ms: u64 },
    SetReminderDone { id: i64, done: bool },
    DeleteReminder { id: i64 },
    /// Side panel: the reminders view is loaded and wants its lists.
    RemindersReady,
    /// Draw page: show the list of drawings.
    DrawReady,
    /// Draw page: a new drawing named `name` (the page's local "Drawing <date> <time>").
    CreateDrawing { name: String },
    RenameDrawing { id: i64, name: String },
    DeleteDrawing { id: i64 },
    /// Top bar: edit the PDF the active tab shows (the tab must be marked `is_pdf`).
    EditPdf,
    /// Top bar ⋯ menu or setup: the interface language (`None` follows Windows).
    SetLanguage { lang: Option<String> },
    /// PDF page: loaded. Rust closes the documents an earlier load of this page left open
    /// and hands over a file waiting from Edit PDF.
    PdfReady,
    /// PDF page: the Windows open dialog for one PDF.
    PdfOpen,
    /// PDF page: the open dialog for several PDFs, appended to `doc`, or with `None` made
    /// into a new document in the order picked.
    PdfMerge { doc: Option<DocId> },
    /// PDF page: the open dialog for pictures (PNG, JPEG, WebP), made into a new PDF.
    PdfOpenImages,
    /// PDF page: the password for the file `PdfPasswordNeeded` named; `None` gives up.
    PdfPassword { password: Option<String> },
    PdfApply { doc: DocId, cmd: PdfCommand },
    PdfUndo { doc: DocId },
    PdfFields { doc: DocId },
    /// Writes `<name> (edited).pdf` to Downloads, or with `save_as` asks where.
    PdfSave { doc: DocId, save_as: bool },
    /// Writes one PDF per range (`"1-3, 5"`; empty means one per page) to Downloads.
    PdfSplit { doc: DocId, ranges: String },
    PdfToImages { doc: DocId },
    /// Writes a password-protected copy to Downloads.
    PdfProtect { doc: DocId, password: String },
    PdfCompress { doc: DocId },
    PdfClose { doc: DocId },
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
    /// A switch kind of site on (allowed) or off; always-blocked kinds are ignored.
    SetKind { kind: Kind, on: bool },
    /// Shield (ad and tracker blocking) on or off.
    SetShield { on: bool },
    /// Allow ads on a site and its subdomains.
    AllowAds { domain: String },
    RemoveAds { domain: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AllowFor {
    Hour,
    Always,
    /// In a school room: until the next local midnight (the only choice there).
    Today,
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
    /// The parent switches for kinds of site, in `Kind::SWITCHES` order.
    pub kinds: Vec<KindView>,
    pub shield_on: bool,
    pub ads_allowed: Vec<String>,
}

/// One kind-of-site switch on the family page.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KindView {
    pub id: Kind,
    pub label: String,
    pub on: bool,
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
    pub fn new(c: &FamilyConfig, cats: &CategoryLists, words: &Catalog) -> Self {
        FamilyView {
            age_group: c.age_group,
            kinds: Kind::SWITCHES.into_iter().map(|k| KindView { id: k, label: k.label(words), on: c.kind_on(k) }).collect(),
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
            shield_on: c.shield_on,
            ads_allowed: c.ads_allowed.clone(),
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
    /// To the top bar: the PIN was right and ads are now allowed on the site.
    AdsAllowed,
    /// To the top bar and the panel: which panel tool is open, if any.
    PanelState { open: Option<PanelTool> },
    /// To the panel: the active tab's URL and title (`url` is `None` with no tab).
    ActivePage { url: Option<String>, title: String },
    /// To the panel: notes for the active page (`page` is `None` when it can't have notes;
    /// then `unattached` lists the notes tied to no page).
    PageNotes { page: Option<PageRef>, this_page: Vec<Note>, this_site: Vec<Note>, unattached: Vec<Note> },
    /// `note` is `None` when the text was too long (nothing was saved).
    NoteSaved { key: String, note: Option<Note> },
    NoteResults { text: String, items: Vec<Note> },
    /// The notes export was written to Downloads under this name.
    Exported { file_name: String },
    /// To the panel: the reminder lists; `focus` is the reminder to scroll to and highlight.
    Reminders { due: Vec<Reminder>, upcoming: Vec<Reminder>, done: Vec<Reminder>, focus: Option<i64> },
    /// To the panel: why an add or edit was refused.
    ReminderRefused { reason: String },
    /// To the top bar: how many reminders are missed or due.
    ReminderBadge { count: u32 },
    /// To the draw page: every drawing, newest first.
    Drawings { items: Vec<DrawingInfo> },
    /// To the draw page that asked: the drawing it just created, to open.
    DrawingCreated { info: DrawingInfo },
    /// To the PDF page: a document is open (from a file, a merge, pictures or Edit PDF).
    PdfOpened { info: DocInfo },
    /// To the PDF page: the document changed; thumbnails reload when `rev` changes.
    PdfChanged { info: DocInfo },
    PdfFieldsList { doc: DocId, fields: Vec<FormField> },
    /// To the PDF page: the file is protected; `retry` after a wrong password.
    PdfPasswordNeeded { name: String, retry: bool },
    PdfError { message: String },
    /// To the PDF page: files written to Downloads (or where Save as put them).
    PdfSaved { file_names: Vec<String> },
    /// To the PDF page: the compressed copy, in bytes, and its file name in Downloads.
    PdfCompressed { before: u64, after: u64, file_name: String },
    /// To the PDF page: a slow call is running (`None` when it ends).
    PdfBusy { label: Option<String> },
    /// To the top bar: a newer, verified version is ready (`portable`: offer the download page).
    UpdateAvailable { version: String, notes: String, portable: bool },
    /// To the top bar: the installer download, in whole percents.
    UpdateProgress { percent: u8 },
    /// To the top bar: the installer is verified and starting.
    UpdateInstalling,
    /// To the top bar: the download or its check failed.
    UpdateFailed,
    /// To the top bar (on ready and after a change) and to the page that changed it: the
    /// language in use and the stored choice (`None` follows Windows).
    Language { lang: String, choice: Option<String> },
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
            view: FamilyView::new(&cfg, &crate::family::ages::CategoryLists::default(), &Catalog::new(crate::l10n::Lang::En)),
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
    fn parse_note_messages() {
        use crate::tools::notes::ExportFormat;
        assert_eq!(
            parse_ui_message(r#"{"type":"saveNote","key":"k1","id":null,"attach":true,"text":"hi","url":"https://a.test/","title":"A"}"#),
            Some(UiMessage::SaveNote {
                key: "k1".into(),
                id: None,
                attach: true,
                text: "hi".into(),
                url: Some("https://a.test/".into()),
                title: "A".into()
            })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"saveNote","key":"k1","id":4,"attach":false,"text":""}"#),
            Some(UiMessage::SaveNote { key: "k1".into(), id: Some(4), attach: false, text: "".into(), url: None, title: "".into() })
        );
        assert_eq!(parse_ui_message(r#"{"type":"deleteNote","id":4}"#), Some(UiMessage::DeleteNote { id: 4 }));
        assert_eq!(parse_ui_message(r#"{"type":"undeleteNote","id":4}"#), Some(UiMessage::UndeleteNote { id: 4 }));
        assert_eq!(parse_ui_message(r#"{"type":"searchNotes","text":"x"}"#), Some(UiMessage::SearchNotes { text: "x".into() }));
        assert_eq!(parse_ui_message(r#"{"type":"exportNotes","format":"md"}"#), Some(UiMessage::ExportNotes { format: ExportFormat::Md }));
        assert_eq!(parse_ui_message(r#"{"type":"exportNotes","format":"pdf"}"#), None);
        let saved = serde_json::to_value(RustMessage::NoteSaved { key: "k1".into(), note: None }).unwrap();
        assert_eq!(saved, serde_json::json!({"type":"noteSaved","key":"k1","note":null}));
        let notes = serde_json::to_value(RustMessage::PageNotes { page: None, this_page: vec![], this_site: vec![], unattached: vec![] }).unwrap();
        assert_eq!(notes, serde_json::json!({"type":"pageNotes","page":null,"thisPage":[],"thisSite":[],"unattached":[]}));
        let exported = serde_json::to_value(RustMessage::Exported { file_name: "a.md".into() }).unwrap();
        assert_eq!(exported, serde_json::json!({"type":"exported","fileName":"a.md"}));
    }

    #[test]
    fn parse_reminder_messages() {
        assert_eq!(
            parse_ui_message(r#"{"type":"addReminder","title":"Quiz","dueMs":5000,"attach":true,"url":"https://a.test/","pageTitle":"A"}"#),
            Some(UiMessage::AddReminder { title: "Quiz".into(), due_ms: 5000, attach: true, url: Some("https://a.test/".into()), page_title: "A".into() })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"addReminder","title":"Quiz","dueMs":5000,"attach":false}"#),
            Some(UiMessage::AddReminder { title: "Quiz".into(), due_ms: 5000, attach: false, url: None, page_title: String::new() })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"updateReminder","id":3,"title":"Q","dueMs":7}"#),
            Some(UiMessage::UpdateReminder { id: 3, title: "Q".into(), due_ms: 7 })
        );
        assert_eq!(parse_ui_message(r#"{"type":"setReminderDone","id":3,"done":true}"#), Some(UiMessage::SetReminderDone { id: 3, done: true }));
        assert_eq!(parse_ui_message(r#"{"type":"deleteReminder","id":3}"#), Some(UiMessage::DeleteReminder { id: 3 }));
        assert_eq!(parse_ui_message(r#"{"type":"remindersReady"}"#), Some(UiMessage::RemindersReady));
        assert_eq!(parse_ui_message(r#"{"type":"addReminder","title":"Q","dueMs":-5,"attach":false}"#), None);
        let json = serde_json::to_value(RustMessage::Reminders { due: vec![], upcoming: vec![], done: vec![], focus: Some(4) }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"reminders","due":[],"upcoming":[],"done":[],"focus":4}));
        let json = serde_json::to_value(RustMessage::ReminderBadge { count: 2 }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"reminderBadge","count":2}));
        let json = serde_json::to_value(RustMessage::ReminderRefused { reason: "x".into() }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"reminderRefused","reason":"x"}));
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
        let json = serde_json::to_value(FamilyView::new(&cfg, &cats, &Catalog::new(crate::l10n::Lang::En))).unwrap();
        assert_eq!(json["ageGroup"], "child");
        assert_eq!(json["social"][0]["id"], "tiktok.com");
        assert_eq!(json["social"][0]["label"], "TikTok");
        assert_eq!(json["social"][0]["on"], false);
        assert_eq!(json["social"][1]["on"], true);
        assert!(!json.to_string().contains("salt") && !json.to_string().contains("hash"));
    }

    #[test]
    fn parse_draw_messages() {
        use crate::tools::drawings::DrawingInfo;
        assert_eq!(parse_ui_message(r#"{"type":"drawReady"}"#), Some(UiMessage::DrawReady));
        assert_eq!(parse_ui_message(r#"{"type":"createDrawing","name":"Drawing 2026-12-22 21:50"}"#), Some(UiMessage::CreateDrawing { name: "Drawing 2026-12-22 21:50".into() }));
        assert_eq!(parse_ui_message(r#"{"type":"renameDrawing","id":2,"name":"Map"}"#), Some(UiMessage::RenameDrawing { id: 2, name: "Map".into() }));
        assert_eq!(parse_ui_message(r#"{"type":"deleteDrawing","id":2}"#), Some(UiMessage::DeleteDrawing { id: 2 }));
        let info = DrawingInfo { id: 1, name: "A".into(), updated_ms: 5 };
        let json = serde_json::to_value(RustMessage::Drawings { items: vec![info.clone()] }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"drawings","items":[{"id":1,"name":"A","updatedMs":5}]}));
        let json = serde_json::to_value(RustMessage::DrawingCreated { info }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"drawingCreated","info":{"id":1,"name":"A","updatedMs":5}}));
    }

    #[test]
    fn parse_pdf_messages() {
        use brisk_pdf::{NumberPosition, PdfCommand};
        assert_eq!(parse_ui_message(r#"{"type":"pdfReady"}"#), Some(UiMessage::PdfReady));
        assert_eq!(parse_ui_message(r#"{"type":"pdfMerge","doc":3}"#), Some(UiMessage::PdfMerge { doc: Some(3) }));
        assert_eq!(parse_ui_message(r#"{"type":"pdfPassword","password":null}"#), Some(UiMessage::PdfPassword { password: None }));
        assert_eq!(
            parse_ui_message(r#"{"type":"pdfApply","doc":2,"cmd":{"type":"pageNumbers","startAt":1,"skipFirst":true,"position":"bottomRight"}}"#),
            Some(UiMessage::PdfApply { doc: 2, cmd: PdfCommand::PageNumbers { start_at: 1, skip_first: true, position: NumberPosition::BottomRight } })
        );
        assert_eq!(parse_ui_message(r#"{"type":"pdfSave","doc":2,"saveAs":true}"#), Some(UiMessage::PdfSave { doc: 2, save_as: true }));
        assert_eq!(parse_ui_message(r#"{"type":"pdfSplit","doc":2,"ranges":"1-3, 5"}"#), Some(UiMessage::PdfSplit { doc: 2, ranges: "1-3, 5".into() }));
        assert_eq!(parse_ui_message(r#"{"type":"pdfApply","doc":2,"cmd":{"type":"evil"}}"#), None);
        assert_eq!(parse_ui_message(r#"{"type":"pdfUnlock","doc":2,"password":"x"}"#), None, "there is no unlock");
        let info = brisk_pdf::DocInfo { id: 2, name: "a.pdf".into(), pages: vec![(612.0, 792.0)], rev: 4, encrypted_input: true };
        let json = serde_json::to_value(RustMessage::PdfOpened { info }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"pdfOpened","info":{"id":2,"name":"a.pdf","pages":[[612.0,792.0]],"rev":4,"encryptedInput":true}}));
        let json = serde_json::to_value(RustMessage::PdfBusy { label: None }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"pdfBusy","label":null}));
        let json = serde_json::to_value(RustMessage::PdfSaved { file_names: vec!["a (edited).pdf".into()] }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"pdfSaved","fileNames":["a (edited).pdf"]}));
        let json = serde_json::to_value(RustMessage::PdfCompressed { before: 10, after: 5, file_name: "a (compressed).pdf".into() }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"pdfCompressed","before":10,"after":5,"fileName":"a (compressed).pdf"}));
        let json = serde_json::to_value(RustMessage::PdfPasswordNeeded { name: "a.pdf".into(), retry: true }).unwrap();
        assert_eq!(json, serde_json::json!({"type":"pdfPasswordNeeded","name":"a.pdf","retry":true}));
    }

    #[test]
    fn parse_suggest_rating() {
        assert_eq!(parse_ui_message(r#"{"type":"suggestRating","domain":"nasa.gov"}"#), Some(UiMessage::SuggestRating { domain: "nasa.gov".into() }));
    }

    #[test]
    fn parse_add_desktop_shortcut() {
        assert_eq!(parse_ui_message(r#"{"type":"addDesktopShortcut"}"#), Some(UiMessage::AddDesktopShortcut));
    }

    #[test]
    fn parse_set_kind() {
        use crate::family::kinds::Kind;
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setKind","kind":"cults","on":true}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetKind { kind: Kind::Cults, on: true } })
        );
        assert_eq!(parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setKind","kind":"adult","on":true}}"#), None);
    }

    #[test]
    fn family_view_lists_five_kinds() {
        let mut c = FamilyConfig::default();
        c.set_age_group(AgeGroup::Child);
        let v = FamilyView::new(&c, &CategoryLists::default(), &Catalog::new(crate::l10n::Lang::En));
        let ids: Vec<&str> = v.kinds.iter().map(|k| k.id.id()).collect();
        assert_eq!(ids, ["dating", "strangers", "cults", "esoteric", "pseudoscience"]);
        assert!(v.kinds.iter().all(|k| !k.on));
        let json = serde_json::to_value(&v).unwrap();
        assert_eq!(json["kinds"][2], serde_json::json!({"id": "cults", "label": "Cults and fanatical groups", "on": false}));
    }

    #[test]
    fn update_messages_round_trip() {
        assert_eq!(parse_ui_message(r#"{"type":"updateNow"}"#), Some(UiMessage::UpdateNow));
        assert_eq!(parse_ui_message(r#"{"type":"updateLater"}"#), Some(UiMessage::UpdateLater));
        assert_eq!(parse_ui_message(r#"{"type":"updateDownload"}"#), Some(UiMessage::UpdateDownload));
        let available = RustMessage::UpdateAvailable { version: "0.2.0".into(), notes: "n".into(), portable: false };
        assert_eq!(
            serde_json::to_string(&available).unwrap(),
            r#"{"type":"updateAvailable","version":"0.2.0","notes":"n","portable":false}"#
        );
        assert_eq!(serde_json::to_string(&RustMessage::UpdateProgress { percent: 45 }).unwrap(), r#"{"type":"updateProgress","percent":45}"#);
        assert_eq!(serde_json::to_string(&RustMessage::UpdateInstalling).unwrap(), r#"{"type":"updateInstalling"}"#);
        assert_eq!(serde_json::to_string(&RustMessage::UpdateFailed).unwrap(), r#"{"type":"updateFailed"}"#);
    }

    #[test]
    fn shield_messages_round_trip() {
        assert_eq!(
            parse_ui_message(r#"{"type":"allowAdsWithPin","pin":"2468","domain":"elpais.com"}"#),
            Some(UiMessage::AllowAdsWithPin { pin: "2468".into(), domain: "elpais.com".into() })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"setShield","on":false}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::SetShield { on: false } })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"allowAds","domain":"a.example"}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::AllowAds { domain: "a.example".into() } })
        );
        assert_eq!(
            parse_ui_message(r#"{"type":"updateFamily","token":"t","change":{"type":"removeAds","domain":"a.example"}}"#),
            Some(UiMessage::UpdateFamily { token: "t".into(), change: FamilyChange::RemoveAds { domain: "a.example".into() } })
        );
        assert_eq!(serde_json::to_value(RustMessage::AdsAllowed).unwrap(), serde_json::json!({"type":"adsAllowed"}));
        let cfg = crate::family::config::FamilyConfig { ads_allowed: vec!["elpais.com".into()], ..Default::default() };
        let view = serde_json::to_value(FamilyView::new(&cfg, &crate::family::ages::CategoryLists::default(), &Catalog::new(crate::l10n::Lang::En))).unwrap();
        assert_eq!(view["shieldOn"], true);
        assert_eq!(view["adsAllowed"], serde_json::json!(["elpais.com"]));
    }

    #[test]
    fn set_language_parses() {
        assert_eq!(parse_ui_message(r#"{"type":"setLanguage","lang":"es-AR"}"#), Some(UiMessage::SetLanguage { lang: Some("es-AR".into()) }));
        assert_eq!(parse_ui_message(r#"{"type":"setLanguage","lang":null}"#), Some(UiMessage::SetLanguage { lang: None }));
    }

    #[test]
    fn language_message_serialises() {
        let json = serde_json::to_string(&RustMessage::Language { lang: "es-AR".into(), choice: None }).unwrap();
        assert_eq!(json, r#"{"type":"language","lang":"es-AR","choice":null}"#);
        let json = serde_json::to_string(&RustMessage::Language { lang: "es-ES".into(), choice: Some("es-ES".into()) }).unwrap();
        assert_eq!(json, r#"{"type":"language","lang":"es-ES","choice":"es-ES"}"#);
    }
}
