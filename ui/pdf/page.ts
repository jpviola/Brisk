import type { DocInfo, PdfCommand, RustMessage, UiMessage } from "../shared/protocol";
import { pictureAspect, setupEditor, typedSignaturePng, type EditorDeps } from "./editor";
import { setupGrid } from "./grid";
import { setupToolForms } from "./tools";
import { t } from "../shared/l10n";

async function postPicture(url: string, body: Blob): Promise<{ id: number }> {
  const response = await fetch(url, { method: "POST", body });
  if (!response.ok) throw new Error(`upload refused: ${response.status}`);
  return (await response.json()) as { id: number };
}

const DEFAULT_DEPS: EditorDeps = { upload: postPicture, typedSignature: typedSignaturePng, aspectOf: pictureAspect };

function el<K extends keyof HTMLElementTagNameMap>(tag: K, props: Partial<HTMLElementTagNameMap[K]> = {}, ...children: (Node | string)[]) {
  const node: HTMLElementTagNameMap[K] = document.createElement(tag);
  Object.assign(node, props);
  node.append(...children);
  return node;
}

/** A toolbar button; `label` and `title` are message ids. */
function actionButton(action: string, label: string, className = "btn-quiet", title?: string) {
  const b = el("button", { type: "button", className, textContent: t(label) });
  b.dataset.action = action;
  if (title) b.title = t(title);
  return b;
}

/** 1536000 → "1.5 MB" ("1,5 MB" in Spanish). */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) return t("pdf-size-bytes", { size: bytes });
  if (bytes < 1024 * 1024) return t("pdf-size-kb", { size: Math.round(bytes / 1024) });
  return t("pdf-size-mb", { size: bytes / (1024 * 1024) });
}

type Output = "save" | "saveAs" | "split" | "images" | "protect";

/**
 * The PDF tools page: a start view (Open PDF, Merge PDFs, Images to PDF), then the page grid
 * with its toolbar, and the one-page editor. Everything happens in Rust; this page shows
 * pictures of the pages and sends commands.
 */
