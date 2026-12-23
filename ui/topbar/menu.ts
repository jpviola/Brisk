import type { ShieldTab, UiMessage } from "../shared/protocol";
import { siteOf } from "./adspin";

/**
 * The top bar's menu: a button that opens a short list (Shield's "Allow ads here" on web
 * pages, Family settings, a desktop shortcut).
 */
export function setupMenu(
  button: HTMLElement,
  menu: HTMLElement,
  send: (m: UiMessage) => void,
  onToggle: () => void,
  onAllowAds: (site: string) => void = () => {},
) {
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

  const item = (label: string, action: () => void) => {
    const li = document.createElement("li");
    li.setAttribute("role", "none");
    const b = document.createElement("button");
    b.type = "button";
    b.setAttribute("role", "menuitem");
    b.textContent = label;
    b.addEventListener("click", () => {
      setOpen(false);
      action();
    });
    li.append(b);
    return li;
  };

  const shieldSlot = document.createElement("li");
  shieldSlot.setAttribute("role", "none");
  shieldSlot.hidden = true;
  menu.append(
    shieldSlot,
    item("Family settings", () => send({ type: "openFamily" })),
    item("Add Brisk to the desktop", () => send({ type: "addDesktopShortcut" })),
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
      if (shield === "on" && tab) {
        const site = siteOf(tab.url);
        shieldSlot.replaceChildren(...item("Site not working? Allow ads here…", () => onAllowAds(site)).childNodes);
      } else if (shield === "allowed") {
        shieldSlot.replaceChildren(...item("Ads are allowed here", () => send({ type: "openFamily" })).childNodes);
      } else {
        shieldSlot.replaceChildren();
      }
      shieldSlot.hidden = shieldSlot.childElementCount === 0;
      if (!menu.hidden) onToggle();
    },
  };
}
