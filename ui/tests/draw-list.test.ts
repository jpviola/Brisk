// Local times below are Madrid times; Node reads TZ when a Date is first made.
process.env.TZ = "Europe/Madrid";

import { defaultName, setupDrawList } from "../draw/list";
import type { DrawingInfo, UiMessage } from "../shared/protocol";

function list(items: DrawingInfo[] = []) {
  const sent: UiMessage[] = [];
  const opened: DrawingInfo[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const l = setupDrawList(root, (m) => sent.push(m), (info) => opened.push(info));
  l.receive({ type: "drawings", items });
  const card = (id: number) => root.querySelector<HTMLElement>(`.drawing[data-id="${id}"]`)!;
  return { root, l, sent, opened, card };
}

const A: DrawingInfo = { id: 1, name: "Fractions", updatedMs: 1000 };
const B: DrawingInfo = { id: 2, name: "Map of Spain", updatedMs: 3000 };
const C: DrawingInfo = { id: 3, name: "Volcano", updatedMs: 2000 };

test("renders drawings newest first", () => {
  const { root } = list([A, B, C]);
  const names = [...root.querySelectorAll(".drawing-name")].map((e) => e.textContent);
  expect(names).toEqual(["Map of Spain", "Volcano", "Fractions"]);
  const thumb = root.querySelector<HTMLImageElement>('.drawing[data-id="2"] img')!;
  expect(thumb.getAttribute("src")).toBe("/api/thumb?id=2&v=3000");
  expect(thumb.alt).toBe("");
});

test("empty list says how to start", () => {
  const { root } = list([]);
  expect(root.querySelector(".empty")!.textContent).toBe("No drawings yet. Start one with New drawing.");
});

test("opening a card opens the editor", () => {
  const { card, opened } = list([A]);
  card(1).querySelector<HTMLButtonElement>("button.open")!.click();
  expect(opened).toEqual([A]);
});

test("new drawing sends a local default name and opens what comes back", () => {
  vi.useFakeTimers();
  vi.setSystemTime(new Date(Date.UTC(2026, 11, 22, 20, 5)));
  const { root, l, sent, opened } = list([]);
  root.querySelector<HTMLButtonElement>("button.new")!.click();
  expect(sent).toEqual([{ type: "createDrawing", name: "Drawing 2026-12-22 21:05" }]);
  l.receive({ type: "drawingCreated", info: A });
  expect(opened).toEqual([A]);
  vi.useRealTimers();
});

test("default name uses local time", () => {
  expect(defaultName(new Date(Date.UTC(2026, 6, 1, 7, 9)))).toBe("Drawing 2026-07-01 09:09");
});

test("rename sends renameDrawing", () => {
  const { card, sent } = list([A]);
  card(1).querySelector<HTMLButtonElement>("button.rename")!.click();
  const input = card(1).querySelector<HTMLInputElement>("input.rename-input")!;
  expect(input.value).toBe("Fractions");
  input.value = "Fractions and decimals";
  input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
  expect(sent).toEqual([{ type: "renameDrawing", id: 1, name: "Fractions and decimals" }]);
  expect(card(1).querySelector(".drawing-name")!.textContent).toBe("Fractions and decimals");
});

test("rename with escape, blank or the same name sends nothing", () => {
  const { card, sent } = list([A]);
  const rename = (value: string, key: string) => {
    card(1).querySelector<HTMLButtonElement>("button.rename")!.click();
    const input = card(1).querySelector<HTMLInputElement>("input.rename-input")!;
    input.value = value;
    input.dispatchEvent(new KeyboardEvent("keydown", { key }));
  };
  rename("Other", "Escape");
  rename("   ", "Enter");
  rename("Fractions", "Enter");
  expect(sent).toEqual([]);
  expect(card(1).querySelector(".drawing-name")!.textContent).toBe("Fractions");
});

test("delete asks first", () => {
  const { card, sent } = list([A, B]);
  card(1).querySelector<HTMLButtonElement>("button.delete")!.click();
  expect(sent).toEqual([]);
  const confirm = card(1).querySelector<HTMLElement>(".confirm")!;
  expect(confirm.textContent).toContain("Delete “Fractions”?");
  confirm.querySelector<HTMLButtonElement>("button.cancel")!.click();
  expect(card(1).querySelector(".confirm")).toBeNull();
  expect(sent).toEqual([]);
  card(1).querySelector<HTMLButtonElement>("button.delete")!.click();
  card(1).querySelector<HTMLButtonElement>(".confirm button.confirm-delete")!.click();
  expect(sent).toEqual([{ type: "deleteDrawing", id: 1 }]);
});
