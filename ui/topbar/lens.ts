import type { Lens, UiMessage } from "../shared/protocol";
import { t } from "../shared/l10n";

/** Faith traditions Brisk names (`lens-tradition-<id>`); the Rust list in brisk-core's trust::tags is the source. */
const TRADITIONS = new Set(["catholic", "christian", "jewish", "muslim", "hindu", "buddhist", "sikh", "bahai", "shinto", "taoist", "confucian", "jain"]);

/** Tags with words of their own (`lens-tag-<tag>`). */
const WORDS = new Set(["educational", "positive", "family-friendly", "ad-heavy", "untrusted"]);

const CAUTION = new Set(["ad-heavy", "untrusted"]);

/** The words shown for one tag. Never "safe". */
export function tagWords(tag: string): string {
  if (tag.startsWith("faith:")) {
    const id = tag.slice("faith:".length);
    return t("lens-faith", { tradition: TRADITIONS.has(id) ? t(`lens-tradition-${id}`) : id });
  }
  return WORDS.has(tag) ? t(`lens-tag-${tag}`) : tag;
}

const lowerFirst = (s: string) => s.charAt(0).toLowerCase() + s.slice(1);
/** "a and b and c", in the interface language. */
const joinAnd = (items: string[]) => (items.length === 0 ? "" : items.reduce((first, second) => t("lens-and", { first, second })));

/** The badge's accessible name and the popover's heading and detail; null when there is no badge. */
export function lensText(lens: Lens): { name: string; heading: string; detail: string } | null {
  switch (lens.state) {
    case "none":
      return null;
    case "rated": {
      const words = lens.tags.map(tagWords);
      return { name: t("lens-rated-name", { tags: words.join(", ") }), heading: t("lens-rated-heading"), detail: words.join(" · ") };
    }
    case "caution": {
      const good = lens.tags.filter((tag) => !CAUTION.has(tag)).map(tagWords);
      const bad = lens.tags.filter((tag) => CAUTION.has(tag)).map(tagWords);
      const heading = t("lens-caution-heading");
      const detail = good.length > 0 ? t("lens-but", { good: good.join(", "), bad: joinAnd(bad.map(lowerFirst)) }) : joinAnd(bad);
      return { name: `${heading}: ${joinAnd(bad)}`, heading, detail };
    }
    case "mixed":
      return { name: t("lens-mixed-heading"), heading: t("lens-mixed-heading"), detail: t("lens-mixed-detail") };
    case "unknown":
      return { name: t("lens-unknown-heading"), heading: t("lens-unknown-heading"), detail: t("lens-unknown-detail") };
  }
}

const SVG_NS = "http://www.w3.org/2000/svg";

/** A 16 px mark per state: a check, an exclamation, a half-filled ring, an empty ring. No shield: a badge is not a promise. */
function icon(state: Lens["state"]): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  const path = (d: string, fill = "none") => {
    const p = document.createElementNS(SVG_NS, "path");
    p.setAttribute("d", d);
    p.setAttribute("fill", fill);
    p.setAttribute("stroke", fill === "none" ? "currentColor" : "none");
    p.setAttribute("stroke-width", "1.6");
    p.setAttribute("stroke-linecap", "round");
    p.setAttribute("stroke-linejoin", "round");
    svg.append(p);
  };
  const ring = "M8 1.8a6.2 6.2 0 1 1 0 12.4A6.2 6.2 0 0 1 8 1.8z";
  if (state === "rated") {
    path(ring, "currentColor");
    const check = document.createElementNS(SVG_NS, "path");
    check.setAttribute("d", "M5 8.2l2 2 4-4.2");
    check.setAttribute("fill", "none");
    check.setAttribute("stroke", "var(--surface)");
    check.setAttribute("stroke-width", "1.8");
    check.setAttribute("stroke-linecap", "round");
    check.setAttribute("stroke-linejoin", "round");
    svg.append(check);
  } else if (state === "caution") {
    path("M8 1.8l6.6 11.6H1.4z");
    path("M8 6.2v3.4M8 11.6v.1");
  } else if (state === "mixed") {
    path(ring);
    path("M8 1.8a6.2 6.2 0 0 1 0 12.4z", "currentColor");
  } else {
    path(ring);
  }
  return svg;
}

/** The Lens badge in the address bar and its popover. */
export function setupLens(button: HTMLButtonElement, pop: HTMLElement, send: (m: UiMessage) => void, onToggle: () => void) {
  button.hidden = true;
  button.type = "button";
  button.setAttribute("aria-haspopup", "dialog");
  button.setAttribute("aria-expanded", "false");
  button.setAttribute("aria-controls", pop.id || "lenspop");
  pop.hidden = true;
  pop.setAttribute("role", "dialog");

  let current: Lens | undefined;
  let host = "";

  const setOpen = (open: boolean) => {
    if (pop.hidden === !open) return;
    if (open) fill();
    pop.hidden = !open;
    button.setAttribute("aria-expanded", String(open));
    onToggle();
  };

  const line = (cls: string, text: string, tag: "p" | "h2" = "p") => {
    const el = document.createElement(tag);
    el.className = cls;
    el.textContent = text;
    return el;
  };

  function fill() {
    const text = current && lensText(current);
    if (!current || !text) return pop.replaceChildren();
    const parts: HTMLElement[] = [line("lens-heading", text.heading, "h2"), line("lens-detail", text.detail)];
    parts.push(line("lens-note", t("lens-note")));
    if (current.listDate) parts.push(line("lens-note", t("lens-list-date", { date: current.listDate })));
    if (current.canSuggest && host) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "lens-suggest btn-quiet";
      b.textContent = t("lens-suggest");
      b.addEventListener("click", () => {
        setOpen(false);
        send({ type: "suggestRating", domain: host });
      });
      parts.push(b);
    }
    pop.setAttribute("aria-label", text.heading);
    pop.replaceChildren(...parts);
  }

  button.addEventListener("click", () => setOpen(pop.hidden));
  pop.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      setOpen(false);
      button.focus();
    }
  });
  button.addEventListener("keydown", (e) => {
    if (e.key === "Escape") setOpen(false);
  });
  document.addEventListener("mousedown", (e) => {
    if (!pop.hidden && !pop.contains(e.target as Node) && !button.contains(e.target as Node)) setOpen(false);
  });

  return {
    /** Shows the badge for the active tab; hidden off the web and while the address is being edited. */
    show(lens: Lens | undefined, url: string, editing: boolean) {
      const text = lens && lensText(lens);
      if (!lens || !text || editing) {
        current = undefined;
        button.hidden = true;
        setOpen(false);
        return;
      }
      let nextHost = "";
      try {
        nextHost = new URL(url).hostname;
      } catch {
        nextHost = "";
      }
      const changed = JSON.stringify(lens) !== JSON.stringify(current) || nextHost !== host;
      current = lens;
      host = nextHost;
      button.hidden = false;
      button.dataset.state = lens.state;
      button.setAttribute("aria-label", text.name);
      button.title = text.name;
      if (changed) {
        button.replaceChildren(icon(lens.state));
        if (!pop.hidden) fill();
      }
    },
    /** Words the badge and an open popover again in the current language. */
    relabel() {
      const text = current && lensText(current);
      if (text) {
        button.setAttribute("aria-label", text.name);
        button.title = text.name;
      }
      if (!pop.hidden) fill();
    },
    /** Closes the popover (on a tab switch). */
    close() {
      setOpen(false);
    },
  };
}
