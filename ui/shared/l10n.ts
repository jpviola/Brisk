// Brisk's interface words, from the Fluent catalogues in ./l10n/.
import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import enText from "./l10n/en.ftl?raw";
import esText from "./l10n/es.ftl?raw";
import esArText from "./l10n/es-AR.ftl?raw";
import esEsText from "./l10n/es-ES.ftl?raw";
import ptBrText from "./l10n/pt-BR.ftl?raw";
import ptPtText from "./l10n/pt-PT.ftl?raw";
import frText from "./l10n/fr.ftl?raw";
import deText from "./l10n/de.ftl?raw";
import itText from "./l10n/it.ftl?raw";
import arText from "./l10n/ar.ftl?raw";
import heText from "./l10n/he.ftl?raw";
import zhHansText from "./l10n/zh-Hans.ftl?raw";
import jaText from "./l10n/ja.ftl?raw";
import koText from "./l10n/ko.ftl?raw";
import statusText from "./l10n/status.txt?raw";

export type LangCode =
  | "en" | "es" | "es-AR" | "es-ES" | "pt-BR" | "pt-PT" | "fr" | "de" | "it"
  | "ar" | "he" | "zh-Hans" | "ja" | "ko";

/** The selector's names, never translated. */
export const LANG_NAMES: Record<LangCode, string> = {
  en: "English",
  es: "Español (Latinoamérica)",
  "es-AR": "Español (Argentina)",
  "es-ES": "Español (España)",
  "pt-BR": "Português (Brasil)",
  "pt-PT": "Português (Portugal)",
  fr: "Français",
  de: "Deutsch",
  it: "Italiano",
  ar: "العربية",
  he: "עברית",
  "zh-Hans": "中文（简体）",
  ja: "日本語",
  ko: "한국어",
};

const TEXTS: Record<LangCode, string> = {
  en: enText,
  es: esText,
  "es-AR": esArText,
  "es-ES": esEsText,
  "pt-BR": ptBrText,
  "pt-PT": ptPtText,
  fr: frText,
  de: deText,
  it: itText,
  ar: arText,
  he: heText,
  "zh-Hans": zhHansText,
  ja: jaText,
  ko: koText,
};

const CHAINS: Record<LangCode, LangCode[]> = {
  en: ["en"],
  es: ["es", "en"],
  "es-AR": ["es-AR", "es", "en"],
  "es-ES": ["es-ES", "es", "en"],
  "pt-BR": ["pt-BR", "en"],
  "pt-PT": ["pt-PT", "pt-BR", "en"],
  fr: ["fr", "en"],
  de: ["de", "en"],
  it: ["it", "en"],
  ar: ["ar", "en"],
  he: ["he", "en"],
  "zh-Hans": ["zh-Hans", "en"],
  ja: ["ja", "en"],
  ko: ["ko", "en"],
};

/** The locale dates and numbers are written in. */
const INTL_LOCALE: Record<LangCode, string> = {
  en: "en-US",
  es: "es-419",
  "es-AR": "es-AR",
  "es-ES": "es-ES",
  "pt-BR": "pt-BR",
  "pt-PT": "pt-PT",
  fr: "fr-FR",
  de: "de-DE",
  it: "it-IT",
  // Latin digits in Arabic: a Claude call the Arabic reviewer may overrule.
  ar: "ar-u-nu-latn",
  he: "he-IL",
  "zh-Hans": "zh-CN",
  ja: "ja-JP",
  ko: "ko-KR",
};

/** The codes on `<code> shipped` lines of a status file; comments and blank lines are ignored. */
export function shippedIn(status: string): Set<string> {
  const shipped = new Set<string>();
  for (const line of status.split("\n")) {
    const words = line.trim().split(/\s+/);
    if (!line.trim().startsWith("#") && words.length === 2 && words[1] === "shipped") shipped.add(words[0]);
  }
  return shipped;
}

/**
 * The languages the selector offers, in its order: all in a dev build; in a release, English and
 * only the shipped languages (one the status file doesn't list stays hidden).
 */
export function selectableIn(shipped: Set<string>, release: boolean): LangCode[] {
  return (Object.keys(LANG_NAMES) as LangCode[]).filter((c) => !release || c === "en" || shipped.has(c));
}

/** The selector's name for `code`: in a dev build, marked " (draft)" while no review covers it. */
export function labelIn(code: LangCode, shipped: Set<string>, release: boolean): string {
  return LANG_NAMES[code] + (!release && code !== "en" && !shipped.has(code) ? " (draft)" : "");
}

/** A release build (VITE_BRISK_RELEASE=1) hides draft languages; a dev build labels them. */
const RELEASE = import.meta.env.VITE_BRISK_RELEASE === "1";
const SHIPPED = shippedIn(statusText);

/** The languages this build offers. */
export function selectableLangs(): LangCode[] {
  return selectableIn(SHIPPED, RELEASE);
}

/** The selector's name for `code` in this build. */
export function langLabel(code: LangCode): string {
  return labelIn(code, SHIPPED, RELEASE);
}

/** The direction `code` is written in: Arabic and Hebrew read right to left. */
export function dirOf(code: LangCode): "rtl" | "ltr" {
  return code === "ar" || code === "he" ? "rtl" : "ltr";
}

const PSEUDO = "x-pseudo";

