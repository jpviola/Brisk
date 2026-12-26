import { blockedDomain } from "../blocked/domain";
import { setupBlocked } from "../blocked/blocked";
import type { UiMessage } from "../shared/protocol";
import { enterPin } from "./pin-helpers";

test("reads and trims the domain", () => {
  expect(blockedDomain("?domain=www.adult.example")).toBe("www.adult.example");
  expect(blockedDomain("?domain=%3Cb%3Ex%3C%2Fb%3E")).toBe("<b>x</b>");
  expect(blockedDomain("")).toBe("");
  expect(blockedDomain("?domain=" + "a".repeat(400)).length).toBe(253);
});

function page(search: string) {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  const p = setupBlocked(root, (m) => sent.push(m), search);
  return { root, sent, p };
}

test("heading follows reason", () => {
  expect(page("?domain=tiktok.com&reason=social").root.querySelector("h1")!.textContent).toBe("Social media is turned off on this computer");
  const headings: [string, string][] = [
    ["porn", "This site shows pornography"],
    ["drugs", "This site sells drugs"],
    ["weapons", "This site sells weapons or explains making them"],
    ["terrorism", "This site promotes terrorism"],
    ["hate", "This site promotes hate"],
    ["dating", "Dating sites are turned off on this computer"],
    ["strangers", "Chat with strangers is turned off on this computer"],
    ["cults", "Sites of cults and fanatical groups are turned off on this computer"],
    ["esoteric", "Esoteric and new age sites are turned off on this computer"],
    ["pseudoscience", "Pseudo-science and paranormal sites are turned off on this computer"],
    ["category", "This page isn't available in Brisk"],
    ["parent", "This page isn't available in Brisk"],
  ];
  for (const [reason, heading] of headings) {
    expect(page(`?domain=x.example&reason=${reason}`).root.querySelector("h1")!.textContent, reason).toBe(heading);
  }
  expect(page("?domain=x.example&reason=adult").root.querySelector("h1")!.textContent).toBe("This page isn't available in Brisk");
  expect(page("?domain=x.example").root.querySelector("h1")!.textContent).toBe("This page isn't available in Brisk");
  expect(page("?domain=%3Cb%3E&reason=social").root.querySelector(".domain")!.textContent).toBe("<b>");
});

test("ask a parent sends allowDomain with duration", () => {
  const { root, sent } = page("?domain=tiktok.com&reason=social");
  expect(root.querySelector("input.pin")).toBeNull();
  root.querySelector<HTMLButtonElement>("button.ask")!.click();
  enterPin(root, "1234");
  expect(sent).toEqual([{ type: "allowDomain", pin: "1234", domain: "tiktok.com", duration: "hour" }]);
  root.querySelector<HTMLInputElement>('input[name="duration"][value="always"]')!.checked = true;
  enterPin(root, "1234");
  expect(sent[1]).toEqual({ type: "allowDomain", pin: "1234", domain: "tiktok.com", duration: "always" });
});

test("wrong pin shows a message", () => {
  const { root, p } = page("?domain=tiktok.com&reason=social");
  root.querySelector<HTMLButtonElement>("button.ask")!.click();
  p.receive({ type: "pinRejected", retryAtMs: null });
  expect(root.textContent).toContain("Wrong PIN");
});

test("domainAllowed shows nothing more", () => {
  const { root, p } = page("?domain=tiktok.com&reason=social");
  root.querySelector<HTMLButtonElement>("button.ask")!.click();
  p.receive({ type: "domainAllowed" });
  expect(root.querySelector("input.pin")).toBeNull();
  expect(root.querySelector("button.ask")).toBeNull();
});

test("block screen words come from the catalogue", async () => {
  const { initL10n } = await import("../shared/l10n");
  const { expectLocalized } = await import("./l10n-helpers");
  initL10n("x-pseudo");
  try {
    const { root } = page("?domain=bet.example&reason=drugs");
    root.querySelector<HTMLButtonElement>(".ask")!.click();
    expectLocalized(root);
    expect(root.querySelector(".domain")!.hasAttribute("data-l10n-data")).toBe(true);
  } finally {
    initL10n("en");
  }
});

test("block_screen_kind_text_in_spanish", async () => {
  const { initL10n } = await import("../shared/l10n");
  initL10n("es");
  try {
    expect(page("?domain=x.example&reason=drugs").root.querySelector("h1")!.textContent).toBe("Este sitio vende drogas");
    expect(page("?domain=x.example&reason=dating").root.querySelector("h1")!.textContent).toBe("Los sitios de citas están desactivados en esta computadora");
    initL10n("es-ES");
    expect(page("?domain=x.example&reason=dating").root.querySelector("h1")!.textContent).toBe("Los sitios de citas están desactivados en este ordenador");
  } finally {
    initL10n("en");
  }
});

describe("in a school room", () => {
  afterEach(() => {
    delete document.documentElement.dataset.room;
  });

  test("room_block_page_allows_today_only", () => {
    document.documentElement.dataset.room = "managed";
    const { root, sent } = page("?domain=game.example&reason=parent");
    const ask = root.querySelector<HTMLButtonElement>("button.ask")!;
    expect(ask.textContent).toBe("Ask a teacher");
    ask.click();
    expect(root.querySelector('input[name="duration"]')).toBeNull();
    expect(root.querySelector(".lead")!.textContent).toBe("A teacher can let this site through until midnight with the school PIN.");
    expect(root.querySelector("button.submit")!.textContent).toBe("Allow today");
    expect(root.querySelector("input.pin")!.getAttribute("aria-label")).toBe("School PIN");
    enterPin(root, "12345678");
    expect(sent).toEqual([{ type: "allowDomain", pin: "12345678", domain: "game.example", duration: "today" }]);
  });

  test("unreadable_block_page_has_no_ask", () => {
    document.documentElement.dataset.room = "unreadable";
    const { root } = page("?domain=game.example&reason=parent");
    expect(root.querySelector("button.ask")).toBeNull();
    expect(root.querySelector(".room-note")!.textContent).toBe(
      "This computer's school settings can't be read, so the strictest settings apply. Ask the school's IT.",
    );
  });
});
