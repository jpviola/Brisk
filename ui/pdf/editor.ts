import type { DocInfo, FormField, PdfCommand } from "../shared/protocol";
import { renderUrl } from "./grid";
import { t, markData } from "../shared/l10n";

export interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

const round2 = (v: number) => Math.round(v * 100) / 100;

/** A point on the page as shown in `box` (CSS pixels) → PDF points, origin bottom-left. */
export function cssToPdf(clientX: number, clientY: number, box: Box, [w, h]: [number, number]): { x: number; y: number } {
  const x = ((clientX - box.left) * w) / box.width;
  const y = h - ((clientY - box.top) * h) / box.height;
  return { x: round2(Math.min(w, Math.max(0, x))), y: round2(Math.min(h, Math.max(0, y))) };
}

/** A picture ready to place: its upload id and width ÷ height. */
export interface Placeable {
  upload: number;
  aspect: number;
  kind: "image" | "sign";
}

export interface EditorDeps {
  /** POSTs a picture to the page's upload route; resolves to its upload id. */
  upload(url: string, body: Blob): Promise<{ id: number }>;
  /** Draws typed text as a signature picture. */
  typedSignature(text: string): Promise<{ blob: Blob; aspect: number }>;
  /** Width ÷ height of a picture file. */
  aspectOf(blob: Blob): Promise<number>;
}

export type Tool = "text" | "image" | "highlight" | "draw" | "sign" | "fields";

const TOOLS: Tool[] = ["text", "image", "highlight", "draw", "sign", "fields"];

/** The ink colours and their names' message ids. */
const COLORS: [string, string][] = [
  ["#0B1220", "pdf-color-black"],
  ["#1F4FBF", "pdf-color-blue"],
  ["#C0392B", "pdf-color-red"],
];

/** What the hint says for each tool. */
const HINTS: Record<Tool, string> = {
  text: "pdf-hint-text",
  image: "pdf-hint-image",
  highlight: "pdf-hint-highlight",
  draw: "pdf-hint-draw",
  sign: "pdf-hint-sign",
  fields: "pdf-hint-fields",
};

/** A placed picture's default width in points. */
const SIGN_WIDTH = 150;
const IMAGE_WIDTH = 200;
const TEXT_SIZES = [10, 12, 14, 18, 24, 32];

function el<K extends keyof HTMLElementTagNameMap>(tag: K, props: Partial<HTMLElementTagNameMap[K]> = {}, ...children: (Node | string)[]) {
  const node: HTMLElementTagNameMap[K] = document.createElement(tag);
  Object.assign(node, props);
  node.append(...children);
  return node;
}

function button(label: string, props: Partial<HTMLButtonElement> = {}) {
  return el("button", { type: "button", textContent: label, ...props });
}

/**
 * The one-page editor: tools Text, Image, Highlight, Draw, Sign (draw, type or pick) and Form
 * fields. Every change is a `PdfCommand` for `apply`; the page reloads from Rust's new rev.
 */