let lang: LangCode = "en";
/** The page's title message, from startPage, so a language switch retitles the tab. */
let titleId: string | undefined;
let pseudo = false;
let bundles: FluentBundle[] = [];
const listeners = new Set<() => void>();

function toCode(s: string): LangCode | undefined {
  return selectableLangs().find((c) => c.toLowerCase() === s.trim().toLowerCase());
}

function build(requested: string): void {
  pseudo = requested.trim().toLowerCase() === PSEUDO;
  lang = pseudo ? "en" : (toCode(requested) ?? "en");
  bundles = CHAINS[lang].map((code) => {
    // Isolation marks keep an address or name whole inside right-to-left text.
    const bundle = new FluentBundle(code, { useIsolating: dirOf(lang) === "rtl" });
    bundle.addResource(new FluentResource(TEXTS[code]));
    return bundle;
  });
}

/** Loads the catalogues for `requested` (default: the page's lang attribute); unknown gives English. */
export function initL10n(requested?: string): void {
  build(requested ?? document.documentElement.lang ?? "");
}

/** Starts a Brisk page: loads its language (from `<html lang>`) and labels its marked HTML. */
export function startPage(title?: string): void {
  titleId = title;
  initL10n();
  applyL10n(document.documentElement);
  if (titleId) document.title = t(titleId);
}

/** The text of message `id`, following the fallback chain; never empty (an unknown id returns the id). */
export function t(id: string, args?: Record<string, string | number>): string {
  for (const bundle of bundles) {
    const message = bundle.getMessage(id);
    if (!message?.value) continue;
    const errors: Error[] = [];
    const text = bundle.formatPattern(message.value, args as Record<string, FluentVariable> | undefined, errors);
    if (!text) continue;
    // Pseudo text runs about 40% longer, like German or French, so cramped layouts show in tests.
    return pseudo ? `⟦${text}${"~".repeat(Math.ceil(text.length * 0.4))}⟧` : text;
  }
  return id;
}

/** `t` without the isolation marks (U+2066–U+2069), for file names and other plain text. */
export function tPlain(id: string, args?: Record<string, string | number>): string {
  return t(id, args).replace(/[\u2066-\u2069]/g, "");
}

export function currentLang(): LangCode {
  return lang;
}

/** Switches language, relabels the page's marked elements and tells every subscriber. */
export function setLang(requested: string): void {
  build(requested);
  if (!pseudo) {
    document.documentElement.lang = lang;
    document.documentElement.dir = dirOf(lang);
  }
  applyL10n(document.documentElement);
  if (titleId) document.title = t(titleId);
  for (const cb of [...listeners]) cb();
}

type Args = Record<string, string | number>;
/** Attributes `labelAttr` and `applyL10n` handle, each marked `data-l10n-<attr>="<id>"`. */
const L10N_ATTRS = ["title", "aria-label", "placeholder", "alt"] as const;
type L10nAttr = (typeof L10N_ATTRS)[number];

function storeArgs(el: Element, args?: Args) {
  if (args) el.setAttribute("data-l10n-args", JSON.stringify(args));
  else el.removeAttribute("data-l10n-args");
}

function readArgs(el: Element): Args | undefined {
  const raw = el.getAttribute("data-l10n-args");
  if (!raw) return undefined;
  try {
    return JSON.parse(raw) as Args;
  } catch {
    return undefined;
  }
}

/**
 * Marks `el` as data (a site, a name, the user's own text): never translated, and read in its own
 * direction. "ltr" for addresses, domains and file names; "auto" for text whose language is unknown.
 */
export function markData<T extends Element>(el: T, dir: "ltr" | "auto"): T {
  el.setAttribute("data-l10n-data", "");
  el.setAttribute("dir", dir);
  return el;
}

/** Sets `el`'s text to message `id` and marks it, so `applyL10n` can relabel it in place. */
export function label<T extends Element>(el: T, id: string, args?: Args): T {
  el.setAttribute("data-l10n", id);
  storeArgs(el, args);
  el.textContent = t(id, args);
  return el;
}

/** Sets one of `el`'s attributes to message `id` and marks it (args are shared with `label`). */
export function labelAttr<T extends Element>(el: T, attr: L10nAttr, id: string, args?: Args): T {
  el.setAttribute(`data-l10n-${attr}`, id);
  if (args) storeArgs(el, args);
  el.setAttribute(attr, t(id, args ?? readArgs(el)));
  return el;
}

/** Relabels every marked element under `root` (text and attributes), keeping everything else. */
export function applyL10n(root: ParentNode & Node): void {
  const all = [root, ...(root as ParentNode).querySelectorAll("*")].filter((n): n is Element => n instanceof Element);
  for (const el of all) {
    const id = el.getAttribute("data-l10n");
    if (id) el.textContent = t(id, readArgs(el));
    for (const attr of L10N_ATTRS) {
      const attrId = el.getAttribute(`data-l10n-${attr}`);
      if (attrId) el.setAttribute(attr, t(attrId, readArgs(el)));
    }
  }
}

/** Calls `cb` after every language switch; returns a function that stops it. */
export function onLangChange(cb: () => void): () => void {
  listeners.add(cb);
  return () => listeners.delete(cb);
}

/** A date written the current language's way. */
export function formatDate(ms: number, options: Intl.DateTimeFormatOptions): string {
  return new Intl.DateTimeFormat(INTL_LOCALE[lang], options).format(new Date(ms));
}

build("en");
