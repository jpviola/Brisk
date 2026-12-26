// The whole top bar page, loaded as Brisk loads it, under a given language.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { RustMessage, UiMessage } from "../shared/protocol";
import { expectLocalized } from "./l10n-helpers";
import { tab } from "./helpers";
import { langLabel } from "../shared/l10n";

const sent: UiMessage[] = [];
let receive: ((json: string) => void) | null = null;

function deliver(msg: RustMessage) {
  receive!(JSON.stringify(msg));
}

beforeAll(async () => {
  const html = readFileSync(resolve(__dirname, "../topbar/index.html"), "utf8");
  document.body.innerHTML = html.split("<body>")[1].split("</body>")[0];
  document.documentElement.lang = "x-pseudo";
  window.brisk = {
    send: (json: string) => sent.push(JSON.parse(json) as UiMessage),
    set onMessage(fn: ((json: string) => void) | null) {
      receive = fn;
    },
    get onMessage() {
      return receive;
    },
  };
  await import("../topbar/main");
});

const $ = (sel: string) => document.querySelector<HTMLElement>(sel)!;
const menuButtons = () => [...document.querySelectorAll<HTMLButtonElement>("#menu button")];

test("every top bar word comes from the catalogue", () => {
  deliver({
    type: "state",
    tabs: [
      tab({ id: 1, title: "Example", lens: { state: "rated", tags: ["educational", "faith:jewish"], listDate: "2026-12-20", canSuggest: true } }),
      tab({ id: 2, url: "brisk://newtab/", title: "" }),
    ],
    activeTabId: 1,
  });
  deliver({ type: "reminderBadge", count: 2 });
  deliver({ type: "updateAvailable", version: "0.2.0", notes: "", portable: false });
  $("#menubutton").click();
  menuButtons().find((b) => b.dataset.l10n === "lang-menu")!.click();
  $("#lens").click();
  expectLocalized(document.body);
  $("#lens").click();
  menuButtons().find((b) => b.dataset.l10n === "menu-allow-ads")!.click();
  expectLocalized(document.body);
  document.dispatchEvent(new MouseEvent("mousedown"));
});

test("language_item_sends_set_language", () => {
  sent.length = 0;
  $("#menubutton").click();
  const langItem = menuButtons().find((b) => b.dataset.l10n === "lang-menu")!;
  if (!document.querySelector("#menu [data-lang]")) langItem.click();
  const option = (code: string) => document.querySelector<HTMLButtonElement>(`#menu [data-lang="${code}"]`)!;
  expect(option("es-AR").textContent).toBe(langLabel("es-AR"));
  const codes = [...document.querySelectorAll<HTMLButtonElement>("#menu [data-lang]")].map((b) => b.dataset.lang);
  expect(codes).toEqual(["windows", "en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "fr", "de", "it", "ar", "he", "zh-Hans", "ja", "ko"]);
  option("es-AR").click();
  option("windows").click();
  expect(sent).toEqual([
    { type: "setLanguage", lang: "es-AR" },
    { type: "setLanguage", lang: null },
  ]);
  expect($("#menu").textContent).toMatch(/⟦Chromium's menus change when Brisk restarts\.~+⟧/);
});

test("switching_language_relabels_open_pin_pad", () => {
  if ($("#menu").hidden) $("#menubutton").click();
  menuButtons().find((b) => b.dataset.l10n === "menu-allow-ads")!.click();
  const pop = $("#adspop");
  expect(pop.hidden).toBe(false);
  const pin = pop.querySelector<HTMLInputElement>("input.pin")!;
  pop.querySelector<HTMLButtonElement>('[data-digit="1"]')!.click();
  pop.querySelector<HTMLButtonElement>('[data-digit="2"]')!.click();
  $("#menubutton").click();
  expect($("#menu").hidden).toBe(false);
  deliver({ type: "language", lang: "es-AR", choice: "es-AR" });
  expect(pop.hidden).toBe(false);
  expect(pin.value).toBe("12");
  expect(pop.querySelector("h2")!.textContent).toBe("¿Permitir anuncios en example.com?");
  expect(pop.querySelector(".ads-line")!.textContent).toBe("Se necesita el PIN de un adulto responsable.");
  expect($("#menu").hidden).toBe(false);
  expect(menuButtons().find((b) => b.dataset.l10n === "lang-menu")!.textContent).toBe("Idioma…");
  expect(document.querySelector<HTMLButtonElement>('#menu [data-lang="es-AR"]')!.getAttribute("aria-checked")).toBe("true");
  expect($("#address").getAttribute("placeholder")).toBe("Buscá o escribí una dirección web");
  expect([...document.querySelectorAll(".tab .label")].map((l) => l.textContent)).toEqual(["Example", "Nueva pestaña"]);
  expect(document.documentElement.lang).toBe("es-AR");
});
