import { t } from "./l10n";
import type { Tab } from "./protocol";

/** What a tab shows: its title, else the URL's host, else "New tab". */
export function tabLabel(tab: Tab): string {
  if (tab.url.startsWith("brisk://newtab")) return t("topbar-new-tab");
  const title = tab.title.trim();
  if (title) return title;
  try {
    return new URL(tab.url).host || tab.url;
  } catch {
    return tab.url;
  }
}

/** Cuts `s` to `max` characters (counting emoji as one), ending with "…". */
export function truncate(s: string, max: number): string {
  const chars = Array.from(s);
  if (chars.length <= max) return s;
  return chars.slice(0, Math.max(0, max - 1)).join("") + "…";
}
