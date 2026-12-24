import type { DrawingInfo, RustMessage, UiMessage } from "../shared/protocol";
import { formatDate, t, markData, tPlain } from "../shared/l10n";

/** "Drawing 2026-12-22 21:05" ("Dibujo …" in Spanish) in this computer's local time. */
export function defaultName(d: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  // A drawing name can become a file name: no isolation marks.
  return tPlain("draw-default-name", { date: `${d.getFullYear()}-${two(d.getMonth() + 1)}-${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}` });
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text) e.textContent = text;
  return e;
}

function button(className: string, text: string, onClick: () => void): HTMLButtonElement {
  const b = el("button", className, text);
  b.type = "button";
  b.addEventListener("click", onClick);
  return b;
}

const EDITED: Intl.DateTimeFormatOptions = { day: "numeric", month: "short", year: "numeric", hour: "numeric", minute: "2-digit" };

/** The list of drawings: cards with a thumbnail, name and last edit; new, rename and delete. */
export function setupDrawList(root: HTMLElement, send: (m: UiMessage) => void, open: (info: DrawingInfo) => void) {
  root.classList.add("list-view");
  const header = el("header", "list-header");
  header.append(el("h1", "", t("draw-title")), button("new btn-primary press", t("draw-new"), () => send({ type: "createDrawing", name: defaultName(new Date()) })));
  const grid = el("ul", "drawings");
  root.replaceChildren(header, grid);

  const card = (d: DrawingInfo) => {
    const li = el("li", "drawing lift");
    li.dataset.id = String(d.id);

    const openButton = button("open", "", () => open(d));
    openButton.setAttribute("aria-label", t("draw-open", { name: d.name }));
    const frame = el("span", "thumb");
    const img = el("img");
    img.alt = "";
    img.loading = "lazy";
    img.src = `/api/thumb?id=${d.id}&v=${d.updatedMs}`;
    img.addEventListener("error", () => frame.classList.add("no-thumb"));
    frame.append(img);
    openButton.append(frame);

    const name = el("p", "drawing-name", d.name);
    markData(name, "auto");
    const meta = el("p", "drawing-meta", t("draw-edited", { date: formatDate(d.updatedMs, EDITED) }));
    const actions = el("div", "drawing-actions");

    const rename = () => {
      const input = el("input", "rename-input");
      input.type = "text";
      input.value = d.name;
      input.maxLength = 120;
      input.setAttribute("aria-label", t("draw-name-label"));
      let done = false;
      const finish = (save: boolean) => {
        if (done) return;
        done = true;
        const value = input.value.trim();
        if (save && value && value !== d.name) {
          d = { ...d, name: value };
          name.textContent = value;
          openButton.setAttribute("aria-label", t("draw-open", { name: value }));
          send({ type: "renameDrawing", id: d.id, name: value });
        }
        input.replaceWith(name);
      };
      input.addEventListener("keydown", (e) => {
        if (e.key === "Enter") finish(true);
        if (e.key === "Escape") finish(false);
      });
      input.addEventListener("blur", () => finish(true));
      name.replaceWith(input);
      input.focus();
      input.select();
    };

    const askDelete = () => {
      if (li.querySelector(".confirm")) return;
      const confirm = el("div", "confirm");
      confirm.setAttribute("role", "alertdialog");
      confirm.append(
        el("p", "", t("draw-delete-confirm", { name: d.name })),
        button("confirm-delete", t("common-delete"), () => send({ type: "deleteDrawing", id: d.id })),
        button("cancel", t("common-cancel"), () => {
          confirm.remove();
          actions.hidden = false;
        }),
      );
      actions.hidden = true;
      li.append(confirm);
      confirm.querySelector<HTMLButtonElement>("button.cancel")!.focus();
    };

    actions.append(button("rename", t("draw-rename"), rename), button("delete", t("common-delete"), askDelete));
    li.append(openButton, name, meta, actions);
    return li;
  };

  const render = (items: DrawingInfo[]) => {
    const sorted = [...items].sort((a, b) => b.updatedMs - a.updatedMs || b.id - a.id);
    grid.replaceChildren(...sorted.map(card));
    if (sorted.length === 0) grid.append(el("li", "empty", t("draw-empty")));
  };

  const receive = (msg: RustMessage) => {
    switch (msg.type) {
      case "drawings":
        render(msg.items);
        break;
      case "drawingCreated":
        open(msg.info);
        break;
    }
  };

  return { receive };
}
