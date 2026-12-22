import type { RustMessage, UiMessage } from "./protocol";

interface BriskBridge {
  send(json: string): void;
  onMessage: ((json: string) => void) | null;
}

declare global {
  interface Window {
    brisk?: BriskBridge;
  }
}

/** Sends a message to Rust. Outside Brisk (npm run dev) it logs instead. */
export function send(msg: UiMessage): void {
  if (window.brisk) {
    window.brisk.send(JSON.stringify(msg));
  } else {
    console.log("[brisk.send]", msg);
  }
}

/** Receives messages from Rust. */
export function onMessage(handler: (msg: RustMessage) => void): void {
  const receive = (json: string) => handler(JSON.parse(json) as RustMessage);
  if (window.brisk) {
    window.brisk.onMessage = receive;
  } else {
    (window as unknown as { briskReceive: typeof receive }).briskReceive = receive;
  }
}
