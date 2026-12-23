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

function shieldMenu() {
  const sent: UiMessage[] = [];
  const allowed: string[] = [];
  const button = document.createElement("button");
  const menu = document.createElement("ul");
  const ctl = setupMenu(button, menu, (m) => sent.push(m), () => {}, (site) => allowed.push(site));
  const find = (label: string) => [...menu.querySelectorAll("button")].find((b) => b.textContent === label);
  return { sent, allowed, button, menu, ctl, find };
}

test("shield item allows ads when on", () => {
  const m = shieldMenu();
  m.ctl.setTab({ url: "https://www.elpais.com/x", shield: "on" });
  m.button.click();
  m.find("Site not working? Allow ads here…")!.click();
  expect(m.allowed).toEqual(["elpais.com"]);
  expect(m.sent).toEqual([]);
  expect(m.menu.hidden).toBe(true);
});

test("shield item opens family when allowed", () => {
  const m = shieldMenu();
  m.ctl.setTab({ url: "https://elpais.com/", shield: "allowed" });
  m.button.click();
  expect(m.find("Site not working? Allow ads here…")).toBeUndefined();
  m.find("Ads are allowed here")!.click();
  expect(m.sent).toEqual([{ type: "openFamily" }]);
});

test("no shield item on brisk pages or when off", () => {
  const m = shieldMenu();
  for (const shield of ["none", "off"] as const) {
    m.ctl.setTab({ url: "https://elpais.com/", shield });
    expect(m.find("Site not working? Allow ads here…")).toBeUndefined();
    expect(m.find("Ads are allowed here")).toBeUndefined();
  }
  m.ctl.setTab(null);
  expect(m.find("Site not working? Allow ads here…")).toBeUndefined();
  expect(m.find("Family settings")).toBeDefined();
});
