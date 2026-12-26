import { createPinPad, pinRejectedText } from "../shared/pinpad";
import type { RustMessage, UiMessage } from "../shared/protocol";
import { label, labelAttr } from "../shared/l10n";

/** The site a page belongs to, as the ads-allowed list stores it: lowercase, no leading www. */
export function siteOf(url: string): string {
  try {
    return new URL(url).hostname.toLowerCase().replace(/^www\./, "");
  } catch {
    return "";
  }
}

/** The "Allow ads on <site>?" popover under the ⋯ menu: a parent's PIN allows ads there. */
export function setupAdsPin(root: HTMLElement, send: (m: UiMessage) => void, onResize: () => void) {
  root.hidden = true;
  root.setAttribute("role", "dialog");
  let site = "";

  const status = document.createElement("p");
  status.className = "error";
  status.setAttribute("role", "status");

  const setOpen = (open: boolean) => {
    if (root.hidden === !open) return;
    root.hidden = !open;
    onResize();
  };

  function fill() {
    const heading = document.createElement("h2");
    heading.className = "ads-heading";
    label(heading, "adspin-heading", { site });
    const line = document.createElement("p");
    line.className = "ads-line";
    label(line, "adspin-line");
    status.textContent = "";
    const pinpad = createPinPad((pin) => send({ type: "allowAdsWithPin", pin, domain: site }), "adspin-pin-label");
    labelAttr(root, "aria-label", "adspin-heading", { site });
    root.replaceChildren(heading, line, pinpad, status);
  }

  root.addEventListener("keydown", (e) => {
    if (e.key === "Escape") setOpen(false);
  });
  document.addEventListener("mousedown", (e) => {
    if (!root.hidden && !root.contains(e.target as Node)) setOpen(false);
  });

  return {
    show(nextSite: string) {
      site = nextSite;
      fill();
      root.hidden = false;
      onResize();
      root.querySelector<HTMLInputElement>("input.pin")?.focus();
    },
    /** Handles the answer to a PIN sent from here; false for anything else. */
    receive(msg: RustMessage): boolean {
      if (root.hidden) return false;
      if (msg.type === "pinRejected") {
        status.textContent = pinRejectedText(msg.retryAtMs);
        onResize();
        return true;
      }
      if (msg.type === "adsAllowed") {
        setOpen(false);
        return true;
      }
      return false;
    },
    height(): number {
      return root.hidden ? 0 : root.offsetHeight;
    },
    close() {
      setOpen(false);
    },
  };
}
