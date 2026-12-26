import { label as labelText, labelAttr, t } from "./l10n";
import { pageFlags } from "./page-flags";

/**
 * A PIN pad: a masked field that takes digits only (from the keyboard or the on-screen
 * keys). A family PIN has 4 to 6 digits; a school room's PIN has 8 to 12 (with a hint).
 * `submitId` names the submit button ("OK" by default).
 */
export function createPinPad(onSubmit: (pin: string) => void, labelId = "pin-label", submitId = "pin-ok"): HTMLElement {
  const inRoom = pageFlags().room !== "home";
  const MIN_DIGITS = inRoom ? 8 : 4;
  const MAX_DIGITS = inRoom ? 12 : 6;
  const form = document.createElement("form");
  form.className = "pinpad";
  form.autocomplete = "off";

  const input = document.createElement("input");
  input.className = "pin";
  input.dir = "ltr"; // digits read left to right on every page
  input.type = "password";
  input.inputMode = "numeric";
  input.setAttribute("autocomplete", "off");
  input.maxLength = MAX_DIGITS;
  labelAttr(input, "aria-label", labelId);

  const keys = document.createElement("div");
  keys.className = "keys";
  const submit = document.createElement("button");
  submit.type = "submit";
  submit.className = "submit btn-primary";
  labelText(submit, submitId);

  const sync = () => {
    input.value = input.value.replace(/\D/g, "").slice(0, MAX_DIGITS);
    submit.disabled = input.value.length < MIN_DIGITS;
  };
  input.addEventListener("input", sync);

  for (const d of ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"]) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "digit press";
    b.dataset.digit = d;
    b.textContent = d;
    b.addEventListener("click", () => {
      input.value += d;
      sync();
      input.focus();
    });
    keys.append(b);
  }
  const del = document.createElement("button");
  del.type = "button";
  del.className = "back press";
  del.textContent = "⌫";
  labelAttr(del, "aria-label", "pin-delete");
  del.addEventListener("click", () => {
    input.value = input.value.slice(0, -1);
    sync();
    input.focus();
  });
  keys.append(del);

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    sync();
    if (input.value.length < MIN_DIGITS) return;
    const pin = input.value;
    input.value = "";
    sync();
    onSubmit(pin);
  });

  sync();
  form.append(input);
  if (inRoom) {
    const hint = document.createElement("p");
    hint.className = "pin-hint line";
    labelText(hint, "pin-room-hint");
    form.append(hint);
  }
  form.append(keys, submit);
  return form;
}

/** "Wrong PIN", or how long to wait while locked out. */
export function pinRejectedText(retryAtMs: number | null, nowMs = Date.now()): string {
  if (retryAtMs === null) return t("pin-wrong");
  const minutes = Math.max(1, Math.ceil((retryAtMs - nowMs) / 60_000));
  return t("pin-locked", { minutes });
}