export function setupEditor(
  root: HTMLElement,
  deps: EditorDeps,
  actions: {
    apply(cmd: PdfCommand): void;
    askFields(): void;
    back(): void;
    error(message: string): void;
    status(message: string): void;
  },
) {
  let info: DocInfo | null = null;
  let page = 0;
  let tool: Tool = "text";
  let color = COLORS[0][0];
  let textSize = 14;
  let pending: Placeable | null = null;

  const back = button(t("pdf-all-pages"), { className: "btn-quiet back" });
  // The ‹ › glyphs sit in an ltr span: bidi would mirror them, and flip-rtl turns them once.
  const glyph = (c: string) => el("span", { className: "flip-rtl", dir: "ltr", textContent: c });
  const prev = el("button", { type: "button", className: "btn-quiet nav prev", title: t("pdf-prev") }, glyph("‹"));
  prev.setAttribute("aria-label", t("pdf-prev"));
  const next = el("button", { type: "button", className: "btn-quiet nav next", title: t("pdf-next") }, glyph("›"));
  next.setAttribute("aria-label", t("pdf-next"));
  const pageLabel = el("span", { className: "page-label" });
  const toolBar = el("div", { className: "tools", role: "toolbar" });
  toolBar.setAttribute("aria-label", t("pdf-tools-label"));
  const toolButtons = new Map<Tool, HTMLButtonElement>();
  for (const name of TOOLS) {
    const b = button(t(`pdf-tool-${name}`), { className: "tool" });
    b.dataset.tool = name;
    b.setAttribute("aria-pressed", "false");
    b.addEventListener("click", () => setTool(name));
    toolButtons.set(name, b);
    toolBar.append(b);
  }
  const bar = el("div", { className: "editor-bar" }, back, el("div", { className: "pager" }, prev, pageLabel, next), toolBar);

  // Tool options: colour, text size, and the signature maker.
  const options = el("div", { className: "tool-options" });
  const colorGroup = el("div", { className: "colors", role: "radiogroup" });
  colorGroup.setAttribute("aria-label", t("pdf-colour"));
  for (const [value, labelId] of COLORS) {
    const b = button("", { className: "swatch", title: t(labelId) });
    b.setAttribute("role", "radio");
    b.setAttribute("aria-label", t(labelId));
    b.style.setProperty("--swatch", value);
    b.addEventListener("click", () => {
      color = value;
      paintOptions();
    });
    b.dataset.color = value;
    colorGroup.append(b);
  }
  const sizeSelect = el("select", { className: "field size" });
  sizeSelect.setAttribute("aria-label", t("pdf-text-size"));
  for (const s of TEXT_SIZES) sizeSelect.append(el("option", { value: String(s), textContent: t("pdf-size-pt", { size: s }) }));
  sizeSelect.value = String(textSize);
  sizeSelect.addEventListener("change", () => (textSize = Number(sizeSelect.value)));
  const hint = el("p", { className: "hint" });

  const imageInput = el("input", { type: "file", accept: "image/png,image/jpeg,image/webp", hidden: true });
  const pickImage = button(t("pdf-choose-picture"), { className: "btn-quiet pick-image" });
  pickImage.addEventListener("click", () => imageInput.click());
  imageInput.addEventListener("change", () => {
    const file = imageInput.files?.[0];
    imageInput.value = "";
    if (file) void uploadPicture(file, "image");
  });

  const sign = setupSignature(deps, (blob, aspect) => void uploadPicture(blob, "sign", aspect));
  options.append(colorGroup, sizeSelect, pickImage, imageInput, sign.root, hint);

  // The page itself, with an overlay for strokes and rectangles while drawing.
  const img = el("img", { alt: "", className: "page-image" });
  const overlay = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  overlay.classList.add("overlay");
  // The page and its overlay are never mirrored: placed text and signatures keep their spot.
  const view = el("div", { className: "page-view", dir: "ltr" }, img, overlay);
  const stage = el("div", { className: "page-stage" }, view);
  const fields = el("aside", { className: "fields-panel", hidden: true });
  fields.setAttribute("aria-label", t("pdf-tool-fields"));
  const body = el("div", { className: "editor-body" }, stage, fields);
  root.append(bar, options, body);

  back.addEventListener("click", () => actions.back());
  prev.addEventListener("click", () => show(page - 1));
  next.addEventListener("click", () => show(page + 1));

  const size = () => info!.pages[page];
  const box = (): Box => view.getBoundingClientRect();
  const toPdf = (e: MouseEvent) => cssToPdf(e.clientX, e.clientY, box(), size());

  function viewWidth(): number {
    const [w, h] = size();
    const room = stage.clientWidth ? stage.clientWidth - 48 : 800;
    const tall = stage.clientHeight ? ((stage.clientHeight - 48) * w) / h : Infinity;
    return Math.max(240, Math.min(960, room, Math.max(480, tall)));
  }

  function show(n: number) {
    if (!info) return;
    page = Math.max(0, Math.min(info.pages.length - 1, n));
    const [w, h] = size();
    const width = Math.round(viewWidth());
    view.style.width = `${width}px`;
    view.style.aspectRatio = `${w} / ${h}`;
    img.setAttribute("src", renderUrl(info, page, width));
    overlay.setAttribute("viewBox", `0 0 ${w} ${h}`);
    overlay.replaceChildren();
    pageLabel.textContent = t("pdf-page-of", { page: page + 1, count: info.pages.length });
    prev.disabled = page === 0;
    next.disabled = page === info.pages.length - 1;
  }

  function setTool(name: Tool) {
    tool = name;
    pending = null;
    for (const [name, b] of toolButtons) {
      b.classList.toggle("selected", name === tool);
      b.setAttribute("aria-pressed", String(name === tool));
    }
    fields.hidden = tool !== "fields";
    if (tool === "fields") actions.askFields();
    paintOptions();
  }

  function paintOptions() {
    colorGroup.hidden = !["text", "draw"].includes(tool);
    sizeSelect.hidden = tool !== "text";
    pickImage.hidden = tool !== "image";
    sign.root.hidden = tool !== "sign" || pending !== null;
    for (const b of colorGroup.querySelectorAll<HTMLButtonElement>(".swatch")) {
      b.setAttribute("aria-checked", String(b.dataset.color === color));
    }
    view.dataset.tool = pending ? "place" : tool;
    hint.textContent = t(pending ? (pending.kind === "sign" ? "pdf-hint-place-sign" : "pdf-hint-place-picture") : HINTS[tool]);
  }

  async function uploadPicture(blob: Blob, kind: "image" | "sign", knownAspect?: number) {
    if (!info) return;
    try {
      const aspect = knownAspect ?? (await deps.aspectOf(blob));
      const { id } = await deps.upload(`/api/upload?doc=${info.id}&kind=${kind === "sign" ? "signature" : "image"}`, blob);
      pending = { upload: id, aspect: aspect > 0 ? aspect : 1, kind };
      paintOptions();
    } catch {
      actions.error(t("pdf-bad-picture"));
    }
  }

  // Placing pictures and starting text: a click on the page.
  view.addEventListener("click", (e) => {
    if (!info) return;
    const at = toPdf(e);
    if (pending) {
      const [W, H] = size();
      const w = Math.min(pending.kind === "sign" ? SIGN_WIDTH : IMAGE_WIDTH, W);
      const h = Math.min(w / pending.aspect, H);
      const x = round2(Math.min(Math.max(at.x - w / 2, 0), W - w));
      const y = round2(Math.min(Math.max(at.y - h / 2, 0), H - h));
      const { upload, kind } = pending;
      pending = null;
      actions.apply(kind === "sign" ? { type: "sign", page, x, y, w, h, upload } : { type: "addImage", page, x, y, w, h, upload });
      paintOptions();
    } else if (tool === "text" && !(e.target as HTMLElement).closest(".text-input")) {
      startText(e, at);
    }
  });

  function startText(e: MouseEvent, at: { x: number; y: number }) {
    view.querySelector(".text-input")?.remove();
    const b = box();
    const scale = b.width / size()[0];
    const input = el("input", { className: "text-input", type: "text" });
    input.setAttribute("aria-label", t("pdf-text-to-add"));
    input.style.left = `${e.clientX - b.left}px`;
    input.style.top = `${e.clientY - b.top}px`;
    input.style.fontSize = `${textSize * scale}px`;
    input.style.color = color;
    const size0 = textSize;
    const color0 = color;
    let done = false;
    const commit = () => {
      if (done) return;
      done = true;
      const text = input.value.trim();
      input.remove();
      // The click marks the top of the text; its baseline sits about 0.8 em lower.
      if (text) actions.apply({ type: "addText", page, x: at.x, y: round2(Math.max(0, at.y - size0 * 0.8)), text, sizePt: size0, color: color0 });
    };
    input.addEventListener("keydown", (k) => {
      if (k.key === "Enter") commit();
      if (k.key === "Escape") {
        done = true;
        input.remove();
      }
    });
    input.addEventListener("blur", commit);
    view.append(input);
    input.focus();
  }

  // Highlight and draw: drags on the page, previewed in the overlay.
  let drag: { points: [number, number][]; shape: SVGElement } | null = null;
  view.addEventListener("pointerdown", (e) => {
    if (!info || pending || (tool !== "highlight" && tool !== "draw") || e.button !== 0) return;
    e.preventDefault();
    view.setPointerCapture?.(e.pointerId);
    const { x, y } = toPdf(e);
    const shape = document.createElementNS("http://www.w3.org/2000/svg", tool === "draw" ? "polyline" : "rect");
    shape.setAttribute("class", tool === "draw" ? "ink-preview" : "highlight-preview");
    if (tool === "draw") shape.setAttribute("stroke", color);
    overlay.append(shape);
    drag = { points: [[x, y]], shape };
    paintDrag();
  });
  view.addEventListener("pointermove", (e) => {
    if (!drag) return;
    const { x, y } = toPdf(e);
    if (tool === "draw") drag.points.push([x, y]);
    else drag.points[1] = [x, y];
    paintDrag();
  });
  const endDrag = () => {
    if (!drag) return;
    const { points, shape } = drag;
    drag = null;
    if (tool === "draw") {
      actions.apply({ type: "ink", page, strokes: [points], widthPt: 2, color });
    } else if (points.length === 2) {
      const [[x1, y1], [x2, y2]] = points;
      const rect: [number, number, number, number] = [Math.min(x1, x2), Math.min(y1, y2), Math.abs(x2 - x1), Math.abs(y2 - y1)].map(round2) as [number, number, number, number];
      if (rect[2] >= 3 && rect[3] >= 3) actions.apply({ type: "highlight", page, rects: [rect] });
      else shape.remove();
    } else {
      shape.remove();
    }
  };
  view.addEventListener("pointerup", endDrag);
  view.addEventListener("pointercancel", () => {
    drag?.shape.remove();
    drag = null;
  });

  function paintDrag() {
    if (!drag || !info) return;
    const h = size()[1];
    if (drag.shape.tagName === "polyline") {
      drag.shape.setAttribute("points", drag.points.map(([x, y]) => `${x},${h - y}`).join(" "));
    } else if (drag.points.length === 2) {
      const [[x1, y1], [x2, y2]] = drag.points;
      drag.shape.setAttribute("x", String(Math.min(x1, x2)));
      drag.shape.setAttribute("y", String(h - Math.max(y1, y2)));
      drag.shape.setAttribute("width", String(Math.abs(x2 - x1)));
      drag.shape.setAttribute("height", String(Math.abs(y2 - y1)));
    }
  }

  function showFields(list: FormField[]) {
    fields.replaceChildren(el("h2", { textContent: t("pdf-tool-fields") }));
    if (!list.length) {
      fields.append(el("p", { className: "empty", textContent: t("pdf-no-fields") }));
      return;
    }
    // The fields' names and choices are the PDF's own words.
    const form = el("div", { className: "field-list" });
    markData(form, "auto");
    for (const f of list) {
      const id = `field-${f.name.replace(/[^\w-]/g, "_")}`;
      const label = el("label", { htmlFor: id, textContent: f.name });
      let input: HTMLInputElement | HTMLSelectElement;
      if (f.kind === "checkbox") {
        const box = el("input", { type: "checkbox", id, checked: f.value === "on" });
        box.addEventListener("change", () => actions.apply({ type: "fillField", name: f.name, value: box.checked ? "on" : "off" }));
        input = box;
        form.append(el("div", { className: "field-row checkbox" }, box, label));
        continue;
      }
      if (f.kind === "choice") {
        const select = el("select", { id, className: "field" });
        for (const o of f.options) select.append(el("option", { value: o, textContent: o }));
        select.value = f.value;
        select.addEventListener("change", () => actions.apply({ type: "fillField", name: f.name, value: select.value }));
        input = select;
      } else {
        const text = el("input", { id, className: "field", type: "text", value: f.value });
        text.addEventListener("change", () => actions.apply({ type: "fillField", name: f.name, value: text.value }));
        input = text;
      }
      form.append(el("div", { className: "field-row" }, label, input));
    }
    fields.append(form);
  }

  setTool("text");

  return {
    open(doc: DocInfo, n: number) {
      info = doc;
      setTool(tool === "fields" ? "text" : tool);
      show(n);
    },
    changed(doc: DocInfo) {
      info = doc;
      show(page);
    },
    fields: showFields,
    get page() {
      return page;
    },
  };
}

