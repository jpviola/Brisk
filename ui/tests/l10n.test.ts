import { currentLang, formatDate, initL10n, onLangChange, setLang, startPage, t } from "../shared/l10n";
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

test("expectLocalized fails on bare text and passes on wrapped text and user data", () => {
  const bare = document.createElement("div");
  bare.innerHTML = "<p>Hello</p>";
  expect(() => expectLocalized(bare)).toThrow();
  const label = document.createElement("div");
  label.innerHTML = `<button aria-label="Close">⟦x⟧</button>`;
  expect(() => expectLocalized(label)).toThrow();
  const ok = document.createElement("div");
  ok.innerHTML = `<p title="⟦Tip⟧">⟦Hello⟧</p> <span data-l10n-data><b>example.com</b></span>`;
  expect(() => expectLocalized(ok)).not.toThrow();
});

test("set_lang_retitles_the_page", () => {
  document.documentElement.lang = "en";
  startPage("setup-title");
  expect(document.title).toBe("Welcome to Brisk");
  setLang("es");
  expect(document.title).toBe("Te damos la bienvenida a Brisk");
  document.documentElement.lang = "en";
});

test("a release hides draft languages; a dev build shows all nine", async () => {
  const { selectableIn } = await import("../shared/l10n");
  const shown = selectableIn(new Set(["fr", "de"]), true);
  expect(shown).not.toContain("fr");
  expect(shown).not.toContain("de");
  expect(shown).toEqual(expect.arrayContaining(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "it"]));
  expect(selectableIn(new Set(["fr", "de"]), false)).toEqual(["en", "es", "es-AR", "es-ES", "pt-BR", "pt-PT", "fr", "de", "it"]);
  expect(selectableIn(new Set(["en"]), true)).toContain("en");
});

test("draftsIn reads the draft lines of a status file", async () => {
  const { draftsIn } = await import("../shared/l10n");
  expect([...draftsIn("# de draft\n\n  it draft \r\nfr shipped\n")]).toEqual(["it"]);
});

test("Portugal's Portuguese falls back to Brazil's, not English", () => {
  initL10n("pt-BR");
  const brazil = t("lang-menu");
  initL10n("pt-PT");
  expect(currentLang()).toBe("pt-PT");
  expect(t("lang-menu")).toBe(brazil);
  expect(brazil).not.toBe("Language…");
});

test("a draft language is labelled in a dev build", async () => {
  const { draftsIn, langLabel, LANG_NAMES } = await import("../shared/l10n");
  const { default: status } = await import("../shared/l10n/status.txt?raw");
  expect(draftsIn(status).has("fr")).toBe(true); // while French has no review
  expect(langLabel("fr")).toBe(`${LANG_NAMES.fr} (draft)`);
  expect(langLabel("en")).toBe("English");
});
