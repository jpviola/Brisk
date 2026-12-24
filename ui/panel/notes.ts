import type { Note, PageRef, RustMessage, UiMessage } from "../shared/protocol";
import { formatDate, t, markData } from "../shared/l10n";

export const MAX_NOTE_CHARS = 20_000;
const AUTOSAVE_MS = 600;
const UNDO_MS = 8_000;
const SEARCH_MS = 200;

const URL_RE = /https?:\/\/[^\s<>"']+/g;
const TRAILING = /[.,;:!?)\]]+$/;

/** The note's text, with web addresses turned into links that open in a new tab. */
function linkified(text: string, send: (m: UiMessage) => void): DocumentFragment {
  const frag = document.createDocumentFragment();
  let last = 0;
  for (const m of text.matchAll(URL_RE)) {
    const url = m[0].replace(TRAILING, "");
    const start = m.index!;
    frag.append(text.slice(last, start));
    const a = document.createElement("a");
    a.href = url;
    a.textContent = url;
    a.addEventListener("click", (e) => {
      e.preventDefault();
      send({ type: "openUrl", url });
    });
    frag.append(a);
    last = start + url.length;
  }
  frag.append(text.slice(last));
  return frag;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text) e.textContent = text;
  return e;
}

/** When a note changed, in the page's language; a date is data to the pseudo check. */
const when = (ms: number) => {
  const time = el("time", "", formatDate(ms, { dateStyle: "medium", timeStyle: "short" }));
  markData(time, "auto");
  return time;
};

let keyCounter = 0;
const newKey = () => `n${Date.now().toString(36)}-${++keyCounter}`;

