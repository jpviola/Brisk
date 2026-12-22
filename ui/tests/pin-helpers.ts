/** Types a PIN into the first PIN pad under `root` and submits it. */
export function enterPin(root: HTMLElement, pin: string) {
  const input = root.querySelector<HTMLInputElement>("input.pin")!;
  input.value = pin;
  input.dispatchEvent(new Event("input"));
  input.closest("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
}
