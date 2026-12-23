import type { UiMessage } from "../shared/protocol";

/** The top bar's menu: a button that opens a short list (Family settings, a desktop shortcut). */
export function setupMenu(button: HTMLElement, menu: HTMLElement, send: (m: UiMessage) => void, onToggle: () => void) {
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

  const item = (label: string, msg: UiMessage) => {
    const li = document.createElement("li");
    li.setAttribute("role", "none");
    const b = document.createElement("button");
    b.type = "button";
    b.setAttribute("role", "menuitem");
    b.textContent = label;
    b.addEventListener("click", () => {
      setOpen(false);
      send(msg);
    });
    li.append(b);
    menu.append(li);
  };
  item("Family settings", { type: "openFamily" });
  item("Add Brisk to the desktop", { type: "addDesktopShortcut" });

  button.addEventListener("click", () => setOpen(menu.hidden));
  menu.addEventListener("keydown", (e) => {
    if (e.key === "Escape") setOpen(false);
  });
  document.addEventListener("mousedown", (e) => {
    if (!menu.hidden && !menu.contains(e.target as Node) && !button.contains(e.target as Node)) setOpen(false);
  });
}
