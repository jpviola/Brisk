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

/** Interface → Rust. */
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
  | { type: "newtabReady" };

/** Rust → interface. */
export type RustMessage =
  | { type: "state"; tabs: Tab[]; activeTabId: TabId | null }
  | { type: "tabUpdated"; tab: Tab }
  | { type: "suggestions"; text: string; items: Suggestion[] }
  | { type: "focusAddressBar" }
  | { type: "showFind" }
  | { type: "findResult"; count: number; activeIndex: number }
  | { type: "mostVisited"; items: HistoryEntry[] };
