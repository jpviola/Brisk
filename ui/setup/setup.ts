import type { AgeGroup, RustMessage, UiMessage } from "../shared/protocol";
import { createPinPad } from "../shared/pinpad";
import { lockup } from "../shared/logo";
import { currentLang, label, langLabel, selectableLangs, setLang, type LangCode } from "../shared/l10n";

/** The three ages: `age-<age>` is the bold opening, `age-<age>-rest` the rest of the sentence. */
export const AGES: AgeGroup[] = ["child", "teen", "adult"];

/** A right arrow that slides 3px when its card is hovered. */
function arrow(): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("class", "arrow flip-rtl");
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

/** First run: the language, who uses this computer, then a parent PIN entered twice. */
export function setupSetup(root: HTMLElement, send: (m: UiMessage) => void, portable = false): SetupPage {
  root.innerHTML = `
    <main class="setup">
      <div class="brand"></div>
      <label class="lang"><span></span><select class="lang-select field"></select></label>
      <section class="step"></section>
    </main>`;
  root.querySelector(".brand")!.append(lockup(40));
  label(root.querySelector(".lang span")!, "setup-lang-label");
  const langSelect = root.querySelector<HTMLSelectElement>("select.lang-select")!;
  for (const code of selectableLangs()) {
    const option = document.createElement("option");
    option.value = code;
    option.textContent = langLabel(code);
    option.setAttribute("data-l10n-data", "");
    langSelect.append(option);
  }
  langSelect.value = currentLang();
  langSelect.addEventListener("change", () => {
    setLang(langSelect.value);
    send({ type: "setLanguage", lang: langSelect.value });
  });
  if (portable) {
    const note = label(document.createElement("p"), "setup-portable-note");
    note.className = "portable-note";
    root.querySelector(".step")!.before(note);
  }
  const step = root.querySelector<HTMLElement>(".step")!;
  let age: AgeGroup | null = null;

  function ageStep() {
    step.innerHTML = `
      <h1 data-l10n="setup-who"></h1>
      <p class="lead" data-l10n="setup-who-lead"></p>
      <div class="ages"></div>`;
    const ages = step.querySelector(".ages")!;
    for (const a of AGES) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "age lift";
      b.dataset.age = a;
      // The spec's sentence, with its opening words in bold.
      const text = document.createElement("span");
      text.append(label(document.createElement("strong"), `age-${a}`), label(document.createElement("span"), `age-${a}-rest`));
      b.append(text, arrow());
      b.addEventListener("click", () => {
        age = a;
        pinStep(null);
      });
      ages.append(b);
    }
    relabel();
  }

  /** Labels the step's marked HTML in the current language. */
  function relabel() {
    for (const e of step.querySelectorAll("[data-l10n]")) label(e, e.getAttribute("data-l10n")!);
  }

  /** The PIN, entered twice; `error` is a message id. */
  function pinStep(error: string | null, first?: string) {
    step.innerHTML = `
      <h1></h1>
      <p class="lead"></p>
      <p class="error" role="alert"></p>
      <div class="pad"></div>
      <button type="button" class="btn-quiet change" data-l10n="setup-change-age"></button>`;
    label(step.querySelector("h1")!, first === undefined ? "setup-pin-choose" : "setup-pin-again");
    label(step.querySelector(".lead")!, first === undefined ? "setup-pin-lead" : "setup-pin-again-lead");
    if (error) label(step.querySelector(".error")!, error);
    relabel();
    step.querySelector(".pad")!.append(
      createPinPad((pin) => {
        if (first === undefined) {
          pinStep(null, pin);
        } else if (pin !== first) {
          pinStep("setup-pin-mismatch");
        } else if (age) {
          send({ type: "setPin", pin, ageGroup: age });
        }
      }, first === undefined ? "setup-pin-label" : "setup-pin-again-label"),
    );
    step.querySelector(".change")!.addEventListener("click", ageStep);
    step.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  ageStep();
  return {
    receive(msg) {
      if (msg.type === "pinRejected") pinStep("setup-pin-not-saved");
      // The answer to this page's own setLanguage (or Rust's choice): show that language.
      if (msg.type === "language") {
        setLang(msg.lang);
        langSelect.value = currentLang() as LangCode;
      }
      // pinSet: Rust opens the new-tab page in this tab.
    },
  };
}
