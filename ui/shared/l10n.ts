// Brisk's interface words, from the Fluent catalogues in ./l10n/.
import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";
import enText from "./l10n/en.ftl?raw";
import esText from "./l10n/es.ftl?raw";
import esArText from "./l10n/es-AR.ftl?raw";
import esEsText from "./l10n/es-ES.ftl?raw";

export type LangCode = "en" | "es" | "es-AR" | "es-ES";

/** The selector's names, never translated. */
export const LANG_NAMES: Record<LangCode, string> = {
  en: "English",
  es: "Español (Latinoamérica)",
  "es-AR": "Español (Argentina)",
  "es-ES": "Español (España)",
};

const TEXTS: Record<LangCode, string> = { en: enText, es: esText, "es-AR": esArText, "es-ES": esEsText };

const CHAINS: Record<LangCode, LangCode[]> = {
  en: ["en"],
  es: ["es", "en"],
  "es-AR": ["es-AR", "es", "en"],
  "es-ES": ["es-ES", "es", "en"],
};

/** The locale dates and numbers are written in. */
const INTL_LOCALE: Record<LangCode, string> = { en: "en-US", es: "es-419", "es-AR": "es-AR", "es-ES": "es-ES" };

const PSEUDO = "x-pseudo";

let lang: LangCode = "en";
let pseudo = false;
let bundles: FluentBundle[] = [];
const listeners = new Set<() => void>();

function toCode(s: string): LangCode | undefined {
  return (Object.keys(TEXTS) as LangCode[]).find((c) => c.toLowerCase() === s.trim().toLowerCase());
}

function build(requested: string): void {
  pseudo = requested.trim().toLowerCase() === PSEUDO;
  lang = pseudo ? "en" : (toCode(requested) ?? "en");
  bundles = CHAINS[lang].map((code) => {
    const bundle = new FluentBundle(code, { useIsolating: false });
    bundle.addResource(new FluentResource(TEXTS[code]));
    return bundle;
  });
}

/** Loads the catalogues for `requested` (default: the page's lang attribute); unknown gives English. */
export function initL10n(requested?: string): void {
  build(requested ?? document.documentElement.lang ?? "");
}

/** The text of message `id`, following the fallback chain; never empty (an unknown id returns the id). */
export function t(id: string, args?: Record<string, string | number>): string {
  for (const bundle of bundles) {
    const message = bundle.getMessage(id);
    if (!message?.value) continue;
    const errors: Error[] = [];
    const text = bundle.formatPattern(message.value, args as Record<string, FluentVariable> | undefined, errors);
    if (!text) continue;
    return pseudo ? `⟦${text}⟧` : text;
  }
  return id;
}

export function currentLang(): LangCode {
  return lang;
}

/** Switches language and tells every subscriber, so open screens relabel. */
export function setLang(requested: string): void {
  build(requested);
  for (const cb of [...listeners]) cb();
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
