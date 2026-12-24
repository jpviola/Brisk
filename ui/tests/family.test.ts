import { setupFamily } from "../family/family";
import type { FamilyView, UiMessage } from "../shared/protocol";
import { enterPin } from "./pin-helpers";

function view(over: Partial<FamilyView> = {}): FamilyView {
  return {
    dns: "cleanBrowsing",
    localBlocking: true,
    allowed: ["school.example"],
    blocked: [],
    blocksPerDay: [["2026-12-21", 3]],
    lastResetMs: null,
    listUpdatedMs: null,
    ageGroup: "child",
    social: [
      { id: "tiktok.com", label: "TikTok", on: false },
      { id: "instagram.com", label: "Instagram", on: false },
    ],
    kinds: [
      { id: "dating", label: "Dating", on: false },
      { id: "strangers", label: "Chat with strangers", on: false },
      { id: "cults", label: "Cults and fanatical groups", on: false },
      { id: "esoteric", label: "Esoteric and new age", on: true },
      { id: "pseudoscience", label: "Pseudo-science and paranormal", on: false },
    ],
    shieldOn: true,
    adsAllowed: [],
    ...over,
  };
}

function unlocked(v = view()) {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const p = setupFamily(root, (m) => sent.push(m));
  enterPin(root, "1234");
  expect(sent).toEqual([{ type: "unlockFamily", pin: "1234" }]);
  sent.length = 0;
  p.receive({ type: "familyUnlocked", token: "tok", view: v });
  return { root, sent, p };
}

test("renders social switches from view", () => {
  const { root } = unlocked();
  const switches = root.querySelectorAll<HTMLInputElement>("input.social");
  expect(switches.length).toBe(2);
  expect(switches[0].closest("label")!.textContent).toContain("TikTok");
  expect(switches[0].checked).toBe(false);
});

test("switch sends setSocial with token", () => {
  const { root, sent } = unlocked();
  const sw = root.querySelector<HTMLInputElement>('input.social[data-id="instagram.com"]')!;
  sw.checked = true;
  sw.dispatchEvent(new Event("change"));
  expect(sent).toEqual([{ type: "updateFamily", token: "tok", change: { type: "setSocial", siteId: "instagram.com", on: true } }]);
});

test("renders kinds switches from view", () => {
  const { root } = unlocked();
  const switches = root.querySelectorAll<HTMLInputElement>("input.kind");
  expect(switches.length).toBe(5);
  expect(switches[2].closest("label")!.textContent).toContain("Cults and fanatical groups");
  expect([...switches].map((s) => s.checked)).toEqual([false, false, false, true, false]);
  expect(root.textContent).toContain("Turn on only the kinds of site this computer may use.");
});

test("kind switch sends setKind with token", () => {
  const { root, sent } = unlocked();
  const sw = root.querySelector<HTMLInputElement>('input.kind[data-id="cults"]')!;
  sw.checked = true;
  sw.dispatchEvent(new Event("change"));
  expect(sent).toEqual([{ type: "updateFamily", token: "tok", change: { type: "setKind", kind: "cults", on: true } }]);
});

test("harmful-site wording and the child-abuse note", () => {
  const { root } = unlocked();
  const text = root.textContent!;
  expect(text).toContain("Brisk's harmful-site lists");
  expect(text).toContain("Block sites on Brisk's lists of harmful sites");
  expect(text).toContain("Blocks pornography, and makes searches safe, at the network level. Recommended.");
  expect(text).toContain("Lists of child sexual abuse sites are given only to vetted organisations, so Brisk can't include one");
});

test("age change asks before sending", () => {
  const { root, sent } = unlocked();
  const teen = root.querySelector<HTMLInputElement>('input[name="age"][value="teen"]')!;
  teen.checked = true;
  teen.dispatchEvent(new Event("change"));
  expect(sent).toEqual([]);
  expect(root.querySelector(".confirm")!.textContent).toContain("This resets the social site and kinds of site switches. Continue?");
  root.querySelector<HTMLButtonElement>(".confirm button.cancel")!.click();
  expect(sent).toEqual([]);
  expect(root.querySelector<HTMLInputElement>('input[name="age"][value="child"]')!.checked).toBe(true);
  teen.checked = true;
  teen.dispatchEvent(new Event("change"));
  root.querySelector<HTMLButtonElement>(".confirm button.ok")!.click();
  expect(sent).toEqual([{ type: "updateFamily", token: "tok", change: { type: "setAgeGroup", ageGroup: "teen" } }]);
});

test("pinRejected with retryAtMs shows wait message", () => {
  const { root, p } = unlocked();
  p.receive({ type: "pinRejected", retryAtMs: Date.now() + 4.5 * 60_000 });
  expect(root.querySelector("input.pin")).not.toBeNull();
  expect(root.textContent).toContain("Try again in 5 minutes");
  p.receive({ type: "pinRejected", retryAtMs: null });
  expect(root.textContent).toContain("Wrong PIN");
});

