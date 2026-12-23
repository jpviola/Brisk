// Pseudo-mode check: every visible word on a screen must come from t().
const ATTRS = ["aria-label", "title", "placeholder", "alt"];
const wrapped = (s: string) => /^\s*⟦[\s\S]*⟧\s*$/.test(s);

/** Fails on any non-blank text, or labelling attribute, not wrapped in ⟦⟧. Skips `data-l10n-data` subtrees. */
export function expectLocalized(root: Element): void {
  const bad: string[] = [];
  const visit = (el: Element) => {
    if (el.hasAttribute("data-l10n-data")) return;
    if (el.tagName === "SCRIPT" || el.tagName === "STYLE") return;
    for (const a of ATTRS) {
      const v = el.getAttribute(a);
      if (v !== null && v.trim() && !wrapped(v)) bad.push(`${el.tagName.toLowerCase()}[${a}="${v}"]`);
    }
    for (const node of Array.from(el.childNodes)) {
      if (node.nodeType === Node.TEXT_NODE) {
        const text = node.textContent ?? "";
        if (text.trim() && !wrapped(text)) bad.push(`"${text.trim()}"`);
      } else if (node.nodeType === Node.ELEMENT_NODE) {
        visit(node as Element);
      }
    }
  };
  visit(root);
  if (bad.length) throw new Error(`Not localized: ${bad.join(", ")}`);
}
