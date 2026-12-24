const SVG_NS = "http://www.w3.org/2000/svg";

/** Drawn on a 32-unit grid. */
const TILE = "M8 0H24A8 8 0 0 1 32 8V24A8 8 0 0 1 24 32H8A8 8 0 0 1 0 24V8A8 8 0 0 1 8 0Z";
/** Lowercase b: the stem, plus the bowl as a ring (outer circle clockwise, inner counter-clockwise). */
const B =
  "M9 6H13V25H9Z" +
  "M10 19A6.5 6.5 0 1 1 23 19A6.5 6.5 0 1 1 10 19Z" +
  "M13.5 19A3 3 0 1 0 19.5 19A3 3 0 1 0 13.5 19Z";
/** A 45° cut through the bowl's upper right, in the tile colour. */
const NOTCH = "M22.4 11.9L23.6 13.1L18.6 18.1L17.4 16.9Z";

function path(d: string, fill: string, cls: string): SVGPathElement {
  const p = document.createElementNS(SVG_NS, "path");
  p.setAttribute("d", d);
  p.setAttribute("fill", fill);
  p.setAttribute("class", cls);
  return p;
}

/**
 * The Speed-B symbol: a white b on a Brisk Teal rounded square. Below 32 px (tab icon,
 * favicon) the notch is left out so the b stays clean.
 */
export function speedB(size: number): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 32 32");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", "Brisk");
  svg.setAttribute("data-l10n-data", ""); // the brand name, never translated
  svg.append(path(TILE, "#0FA38A", "tile"), path(B, "#FFFFFF", "b"));
  if (size >= 32) {
    svg.append(path(NOTCH, "#0FA38A", "notch"));
  }
  return svg;
}

/** The lockup: symbol left, "Brisk" wordmark right. */
export function lockup(size: number): HTMLElement {
  const span = document.createElement("span");
  span.className = "lockup";
  const word = document.createElement("span");
  word.className = "wordmark";
  word.textContent = "Brisk";
  word.setAttribute("data-l10n-data", "");
  span.append(speedB(size), word);
  return span;
}
