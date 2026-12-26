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
  /** The tab shows a PDF in the browser's viewer: the top bar offers Edit PDF. */
  isPdf: boolean;
  /** The Lens badge for the page, from the ratings list. */
  lens: Lens;
  /** Shield's state for the page, for the menu's "Allow ads here" item. */
  shield: ShieldTab;
}

/** Shield's state for a tab: none off the web, off when a parent switched it off. */
export type ShieldTab = "none" | "off" | "on" | "allowed";

/** What the Lens badge shows. `none`: not a web page, no badge. */
export interface Lens {
  state: "none" | "rated" | "caution" | "mixed" | "unknown";
  tags: string[];
  listDate: string | null;
  canSuggest: boolean;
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
export type AllowFor = "hour" | "always" | "today";
export type AgeGroup = "child" | "teen" | "adult";

export type FamilyChange =
  | { type: "setDns"; dns: DnsChoice }
  | { type: "setLocalBlocking"; on: boolean }
  | { type: "allow"; domain: string }
  | { type: "block"; domain: string }
  | { type: "remove"; domain: string }
  | { type: "setAgeGroup"; ageGroup: AgeGroup }
  | { type: "setSocial"; siteId: string; on: boolean }
  | { type: "setKind"; kind: KindId; on: boolean }
  | { type: "setShield"; on: boolean }
  | { type: "allowAds"; domain: string }
  | { type: "removeAds"; domain: string };

/** The kinds of site a parent can switch (ids match Rust's `Kind`). */
export type KindId = "dating" | "strangers" | "cults" | "esoteric" | "pseudoscience";

export interface KindView {
  id: KindId;
  label: string;
  on: boolean;
}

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
  kinds: KindView[];
  shieldOn: boolean;
  adsAllowed: string[];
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

/** An open PDF; `pages` are [width, height] in points, as shown (rotation applied). */
export interface DocInfo {
  id: number;
  name: string;
  pages: [number, number][];
  rev: number;
  encryptedInput: boolean;
}

export type FieldKind = "text" | "checkbox" | "choice";

export interface FormField {
  name: string;
  kind: FieldKind;
  /** Text as typed; "on"/"off" for a checkbox; the chosen option for a choice. */
  value: string;
  options: string[];
}

export type NumberPosition = "bottomCenter" | "bottomRight" | "topRight";

/** A change to an open PDF. Pages are 0-based; coordinates are points on the page as shown,
 * origin bottom-left. */
export type PdfCommand =
  | { type: "rotate"; pages: number[]; quarterTurns: number }
  | { type: "delete"; pages: number[] }
  | { type: "move"; from: number[]; to: number }
  | { type: "merge"; other: number }
  | { type: "addText"; page: number; x: number; y: number; text: string; sizePt: number; color: string }
  | { type: "addImage"; page: number; x: number; y: number; w: number; h: number; upload: number }
  | { type: "highlight"; page: number; rects: [number, number, number, number][] }
  | { type: "ink"; page: number; strokes: [number, number][][]; widthPt: number; color: string }
  | { type: "fillField"; name: string; value: string }
  | { type: "sign"; page: number; x: number; y: number; w: number; h: number; upload: number }
  | { type: "pageNumbers"; startAt: number; skipFirst: boolean; position: NumberPosition }
  | { type: "watermark"; text: string; opacity: number };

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
  | { type: "allowAdsWithPin"; pin: string; domain: string }
  | { type: "openFamily" }
  | { type: "suggestRating"; domain: string }
  | { type: "addDesktopShortcut" }
  | { type: "hideToolsHint" }
  | { type: "togglePanel"; tool: PanelTool }
  | { type: "openTool"; tool: Tool }
  | { type: "panelReady" }
  | { type: "updateNow" }
  | { type: "updateLater" }
  | { type: "updateDownload" }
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
  | { type: "deleteDrawing"; id: number }
  | { type: "editPdf" }
  /** ⋯ menu or setup: the interface language; null follows Windows. */
  | { type: "setLanguage"; lang: string | null }
  | { type: "pdfReady" }
  | { type: "pdfOpen" }
  | { type: "pdfMerge"; doc: number | null }
  | { type: "pdfOpenImages" }
  | { type: "pdfPassword"; password: string | null }
  | { type: "pdfApply"; doc: number; cmd: PdfCommand }
  | { type: "pdfUndo"; doc: number }
  | { type: "pdfFields"; doc: number }
  | { type: "pdfSave"; doc: number; saveAs: boolean }
  | { type: "pdfSplit"; doc: number; ranges: string }
  | { type: "pdfToImages"; doc: number }
  | { type: "pdfProtect"; doc: number; password: string }
  | { type: "pdfCompress"; doc: number }
  | { type: "pdfClose"; doc: number };

/** Rust → interface. */
export type RustMessage =
  | { type: "state"; tabs: Tab[]; activeTabId: TabId | null }
  | { type: "tabUpdated"; tab: Tab }
  | { type: "suggestions"; text: string; items: Suggestion[] }
  | { type: "focusAddressBar" }
  | { type: "showFind" }
  | { type: "findResult"; count: number; activeIndex: number }
  | { type: "updateAvailable"; version: string; notes: string; portable: boolean }
  | { type: "updateProgress"; percent: number }
  | { type: "updateInstalling" }
  | { type: "updateFailed" }
  /** The language in use and the stored choice (null follows Windows). */
  | { type: "language"; lang: string; choice: string | null }
  | { type: "mostVisited"; items: HistoryEntry[]; showToolsHint: boolean }
  | { type: "familyUnlocked"; token: string; view: FamilyView }
  | { type: "pinRejected"; retryAtMs: number | null }
  | { type: "pinSet" }
  | { type: "domainAllowed" }
  | { type: "adsAllowed" }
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
  | { type: "drawingCreated"; info: DrawingInfo }
  | { type: "pdfOpened"; info: DocInfo }
  | { type: "pdfChanged"; info: DocInfo }
  | { type: "pdfFieldsList"; doc: number; fields: FormField[] }
  | { type: "pdfPasswordNeeded"; name: string; retry: boolean }
  | { type: "pdfError"; message: string }
  | { type: "pdfSaved"; fileNames: string[] }
  | { type: "pdfCompressed"; before: number; after: number; fileName: string }
  | { type: "pdfBusy"; label: string | null };
