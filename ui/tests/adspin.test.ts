import { setupAdsPin, siteOf } from "../topbar/adspin";
import { pinRejectedText } from "../shared/pinpad";
import type { UiMessage } from "../shared/protocol";
import { enterPin } from "./pin-helpers";

function pad() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  let resized = 0;
  const p = setupAdsPin(root, (m) => sent.push(m), () => resized++);
  return { sent, root, p, resized: () => resized };
}

test("shows the site and the parent line", () => {
  const { root, p, resized } = pad();
  expect(root.hidden).toBe(true);
  p.show("elpais.com");
  expect(root.hidden).toBe(false);
  expect(root.textContent).toContain("Allow ads on elpais.com?");
  expect(root.textContent).toContain("A parent's PIN is needed.");
  expect(resized()).toBeGreaterThan(0);
});

test("pin sends allowAdsWithPin", () => {
  const { root, p, sent } = pad();
  p.show("elpais.com");
  enterPin(root, "2468");
  expect(sent).toEqual([{ type: "allowAdsWithPin", pin: "2468", domain: "elpais.com" }]);
});

test("wrong pin shows the lockout text", () => {
  const { root, p } = pad();
  p.show("elpais.com");
  expect(p.receive({ type: "pinRejected", retryAtMs: null })).toBe(true);
  expect(root.textContent).toContain(pinRejectedText(null));
  expect(root.hidden).toBe(false);
});

test("adsAllowed hides it", () => {
  const { root, p } = pad();
  p.show("elpais.com");
  expect(p.receive({ type: "adsAllowed" })).toBe(true);
  expect(root.hidden).toBe(true);
  expect(p.height()).toBe(0);
});

test("ignores messages while closed, and Escape closes it", () => {
  const { root, p } = pad();
  expect(p.receive({ type: "pinRejected", retryAtMs: null })).toBe(false);
  p.show("elpais.com");
  root.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  expect(root.hidden).toBe(true);
});

test("siteOf strips www and lowercases", () => {
  expect(siteOf("https://WWW.ElPais.com/a")).toBe("elpais.com");
  expect(siteOf("https://news.example/")).toBe("news.example");
  expect(siteOf("not a url")).toBe("");
});
