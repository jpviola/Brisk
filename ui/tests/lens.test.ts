import { lensText, setupLens, tagWords } from "../topbar/lens";
import type { Lens, UiMessage } from "../shared/protocol";

const lens = (o: Partial<Lens>): Lens => ({ state: "none", tags: [], listDate: null, canSuggest: false, ...o });

test("tag words", () => {
  expect(tagWords("educational")).toBe("Educational");
  expect(tagWords("family-friendly")).toBe("Family-friendly");
  expect(tagWords("faith:christian")).toBe("Faith: Christian");
  expect(tagWords("faith:bahai")).toBe("Faith: Bahá'í");
  expect(tagWords("ad-heavy")).toBe("Lots of ads");
  expect(tagWords("untrusted")).toBe("Known for scams or false information");
});

test("rated, caution, mixed, unknown and none", () => {
  expect(lensText(lens({ state: "rated", tags: ["educational", "family-friendly"] }))).toEqual({
    name: "Rated by Brisk: Educational, Family-friendly", heading: "Rated by Brisk", detail: "Educational · Family-friendly" });
  expect(lensText(lens({ state: "caution", tags: ["educational", "ad-heavy"] }))!.detail).toBe("Educational, but lots of ads");
  expect(lensText(lens({ state: "caution", tags: ["untrusted"] }))!.detail).toBe("Known for scams or false information");
  expect(lensText(lens({ state: "rated", tags: ["faith:jewish"] }))!.detail).toBe("Faith: Jewish");
  expect(lensText(lens({ state: "mixed" }))!.heading).toBe("Content varies on this site");
  expect(lensText(lens({ state: "unknown" }))!.heading).toBe("Not rated by Brisk yet");
  expect(lensText(lens({ state: "none" }))).toBeNull();
});

test("caution names and details with several tags", () => {
  const c = lensText(lens({ state: "caution", tags: ["untrusted", "educational", "positive", "ad-heavy"] }))!;
  expect(c.name).toBe("Be careful on this site: Known for scams or false information and Lots of ads");
  expect(c.heading).toBe("Be careful on this site");
  expect(c.detail).toBe("Educational, Positive, but known for scams or false information and lots of ads");
});

test("no wording ever says safe", () => {
  const all = [["educational"], ["positive"], ["family-friendly"], ["faith:muslim"], ["ad-heavy"], ["untrusted", "educational"]];
  for (const state of ["rated", "caution", "mixed", "unknown"] as const)
    for (const tags of all) expect(JSON.stringify(lensText(lens({ state, tags }))).toLowerCase()).not.toContain("safe");
});

test("badge hidden for none and while editing; popover and suggest", () => {
  const sent: UiMessage[] = [];
  const button = document.createElement("button"); const pop = document.createElement("div");
  const l = setupLens(button, pop, (m) => sent.push(m), () => {});
  l.show(lens({ state: "none" }), "brisk://newtab/", false);
  expect(button.hidden).toBe(true);
  l.show(lens({ state: "rated", tags: ["educational"], listDate: "2026-12-23", canSuggest: true }), "https://www.nasa.gov/x", false);
  expect(button.hidden).toBe(false);
  expect(button.getAttribute("aria-label")).toBe("Rated by Brisk: Educational");
  expect(button.dataset.state).toBe("rated");
  button.click();
  expect(pop.hidden).toBe(false);
  expect(pop.textContent).toContain("Brisk's list, updated 2026-12-23");
  [...pop.querySelectorAll("button")].find((b) => b.textContent === "Suggest a change")!.click();
  expect(sent).toEqual([{ type: "suggestRating", domain: "www.nasa.gov" }]);
  l.show(lens({ state: "rated", tags: ["educational"] }), "https://nasa.gov/", true);
  expect(button.hidden).toBe(true);
  expect(pop.hidden).toBe(true);
});

test("no suggest button without canSuggest", () => {
  const button = document.createElement("button"); const pop = document.createElement("div");
  const l = setupLens(button, pop, () => {}, () => {});
  l.show(lens({ state: "unknown" }), "https://a.org/", false);
  button.click();
  expect(pop.querySelector("button")).toBeNull();
  expect(pop.textContent).toContain("Ratings describe the site, not every page on it.");
  expect(pop.textContent).not.toContain("Brisk's list, updated");
});

test("popover closes on Escape, a click outside, and close()", () => {
  const button = document.createElement("button"); const pop = document.createElement("div");
  document.body.append(button, pop);
  let toggles = 0;
  const l = setupLens(button, pop, () => {}, () => toggles++);
  l.show(lens({ state: "mixed" }), "https://youtube.com/", false);
  button.click();
  expect(button.getAttribute("aria-expanded")).toBe("true");
  pop.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  expect(pop.hidden).toBe(true);
  button.click();
  document.body.dispatchEvent(new MouseEvent("mousedown", { bubbles: true }));
  expect(pop.hidden).toBe(true);
  button.click();
  l.close();
  expect(pop.hidden).toBe(true);
  expect(toggles).toBe(6);
  button.remove(); pop.remove();
});

test("no wording in any language says safe", async () => {
  const { initL10n, LANG_NAMES } = await import("../shared/l10n");
  const never: Record<string, RegExp> = { en: /safe/, es: /segur|safe/, pt: /segur|safe/, fr: /sûr|sans danger|safe/, de: /sicher|safe/, it: /sicur|safe/,
    ar: /آمن|safe/, he: /בטוח|safe/, zh: /安全|safe/, ja: /安全|safe/, ko: /안전|safe/ };
  const all = [["educational"], ["positive"], ["family-friendly"], ["faith:muslim"], ["ad-heavy"], ["untrusted", "educational"]];
  try {
    for (const code of Object.keys(LANG_NAMES)) {
      initL10n(code);
      const word = never[code.split("-")[0]];
      expect(word, code).toBeDefined();
      for (const state of ["rated", "caution", "mixed", "unknown"] as const)
        for (const tags of all) expect(JSON.stringify(lensText(lens({ state, tags }))).toLowerCase()).not.toMatch(word);
    }
    initL10n("es");
    expect(lensText(lens({ state: "caution", tags: ["educational", "ad-heavy"] }))!.detail).toBe("Educativo, pero muchos anuncios");
  } finally {
    initL10n("en");
  }
});
