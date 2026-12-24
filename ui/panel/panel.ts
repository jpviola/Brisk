import type { PanelTool, RustMessage, UiMessage } from "../shared/protocol";
import { setupNotes } from "./notes";
import { setupReminders } from "./reminders";
import { setLang, t } from "../shared/l10n";

const TITLES: Record<PanelTool, string> = { notes: "panel-notes", reminders: "panel-reminders" };

/** The host shown under the page title; internal pages (brisk://) show none. */
function siteOf(url: string | null): string {
  if (!url) return "";
  try {
    const u = new URL(url);
    return u.protocol === "http:" || u.protocol === "https:" ? u.hostname : "";
  } catch {
    return "";
  }
}

/** The side panel: a header for the active page, then the open tool (notes or reminders). */
export function setupPanel(root: HTMLElement, send: (m: UiMessage) => void) {
  root.className = "panel";
  const header = document.createElement("header");
  const h1 = document.createElement("h1");
  const pageTitle = document.createElement("p");
  pageTitle.className = "page-title";
  pageTitle.setAttribute("data-l10n-data", "");
  const pageSite = document.createElement("p");
  pageSite.className = "page-site";
  pageSite.setAttribute("data-l10n-data", "");
  header.append(h1, pageTitle, pageSite);

  const section = (tool: PanelTool) => {
    const s = document.createElement("section");
    s.dataset.tool = tool;
    s.setAttribute("aria-label", t(TITLES[tool]));
    s.hidden = true;
    return s;
  };
  const tools: Record<PanelTool, HTMLElement> = { notes: section("notes"), reminders: section("reminders") };
  root.replaceChildren(header, tools.notes, tools.reminders);
  const notes = setupNotes(tools.notes, send);
  const reminders = setupReminders(tools.reminders, send);

  const receive = (msg: RustMessage) => {
    notes.receive(msg);
    reminders.receive(msg);
    switch (msg.type) {
      case "panelState":
        for (const [tool, el] of Object.entries(tools) as [PanelTool, HTMLElement][]) el.hidden = tool !== msg.open;
        h1.textContent = msg.open ? t(TITLES[msg.open]) : "";
        break;
      case "activePage":
        pageTitle.textContent = msg.title || msg.url || "";
        pageSite.textContent = siteOf(msg.url);
        break;
    }
  };

  send({ type: "panelReady" });
  return { receive, tools, flush: notes.flush };
}

/**
 * The side panel as the page runs it: on a language switch it saves the note being typed,
 * then builds itself again in the new language and asks Rust for its state (panelReady,
 * remindersReady). The panel is never reloaded, so this is how it follows the ⋯ menu.
 */
export function mountPanel(root: HTMLElement, send: (m: UiMessage) => void) {
  let panel = setupPanel(root, send);
  return {
    receive(msg: RustMessage) {
      if (msg.type === "language") {
        panel.flush();
        setLang(msg.lang);
        panel = setupPanel(root, send);
        return;
      }
      panel.receive(msg);
    },
  };
}
