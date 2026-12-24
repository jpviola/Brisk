import { setupNotes } from "../panel/notes";
import type { Note, PageRef, UiMessage } from "../shared/protocol";

const PAGE: PageRef = { url: "https://a.test/x", title: "Page X", host: "a.test" };

function note(over: Partial<Note> = {}): Note {
  return { id: 1, pageUrl: PAGE.url, pageTitle: PAGE.title, host: PAGE.host, text: "hello", createdMs: 0, updatedMs: 0, ...over };
}

function notes(page: PageRef | null = PAGE, thisPage: Note[] = []) {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const n = setupNotes(root, (m) => sent.push(m));
  n.receive({ type: "pageNotes", page, thisPage, thisSite: [], unattached: [] });
  const box = root.querySelector<HTMLTextAreaElement>("textarea.new-note")!;
  const type = (text: string) => {
    box.value = text;
    box.dispatchEvent(new Event("input"));
  };
  return { root, n, sent, box, type };
}

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("typing autosaves once after pause", () => {
  const { sent, type } = notes();
  type("h");
  vi.advanceTimersByTime(300);
  type("hi");
  vi.advanceTimersByTime(599);
  expect(sent).toEqual([]);
  vi.advanceTimersByTime(1);
  expect(sent).toHaveLength(1);
  expect(sent[0]).toMatchObject({ type: "saveNote", id: null, attach: true, text: "hi", url: PAGE.url, title: PAGE.title });
});

test("noteSaved maps key to id", () => {
  const { n, sent, type } = notes();
  type("hi");
  vi.advanceTimersByTime(600);
  const first = sent[0] as Extract<UiMessage, { type: "saveNote" }>;
  n.receive({ type: "noteSaved", key: "someone else", note: note({ id: 9 }) });
  n.receive({ type: "noteSaved", key: first.key, note: note({ id: 7, text: "hi" }) });
  type("hi there");
  vi.advanceTimersByTime(600);
  expect(sent[1]).toMatchObject({ type: "saveNote", key: first.key, id: 7, text: "hi there" });
});

test("too long shows message", () => {
  const { root, n, sent, type } = notes();
  type("x");
  vi.advanceTimersByTime(600);
  const key = (sent[0] as Extract<UiMessage, { type: "saveNote" }>).key;
  n.receive({ type: "noteSaved", key, note: null });
  expect(root.querySelector(".note-error")!.textContent).toBe("This note is too long. Notes can have up to 20,000 characters.");
  type("y".repeat(20_001));
  vi.advanceTimersByTime(600);
  expect(sent).toHaveLength(1);
  type("short again");
  expect(root.querySelector<HTMLElement>(".note-error")!.hidden).toBe(true);
});

test("undo restores", () => {
  const { root, sent } = notes(PAGE, [note({ id: 3, text: "keep me" })]);
  root.querySelector<HTMLButtonElement>('[data-id="3"] button.delete')!.click();
  expect(sent).toEqual([{ type: "deleteNote", id: 3 }]);
  const bar = root.querySelector<HTMLElement>(".undo")!;
  expect(bar.hidden).toBe(false);
  bar.querySelector("button")!.click();
  expect(sent[1]).toEqual({ type: "undeleteNote", id: 3 });
  expect(bar.hidden).toBe(true);
  root.querySelector<HTMLButtonElement>('[data-id="3"] button.delete')!.click();
  vi.advanceTimersByTime(8000);
  expect(bar.hidden).toBe(true);
});

test("links send openUrl", () => {
  const { root, sent } = notes(PAGE, [note({ id: 3, text: "read https://b.test/doc?x=1. and javascript:alert(1)" })]);
  const links = root.querySelectorAll<HTMLAnchorElement>('[data-id="3"] .note-text a');
  expect(links).toHaveLength(1);
  expect(links[0].textContent).toBe("https://b.test/doc?x=1");
  links[0].click();
  expect(sent).toEqual([{ type: "openUrl", url: "https://b.test/doc?x=1" }]);
});

test("sections follow the page", () => {
  const { root, n } = notes(null);
  expect(root.querySelector(".new-note")!.getAttribute("placeholder")).toBe("Write a note");
  n.receive({ type: "pageNotes", page: null, thisPage: [], thisSite: [], unattached: [note({ id: 5, pageUrl: null, text: "loose" })] });
  const headings = [...root.querySelectorAll("h2")].map((h) => h.textContent);
  expect(headings).toEqual(["Not tied to a page"]);
  n.receive({ type: "pageNotes", page: PAGE, thisPage: [note()], thisSite: [note({ id: 2, pageUrl: "https://a.test/y" })], unattached: [] });
  expect([...root.querySelectorAll("h2")].map((h) => h.textContent)).toEqual(["This page", "This site"]);
});

test("all notes view searches and exports", () => {
  const { root, n, sent } = notes();
  root.querySelector<HTMLButtonElement>("button.all-notes")!.click();
  expect(sent.at(-1)).toEqual({ type: "searchNotes", text: "" });
  const search = root.querySelector<HTMLInputElement>("input.search")!;
  search.value = "pho";
  search.dispatchEvent(new Event("input"));
  vi.advanceTimersByTime(200);
  expect(sent.at(-1)).toEqual({ type: "searchNotes", text: "pho" });
  n.receive({ type: "noteResults", text: "old", items: [note({ text: "stale" })] });
  n.receive({ type: "noteResults", text: "pho", items: [note({ text: "photo notes" })] });
  expect(root.querySelector(".results")!.textContent).toContain("photo notes");
  expect(root.querySelector(".results")!.textContent).not.toContain("stale");
  root.querySelector<HTMLButtonElement>("button.export-md")!.click();
  expect(sent.at(-1)).toEqual({ type: "exportNotes", format: "md" });
  n.receive({ type: "exported", fileName: "Brisk notes 2026-12-22.md" });
  expect(root.textContent).toContain("Saved to Downloads as Brisk notes 2026-12-22.md");
});

test("a page link lets its title choose its direction", () => {
  const { root, n } = notes();
  n.receive({ type: "pageNotes", page: PAGE, thisPage: [], thisSite: [note({ id: 2, pageUrl: "https://a.test/y", pageTitle: "חדשות - ynet" })], unattached: [] });
  expect(root.querySelector(".page-link")!.getAttribute("dir")).toBe("auto");
});
