import type { LangCode } from "../shared/l10n";

/** Excalidraw's language for Brisk's: it has one Spanish ("es-ES"), used for every Spanish. */
export function excalidrawLangCode(lang: LangCode): "es-ES" | "pt-BR" | "pt-PT" | "fr-FR" | "de-DE" | "it-IT" | "en" {
  switch (lang) {
    case "es":
    case "es-AR":
    case "es-ES":
      return "es-ES";
    case "pt-BR":
    case "pt-PT":
      return lang;
    case "fr":
      return "fr-FR";
    case "de":
      return "de-DE";
    case "it":
      return "it-IT";
    default:
      return "en";
  }
}
