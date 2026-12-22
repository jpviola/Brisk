import { renderTabs } from "../topbar/tabstrip";
import type { UiMessage } from "../shared/protocol";
import { tab } from "./helpers";

function setup() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  renderTabs(root, [tab({ id: 1 }), tab({ id: 2, title: "Two" }), tab({ id: 3, title: "Three" })], 2, (m) => sent.push(m));
  return { root, sent };
}

test("renders one element per tab with active class", () => {
  const { root } = setup();
  const tabs = root.querySelectorAll(".tab");
  expect(tabs.length).toBe(3);
  expect(tabs[1].classList.contains("active")).toBe(true);
  expect(tabs[0].classList.contains("active")).toBe(false);
});

test("close button sends closeTab", () => {
  const { root, sent } = setup();
  (root.querySelectorAll(".tab .close")[2] as HTMLElement).click();
  expect(sent).toEqual([{ type: "closeTab", tabId: 3 }]);
});

test("drop sends moveTab with target index", () => {
  const { root, sent } = setup();
  const tabs = root.querySelectorAll(".tab");
  const data = new Map<string, string>();
  const dt = { setData: (k: string, v: string) => data.set(k, v), getData: (k: string) => data.get(k) ?? "", effectAllowed: "", dropEffect: "" };
  const start = new Event("dragstart", { bubbles: true }) as Event & { dataTransfer: unknown };
  start.dataTransfer = dt;
  tabs[0].dispatchEvent(start);
  const drop = new Event("drop", { bubbles: true, cancelable: true }) as Event & { dataTransfer: unknown };
  drop.dataTransfer = dt;
  tabs[2].dispatchEvent(drop);
  expect(sent).toEqual([{ type: "moveTab", tabId: 1, toIndex: 2 }]);
});