/** Notes in the side panel: this page, this site, notes tied to no page, and "All notes". */
export function setupNotes(root: HTMLElement, send: (m: UiMessage) => void) {
  // The note being written: a client key until Rust gives its id.
  let draft = { key: newKey(), id: null as number | null };
  let page: PageRef | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let searchTimer: ReturnType<typeof setTimeout> | undefined;
  let undoTimer: ReturnType<typeof setTimeout> | undefined;
  let deletedId: number | null = null;

  const switcher = el("div", "switcher");
  const pageButton = el("button", "page-notes", t("notes-this-page"));
  const allButton = el("button", "all-notes", t("notes-all"));
  pageButton.type = allButton.type = "button";
  switcher.append(pageButton, allButton);

  const pageView = el("div", "page-view");
  const box = el("textarea", "new-note");
  box.rows = 4;
  box.setAttribute("aria-label", t("notes-box-label"));
  const boxRow = el("div", "box-row");
  const newButton = el("button", "new", t("notes-new"));
  newButton.type = "button";
  boxRow.append(newButton);
  const error = el("p", "note-error", t("notes-too-long"));
  error.hidden = true;
  error.setAttribute("role", "alert");
  const lists = el("div", "lists");
  pageView.append(box, boxRow, error, lists);

  const allView = el("div", "all-view");
  allView.hidden = true;
  const search = el("input", "search");
  search.type = "search";
  search.placeholder = t("notes-search");
  search.setAttribute("aria-label", search.placeholder);
  const results = el("div", "results");
  const exportRow = el("div", "export-row");
  const exportMd = el("button", "export-md", t("notes-export-md"));
  const exportTxt = el("button", "export-txt", t("notes-export-txt"));
  exportMd.type = exportTxt.type = "button";
  const exportStatus = el("p", "export-status");
  exportStatus.setAttribute("aria-live", "polite");
  exportRow.append(exportMd, exportTxt);
  allView.append(search, results, exportRow, exportStatus);

  const undo = el("div", "undo");
  undo.hidden = true;
  const undoButton = el("button", "", t("common-undo"));
  undoButton.type = "button";
  undo.append(el("span", "", t("notes-deleted")), undoButton);

  root.replaceChildren(switcher, pageView, allView, undo);

  const showError = (on: boolean) => (error.hidden = !on);

  const resetDraft = () => {
    draft = { key: newKey(), id: null };
    box.value = "";
    showError(false);
  };

  /** Sends the box's text now (the autosave). */
  const flush = () => {
    clearTimeout(timer);
    timer = undefined;
    const text = box.value;
    if (text.length > MAX_NOTE_CHARS) return;
    if (text.trim() === "") {
      if (draft.id !== null) {
        send({ type: "saveNote", key: draft.key, id: draft.id, attach: false, text: "" });
        draft = { key: newKey(), id: null };
      }
      return;
    }
    send({ type: "saveNote", key: draft.key, id: draft.id, attach: page !== null, text, url: page?.url ?? null, title: page?.title ?? "" });
  };

  box.addEventListener("input", () => {
    clearTimeout(timer);
    const tooLong = box.value.length > MAX_NOTE_CHARS;
    showError(tooLong);
    if (!tooLong) timer = setTimeout(flush, AUTOSAVE_MS);
  });
  newButton.addEventListener("click", () => {
    if (timer) flush();
    resetDraft();
    box.focus();
  });

  const remove = (id: number) => {
    send({ type: "deleteNote", id });
    if (draft.id === id) resetDraft();
    deletedId = id;
    undo.hidden = false;
    clearTimeout(undoTimer);
    undoTimer = setTimeout(() => (undo.hidden = true), UNDO_MS);
  };
  undoButton.addEventListener("click", () => {
    if (deletedId !== null) send({ type: "undeleteNote", id: deletedId });
    deletedId = null;
    clearTimeout(undoTimer);
    undo.hidden = true;
  });

  const edit = (n: Note) => {
    if (timer) flush();
    draft = { key: newKey(), id: n.id };
    box.value = n.text;
    showError(false);
    showView("page");
    box.focus();
  };

  /** One note: its text with links, when it changed, its page (outside "This page"), Edit and Delete. */
  const item = (n: Note, showPage: boolean) => {
    const li = el("li", "note");
    li.dataset.id = String(n.id);
    const text = el("div", "note-text");
    markData(text, "auto");
    text.append(linkified(n.text, send));
    const meta = el("div", "note-meta");
    if (showPage && n.pageUrl) {
      const a = el("a", "page-link", n.pageTitle || n.pageUrl);
      // Usually the page's own title, in any language; a bare address still reads left to right.
      markData(a, "auto");
      a.href = n.pageUrl;
      a.addEventListener("click", (e) => {
        e.preventDefault();
        send({ type: "openUrl", url: n.pageUrl! });
      });
      meta.append(a, " · ");
    }
    meta.append(when(n.updatedMs));
    const editButton = el("button", "edit", t("common-edit"));
    const deleteButton = el("button", "delete", t("common-delete"));
    editButton.type = deleteButton.type = "button";
    editButton.addEventListener("click", () => edit(n));
    deleteButton.addEventListener("click", () => remove(n.id));
    meta.append(editButton, deleteButton);
    li.append(text, meta);
    return li;
  };

  /** A titled list; "This page" says when it is empty, the others are left out. */
  const section = (titleId: string, notes: Note[], showPage: boolean) => {
    if (titleId !== "notes-this-page" && notes.length === 0) return [];
    const ul = el("ul", "note-list");
    ul.append(...notes.map((n) => item(n, showPage)));
    if (notes.length === 0) ul.append(el("li", "empty", t("notes-empty-page")));
    return [el("h2", "", t(titleId)), ul];
  };

  const showView = (view: "page" | "all") => {
    pageView.hidden = view !== "page";
    allView.hidden = view !== "all";
    pageButton.setAttribute("aria-pressed", String(view === "page"));
    allButton.setAttribute("aria-pressed", String(view === "all"));
  };
  pageButton.addEventListener("click", () => showView("page"));
  allButton.addEventListener("click", () => {
    showView("all");
    send({ type: "searchNotes", text: search.value });
    search.focus();
  });
  search.addEventListener("input", () => {
    clearTimeout(searchTimer);
    searchTimer = setTimeout(() => send({ type: "searchNotes", text: search.value }), SEARCH_MS);
  });
  exportMd.addEventListener("click", () => send({ type: "exportNotes", format: "md" }));
  exportTxt.addEventListener("click", () => send({ type: "exportNotes", format: "txt" }));
  showView("page");

  const receive = (msg: RustMessage) => {
    switch (msg.type) {
      case "pageNotes": {
        if ((msg.page?.url ?? null) !== (page?.url ?? null)) {
          // Another page: the note being typed is saved on the page it was started on.
          if (timer) flush();
          page = msg.page;
          resetDraft();
        }
        page = msg.page;
        box.placeholder = t(page ? "notes-placeholder-page" : "notes-placeholder");
        lists.replaceChildren(
          ...(page
            ? [...section("notes-this-page", msg.thisPage, false), ...section("notes-this-site", msg.thisSite, true)]
            : section("notes-unattached", msg.unattached, false)),
        );
        break;
      }
      case "noteSaved":
        if (msg.key !== draft.key) break;
        if (msg.note) draft.id = msg.note.id;
        else showError(true);
        break;
      case "noteResults":
        if (msg.text !== search.value) break;
        results.replaceChildren(
          msg.items.length ? el("ul", "note-list") : el("p", "empty", t(msg.text ? "notes-no-match" : "notes-none")),
        );
        results.firstElementChild!.append(...msg.items.map((n) => item(n, true)));
        break;
      case "exported":
        exportStatus.textContent = t("saved-to-downloads", { fileName: msg.fileName });
        break;
    }
  };

  /** Saves the note being typed now, if its autosave is still waiting. */
  const flushPending = () => {
    if (timer) flush();
  };

  return { receive, flush: flushPending };
}
