import { setupNewtab } from "../newtab/newtab";
import type { HistoryEntry, UiMessage } from "../shared/protocol";

function entry(i: number): HistoryEntry {
  return { url: `https://site${i}.example/page`, title: `Site ${i}`, visitCount: 20 - i, lastVisitMs: 0 };
}

function setup() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  const page = setupNewtab(root, (m) => sent.push(m));
  return { root, sent, page };
}

test("renders up to 8 tiles from mostVisited", () => {
  const { root, page } = setup();
  page.mostVisited(Array.from({ length: 10 }, (_, i) => entry(i)));
  const tiles = root.querySelectorAll<HTMLAnchorElement>("a.tile");
  expect(tiles.length).toBe(8);
  expect(tiles[0].getAttribute("href")).toBe("https://site0.example/page");
  expect(tiles[0].querySelector(".label")!.textContent).toBe("Site 0");
  expect(tiles[0].querySelector(".host")!.textContent).toBe("site0.example");
  expect(tiles[0].querySelector("img")!.getAttribute("src")).toBe("https://site0.example/favicon.ico");
});

test("submitting the search box sends navigate with the text", () => {
  const { root, sent } = setup();
  const input = root.querySelector<HTMLInputElement>("input.search")!;
  input.value = "  rust lang ";
  root.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(sent).toEqual([{ type: "navigate", input: "rust lang" }]);
  input.value = "   ";
  root.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(sent.length).toBe(1);
});

test("empty history shows only the search box", () => {
  const { root, page } = setup();
  page.mostVisited([]);
  expect(root.querySelectorAll("a.tile").length).toBe(0);
  expect(root.querySelector<HTMLElement>(".tiles")!.hidden).toBe(true);
  expect(root.querySelector("input.search")).not.toBeNull();
});

test("hint shown once and close sends hideToolsHint", () => {
  const { root, sent, page } = setup();
  page.mostVisited([], false);
  expect(root.querySelector(".toolshint")).toBeNull();
  page.mostVisited([], true);
  const hint = root.querySelector<HTMLElement>(".toolshint")!;
  expect(hint.textContent).toContain("Notes, Reminders, Draw and PDF are up in the top bar.");
  hint.querySelector<HTMLButtonElement>("button")!.click();
  expect(sent).toEqual([{ type: "hideToolsHint" }]);
  expect(root.querySelector(".toolshint")).toBeNull();
  page.mostVisited([], true);
  expect(root.querySelector(".toolshint")).toBeNull();
});

test("new tab words come from the catalogue", async () => {
  const { initL10n } = await import("../shared/l10n");
  const { expectLocalized } = await import("./l10n-helpers");
  initL10n("x-pseudo");
  try {
    const { root, page } = setup();
    page.mostVisited([entry(1), entry(2)], true);
    expectLocalized(root);
  } finally {
    initL10n("en");
  }
});
