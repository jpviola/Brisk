import type { DocInfo } from "../shared/protocol";
import { t } from "../shared/l10n";

/** Thumbnails are this many CSS pixels wide (rendered at up to 2× for sharp screens). */
export const THUMB_WIDTH = 200;

/** The render route for one page at `width` CSS pixels. */
export function renderUrl(info: DocInfo, page: number, width: number): string {
  const px = Math.min(4096, Math.round(width * Math.min(2, window.devicePixelRatio || 1)));
  return `/api/render?doc=${info.id}&page=${page}&width=${px}&rev=${info.rev}`;
}

/**
 * Where `from` lands when dropped on page `target`: the `to` of a move command, counted
 * after taking `from` out. Dropping forward puts the pages after the target, dropping back
 * puts them before it. `null` when the drop changes nothing.
 */
export function moveTarget(from: number[], target: number): number | null {
  if (from.includes(target)) return null;
  const forward = target > Math.max(...from);
  const rest = (p: number) => !from.includes(p);
  let to = 0;
  for (let p = 0; p <= target; p++) {
    if (rest(p) && (p < target || forward)) to++;
  }
  return to;
}

export interface GridEvents {
  /** Pages dropped on another page (or moved with Alt+arrow keys). */
  move(from: number[], to: number): void;
  /** Edit one page. */
  edit(page: number): void;
  /** The selection changed. */
  selection(pages: number[]): void;
}

/** The thumbnail grid: click to select, drag (or Alt+arrows) to reorder, Edit to open a page. */
export function setupGrid(list: HTMLOListElement, events: GridEvents) {
  let info: DocInfo | null = null;
  const selected = new Set<number>();
  let dragFrom: number[] = [];

  const sorted = () => [...selected].sort((a, b) => a - b);
  const item = (n: number) => list.querySelector<HTMLLIElement>(`.page[data-page="${n}"]`);

  function paintSelection() {
    for (const li of list.querySelectorAll<HTMLLIElement>(".page")) {
      const on = selected.has(Number(li.dataset.page));
      li.classList.toggle("selected", on);
      li.querySelector("button.select")!.setAttribute("aria-pressed", String(on));
    }
    events.selection(sorted());
  }

  function render(next: DocInfo, keepSelection: boolean) {
    const countChanged = !info || info.pages.length !== next.pages.length;
    info = next;
    if (!keepSelection || countChanged) selected.clear();
    const existing = list.querySelectorAll<HTMLLIElement>(".page");
    // Same pages: only the pictures change (a new rev), so focus and scroll stay put.
    if (existing.length === next.pages.length) {
      existing.forEach((li, n) => {
        const img = li.querySelector("img")!;
        const [w, h] = next.pages[n];
        img.setAttribute("src", renderUrl(next, n, THUMB_WIDTH));
        img.width = THUMB_WIDTH;
        img.height = Math.round((THUMB_WIDTH * h) / w);
      });
      paintSelection();
      return;
    }
    list.replaceChildren(...next.pages.map(([w, h], n) => pageItem(next, n, w, h)));
    paintSelection();
  }

  function pageItem(doc: DocInfo, n: number, w: number, h: number): HTMLLIElement {
    const li = document.createElement("li");
    li.className = "page";
    li.dataset.page = String(n);
    li.draggable = true;
    const select = document.createElement("button");
    select.type = "button";
    select.className = "select";
    select.setAttribute("aria-label", t("pdf-page-n", { page: n + 1 }));
    select.title = t("pdf-page-title");
    const img = document.createElement("img");
    img.alt = "";
    img.loading = "lazy";
    img.decoding = "async";
    img.width = THUMB_WIDTH;
    img.height = Math.round((THUMB_WIDTH * h) / w);
    img.setAttribute("src", renderUrl(doc, n, THUMB_WIDTH));
    select.append(img);
    const foot = document.createElement("div");
    foot.className = "page-foot";
    const number = document.createElement("span");
    number.className = "page-number";
    number.textContent = String(n + 1);
    const edit = document.createElement("button");
    edit.type = "button";
    edit.className = "edit";
    edit.textContent = t("common-edit");
    edit.setAttribute("aria-label", t("pdf-edit-page", { page: n + 1 }));
    foot.append(number, edit);
    li.append(select, foot);
    return li;
  }

  const pageOf = (e: Event) => {
    const li = (e.target as HTMLElement | null)?.closest<HTMLLIElement>(".page");
    return li ? Number(li.dataset.page) : null;
  };

  list.addEventListener("click", (e) => {
    const page = pageOf(e);
    if (page === null) return;
    const target = e.target as HTMLElement;
    if (target.closest("button.edit")) {
      events.edit(page);
    } else if (target.closest("button.select")) {
      if (selected.has(page)) selected.delete(page);
      else selected.add(page);
      paintSelection();
    }
  });
  list.addEventListener("dblclick", (e) => {
    const page = pageOf(e);
    if (page !== null) events.edit(page);
  });
  list.addEventListener("keydown", (e) => {
    const page = pageOf(e);
    if (page === null || !info || !e.altKey || (e.key !== "ArrowLeft" && e.key !== "ArrowRight")) return;
    e.preventDefault();
    const from = selected.has(page) ? sorted() : [page];
    // The grid mirrors right to left: there the earlier page is to the right.
    const back = document.documentElement.dir === "rtl" ? "ArrowRight" : "ArrowLeft";
    const to = e.key === back ? from[0] - 1 : from[0] + 1;
    if (to < 0 || to > info.pages.length - from.length) return;
    moveAndSelect(from, to);
  });

  function moveAndSelect(from: number[], to: number) {
    // The moved pages stay selected at their new places.
    selected.clear();
    from.forEach((_, i) => selected.add(to + i));
    events.move(from, to);
  }

  list.addEventListener("dragstart", (e) => {
    const page = pageOf(e);
    if (page === null) return;
    dragFrom = selected.has(page) ? sorted() : [page];
    const dt = (e as DragEvent).dataTransfer;
    if (dt) {
      dt.effectAllowed = "move";
      dt.setData("text/plain", dragFrom.map((p) => p + 1).join(","));
    }
  });
  list.addEventListener("dragover", (e) => {
    if (!dragFrom.length || pageOf(e) === null) return;
    e.preventDefault();
    const li = (e.target as HTMLElement).closest(".page");
    list.querySelectorAll(".drop-target").forEach((el) => el !== li && el.classList.remove("drop-target"));
    li?.classList.add("drop-target");
  });
  list.addEventListener("dragleave", (e) => (e.target as HTMLElement).closest?.(".page")?.classList.remove("drop-target"));
  list.addEventListener("dragend", () => {
    dragFrom = [];
    list.querySelectorAll(".drop-target").forEach((el) => el.classList.remove("drop-target"));
  });
  list.addEventListener("drop", (e) => {
    const target = pageOf(e);
    const from = dragFrom;
    dragFrom = [];
    list.querySelectorAll(".drop-target").forEach((el) => el.classList.remove("drop-target"));
    if (target === null || !from.length) return;
    e.preventDefault();
    const to = moveTarget(from, target);
    if (to !== null) moveAndSelect(from, to);
  });

  return {
    render,
    selected: sorted,
    clearSelection() {
      selected.clear();
      paintSelection();
    },
    focusPage(n: number) {
      item(n)?.querySelector<HTMLButtonElement>("button.select")?.focus();
    },
  };
}
