// TypeScript mirror of crates/brisk-core/src/protocol.rs. Keep the two in step.

export type TabId = number;

export interface Tab {
  id: TabId;
  url: string;
  title: string;
  faviconUrl: string | null;
  loading: boolean;
  canGoBack: boolean;
  canGoForward: boolean;
  asleep: boolean;
  audible: boolean;
  lastViewedMs: number;
}

export type SuggestionKind = "tab" | "history" | "search";

export interface Suggestion {
  kind: SuggestionKind;
  title: string;
  url: string;
  tabId: TabId | null;
}

export interface HistoryEntry {
  url: string;
  title: string;
  visitCount: number;
  lastVisitMs: number;
}

export type DnsChoice = "cleanBrowsing" | "cloudflare" | "off";
export type AllowFor = "hour" | "always";
export type AgeGroup = "child" | "teen" | "adult";

export type FamilyChange =
  | { type: "setDns"; dns: DnsChoice }
  | { type: "setLocalBlocking"; on: boolean }
  | { type: "allow"; domain: string }
  | { type: "block"; domain: string }
  | { type: "remove"; domain: string }
  | { type: "setAgeGroup"; ageGroup: AgeGroup }
  | { type: "setSocial"; siteId: string; on: boolean };

/** One social switch on the family page. */
export interface SocialView {
  id: string;
  label: string;
  on: boolean;
}

/** The family settings as the family page sees them (no PIN hash). */
export interface FamilyView {
  dns: DnsChoice;
  localBlocking: boolean;
  allowed: string[];
  blocked: string[];
  blocksPerDay: [string, number][];
  lastResetMs: number | null;
  listUpdatedMs: number | null;
  ageGroup: AgeGroup | null;
  social: SocialView[];
}

/** Interface → Rust. */
/** Tools shown in the side panel, and tools that open in their own tab. */
export type PanelTool = "notes" | "reminders";
export type Tool = "draw" | "pdf";

/** A page notes are tied to: URL without the #fragment, title, host ("" for files). */
export interface PageRef {
  url: string;
  title: string;
  host: string;
}

export interface Note {
  id: number;
  pageUrl: string | null;
  pageTitle: string;
  host: string;
  text: string;
  createdMs: number;
  updatedMs: number;
}

export type ExportFormat = "txt" | "md";

/** A drawing on the draw page. */
export interface DrawingInfo {
  id: number;
  name: string;
  updatedMs: number;
}

/** A reminder; `dueMs` is UTC. */
export interface Reminder {
  id: number;
  title: string;
  dueMs: number;
  pageUrl: string | null;
  pageTitle: string;
  done: boolean;
  createdMs: number;
}

export type UiMessage =
  | { type: "ready" }
  | { type: "navigate"; input: string }
  | { type: "newTab" }
  | { type: "closeTab"; tabId: TabId }
  | { type: "activateTab"; tabId: TabId }
  | { type: "moveTab"; tabId: TabId; toIndex: number }
  | { type: "back" }
  | { type: "forward" }
  | { type: "reload" }
  | { type: "stop" }
  | { type: "suggest"; text: string }
  | { type: "setUiHeight"; px: number }
  | { type: "find"; text: string; forward: boolean }
  | { type: "stopFind" }
  | { type: "newtabReady" }
  | { type: "setPin"; pin: string; ageGroup: AgeGroup }
  | { type: "unlockFamily"; pin: string }
  | { type: "updateFamily"; token: string; change: FamilyChange }
  | { type: "changePin"; token: string; newPin: string }
  | { type: "allowDomain"; pin: string; domain: string; duration: AllowFor }
  | { type: "openFamily" }
  | { type: "hideToolsHint" }
  | { type: "togglePanel"; tool: PanelTool }
  | { type: "openTool"; tool: Tool }
  | { type: "panelReady" }
  | { type: "openUrl"; url: string }
  | { type: "saveNote"; key: string; id: number | null; attach: boolean; text: string; url?: string | null; title?: string }
  | { type: "deleteNote"; id: number }
  | { type: "undeleteNote"; id: number }
  | { type: "searchNotes"; text: string }
  | { type: "exportNotes"; format: ExportFormat }
  | { type: "addReminder"; title: string; dueMs: number; attach: boolean; url?: string | null; pageTitle?: string }
  | { type: "updateReminder"; id: number; title: string; dueMs: number }
  | { type: "setReminderDone"; id: number; done: boolean }
  | { type: "deleteReminder"; id: number }
  | { type: "remindersReady" }
  | { type: "drawReady" }
  | { type: "createDrawing"; name: string }
  | { type: "renameDrawing"; id: number; name: string }
  | { type: "deleteDrawing"; id: number };

/** Rust → interface. */
export type RustMessage =
  | { type: "state"; tabs: Tab[]; activeTabId: TabId | null }
  | { type: "tabUpdated"; tab: Tab }
  | { type: "suggestions"; text: string; items: Suggestion[] }
  | { type: "focusAddressBar" }
  | { type: "showFind" }
  | { type: "findResult"; count: number; activeIndex: number }
  | { type: "mostVisited"; items: HistoryEntry[]; showToolsHint: boolean }
  | { type: "familyUnlocked"; token: string; view: FamilyView }
  | { type: "pinRejected"; retryAtMs: number | null }
  | { type: "pinSet" }
  | { type: "domainAllowed" }
  | { type: "panelState"; open: PanelTool | null }
  | { type: "activePage"; url: string | null; title: string }
  | { type: "pageNotes"; page: PageRef | null; thisPage: Note[]; thisSite: Note[]; unattached: Note[] }
  | { type: "noteSaved"; key: string; note: Note | null }
  | { type: "noteResults"; text: string; items: Note[] }
  | { type: "exported"; fileName: string }
  | { type: "reminders"; due: Reminder[]; upcoming: Reminder[]; done: Reminder[]; focus: number | null }
  | { type: "reminderRefused"; reason: string }
  | { type: "reminderBadge"; count: number }
  | { type: "drawings"; items: DrawingInfo[] }
  | { type: "drawingCreated"; info: DrawingInfo };
