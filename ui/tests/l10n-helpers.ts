// Pseudo-mode check: every visible word on a screen must come from t().
const ATTRS = ["aria-label", "title", "placeholder", "alt"];
const wrapped = (s: string) => /^\s*⟦[\s\S]*⟧\s*$/.test(s);
/** Symbols and numbers ("×", "‹", "3/5", "99+") are not words. */
const hasWords = (s: string) => /\p{L}/u.test(s);

/**
 * Fails on any text with words, or labelling attribute, not wrapped in ⟦⟧. Skips `data-l10n-data`
 * subtrees (site names, addresses, user content) and the attributes an element lists in
 * `data-l10n-data-attrs` (a tab's title tooltip is the page's title).
 */
export function expectLocalized(root: Element): void {
  const bad: string[] = [];
  const visit = (el: Element) => {
    if (el.hasAttribute("data-l10n-data")) {
      // Data reads in its own direction: "ltr" for addresses and names, "auto" for user text.
      const dir = el.getAttribute("dir");
      if (dir !== "ltr" && dir !== "auto") bad.push(`${el.tagName.toLowerCase()}[data-l10n-data] without dir="ltr" or dir="auto"`);
      return;
    }
    if (el.tagName === "SCRIPT" || el.tagName === "STYLE") return;
    const dataAttrs = (el.getAttribute("data-l10n-data-attrs") ?? "").split(/\s+/);
    for (const a of ATTRS) {
      const v = el.getAttribute(a);
      if (dataAttrs.includes(a)) continue;
      if (v !== null && hasWords(v) && !wrapped(v)) bad.push(`${el.tagName.toLowerCase()}[${a}="${v}"]`);
    }
    for (const node of Array.from(el.childNodes)) {
      if (node.nodeType === Node.TEXT_NODE) {
        const text = node.textContent ?? "";
        if (hasWords(text) && !wrapped(text)) bad.push(`"${text.trim()}"`);
      } else if (node.nodeType === Node.ELEMENT_NODE) {
        visit(node as Element);
      }
    }
  };
  visit(root);
  if (bad.length) throw new Error(`Not localized: ${bad.join(", ")}`);
}
