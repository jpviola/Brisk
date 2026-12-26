/** Where Brisk runs, as Rust writes it on `<html>` (scheme.rs `localize_html`). */
export interface PageFlags {
  linux: boolean;
  room: "home" | "managed" | "unreadable";
}

export function pageFlags(): PageFlags {
  const d = document.documentElement.dataset;
  const room = d.room === "managed" || d.room === "unreadable" ? d.room : "home";
  return { linux: d.os === "linux", room };
}