/** The signature maker: draw with the mouse or a pen, type a name, or pick a picture. */
function setupSignature(deps: EditorDeps, use: (blob: Blob, aspect: number) => void) {
  const root = el("div", { className: "signature" });
  const tabs = el("div", { className: "sign-tabs", role: "tablist" });
  const panes = new Map<string, HTMLElement>();
  const modes: [string, string][] = [
    ["draw", "pdf-sign-draw"],
    ["type", "pdf-sign-type"],
    ["pick", "pdf-sign-pick"],
  ];
  for (const [mode, label] of modes) {
    const b = button(t(label), { className: "sign-tab" });
    b.dataset.sign = mode;
    b.setAttribute("role", "tab");
    b.addEventListener("click", () => choose(mode));
    tabs.append(b);
  }

  // Draw: a pad that keeps the strokes as drawn.
  const pad = el("canvas", { className: "sign-pad", width: 480, height: 160 });
  pad.setAttribute("aria-label", t("pdf-sign-pad"));
  const clear = button(t("pdf-sign-clear"), { className: "btn-quiet" });
  let inked = false;
  let last: [number, number] | null = null;
  const ctx = () => pad.getContext("2d");
  const padPoint = (e: PointerEvent): [number, number] => {
    const r = pad.getBoundingClientRect();
    return [((e.clientX - r.left) * pad.width) / (r.width || pad.width), ((e.clientY - r.top) * pad.height) / (r.height || pad.height)];
  };
  pad.addEventListener("pointerdown", (e) => {
    pad.setPointerCapture?.(e.pointerId);
    last = padPoint(e);
  });
  pad.addEventListener("pointermove", (e) => {
    const c = ctx();
    if (!last || !c) return;
    const p = padPoint(e);
    c.strokeStyle = "#0B1220";
    c.lineWidth = 3;
    c.lineCap = "round";
    c.lineJoin = "round";
    c.beginPath();
    c.moveTo(...last);
    c.lineTo(...p);
    c.stroke();
    last = p;
    inked = true;
  });
  pad.addEventListener("pointerup", () => (last = null));
  clear.addEventListener("click", () => {
    ctx()?.clearRect(0, 0, pad.width, pad.height);
    inked = false;
  });
  panes.set("draw", el("div", { className: "sign-pane" }, pad, el("div", { className: "sign-actions" }, clear)));

  // Type: the name in Segoe Script, drawn into a picture.
  const typed = el("input", { className: "field sign-text", type: "text", placeholder: t("pdf-sign-placeholder") });
  typed.setAttribute("aria-label", t("pdf-sign-name"));
  const preview = el("p", { className: "sign-preview" });
  markData(preview, "auto");
  typed.addEventListener("input", () => (preview.textContent = typed.value));
  panes.set("type", el("div", { className: "sign-pane" }, typed, preview));

  // Pick: a picture of a signature already on the computer.
  const file = el("input", { type: "file", accept: "image/png,image/jpeg,image/webp", hidden: true });
  const pick = button(t("pdf-choose-picture"), { className: "btn-quiet" });
  pick.addEventListener("click", () => file.click());
  file.addEventListener("change", async () => {
    const f = file.files?.[0];
    file.value = "";
    if (f) use(f, await deps.aspectOf(f));
  });
  panes.set("pick", el("div", { className: "sign-pane" }, pick, file));

  // One "Use signature" for the drawn or typed signature (a picked one is used at once).
  let mode = "draw";
  const useIt = button(t("pdf-sign-use"), { className: "btn-primary sign-use" });
  useIt.addEventListener("click", async () => {
    if (mode === "draw") {
      if (inked) pad.toBlob((blob) => blob && use(blob, pad.width / pad.height), "image/png");
    } else if (mode === "type") {
      const text = typed.value.trim();
      if (!text) return;
      const { blob, aspect } = await deps.typedSignature(text);
      use(blob, aspect);
    }
  });
  root.append(tabs, ...panes.values(), useIt);

  function choose(next: string) {
    mode = next;
    for (const b of tabs.querySelectorAll<HTMLButtonElement>(".sign-tab")) b.setAttribute("aria-selected", String(b.dataset.sign === mode));
    for (const [m, pane] of panes) pane.hidden = m !== mode;
    useIt.hidden = mode === "pick";
  }
  choose("draw");
  return { root };
}

/** A typed signature as a PNG, in Segoe Script (installed with Windows). */
export async function typedSignaturePng(text: string): Promise<{ blob: Blob; aspect: number }> {
  const font = '64px "Segoe Script", "Segoe Print", cursive';
  await document.fonts?.load(font).catch(() => undefined);
  const measure = document.createElement("canvas").getContext("2d")!;
  measure.font = font;
  const width = Math.ceil(measure.measureText(text).width) + 32;
  const canvas = Object.assign(document.createElement("canvas"), { width, height: 120 });
  const c = canvas.getContext("2d")!;
  c.font = font;
  c.fillStyle = "#0B1220";
  c.textBaseline = "middle";
  c.fillText(text, 16, 64);
  const blob = await new Promise<Blob>((resolve, reject) => canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("no picture"))), "image/png"));
  return { blob, aspect: width / 120 };
}

/** Width ÷ height of a picture file. */
export async function pictureAspect(blob: Blob): Promise<number> {
  const bitmap = await createImageBitmap(blob);
  const aspect = bitmap.width / bitmap.height;
  bitmap.close();
  return aspect;
}
