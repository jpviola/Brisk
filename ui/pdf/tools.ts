import type { NumberPosition, PdfCommand, UiMessage } from "../shared/protocol";
import { t } from "../shared/l10n";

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

/** A form row: the label (a message id) and its control. */
function labelled(text: string, control: HTMLElement, id: string) {
  control.id = id;
  return el("label", { className: "form-row", htmlFor: id }, el("span", { textContent: t(text) }), control);
}

/**
 * The small forms under the toolbar: Split, Page numbers, Watermark and Protect. One shows at
 * a time; `open(name)` shows it (or hides it when it's already open).
 */
export function setupToolForms(root: HTMLElement, actions: ToolActions) {
  const forms = new Map<string, HTMLFormElement>();
  let openName: string | null = null;

  /** One form; `title` and `submitLabel` are message ids, and `submit` returns a problem's id or null. */
  function form(name: string, title: string, submitLabel: string, fields: HTMLElement[], submit: () => string | null) {
    const error = el("p", { className: "form-error", hidden: true });
    error.setAttribute("role", "alert");
    const cancel = el("button", { type: "button", className: "btn-quiet", textContent: t("common-cancel") });
    cancel.addEventListener("click", () => close());
    const f = el(
      "form",
      { className: "tool-form", hidden: true },
      el("h2", { textContent: t(title) }),
      ...fields,
      error,
      el("div", { className: "form-actions" }, el("button", { type: "submit", className: "btn-primary", textContent: t(submitLabel) }), cancel),
    );
    f.dataset.form = name;
    f.addEventListener("submit", (e) => {
      e.preventDefault();
      if (actions.doc() === null) return;
      const problem = submit();
      error.hidden = !problem;
      error.textContent = problem ? t(problem) : "";
      if (!problem) close();
    });
    forms.set(name, f);
    root.append(f);
  }

  // Split
  const ranges = el("input", { className: "field", type: "text", placeholder: "1-3, 5, 8-", dir: "ltr" });
  form(
    "split",
    "pdf-split-title",
    "pdf-split",
    [labelled("pdf-split-pages", ranges, "split-ranges"), el("p", { className: "hint", textContent: t("pdf-split-hint") })],
    () => {
      actions.send({ type: "pdfSplit", doc: actions.doc()!, ranges: ranges.value.trim() });
      return null;
    },
  );

  // Page numbers
  const startAt = el("input", { className: "field", type: "number", min: "0", value: "1", dir: "ltr" });
  const skipFirst = el("input", { type: "checkbox" });
  const position = el("select", { className: "field" });
  for (const [value, text] of [
    ["bottomCenter", "pdf-pos-bottom-center"],
    ["bottomRight", "pdf-pos-bottom-right"],
    ["topRight", "pdf-pos-top-right"],
  ]) {
    position.append(el("option", { value, textContent: t(text) }));
  }
  form(
    "numbers",
    "pdf-numbers-title",
    "pdf-numbers-submit",
    [
      labelled("pdf-numbers-start", startAt, "numbers-start"),
      labelled("pdf-numbers-where", position, "numbers-where"),
      el("label", { className: "form-row checkbox" }, skipFirst, el("span", { textContent: t("pdf-numbers-skip") })),
    ],
    () => {
      const n = Number(startAt.value);
      if (!Number.isInteger(n) || n < 0 || n > 1_000_000) return "pdf-numbers-bad";
      actions.apply({ type: "pageNumbers", startAt: n, skipFirst: skipFirst.checked, position: position.value as NumberPosition });
      return null;
    },
  );

  // Watermark
  const mark = el("input", { className: "field", type: "text", placeholder: t("pdf-watermark-placeholder"), maxLength: 60 });
  const strength = el("select", { className: "field" });
  for (const [value, text] of [
    ["0.15", "pdf-strength-light"],
    ["0.3", "pdf-strength-medium"],
    ["0.5", "pdf-strength-strong"],
  ]) {
    strength.append(el("option", { value, textContent: t(text) }));
  }
  strength.value = "0.3";
  form("watermark", "pdf-watermark-title", "pdf-watermark-submit", [labelled("pdf-watermark-text", mark, "watermark-text"), labelled("pdf-watermark-strength", strength, "watermark-strength")], () => {
    const text = mark.value.trim();
    if (!text) return "pdf-watermark-empty";
    actions.apply({ type: "watermark", text, opacity: Number(strength.value) });
    return null;
  });

  // Protect
  const pw = el("input", { className: "field", type: "password", autocomplete: "new-password" });
  const again = el("input", { className: "field", type: "password", autocomplete: "new-password" });
  form(
    "protect",
    "pdf-protect-title",
    "pdf-protect-submit",
    [
      labelled("pdf-password-label", pw, "protect-password"),
      labelled("pdf-protect-again", again, "protect-again"),
      el("p", { className: "hint", textContent: t("pdf-protect-hint") }),
    ],
    () => {
      if (!pw.value) return "pdf-protect-empty";
      if (pw.value !== again.value) return "pdf-protect-mismatch";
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
