import type { AllowFor, RustMessage, UiMessage } from "../shared/protocol";
import { blockedDomain } from "./domain";
import { createPinPad, pinRejectedText } from "../shared/pinpad";
import { speedB } from "../shared/logo";
import { applyL10n, t } from "../shared/l10n";
import { pageFlags } from "../shared/page-flags";

/** Block reasons with a heading of their own (`blocked-heading-<reason>`). */
const REASONS = new Set(["social", "porn", "drugs", "weapons", "terrorism", "hate", "dating", "strangers", "cults", "esoteric", "pseudoscience"]);

/** The heading for each block reason (`?reason=` from Rust: a kind id, social, parent or address). */
export function headingFor(reason: string | null): string {
  return t(reason !== null && REASONS.has(reason) ? `blocked-heading-${reason}` : "blocked-heading-default");
}

export interface BlockedPage {
  receive(msg: RustMessage): void;
}

/**
 * The block screen: why, which site, and "Ask a parent" (PIN, for an hour or always). In a
 * school room it is "Ask a teacher" (school PIN, until midnight); in a room whose settings
 * can't be read, nobody can let a site through, so it says so instead.
 */
export function setupBlocked(root: HTMLElement, send: (m: UiMessage) => void, search: string): BlockedPage {
  const domain = blockedDomain(search);
  const reason = new URLSearchParams(search).get("reason");
  const { room } = pageFlags();
  const inRoom = room !== "home";
  root.innerHTML = `
    <main class="blocked">
      <h1></h1>
      <p class="domain" data-l10n-data dir="ltr"></p>
      <div class="ask-area">
        <button type="button" class="ask btn-primary" data-l10n="${inRoom ? "blocked-ask-teacher" : "blocked-ask"}"></button>
      </div>
    </main>`;
  applyL10n(root);
  const main = root.querySelector<HTMLElement>(".blocked")!;
  main.prepend(speedB(48));
  main.querySelector("h1")!.textContent = headingFor(reason);
  main.querySelector(".domain")!.textContent = domain;
  const area = main.querySelector<HTMLElement>(".ask-area")!;

  function askForm() {
    if (inRoom) return roomAskForm();
    area.innerHTML = `
      <p class="lead" data-l10n="blocked-lead"></p>
      <fieldset class="duration">
        <legend data-l10n="blocked-allow-it"></legend>
        <label><input type="radio" name="duration" value="hour" checked /> <span data-l10n="blocked-for-hour"></span></label>
        <label><input type="radio" name="duration" value="always" /> <span data-l10n="blocked-always"></span></label>
      </fieldset>
      <p class="error" role="alert"></p>
      <div class="pad"></div>`;
    applyL10n(area);
    area.querySelector(".pad")!.append(
      createPinPad((pin) => {
        const checked = area.querySelector<HTMLInputElement>('input[name="duration"]:checked');
        const duration = (checked?.value ?? "hour") as AllowFor;
        send({ type: "allowDomain", pin, domain, duration });
      }, "blocked-pin-label"),
    );
    area.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  /** A teacher's allow: no duration choice, always until midnight. */
  function roomAskForm() {
    area.innerHTML = `
      <p class="lead" data-l10n="blocked-lead-teacher"></p>
      <p class="error" role="alert"></p>
      <div class="pad"></div>`;
    applyL10n(area);
    area.querySelector(".pad")!.append(
      createPinPad((pin) => send({ type: "allowDomain", pin, domain, duration: "today" }), "pin-label-school", "blocked-allow-today"),
    );
    area.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  area.querySelector(".ask")!.addEventListener("click", askForm);
  if (!domain) area.replaceChildren();
  else if (room === "unreadable") {
    const note = document.createElement("p");
    note.className = "room-note lead";
    note.textContent = t("family-school-unreadable");
    area.replaceChildren(note);
  }

  return {
    receive(msg) {
      if (msg.type === "pinRejected") {
        if (!area.querySelector("input.pin")) askForm();
        area.querySelector(".error")!.textContent = pinRejectedText(msg.retryAtMs);
      } else if (msg.type === "domainAllowed") {
        // Rust reloads the page that was blocked.
        area.replaceChildren();
      }
    },
  };
}
