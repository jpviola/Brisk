import type { LangCode } from "../shared/l10n";

/** Excalidraw's language for Brisk's: it has one Spanish ("es-ES"), used for every Spanish. */
export function excalidrawLangCode(lang: LangCode): "es-ES" | "en" {
  return lang === "es" || lang.startsWith("es-") ? "es-ES" : "en";
}
