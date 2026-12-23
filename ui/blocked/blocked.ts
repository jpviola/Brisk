import type { AllowFor, RustMessage, UiMessage } from "../shared/protocol";
import { blockedDomain } from "./domain";
import { createPinPad, pinRejectedText } from "../shared/pinpad";
import { speedB } from "../shared/logo";

const HEADINGS: Record<string, string> = {
  social: "Social media is turned off on this computer",
  porn: "This site shows pornography",
  drugs: "This site sells drugs",
  weapons: "This site sells weapons or explains making them",
  terrorism: "This site promotes terrorism",
  hate: "This site promotes hate",
  dating: "Dating sites are turned off on this computer",
  strangers: "Chat with strangers is turned off on this computer",
  cults: "Sites of cults and fanatical groups are turned off on this computer",
  esoteric: "Esoteric and new age sites are turned off on this computer",
  pseudoscience: "Pseudo-science and paranormal sites are turned off on this computer",
};

/** The heading for each block reason (`?reason=` from Rust: a kind id, social, parent or address). */
export function headingFor(reason: string | null): string {
  return (reason !== null && Object.hasOwn(HEADINGS, reason) ? HEADINGS[reason] : undefined) ?? "This page isn't available in Brisk";
}

export interface BlockedPage {
  receive(msg: RustMessage): void;
}

/** The block screen: why, which site, and "Ask a parent" (PIN, for an hour or always). */
export function setupBlocked(root: HTMLElement, send: (m: UiMessage) => void, search: string): BlockedPage {
  const domain = blockedDomain(search);
  const reason = new URLSearchParams(search).get("reason");
  root.innerHTML = `
    <main class="blocked">
      <h1></h1>
      <p class="domain"></p>
      <div class="ask-area">
        <button type="button" class="ask btn-primary">Ask a parent</button>
      </div>
    </main>`;
  const main = root.querySelector<HTMLElement>(".blocked")!;
  main.prepend(speedB(48));
  main.querySelector("h1")!.textContent = headingFor(reason);
  main.querySelector(".domain")!.textContent = domain;
  const area = main.querySelector<HTMLElement>(".ask-area")!;

  function askForm() {
    area.innerHTML = `
      <p class="lead">A parent can let this site through with their PIN.</p>
      <fieldset class="duration">
        <legend>Allow it</legend>
        <label><input type="radio" name="duration" value="hour" checked /> For 1 hour</label>
        <label><input type="radio" name="duration" value="always" /> Always</label>
      </fieldset>
      <p class="error" role="alert"></p>
      <div class="pad"></div>`;
    area.querySelector(".pad")!.append(
      createPinPad((pin) => {
        const checked = area.querySelector<HTMLInputElement>('input[name="duration"]:checked');
        const duration = (checked?.value ?? "hour") as AllowFor;
        send({ type: "allowDomain", pin, domain, duration });
      }, "Parent PIN"),
    );
    area.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  area.querySelector(".ask")!.addEventListener("click", askForm);
  if (!domain) area.replaceChildren();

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
