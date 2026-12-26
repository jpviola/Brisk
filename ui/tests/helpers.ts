import type { Tab } from "../shared/protocol";

export function tab(overrides: Partial<Tab> = {}): Tab {
  return {
    id: 1,
    url: "https://example.com/",
    title: "Example",
    faviconUrl: null,
    loading: false,
    canGoBack: false,
    canGoForward: false,
    asleep: false,
    audible: false,
    lastViewedMs: 0,
    isPdf: false,
    lens: { state: "none", tags: [], listDate: null, canSuggest: false },
    shield: "on",
    ...overrides,
  };
}
