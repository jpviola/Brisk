import { setupMenu } from "../topbar/menu";
import type { UiMessage } from "../shared/protocol";

test("family settings sends openFamily and closes the menu", () => {
  const sent: UiMessage[] = [];
  const button = document.createElement("button");
  const menu = document.createElement("ul");
  let toggles = 0;
  setupMenu(button, menu, (m) => sent.push(m), () => toggles++);
  expect(menu.hidden).toBe(true);
  button.click();
  expect(menu.hidden).toBe(false);
  const item = [...menu.querySelectorAll("button")].find((b) => b.textContent === "Family settings")!;
  item.click();
  expect(sent).toEqual([{ type: "openFamily" }]);
  expect(menu.hidden).toBe(true);
  expect(toggles).toBe(2);
});

test("add Brisk to the desktop sends addDesktopShortcut", () => {
  const sent: UiMessage[] = [];
  const button = document.createElement("button");
  const menu = document.createElement("ul");
  setupMenu(button, menu, (m) => sent.push(m), () => {});
  button.click();
  [...menu.querySelectorAll("button")].find((b) => b.textContent === "Add Brisk to the desktop")!.click();
  expect(sent).toEqual([{ type: "addDesktopShortcut" }]);
  expect(menu.hidden).toBe(true);
});
