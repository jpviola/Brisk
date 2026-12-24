import type { ShieldTab, UiMessage } from "../shared/protocol";
import { siteOf } from "./adspin";
import { label, labelAttr, langLabel, selectableLangs, markData } from "../shared/l10n";
import { pageFlags } from "../shared/page-flags";

/**
 * The top bar's menu: a button that opens a short list (Shield's "Allow ads here" on web
 * pages, Family settings, a desktop shortcut, and the interface language).
 */
export function setupMenu(
  button: HTMLElement,
  menu: HTMLElement,
  send: (m: UiMessage) => void,
  onToggle: () => void,
  onAllowAds: (site: string) => void = () => {},
) {
  // On Linux there is no desktop shortcut to add and the language follows the system's; in a
  // school room nobody may allow ads, so Shield's "Allow ads here" is left out.
  const { linux, room } = pageFlags();
  menu.hidden = true;
  menu.setAttribute("role", "menu");
  button.setAttribute("aria-haspopup", "menu");
  button.setAttribute("aria-expanded", "false");

  const setOpen = (open: boolean) => {
    if (menu.hidden === !open) return;
    menu.hidden = !open;
    button.setAttribute("aria-expanded", String(open));
    onToggle();
  };

  const item = (id: string, action: () => void, close = true) => {
    const li = document.createElement("li");
    li.setAttribute("role", "none");
    const b = document.createElement("button");
    b.type = "button";
    b.setAttribute("role", "menuitem");
    label(b, id);
    b.addEventListener("click", () => {
      if (close) setOpen(false);
      action();
    });
    li.append(b);
    return li;
  };

  // The language list: "Follow Windows" and the languages this build offers, each named in itself.
  let choice: string | null = null;
  const langList = document.createElement("ul");
  langList.className = "lang-list";
  langList.setAttribute("role", "group");
  langList.hidden = true;
  const option = (code: string, name: string | null) => {
    const li = document.createElement("li");
    li.setAttribute("role", "none");
    const b = document.createElement("button");
    b.type = "button";
    b.setAttribute("role", "menuitemradio");
    b.dataset.lang = code;
    if (name === null) label(b, linux ? "lang-follow-system" : "lang-follow-windows");
    else {
      b.textContent = name;
      b.lang = code;
      markData(b, "auto"); // a language's own name, never translated
    }
    b.addEventListener("click", () => send({ type: "setLanguage", lang: code === "windows" ? null : code }));
    li.append(b);
    return li;
  };
  const restart = label(document.createElement("li"), "restart-chromium");
  restart.className = "lang-restart";
  restart.setAttribute("role", "none");
  const langItem = item("lang-menu", () => {
    langList.hidden = !langList.hidden;
    langButton.setAttribute("aria-expanded", String(!langList.hidden));
    onToggle();
  }, false);
  const langButton = langItem.querySelector("button")!;
  langButton.setAttribute("aria-haspopup", "true");
  langButton.setAttribute("aria-expanded", "false");
  labelAttr(langList, "aria-label", "lang-list-label");
  langList.append(option("windows", null), ...selectableLangs().map((c) => option(c, langLabel(c))), restart);
  langItem.append(langList);
  const markChoice = () => {
    for (const b of langList.querySelectorAll<HTMLButtonElement>("[data-lang]")) {
      b.setAttribute("aria-checked", String((b.dataset.lang === "windows" ? null : b.dataset.lang) === choice));
    }
  };
  markChoice();

  const shieldSlot = document.createElement("li");
  shieldSlot.setAttribute("role", "none");
  shieldSlot.hidden = true;
  menu.append(
    shieldSlot,
    item("menu-family", () => send({ type: "openFamily" })),
    ...(linux ? [] : [item("menu-desktop", () => send({ type: "addDesktopShortcut" }))]),
    langItem,
  );

  button.addEventListener("click", () => setOpen(menu.hidden));
  menu.addEventListener("keydown", (e) => {
    if (e.key === "Escape") setOpen(false);
  });
  document.addEventListener("mousedown", (e) => {
    if (!menu.hidden && !menu.contains(e.target as Node) && !button.contains(e.target as Node)) setOpen(false);
  });

  return {
    /** Shows Shield's item for the active tab: absent off the web or when Shield is off. */
    setTab(tab: { url: string; shield: ShieldTab } | null) {
      const shield = tab?.shield ?? "none";
      if (shield === "on" && tab && room === "home") {
        const site = siteOf(tab.url);
        shieldSlot.replaceChildren(...item("menu-allow-ads", () => onAllowAds(site)).childNodes);
      } else if (shield === "allowed") {
        shieldSlot.replaceChildren(...item("menu-ads-allowed", () => send({ type: "openFamily" })).childNodes);
      } else {
        shieldSlot.replaceChildren();
      }
      shieldSlot.hidden = shieldSlot.childElementCount === 0;
      if (!menu.hidden) onToggle();
    },
    /** Marks the stored language choice (null follows Windows) in the language list. */
    setLanguage(next: string | null) {
      choice = next;
      markChoice();
    },
  };
}
