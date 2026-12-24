import { tabLabel } from "../shared/format";
import type { Tab, TabId, UiMessage } from "../shared/protocol";
import { label as labelText, labelAttr } from "../shared/l10n";

const DRAG_TYPE = "text/brisk-tab";

/** Draws the tabs into `root`. Clicking, closing and drag-to-reorder send messages. */
export function renderTabs(root: HTMLElement, tabs: Tab[], activeId: TabId | null, send: (m: UiMessage) => void): void {
  root.replaceChildren(
    ...tabs.map((t, index) => {
      const el = document.createElement("div");
      el.className = "tab";
      el.classList.toggle("active", t.id === activeId);
      el.classList.toggle("asleep", t.asleep);
      el.classList.toggle("loading", t.loading);
      el.draggable = true;
      el.dataset.id = String(t.id);
      el.title = t.title || t.url;
      el.setAttribute("data-l10n-data-attrs", "title"); // the page's own title

      const icon = document.createElement(t.loading ? "span" : "img");
      icon.className = t.loading ? "spinner" : "favicon";
      if (!t.loading && t.faviconUrl) (icon as HTMLImageElement).src = t.faviconUrl;
      icon.setAttribute("aria-hidden", "true");

      const label = document.createElement("span");
      label.className = "label";
      label.textContent = tabLabel(t);
      if (!t.url.startsWith("brisk://newtab")) label.setAttribute("data-l10n-data", "");
      else labelText(label, "topbar-new-tab");

      const close = document.createElement("button");
      close.className = "close";
      labelAttr(close, "title", "tab-close-title");
      labelAttr(close, "aria-label", "tab-close");
      close.textContent = "×";
      close.addEventListener("click", (e) => {
        e.stopPropagation();
        send({ type: "closeTab", tabId: t.id });
      });

      el.append(icon, label, close);
      el.addEventListener("click", () => send({ type: "activateTab", tabId: t.id }));
      el.addEventListener("auxclick", (e) => {
        if ((e as MouseEvent).button === 1) send({ type: "closeTab", tabId: t.id });
      });
      el.addEventListener("dragstart", (e) => {
        const dt = (e as DragEvent).dataTransfer;
        if (!dt) return;
        dt.setData(DRAG_TYPE, String(t.id));
        dt.effectAllowed = "move";
      });
      el.addEventListener("dragover", (e) => e.preventDefault());
      el.addEventListener("drop", (e) => {
        e.preventDefault();
        const dragged = Number((e as DragEvent).dataTransfer?.getData(DRAG_TYPE));
        if (Number.isFinite(dragged) && dragged > 0 && dragged !== t.id) {
          send({ type: "moveTab", tabId: dragged, toIndex: index });
        }
      });
      return el;
    }),
  );
}
