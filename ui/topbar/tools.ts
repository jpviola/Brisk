import type { PanelTool, Tool, UiMessage } from "../shared/protocol";

/** 24×24 line icons, drawn in the button's text colour. */
const ICONS: Record<PanelTool | Tool, string[]> = {
  notes: ["M6 3h9l4 4v14H6z", "M14 3v5h5", "M9 12h7", "M9 16h5"],
  reminders: ["M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15z", "M10 20.5a2 2 0 0 0 4 0"],
  draw: ["M4 20l1-4L16 5l3 3L8 19z", "M14 7l3 3"],
  pdf: ["M6 3h9l4 4v14H6z", "M14 3v5h5", "M9 13h2.5a1.5 1.5 0 0 1 0 3H9v-3zm0 3v2"],
};

const SVG_NS = "http://www.w3.org/2000/svg";

function icon(name: PanelTool | Tool): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.8");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");
  for (const d of ICONS[name]) {
    const path = document.createElementNS(SVG_NS, "path");
    path.setAttribute("d", d);
    svg.append(path);
  }
  return svg;
}

/** The top bar's tool buttons: Notes and Reminders toggle the side panel; Draw and PDF open tabs.
 * Edit PDF shows while the active tab shows a PDF. */
export function setupTools(root: HTMLElement, send: (m: UiMessage) => void) {
  const editPdfButton = document.createElement("button");
  editPdfButton.type = "button";
  editPdfButton.className = "edit-pdf";
  editPdfButton.textContent = "Edit PDF";
  editPdfButton.title = "Open this PDF in the PDF tools";
  editPdfButton.hidden = true;
  editPdfButton.addEventListener("click", () => send({ type: "editPdf" }));
  root.append(editPdfButton);

  const button = (label: string, name: PanelTool | Tool, msg: UiMessage) => {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "icon tool";
    b.title = label;
    b.setAttribute("aria-label", label);
    b.append(icon(name));
    b.addEventListener("click", () => send(msg));
    root.append(b);
    return b;
  };
  const panelButtons: Record<PanelTool, HTMLButtonElement> = {
    notes: button("Notes", "notes", { type: "togglePanel", tool: "notes" }),
    reminders: button("Reminders", "reminders", { type: "togglePanel", tool: "reminders" }),
  };
  const badge = document.createElement("span");
  badge.className = "badge";
  badge.setAttribute("aria-hidden", "true");
  badge.hidden = true;
  panelButtons.reminders.append(badge);
  button("Draw", "draw", { type: "openTool", tool: "draw" });
  button("PDF", "pdf", { type: "openTool", tool: "pdf" });

  const panelState = (open: PanelTool | null) => {
    for (const [tool, b] of Object.entries(panelButtons) as [PanelTool, HTMLButtonElement][]) {
      b.classList.toggle("selected", tool === open);
      b.setAttribute("aria-pressed", String(tool === open));
    }
  };
  /** The count of missed or due reminders on the Reminders button; 0 hides it. */
  const reminderBadge = (count: number) => {
    badge.hidden = count <= 0;
    badge.textContent = count > 99 ? "99+" : String(count);
    panelButtons.reminders.setAttribute("aria-label", count > 0 ? `Reminders, ${count} missed or due` : "Reminders");
  };
  const editPdf = (show: boolean) => {
    editPdfButton.hidden = !show;
  };
  panelState(null);
  return { panelState, reminderBadge, editPdf };
}
