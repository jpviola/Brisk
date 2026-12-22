import type { Suggestion, UiMessage } from "../shared/protocol";

export interface AbState {
  /** What the field shows. */
  text: string;
  /** The active tab's current URL. */
  url: string;
  /** The suggestions dropdown is open (the user is editing). */
  open: boolean;
  items: Suggestion[];
  /** Index into items, or -1 for none. */
  highlighted: number;
}

export type AbEvent =
  | { kind: "focus" }
  | { kind: "input"; text: string }
  | { kind: "key"; key: string }
  | { kind: "suggestions"; text: string; items: Suggestion[] }
  | { kind: "urlChanged"; url: string };

export interface AbResult {
  state: AbState;
  effects: UiMessage[];
}

export function initialState(url: string): AbState {
  return { text: url, url, open: false, items: [], highlighted: -1 };
}

/** The address bar's behaviour, as a pure function. */
export function reduce(state: AbState, ev: AbEvent): AbResult {
  switch (ev.kind) {
    case "focus":
      return { state, effects: [] };
    case "input":
      return {
        state: { ...state, text: ev.text, open: true, highlighted: -1 },
        effects: [{ type: "suggest", text: ev.text }],
      };
    case "suggestions":
      // Replies for text the user has since changed are stale.
      if (!state.open || ev.text !== state.text) return { state, effects: [] };
      return { state: { ...state, items: ev.items, highlighted: -1 }, effects: [] };
    case "urlChanged":
      return { state: { ...state, url: ev.url, text: state.open ? state.text : ev.url }, effects: [] };
    case "key":
      return onKey(state, ev.key);
  }
}

function onKey(state: AbState, key: string): AbResult {
  const n = state.items.length;
  switch (key) {
    case "ArrowDown":
      if (!state.open || n === 0) return { state, effects: [] };
      return { state: { ...state, highlighted: state.highlighted + 1 >= n ? -1 : state.highlighted + 1 }, effects: [] };
    case "ArrowUp":
      if (!state.open || n === 0) return { state, effects: [] };
      return { state: { ...state, highlighted: state.highlighted - 1 < -1 ? n - 1 : state.highlighted - 1 }, effects: [] };
    case "Enter": {
      const item = state.items[state.highlighted];
      const closed = { ...state, open: false, items: [], highlighted: -1 };
      if (item && item.kind === "tab" && item.tabId !== null) {
        return { state: { ...closed, text: state.url }, effects: [{ type: "activateTab", tabId: item.tabId }] };
      }
      const input = item ? item.url : state.text.trim();
      if (!input) return { state: closed, effects: [] };
      return { state: { ...closed, text: input }, effects: [{ type: "navigate", input }] };
    }
    case "Escape":
      if (state.open) return { state: { ...state, open: false, items: [], highlighted: -1 }, effects: [] };
      return { state: { ...state, text: state.url }, effects: [] };
    default:
      return { state, effects: [] };
  }
}