export function setupPdf(root: HTMLElement, send: (m: UiMessage) => void, deps: Partial<EditorDeps> = {}) {
  let info: DocInfo | null = null;
  let savedRev = 0;
  let lastOutput: Output = "save";
  let closeArmed: ReturnType<typeof setTimeout> | null = null;

  const docId = () => info?.id ?? null;
  const apply = (cmd: PdfCommand) => {
    if (info) send({ type: "pdfApply", doc: info.id, cmd });
  };

  // ---- Notices: errors, status, busy ----
  const errorText = el("span", { className: "error-text" });
  const dismiss = el("button", { type: "button", className: "dismiss", textContent: "×" });
  dismiss.setAttribute("aria-label", t("pdf-dismiss"));
  const errorBar = el("div", { className: "error-bar", hidden: true }, errorText, dismiss);
  errorBar.setAttribute("role", "alert");
  dismiss.addEventListener("click", () => (errorBar.hidden = true));
  const status = el("p", { className: "status" });
  status.setAttribute("role", "status");
  const busyLabel = el("span");
  const busy = el("div", { className: "busy", hidden: true }, el("span", { className: "spinner" }), busyLabel);
  busy.setAttribute("aria-live", "polite");

  const showError = (message: string) => {
    errorText.textContent = message;
    errorBar.hidden = false;
  };
  const showStatus = (message: string) => (status.textContent = message);

  // ---- Start view ----
  const startCard = (action: string, title: string, text: string) => {
    const b = el("button", { type: "button", className: "start-card lift" }, el("strong", { textContent: t(title) }), el("span", { textContent: t(text) }));
    b.dataset.action = action;
    return b;
  };
  const start = el(
    "section",
    { className: "start-view" },
    el("h1", { textContent: t("pdf-title") }),
    el("p", { className: "lead", textContent: t("pdf-lead") }),
    el(
      "div",
      { className: "start-cards" },
      startCard("open", "pdf-open", "pdf-open-line"),
      startCard("merge-new", "pdf-merge", "pdf-merge-line"),
      startCard("images", "pdf-images", "pdf-images-line"),
    ),
  );

  // ---- Grid view ----
  const docName = el("h1", { className: "doc-name" });
  docName.setAttribute("data-l10n-data", "");
  const docNote = el("p", { className: "doc-note", hidden: true, textContent: t("pdf-has-password") });
  const selectionLabel = el("span", { className: "selection-label" });
  const pageActions = el(
    "div",
    { className: "group" },
    actionButton("rotate-left", "pdf-rotate-left", "btn-quiet", "pdf-rotate-left-title"),
    actionButton("rotate-right", "pdf-rotate-right", "btn-quiet", "pdf-rotate-right-title"),
    actionButton("delete", "common-delete", "btn-quiet danger", "pdf-delete-title"),
    selectionLabel,
  );
  const docActions = el(
    "div",
    { className: "group" },
    actionButton("add-pdf", "pdf-add", "btn-quiet", "pdf-add-title"),
    actionButton("split", "pdf-split"),
    actionButton("to-images", "pdf-to-images", "btn-quiet", "pdf-to-images-title"),
    actionButton("numbers", "pdf-numbers"),
    actionButton("watermark", "pdf-watermark"),
    actionButton("protect", "pdf-protect"),
    actionButton("compress", "pdf-compress", "btn-quiet", "pdf-compress-title"),
  );
  const fileActions = el(
    "div",
    { className: "group end" },
    actionButton("undo", "common-undo"),
    actionButton("save-as", "pdf-save-as"),
    actionButton("save", "common-save", "btn-primary", "pdf-save-title"),
    actionButton("close", "pdf-close"),
  );
  const toolbar = el("div", { className: "toolbar", role: "toolbar" }, pageActions, docActions, fileActions);
  toolbar.setAttribute("aria-label", t("pdf-title"));
  const formsRoot = el("div", { className: "tool-forms" });
  const pages = el("ol", { className: "pages" });
  pages.setAttribute("aria-label", t("pdf-pages-label"));
  const gridView = el(
    "section",
    { className: "grid-view", hidden: true },
    el("header", { className: "doc-header" }, docName, docNote),
    toolbar,
    formsRoot,
    pages,
  );

  // ---- Editor view ----
  const editorView = el("section", { className: "editor-view", hidden: true });

  // ---- Password ----
  const pwTitle = el("h2", { id: "password-title" });
  const pwError = el("p", { className: "password-error", hidden: true, textContent: t("pdf-password-wrong") });
  const pwInput = el("input", { className: "field", type: "password", autocomplete: "off" });
  pwInput.setAttribute("aria-label", t("pdf-password-label"));
  const pwCancel = el("button", { type: "button", className: "btn-quiet cancel", textContent: t("common-cancel") });
  const pwForm = el(
    "form",
    {},
    pwTitle,
    el("p", { textContent: t("pdf-password-line") }),
    pwInput,
    pwError,
    el("div", { className: "form-actions" }, el("button", { type: "submit", className: "btn-primary", textContent: t("pdf-password-open") }), pwCancel),
  );
  const pwDialog = el("div", { className: "password-dialog", hidden: true }, pwForm);
  pwDialog.setAttribute("role", "dialog");
  pwDialog.setAttribute("aria-modal", "true");
  pwDialog.setAttribute("aria-labelledby", "password-title");
  pwForm.addEventListener("submit", (e) => {
    e.preventDefault();
    if (!pwInput.value) return;
    send({ type: "pdfPassword", password: pwInput.value });
    pwInput.value = "";
    pwDialog.hidden = true;
  });
  pwCancel.addEventListener("click", () => {
    pwInput.value = "";
    pwDialog.hidden = true;
    send({ type: "pdfPassword", password: null });
  });

  root.append(el("div", { className: "notices" }, errorBar, status), start, gridView, editorView, pwDialog, busy);

  // ---- Parts ----
  const grid = setupGrid(pages, {
    move: (from, to) => apply({ type: "move", from, to }),
    edit: (n) => openEditor(n),
    selection: (sel) => {
      for (const b of pageActions.querySelectorAll<HTMLButtonElement>("button")) b.disabled = sel.length === 0;
      selectionLabel.textContent = sel.length ? t("pdf-selected", { count: sel.length }) : t("pdf-select-hint");
    },
  });
  const forms = setupToolForms(formsRoot, { send, apply, doc: docId });
  const editor = setupEditor(editorView, { ...DEFAULT_DEPS, ...deps }, {
    apply,
    askFields: () => info && send({ type: "pdfFields", doc: info.id }),
    back: () => showView("grid"),
    error: showError,
    status: showStatus,
  });

  function showView(view: "start" | "grid" | "editor") {
    start.hidden = view !== "start";
    gridView.hidden = view !== "grid";
    editorView.hidden = view !== "editor";
    document.title = info && view !== "start" ? info.name : t("pdf-title");
    if (view === "grid" && info) grid.focusPage(Math.min(editor.page, info.pages.length - 1));
  }

  function openEditor(n: number) {
    if (!info) return;
    forms.close();
    showView("editor");
    editor.open(info, n);
  }

  function setDoc(next: DocInfo, opened: boolean) {
    info = next;
    docName.textContent = next.name;
    docNote.hidden = !next.encryptedInput;
    if (opened) savedRev = next.rev;
    grid.render(next, !opened);
    if (!editorView.hidden) editor.changed(next);
  }

  function clearDoc() {
    info = null;
    forms.close();
    pages.replaceChildren();
    showView("start");
  }

  // ---- Toolbar ----
  root.addEventListener("click", (e) => {
    const b = (e.target as HTMLElement).closest<HTMLButtonElement>("button[data-action]");
    if (!b || b.disabled) return;
    const doc = info?.id;
    const selected = grid.selected();
    switch (b.dataset.action) {
      case "open":
        send({ type: "pdfOpen" });
        break;
      case "merge-new":
        send({ type: "pdfMerge", doc: null });
        break;
      case "images":
        send({ type: "pdfOpenImages" });
        break;
      case "rotate-left":
      case "rotate-right":
        if (selected.length) apply({ type: "rotate", pages: selected, quarterTurns: b.dataset.action === "rotate-left" ? -1 : 1 });
        break;
      case "delete":
        if (selected.length) apply({ type: "delete", pages: selected });
        break;
      case "add-pdf":
        if (doc !== undefined) send({ type: "pdfMerge", doc });
        break;
      case "split":
      case "numbers":
      case "watermark":
      case "protect":
        if (b.dataset.action === "split" || b.dataset.action === "protect") lastOutput = b.dataset.action;
        forms.open(b.dataset.action);
        break;
      case "to-images":
        lastOutput = "images";
        if (doc !== undefined) send({ type: "pdfToImages", doc });
        break;
      case "compress":
        if (doc !== undefined) send({ type: "pdfCompress", doc });
        break;
      case "undo":
        if (doc !== undefined) send({ type: "pdfUndo", doc });
        break;
      case "save":
      case "save-as":
        lastOutput = b.dataset.action === "save" ? "save" : "saveAs";
        if (doc !== undefined) send({ type: "pdfSave", doc, saveAs: b.dataset.action === "save-as" });
        break;
      case "close":
        if (doc === undefined) break;
        if (info!.rev !== savedRev && !closeArmed) {
          b.textContent = t("pdf-close-unsaved");
          closeArmed = setTimeout(() => {
            b.textContent = t("pdf-close");
            closeArmed = null;
          }, 4000);
          break;
        }
        if (closeArmed) clearTimeout(closeArmed);
        closeArmed = null;
        b.textContent = t("pdf-close");
        send({ type: "pdfClose", doc });
        clearDoc();
        break;
    }
  });

  function receive(msg: RustMessage) {
    switch (msg.type) {
      case "pdfOpened":
        errorBar.hidden = true;
        showStatus("");
        setDoc(msg.info, true);
        showView("grid");
        break;
      case "pdfChanged":
        if (info && msg.info.id === info.id) setDoc(msg.info, false);
        break;
      case "pdfFieldsList":
        if (info && msg.doc === info.id) editor.fields(msg.fields);
        break;
      case "pdfPasswordNeeded":
        pwTitle.textContent = t("pdf-locked-title", { name: msg.name });
        pwError.hidden = !msg.retry;
        pwInput.value = "";
        pwDialog.hidden = false;
        pwInput.focus();
        break;
      case "pdfError":
        showError(msg.message);
        break;
      case "pdfSaved": {
        const names = msg.fileNames;
        if (lastOutput === "save" || lastOutput === "saveAs") savedRev = info?.rev ?? savedRev;
        showStatus(
          lastOutput === "saveAs"
            ? t("pdf-saved-as", { fileName: names[0] })
            : lastOutput === "images"
              ? t("pdf-saved-images", { folder: names[0] })
              : names.length > 1
                ? t("pdf-saved-files", { count: names.length, names: names.join(", ") })
                : t("pdf-saved-one", { fileName: names[0] }),
        );
        break;
      }
      case "pdfCompressed":
        showStatus(
          msg.after < msg.before
            ? t("pdf-compressed", { before: formatBytes(msg.before), after: formatBytes(msg.after), fileName: msg.fileName })
            : t("pdf-not-smaller", { fileName: msg.fileName }),
        );
        break;
      case "pdfBusy":
        busy.hidden = msg.label === null;
        busyLabel.textContent = msg.label ?? "";
        break;
      default:
        break;
    }
  }

  showView("start");
  return { receive };
}
