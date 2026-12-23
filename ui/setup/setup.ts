import type { AgeGroup, RustMessage, UiMessage } from "../shared/protocol";
import { createPinPad } from "../shared/pinpad";
import { lockup } from "../shared/logo";

const AGES: { age: AgeGroup; title: string; text: string }[] = [
  { age: "child", title: "A child under 13", text: "A child under 13: blocks harmful sites, social media, chat with strangers, dating, cults, esoteric and pseudo-science sites." },
  { age: "teen", title: "A teenager", text: "A teenager: blocks harmful sites, chat with strangers, dating, cults, esoteric and pseudo-science sites." },
  { age: "adult", title: "Adults", text: "Adults: blocks harmful sites: pornography, drug and weapons sales, terrorism and hate." },
];

/** A right arrow that slides 3px when its card is hovered. */
function arrow(): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("class", "arrow");
  svg.setAttribute("viewBox", "0 0 20 20");
  svg.setAttribute("width", "20");
  svg.setAttribute("height", "20");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(ns, "path");
  path.setAttribute("d", "M4 10h11M11 5l5 5-5 5");
  path.setAttribute("fill", "none");
  path.setAttribute("stroke", "currentColor");
  path.setAttribute("stroke-width", "1.8");
  path.setAttribute("stroke-linecap", "round");
  path.setAttribute("stroke-linejoin", "round");
  svg.append(path);
  return svg;
}

export interface SetupPage {
  receive(msg: RustMessage): void;
}

/** First run: who uses this computer, then a parent PIN entered twice. */
export function setupSetup(root: HTMLElement, send: (m: UiMessage) => void, portable = false): SetupPage {
  root.innerHTML = `
    <main class="setup">
      <div class="brand"></div>
      <section class="step"></section>
    </main>`;
  root.querySelector(".brand")!.append(lockup(40));
  if (portable) {
    const note = document.createElement("p");
    note.className = "portable-note";
    note.textContent = "Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety.";
    root.querySelector(".step")!.before(note);
  }
  const step = root.querySelector<HTMLElement>(".step")!;
  let age: AgeGroup | null = null;

  function ageStep() {
    step.innerHTML = `
      <h1>Who uses this computer?</h1>
      <p class="lead">Brisk sets its filter for them. A parent can change this later in Family settings.</p>
      <div class="ages"></div>`;
    const ages = step.querySelector(".ages")!;
    for (const a of AGES) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "age lift";
      b.dataset.age = a.age;
      // The spec's sentence, with its opening words in bold.
      const title = document.createElement("strong");
      title.textContent = a.title;
      const text = document.createElement("span");
      text.append(title, a.text.slice(a.title.length));
      b.append(text, arrow());
      b.addEventListener("click", () => {
        age = a.age;
        pinStep(null);
      });
      ages.append(b);
    }
  }

  function pinStep(error: string | null, first?: string) {
    step.innerHTML = `
      <h1></h1>
      <p class="lead"></p>
      <p class="error" role="alert"></p>
      <div class="pad"></div>
      <button type="button" class="btn-quiet change">Change who uses this computer</button>`;
    step.querySelector("h1")!.textContent = first === undefined ? "Choose a parent PIN" : "Enter the PIN again";
    step.querySelector(".lead")!.textContent =
      first === undefined ? "4 to 6 digits. You'll need it to change settings or let a blocked site through." : "To make sure it's right.";
    step.querySelector(".error")!.textContent = error ?? "";
    step.querySelector(".pad")!.append(
      createPinPad((pin) => {
        if (first === undefined) {
          pinStep(null, pin);
        } else if (pin !== first) {
          pinStep("The PINs don't match. Try again.");
        } else if (age) {
          send({ type: "setPin", pin, ageGroup: age });
        }
      }, first === undefined ? "Parent PIN" : "Parent PIN again"),
    );
    step.querySelector(".change")!.addEventListener("click", ageStep);
    step.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  ageStep();
  return {
    receive(msg) {
      if (msg.type === "pinRejected") pinStep("That PIN couldn't be saved. Try another.");
      // pinSet: Rust opens the new-tab page in this tab.
    },
  };
}
