import type { Lens, UiMessage } from "../shared/protocol";

/** Faith traditions' display names; the Rust list in brisk-core's trust::tags is the source. */
const TRADITIONS: Record<string, string> = {
  catholic: "Catholic",
  christian: "Christian",
  jewish: "Jewish",
  muslim: "Muslim",
  hindu: "Hindu",
  buddhist: "Buddhist",
  sikh: "Sikh",
  bahai: "Bahá'í",
  shinto: "Shinto",
  taoist: "Taoist",
  confucian: "Confucian",
  jain: "Jain",
};

const WORDS: Record<string, string> = {
  educational: "Educational",
  positive: "Positive",
  "family-friendly": "Family-friendly",
  "ad-heavy": "Lots of ads",
  untrusted: "Known for scams or false information",
};

const CAUTION = new Set(["ad-heavy", "untrusted"]);

/** The words shown for one tag. Never "safe". */
export function tagWords(tag: string): string {
  if (tag.startsWith("faith:")) {
    const t = tag.slice("faith:".length);
    return `Faith: ${TRADITIONS[t] ?? t}`;
  }
  return WORDS[tag] ?? tag;
}

const lowerFirst = (s: string) => s.charAt(0).toLowerCase() + s.slice(1);

/** The badge's accessible name and the popover's heading and detail; null when there is no badge. */
export function lensText(lens: Lens): { name: string; heading: string; detail: string } | null {
  switch (lens.state) {
    case "none":
      return null;
    case "rated": {
      const words = lens.tags.map(tagWords);
      return { name: `Rated by Brisk: ${words.join(", ")}`, heading: "Rated by Brisk", detail: words.join(" · ") };
    }
    case "caution": {
      const good = lens.tags.filter((t) => !CAUTION.has(t)).map(tagWords);
      const bad = lens.tags.filter((t) => CAUTION.has(t)).map(tagWords);
      const heading = "Be careful on this site";
      const detail = good.length > 0 ? `${good.join(", ")}, but ${bad.map(lowerFirst).join(" and ")}` : bad.join(" and ");
      return { name: `${heading}: ${bad.join(" and ")}`, heading, detail };
    }
    case "mixed":
      return {
        name: "Content varies on this site",
        heading: "Content varies on this site",
        detail: "Brisk doesn't rate sites where pages differ this much.",
      };
    case "unknown":
      return { name: "Not rated by Brisk yet", heading: "Not rated by Brisk yet", detail: "That doesn't mean it's good or bad." };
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
    parts.push(line("lens-note", "Ratings describe the site, not every page on it."));
    if (current.listDate) parts.push(line("lens-note", `Brisk's list, updated ${current.listDate}`));
    if (current.canSuggest && host) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "lens-suggest btn-quiet";
      b.textContent = "Suggest a change";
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
    /** Closes the popover (on a tab switch). */
    close() {
      setOpen(false);
    },
  };
}