test("reset date shown when present", () => {
  const { root, p } = unlocked();
  expect(root.textContent).not.toContain("Settings set up");
  p.receive({ type: "familyUnlocked", token: "tok", view: view({ lastResetMs: Date.UTC(2026, 11, 20, 12) }) });
  expect(root.textContent).toContain("Settings set up: ");
  expect(root.textContent).toContain("2026");
});

test("shows the limits and data-folder note", () => {
  const { root } = unlocked();
  expect(root.textContent).toContain("Deleting Brisk's data folder resets these settings and deletes notes, reminders and drawings.");
  expect(root.textContent).toContain("Microsoft Family Safety");
});

test("ads section shows the switch and list", () => {
  const { root, sent } = unlocked(view({ shieldOn: true, adsAllowed: ["elpais.com"] }));
  const card = [...root.querySelectorAll("h2")].find((h) => h.textContent === "Ads and trackers")!.parentElement!;
  const box = [...card.querySelectorAll("label")].find((l) => l.textContent === "Block ads and trackers")!.querySelector("input")!;
  expect(box.checked).toBe(true);
  expect(card.textContent).toContain("Sites where ads are allowed");
  expect(card.textContent).toContain("elpais.com");
  box.checked = false;
  box.dispatchEvent(new Event("change"));
  expect(sent.pop()).toEqual({ type: "updateFamily", token: "tok", change: { type: "setShield", on: false } });
  card.querySelector<HTMLButtonElement>('button[aria-label="Remove elpais.com"]')!.click();
  expect(sent.pop()).toEqual({ type: "updateFamily", token: "tok", change: { type: "removeAds", domain: "elpais.com" } });
  const input = card.querySelector<HTMLInputElement>('input[placeholder="Add a site, like news.example"]')!;
  input.value = "news.example";
  input.closest("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(sent.pop()).toEqual({ type: "updateFamily", token: "tok", change: { type: "allowAds", domain: "news.example" } });
});

test("the always-allowed list still removes with remove", () => {
  const { root, sent } = unlocked();
  root.querySelector<HTMLButtonElement>('button[aria-label="Remove school.example"]')!.click();
  expect(sent.pop()).toEqual({ type: "updateFamily", token: "tok", change: { type: "remove", domain: "school.example" } });
});

describe("in a school room and on Linux", () => {
  afterEach(() => {
    delete document.documentElement.dataset.room;
    delete document.documentElement.dataset.os;
  });

  function roomUnlocked(v = view()) {
    const sent: UiMessage[] = [];
    const root = document.createElement("div");
    document.body.append(root);
    const p = setupFamily(root, (m) => sent.push(m));
    expect(root.querySelector(".lead")!.textContent).toBe("Enter the school PIN.");
    expect(root.querySelector("input.pin")!.getAttribute("aria-label")).toBe("School PIN");
    enterPin(root, "12345678");
    expect(sent).toEqual([{ type: "unlockFamily", pin: "12345678" }]);
    sent.length = 0;
    p.receive({ type: "familyUnlocked", token: "tok", view: v });
    return { root, sent, p };
  }

  test("room_family_page_is_read_only", () => {
    document.documentElement.dataset.room = "managed";
    const { root, sent } = roomUnlocked(view({ adsAllowed: ["elpais.com"], blocked: ["game.example"] }));
    expect(root.querySelector(".room-note")!.textContent).toBe(
      "This computer's settings come from your school. Ask the school's IT to change them.",
    );
    expect(root.querySelector("h1 + .room-note")).not.toBeNull();
    expect([...root.querySelectorAll<HTMLInputElement>("input")].filter((i) => !i.disabled)).toEqual([]);
    expect(root.querySelector("button.remove")).toBeNull();
    expect(root.querySelector("form.add")).toBeNull();
    expect(root.querySelector(".pinpad")).toBeNull();
    expect(root.querySelector(".confirm button")).toBeNull();
    // The lists are still shown, to read.
    expect(root.textContent).toContain("school.example");
    expect(root.textContent).toContain("game.example");
    expect(root.textContent).not.toContain("Deleting Brisk's data folder");
    // A forced change event sends nothing.
    const sw = root.querySelector<HTMLInputElement>("input.social")!;
    sw.checked = true;
    sw.dispatchEvent(new Event("change"));
    expect(sent).toEqual([]);
  });

  test("unreadable_family_page_explains_and_has_no_pad", () => {
    document.documentElement.dataset.room = "unreadable";
    const root = document.createElement("div");
    setupFamily(root, () => {});
    expect(root.querySelector("input.pin")).toBeNull();
    expect(root.querySelector(".room-note")!.textContent).toBe(
      "This computer's school settings can't be read, so the strictest settings apply. Ask the school's IT.",
    );
  });

  test("linux_family_page_has_linux_limits", () => {
    document.documentElement.dataset.os = "linux";
    const { root } = unlocked();
    expect(root.querySelector(".limits")!.textContent).toBe(
      "What Brisk can't do: it only protects browsing inside Brisk. A student who uses another browser bypasses it, so remove other browsers and give each student a standard account, not an administrator one.",
    );
    expect(root.textContent).not.toContain("Microsoft Family Safety");
  });
});
