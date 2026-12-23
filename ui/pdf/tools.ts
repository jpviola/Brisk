import type { NumberPosition, PdfCommand, UiMessage } from "../shared/protocol";

/** What the toolbar's forms send, for the open document. */
export interface ToolActions {
  send(msg: UiMessage): void;
  apply(cmd: PdfCommand): void;
  doc(): number | null;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, props: Partial<HTMLElementTagNameMap[K]> = {}, ...children: (Node | string)[]) {
  const node: HTMLElementTagNameMap[K] = document.createElement(tag);
  Object.assign(node, props);
  node.append(...children);
  return node;
}

function labelled(text: string, control: HTMLElement, id: string) {
  control.id = id;
  return el("label", { className: "form-row", htmlFor: id }, el("span", { textContent: text }), control);
}

/**
 * The small forms under the toolbar: Split, Page numbers, Watermark and Protect. One shows at
 * a time; `open(name)` shows it (or hides it when it's already open).
 */
export function setupToolForms(root: HTMLElement, actions: ToolActions) {
  const forms = new Map<string, HTMLFormElement>();
  let openName: string | null = null;

  function form(name: string, title: string, submitLabel: string, fields: HTMLElement[], submit: () => string | null) {
    const error = el("p", { className: "form-error", hidden: true });
    error.setAttribute("role", "alert");
    const cancel = el("button", { type: "button", className: "btn-quiet", textContent: "Cancel" });
    cancel.addEventListener("click", () => close());
    const f = el(
      "form",
      { className: "tool-form", hidden: true },
      el("h2", { textContent: title }),
      ...fields,
      error,
      el("div", { className: "form-actions" }, el("button", { type: "submit", className: "btn-primary", textContent: submitLabel }), cancel),
    );
    f.dataset.form = name;
    f.addEventListener("submit", (e) => {
      e.preventDefault();
      if (actions.doc() === null) return;
      const problem = submit();
      error.hidden = !problem;
      error.textContent = problem ?? "";
      if (!problem) close();
    });
    forms.set(name, f);
    root.append(f);
  }

  // Split
  const ranges = el("input", { className: "field", type: "text", placeholder: "1-3, 5, 8-" });
  form(
    "split",
    "Split into separate PDFs",
    "Split",
    [labelled("Pages for each file", ranges, "split-ranges"), el("p", { className: "hint", textContent: "Leave it empty to save every page as its own file. The files go to Downloads." })],
    () => {
      actions.send({ type: "pdfSplit", doc: actions.doc()!, ranges: ranges.value.trim() });
      return null;
    },
  );

  // Page numbers
  const startAt = el("input", { className: "field", type: "number", min: "0", value: "1" });
  const skipFirst = el("input", { type: "checkbox" });
  const position = el("select", { className: "field" });
  for (const [value, text] of [
    ["bottomCenter", "Bottom, centre"],
    ["bottomRight", "Bottom, right"],
    ["topRight", "Top, right"],
  ]) {
    position.append(el("option", { value, textContent: text }));
  }
  form(
    "numbers",
    "Add page numbers",
    "Add numbers",
    [
      labelled("Start at", startAt, "numbers-start"),
      labelled("Where", position, "numbers-where"),
      el("label", { className: "form-row checkbox" }, skipFirst, el("span", { textContent: "Skip the first page (a cover)" })),
    ],
    () => {
      const n = Number(startAt.value);
      if (!Number.isInteger(n) || n < 0 || n > 1_000_000) return "Type a whole number to start from.";
      actions.apply({ type: "pageNumbers", startAt: n, skipFirst: skipFirst.checked, position: position.value as NumberPosition });
      return null;
    },
  );

  // Watermark
  const mark = el("input", { className: "field", type: "text", placeholder: "DRAFT", maxLength: 60 });
  const strength = el("select", { className: "field" });
  for (const [value, text] of [
    ["0.15", "Light"],
    ["0.3", "Medium"],
    ["0.5", "Strong"],
  ]) {
    strength.append(el("option", { value, textContent: text }));
  }
  strength.value = "0.3";
  form("watermark", "Add a watermark", "Add watermark", [labelled("Text", mark, "watermark-text"), labelled("Strength", strength, "watermark-strength")], () => {
    const text = mark.value.trim();
    if (!text) return "Type the watermark text.";
    actions.apply({ type: "watermark", text, opacity: Number(strength.value) });
    return null;
  });

  // Protect
  const pw = el("input", { className: "field", type: "password", autocomplete: "new-password" });
  const again = el("input", { className: "field", type: "password", autocomplete: "new-password" });
  form(
    "protect",
    "Protect with a password",
    "Save protected copy",
    [
      labelled("Password", pw, "protect-password"),
      labelled("Type it again", again, "protect-again"),
      el("p", { className: "hint", textContent: "A protected copy goes to Downloads. Nobody can open it without this password, and Brisk can't recover a forgotten one." }),
    ],
    () => {
      if (!pw.value) return "Type a password.";
      if (pw.value !== again.value) return "The two passwords are different.";
      actions.send({ type: "pdfProtect", doc: actions.doc()!, password: pw.value });
      pw.value = again.value = "";
      return null;
    },
  );

  function close() {
    openName = null;
    for (const f of forms.values()) f.hidden = true;
  }

  return {
    open(name: string) {
      const show = openName !== name;
      close();
      if (!show) return;
      openName = name;
      const f = forms.get(name)!;
      f.hidden = false;
      f.querySelector<HTMLElement>("input, select")?.focus();
    },
    close,
  };
}
