import type { RustMessage, UiMessage } from "../shared/protocol";
import { t } from "../shared/l10n";

/**
 * The update bar under the toolbar: a new version is ready, the download's progress,
 * the administrator prompt, or a failure. `onResize` runs whenever it shows or hides,
 * so the top bar can grow to fit it.
 */
export function setupUpdateBar(root: HTMLElement, send: (m: UiMessage) => void, onResize: () => void) {
  const show = (text: string, notes: string, actions: [string, () => void][]) => {
    root.replaceChildren();
    const line = document.createElement("span");
    line.className = "update-text";
    line.textContent = text;
    root.append(line);
    if (notes) {
      const n = document.createElement("span");
      n.className = "update-notes";
      n.setAttribute("data-l10n-data", ""); // the release's own notes
      n.textContent = notes;
      root.append(n);
    }
    for (const [label, act] of actions) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "update-action";
      b.textContent = label;
      b.addEventListener("click", act);
      root.append(b);
    }
    root.hidden = false;
    onResize();
  };
  const hide = () => {
    root.hidden = true;
    root.replaceChildren();
    onResize();
  };
  const sendAndHide = (m: UiMessage) => () => {
    send(m);
    hide();
  };

  /** What the bar shows now, so a language switch can draw it again. */
  let shown: RustMessage | null = null;
  const receive = (msg: RustMessage): boolean => {
    switch (msg.type) {
      case "updateAvailable":
        show(t("update-ready", { version: msg.version }), msg.notes, [
          msg.portable ? [t("update-download"), sendAndHide({ type: "updateDownload" })] : [t("update-now"), () => send({ type: "updateNow" })],
          [t("update-later"), sendAndHide({ type: "updateLater" })],
        ]);
        break;
      case "updateProgress":
        show(t("update-progress", { percent: msg.percent }), "", []);
        break;
      case "updateInstalling":
        show(t("update-installing"), "", []);
        break;
      case "updateFailed":
        show(t("update-failed"), "", [[t("update-close"), hide]]);
        break;
      default:
        return false;
    }
    shown = msg;
    return true;
  };

  return {
    receive,
    /** Draws what is showing again in the current language. */
    relabel() {
      if (shown && !root.hidden) receive(shown);
    },
    height(): number {
      return root.hidden ? 0 : root.offsetHeight;
    },
  };
}
