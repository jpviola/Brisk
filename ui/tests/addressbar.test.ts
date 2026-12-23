import { reduce, initialState, type AbState } from "../topbar/addressbar";
import type { Suggestion } from "../shared/protocol";

const items: Suggestion[] = [
  { kind: "tab", title: "Rust", url: "https://rust-lang.org/", tabId: 7 },
  { kind: "history", title: "Docs", url: "https://docs.rs/", tabId: null },
  { kind: "search", title: "Search for ru", url: "https://s.test/?q=ru", tabId: null },
];

function typed(text: string): AbState {
  let s = reduce(initialState("https://old.test/"), { kind: "focus" }).state;
  s = reduce(s, { kind: "input", text }).state;
  return reduce(s, { kind: "suggestions", text, items }).state;
}

test("typing emits suggest and opens", () => {
  const r = reduce(initialState("https://old.test/"), { kind: "input", text: "ru" });
  expect(r.effects).toEqual([{ type: "suggest", text: "ru" }]);
  expect(r.state.open).toBe(true);
  expect(r.state.text).toBe("ru");
});

test("arrow down then enter navigates to highlighted url", () => {
  let s = typed("ru");
  s = reduce(s, { kind: "key", key: "ArrowDown" }).state;
  s = reduce(s, { kind: "key", key: "ArrowDown" }).state;
  const r = reduce(s, { kind: "key", key: "Enter" });
  expect(r.effects).toEqual([{ type: "navigate", input: "https://docs.rs/" }]);
  expect(r.state.open).toBe(false);
});

test("enter on tab suggestion activates the tab", () => {
  let s = typed("ru");
  s = reduce(s, { kind: "key", key: "ArrowDown" }).state;
  const r = reduce(s, { kind: "key", key: "Enter" });
  expect(r.effects).toEqual([{ type: "activateTab", tabId: 7 }]);
});

test("enter without highlight navigates typed text", () => {
  const r = reduce(typed("ru"), { kind: "key", key: "Enter" });
  expect(r.effects).toEqual([{ type: "navigate", input: "ru" }]);
});

test("escape closes then reverts", () => {
  let r = reduce(typed("ru"), { kind: "key", key: "Escape" });
  expect(r.state.open).toBe(false);
  expect(r.state.text).toBe("ru");
  r = reduce(r.state, { kind: "key", key: "Escape" });
  expect(r.state.text).toBe("https://old.test/");
});

test("url change does not clobber text while editing", () => {
  let s = reduce(typed("ru"), { kind: "urlChanged", url: "https://new.test/" }).state;
  expect(s.text).toBe("ru");
  expect(s.url).toBe("https://new.test/");
  s = reduce(initialState("https://a.test/"), { kind: "urlChanged", url: "https://b.test/" }).state;
  expect(s.text).toBe("https://b.test/");
});

test("arrow keys wrap", () => {
  let s = typed("ru");
  s = reduce(s, { kind: "key", key: "ArrowUp" }).state;
  expect(s.highlighted).toBe(2);
  s = reduce(s, { kind: "key", key: "ArrowDown" }).state;
  expect(s.highlighted).toBe(-1);
});

test("stale_suggestions_ignored", () => {
  let s = reduce(initialState("https://old.test/"), { kind: "focus" }).state;
  s = reduce(s, { kind: "input", text: "r" }).state;
  s = reduce(s, { kind: "input", text: "ru" }).state;
  // The reply for "r" arrives after the user typed "ru".
  s = reduce(s, { kind: "suggestions", text: "r", items }).state;
  expect(s.items).toEqual([]);
  s = reduce(s, { kind: "suggestions", text: "ru", items }).state;
  expect(s.items).toEqual(items);
});
