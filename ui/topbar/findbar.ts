import type { UiMessage } from "../shared/protocol";

/** Wires the find bar. Returns functions to show it and to display result counts. */
export function setupFindBar(send: (m: UiMessage) => void) {
  const bar = document.getElementById("findbar") as HTMLElement;
  const input = document.getElementById("find") as HTMLInputElement;
  const count = document.getElementById("findcount") as HTMLElement;
  const close = document.getElementById("findclose") as HTMLButtonElement;

  const hide = () => {
    bar.hidden = true;
    count.textContent = "";
    send({ type: "stopFind" });
  };
  input.addEventListener("input", () => {
    if (input.value) send({ type: "find", text: input.value, forward: true });
    else send({ type: "stopFind" });
  });
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && input.value) send({ type: "find", text: input.value, forward: !e.shiftKey });
    if (e.key === "Escape") hide();
  });
  close.addEventListener("click", hide);

  return {
    show() {
      bar.hidden = false;
      input.focus();
      input.select();
    },
    result(total: number, activeIndex: number) {
      count.textContent = total === 0 ? "0/0" : `${activeIndex}/${total}`;
    },
  };
}
