// Pseudo-mode checks for the pages Task 5 translates: every visible word comes from t().
import { excalidrawLangCode } from "../draw/lang";
import { setupDrawList } from "../draw/list";
import { setupFamily } from "../family/family";
import { setupNewtab } from "../newtab/newtab";
import { mountPanel, setupPanel } from "../panel/panel";
import { setupBlocked } from "../blocked/blocked";
import { setupPdf } from "../pdf/page";
import { setupSetup } from "../setup/setup";
import { initL10n, LANG_NAMES, langLabel, selectableLangs } from "../shared/l10n";
import type { DocInfo, FamilyView, UiMessage } from "../shared/protocol";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expectLocalized } from "./l10n-helpers";

afterEach(() => {
  initL10n("en");
  document.documentElement.lang = "en";
  document.body.replaceChildren();
});

function mount() {
  const root = document.createElement("div");
  document.body.append(root);
  return root;
}

test("setup_page_is_localized", () => {
  initL10n("x-pseudo");
  const root = mount();
  setupSetup(root, () => {}, true);
  expectLocalized(root);
  root.querySelector<HTMLButtonElement>('button.age[data-age="child"]')!.click();
  expectLocalized(root);
});

test("setup_language_selector_sends_and_relabels", () => {
  initL10n("en");
  const sent: UiMessage[] = [];
  const root = mount();
  setupSetup(root, (m) => sent.push(m));
  const select = root.querySelector<HTMLSelectElement>("select.lang-select")!;
  // Above the age question.
  expect(select.compareDocumentPosition(root.querySelector("h1")!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect([...select.options].map((o) => o.value)).toEqual(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "fr", "de", "it", "ar", "he", "zh-Hans", "ja", "ko"]);
  expect([...select.options].map((o) => o.textContent)).toEqual(selectableLangs().map(langLabel));
  expect(select.options[0].textContent).toBe(LANG_NAMES.en);
  expect(select.value).toBe("en");
  select.value = "es-AR";
  select.dispatchEvent(new Event("change"));
  expect(sent).toEqual([{ type: "setLanguage", lang: "es-AR" }]);
  expect(root.querySelector("h1")!.textContent).toBe("¿Quién usa esta computadora?");
  expect(document.documentElement.lang).toBe("es-AR");
  expect(select.value).toBe("es-AR");
});

test("setup_follows_language_reply", () => {
  initL10n("en");
  const root = mount();
  const p = setupSetup(root, () => {});
  p.receive({ type: "language", lang: "es-ES", choice: "es-ES" });
  expect(root.querySelector("h1")!.textContent).toBe("¿Quién usa este ordenador?");
  expect(root.querySelector<HTMLSelectElement>("select.lang-select")!.value).toBe("es-ES");
});

function familyView(): FamilyView {
  return {
    dns: "cleanBrowsing",
    localBlocking: true,
    allowed: ["school.example"],
    blocked: [],
    blocksPerDay: [],
    lastResetMs: Date.UTC(2026, 11, 1),
    listUpdatedMs: null,
    ageGroup: "child",
    social: [{ id: "tiktok.com", label: "TikTok", on: false }],
    kinds: [{ id: "dating", label: "Dating", on: false }],
    shieldOn: true,
    adsAllowed: ["news.example"],
  };
}

test("family_page_is_localized", () => {
  initL10n("x-pseudo");
  const root = mount();
  const p = setupFamily(root, () => {});
  expectLocalized(root);
  p.receive({ type: "familyUnlocked", token: "t", view: familyView() });
  root.querySelector<HTMLInputElement>('input[name="age"][value="teen"]')!.click();
  expectLocalized(root);
  p.receive({ type: "pinSet" });
  expectLocalized(root);
});

test("family_dates_use_the_chosen_language", () => {
  initL10n("es");
  const root = mount();
  const p = setupFamily(root, () => {});
  p.receive({ type: "familyUnlocked", token: "t", view: { ...familyView(), lastResetMs: Date.UTC(2026, 11, 15, 12) } });
  expect(root.querySelector(".date")!.textContent).toContain("diciembre");
});

test("panel_is_localized", () => {
  initL10n("x-pseudo");
  const root = mount();
  const p = setupPanel(root, () => {});
  const page = { url: "https://a.test/x", title: "Page X", host: "a.test" };
  const note = { id: 1, pageUrl: page.url, pageTitle: page.title, host: page.host, text: "hello", createdMs: 0, updatedMs: 0 };
  p.receive({ type: "panelState", open: "notes" });
  p.receive({ type: "activePage", url: page.url, title: page.title });
  p.receive({ type: "pageNotes", page, thisPage: [note], thisSite: [{ ...note, id: 2 }], unattached: [] });
  p.receive({ type: "exported", fileName: "notes.md" });
  const reminder = { id: 1, title: "Homework", dueMs: Date.UTC(2030, 0, 1, 12), pageUrl: page.url, pageTitle: "Page X", done: false, createdMs: 0 };
  p.receive({ type: "reminders", due: [reminder], upcoming: [], done: [{ ...reminder, id: 2, done: true }], focus: null });
  expectLocalized(root);
  root.querySelector<HTMLButtonElement>("li.note button.delete")!.click();
  root.querySelector<HTMLButtonElement>("button.all-notes")!.click();
  p.receive({ type: "noteResults", text: "", items: [] });
  root.querySelector<HTMLButtonElement>(".reminder button.edit")!.click();
  expectLocalized(root);
});

const INFO: DocInfo = { id: 1, name: "worksheet.pdf", pages: [[612, 792], [612, 792]], rev: 0, encryptedInput: true };

test("pdf_tools_are_localized", () => {
  initL10n("x-pseudo");
  const root = mount();
  const deps = { upload: async () => ({ id: 1 }), typedSignature: async () => ({ blob: new Blob(), aspect: 3 }), aspectOf: async () => 1 };
  const p = setupPdf(root, () => {}, deps);
  expectLocalized(root);
  p.receive({ type: "pdfOpened", info: INFO });
  for (const action of ["split", "numbers", "watermark", "protect"]) {
    root.querySelector<HTMLButtonElement>(`button[data-action="${action}"]`)!.click();
  }
  // An unsaved change, so Close asks first.
  p.receive({ type: "pdfChanged", info: { ...INFO, rev: 1 } });
  root.querySelector<HTMLButtonElement>('button[data-action="close"]')!.click();
  expect(root.querySelector('button[data-action="close"]')!.textContent).toMatch(/^⟦Close without saving\?~+⟧$/);
  p.receive({ type: "pdfPasswordNeeded", name: "locked.pdf", retry: true });
  p.receive({ type: "pdfCompressed", before: 2_000_000, after: 1_000_000, fileName: "small.pdf" });
  expectLocalized(root);
  root.querySelector<HTMLButtonElement>("li.page button.edit")!.click();
  root.querySelector<HTMLButtonElement>('button.tool[data-tool="sign"]')!.click();
  p.receive({ type: "pdfFieldsList", doc: 1, fields: [] });
  root.querySelector<HTMLButtonElement>('button.tool[data-tool="fields"]')!.click();
  p.receive({ type: "pdfFieldsList", doc: 1, fields: [] });
  expectLocalized(root);
});

test("drawing_list_is_localized", () => {
  initL10n("x-pseudo");
  const root = mount();
  const l = setupDrawList(root, () => {}, () => {});
  l.receive({ type: "drawings", items: [] });
  expectLocalized(root);
  l.receive({ type: "drawings", items: [{ id: 1, name: "Fractions", updatedMs: 1000 }] });
  root.querySelector<HTMLButtonElement>("button.delete")!.click();
  expectLocalized(root);
});

test("drawing_editor_gets_spanish_lang_code", () => {
  expect(excalidrawLangCode("es-AR")).toBe("es-ES");
  expect(excalidrawLangCode("es")).toBe("es-ES");
  expect(excalidrawLangCode("es-ES")).toBe("es-ES");
  expect(excalidrawLangCode("en")).toBe("en");
  expect(excalidrawLangCode("pt-BR")).toBe("pt-BR");
  expect(excalidrawLangCode("pt-PT")).toBe("pt-PT");
  expect(excalidrawLangCode("fr")).toBe("fr-FR");
  expect(excalidrawLangCode("de")).toBe("de-DE");
  expect(excalidrawLangCode("it")).toBe("it-IT");
  expect(excalidrawLangCode("ar")).toBe("ar-SA");
  expect(excalidrawLangCode("he")).toBe("he-IL");
  expect(excalidrawLangCode("zh-Hans")).toBe("zh-CN");
  expect(excalidrawLangCode("ja")).toBe("ja-JP");
  expect(excalidrawLangCode("ko")).toBe("ko-KR");
});

test("panel_relabels_on_language_switch", () => {
  vi.useFakeTimers();
  try {
    initL10n("en");
    const sent: UiMessage[] = [];
    const root = mount();
    const p = mountPanel(root, (m) => sent.push(m));
    const page = { url: "https://a.test/x", title: "Page X", host: "a.test" };
    p.receive({ type: "panelState", open: "notes" });
    p.receive({ type: "pageNotes", page, thisPage: [], thisSite: [], unattached: [] });
    const box = root.querySelector<HTMLTextAreaElement>("textarea.new-note")!;
    box.value = "half typed";
    box.dispatchEvent(new Event("input"));
    sent.length = 0;
    p.receive({ type: "language", lang: "es", choice: "es" });
    // The note being typed is saved first, then the panel asks Rust for its state again.
    expect(sent[0]).toMatchObject({ type: "saveNote", text: "half typed" });
    expect(sent.map((m) => m.type)).toEqual(expect.arrayContaining(["remindersReady", "panelReady"]));
    p.receive({ type: "panelState", open: "notes" });
    p.receive({ type: "pageNotes", page, thisPage: [], thisSite: [], unattached: [] });
    expect(root.querySelector("h1")!.textContent).toBe("Notas");
    expect(root.querySelector("button.page-notes")!.textContent).toBe("Esta página");
    expect(root.querySelectorAll("textarea.new-note")).toHaveLength(1);
    expect(document.documentElement.lang).toBe("es");
  } finally {
    vi.useRealTimers();
  }
});

test("rtl_pages_keep_addresses_and_pins_ltr", () => {
  initL10n("he");
  const ltr = (el: Element | null, what: string) => expect(el?.getAttribute("dir"), what).toBe("ltr");

  const setup = mount();
  setupSetup(setup, () => {}, true);
  setup.querySelector<HTMLButtonElement>('button.age[data-age="child"]')!.click();
  const setupPins = setup.querySelectorAll("input.pin");
  expect(setupPins.length).toBeGreaterThan(0);
  setupPins.forEach((pin) => ltr(pin, "setup pin"));

  const blocked = mount();
  setupBlocked(blocked, () => {}, "?domain=example.com&reason=porn");
  ltr(blocked.querySelector(".domain"), "blocked domain");
  blocked.querySelector<HTMLButtonElement>("button.ask")!.click();
  blocked.querySelectorAll("input.pin").forEach((pin) => ltr(pin, "blocked pin"));

  const family = mount();
  const f = setupFamily(family, () => {});
  family.querySelectorAll("input.pin").forEach((pin) => ltr(pin, "family pin"));
  f.receive({ type: "familyUnlocked", token: "t", view: familyView() });
  const sites = family.querySelectorAll("[data-l10n-data]");
  expect(sites.length).toBeGreaterThan(0);
  sites.forEach((site) => ltr(site, "family site"));
  const addInputs = family.querySelectorAll("form.add input");
  expect(addInputs.length).toBe(3);
  addInputs.forEach((input) => ltr(input, "family add-a-site field"));

  const newtab = mount();
  setupNewtab(newtab, () => {});
  ltr(newtab.querySelector("input.search"), "new-tab search box");

  const pdf = mount();
  const deps = { upload: async () => ({ id: 1 }), typedSignature: async () => ({ blob: new Blob(), aspect: 3 }), aspectOf: async () => 1 };
  const p = setupPdf(pdf, () => {}, deps);
  p.receive({ type: "pdfOpened", info: INFO });
  ltr(pdf.querySelector(".doc-name"), "PDF name");
  ltr(pdf.querySelector("#split-ranges"), "split ranges");
  ltr(pdf.querySelector("#numbers-start"), "numbers start");
  pdf.querySelector<HTMLButtonElement>("li.page button.edit")!.click();
  ltr(pdf.querySelector(".page-view"), "page view");

  const topbar = readFileSync(join(__dirname, "../topbar/index.html"), "utf8");
  expect(topbar).toMatch(/<input id="address"[^>]*\sdir="ltr"/);
});
