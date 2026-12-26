import { currentLang, formatDate, initL10n, onLangChange, setLang, startPage, t, tPlain } from "../shared/l10n";
import { expectLocalized } from "./l10n-helpers";

afterEach(() => initL10n("en"));

test("Argentine Spanish falls back to the base Spanish text", () => {
  initL10n("es-AR");
  expect(currentLang()).toBe("es-AR");
  expect(t("lang-menu")).toBe("Idioma…");
});

test("English is the source text", () => {
  initL10n("en");
  expect(t("lang-menu")).toBe("Language…");
  expect(t("restart-chromium")).toBe("Chromium's menus change when Brisk restarts.");
});

test("an unknown language gives English", () => {
  initL10n("fr-FR");
  expect(currentLang()).toBe("en");
  expect(t("lang-menu")).toBe("Language…");
});

test("the page's lang attribute is the default", () => {
  document.documentElement.lang = "es";
  initL10n();
  expect(t("lang-menu")).toBe("Idioma…");
  document.documentElement.lang = "";
});

test("t never returns empty: an unknown id returns the id", () => {
  initL10n("es");
  expect(t("no-such-message")).toBe("no-such-message");
});

test("pseudo mode wraps and lengthens the English text", () => {
  initL10n("x-pseudo");
  expect(t("lang-menu")).toBe("⟦Language…~~~~⟧");
});

test("setLang rebuilds and notifies subscribers until they unsubscribe", () => {
  initL10n("en");
  let calls = 0;
  const off = onLangChange(() => calls++);
  setLang("es-ES");
  expect(calls).toBe(1);
  expect(t("lang-menu")).toBe("Idioma…");
  off();
  setLang("en");
  expect(calls).toBe(1);
});

test("dates follow the current language", () => {
  initL10n("es-AR");
  expect(formatDate(Date.UTC(2026, 11, 23, 14, 30), { dateStyle: "short", timeZone: "UTC" })).toContain("23/12/");
});

test("Arabic counts pick six plural forms", () => {
  initL10n("ar");
  expect(currentLang()).toBe("ar");
  // Six wordings, not six numbers: the digits are taken out before counting.
  const forms = new Set([0, 1, 2, 3, 11, 100].map((minutes) => t("pin-locked", { minutes }).replace(/[0-9]/g, "#")));
  expect(forms.size).toBe(6);
});

test("Arabic dates use Latin digits", () => {
  initL10n("ar");
  expect(currentLang()).toBe("ar");
  const text = formatDate(Date.UTC(2026, 11, 23, 14, 30), { dateStyle: "short", timeZone: "UTC" });
  expect(text).toMatch(/[0-9]/);
  expect(text).not.toMatch(/[٠-٩]/);
});

test("setLang sets the page direction both ways", () => {
  setLang("he");
  expect(document.documentElement.dir).toBe("rtl");
  setLang("en");
  expect(document.documentElement.dir).toBe("ltr");
  setLang("ar");
  expect(document.documentElement.dir).toBe("rtl");
  setLang("en");
});

test("a sentence holding a domain keeps it whole", () => {
  initL10n("he");
  expect(t("adspin-heading", { site: "example.com" })).toContain("\u2068example.com\u2069");
  initL10n("es");
  expect(t("adspin-heading", { site: "example.com" })).not.toContain("\u2068");
});

test("tPlain strips isolation marks", () => {
  initL10n("ar");
  expect(t("draw-default-name", { date: "2026-12-24 10:00" })).toMatch(/[\u2066-\u2069]/);
  const name = tPlain("draw-default-name", { date: "2026-12-24 10:00" });
  expect(name).not.toMatch(/[\u2066-\u2069]/);
  expect(name).toContain("2026-12-24 10:00");
});

test("expectLocalized fails on bare text and passes on wrapped text and user data", () => {
  const bare = document.createElement("div");
  bare.innerHTML = "<p>Hello</p>";
  expect(() => expectLocalized(bare)).toThrow();
  const label = document.createElement("div");
  label.innerHTML = `<button aria-label="Close">⟦x⟧</button>`;
  expect(() => expectLocalized(label)).toThrow();
  const ok = document.createElement("div");
  ok.innerHTML = `<p title="⟦Tip⟧">⟦Hello⟧</p> <span data-l10n-data dir="ltr"><b>example.com</b></span>`;
  expect(() => expectLocalized(ok)).not.toThrow();
  const noDir = document.createElement("div");
  noDir.innerHTML = `<span data-l10n-data>example.com</span>`;
  expect(() => expectLocalized(noDir)).toThrow(/dir/);
});

test("set_lang_retitles_the_page", () => {
  document.documentElement.lang = "en";
  startPage("setup-title");
  expect(document.title).toBe("Welcome to Brisk");
  setLang("es");
  expect(document.title).toBe("Te damos la bienvenida a Brisk");
  document.documentElement.lang = "en";
});

test("a release offers English and the shipped languages; a dev build shows all fourteen", async () => {
  const { selectableIn } = await import("../shared/l10n");
  const shipped = new Set(["es", "es-AR", "es-ES", "pt-BR", "pt-PT", "it"]);
  const shown = selectableIn(shipped, true);
  expect(shown).toEqual(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "it"]);
  expect(selectableIn(shipped, false)).toEqual(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "fr", "de", "it", "ar", "he", "zh-Hans", "ja", "ko"]);
  expect(selectableIn(new Set(), false)).toEqual(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "fr", "de", "it", "ar", "he", "zh-Hans", "ja", "ko"]);
  expect(selectableIn(new Set(), true)).toEqual(["en"]);
});

test("shippedIn reads the shipped lines of a status file", async () => {
  const { shippedIn } = await import("../shared/l10n");
  expect([...shippedIn("# de shipped\n\n  it shipped \r\nfr draft\n")]).toEqual(["it"]);
});

test("the status file lists every language Brisk knows", async () => {
  const { LANG_NAMES } = await import("../shared/l10n");
  const { default: status } = await import("../shared/l10n/status.txt?raw");
  const listed = status
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith("#"))
    .map((l) => l.split(/\s+/)[0]);
  expect(listed).toEqual(Object.keys(LANG_NAMES).filter((c) => c !== "en"));
});

test("Portugal's Portuguese falls back to Brazil's, not English", () => {
  initL10n("pt-BR");
  const brazil = t("lang-menu");
  initL10n("pt-PT");
  expect(currentLang()).toBe("pt-PT");
  expect(t("lang-menu")).toBe(brazil);
  expect(brazil).not.toBe("Language…");
});

test("a language without a review is labelled in a dev build only", async () => {
  const { labelIn, LANG_NAMES } = await import("../shared/l10n");
  expect(labelIn("fr", new Set(), false)).toBe(`${LANG_NAMES.fr} (draft)`);
  expect(labelIn("fr", new Set(["fr"]), false)).toBe(LANG_NAMES.fr);
  expect(labelIn("fr", new Set(), true)).toBe(LANG_NAMES.fr);
  expect(labelIn("en", new Set(), false)).toBe("English");
});
