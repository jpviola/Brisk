import type { HistoryEntry, UiMessage } from "../shared/protocol";
import { truncate } from "../shared/format";
import { lockup } from "../shared/logo";
import { label, labelAttr, markData } from "../shared/l10n";

const MAX_TILES = 8;
const LABEL_MAX = 24;

export interface NewtabPage {
  mostVisited(items: HistoryEntry[], showToolsHint?: boolean): void;
}

/** Builds the new-tab page in `root`: a search box and up to 8 most-visited tiles. */
export function setupNewtab(root: HTMLElement, send: (m: UiMessage) => void): NewtabPage {
  root.innerHTML = `
    <main class="newtab">
      <div class="brand"></div>
      <form class="searchform" role="search">
        <input class="search" type="text" name="q" dir="ltr" spellcheck="false" autocomplete="off" autofocus />
      </form>
      <div class="hint-slot"></div>
      <nav class="tiles" hidden></nav>
    </main>`;
  root.querySelector(".brand")!.append(lockup(40));
  const form = root.querySelector("form")!;
  const input = root.querySelector<HTMLInputElement>("input.search")!;
  const tiles = root.querySelector<HTMLElement>(".tiles")!;
  labelAttr(input, "placeholder", "newtab-search");
  labelAttr(input, "aria-label", "newtab-search");
  labelAttr(tiles, "aria-label", "newtab-most-visited");

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (text) send({ type: "navigate", input: text });
  });

  const hintSlot = root.querySelector<HTMLElement>(".hint-slot")!;
  let hintClosed = false;

  return {
    mostVisited(items, showToolsHint = false) {
      if (showToolsHint && !hintClosed && !hintSlot.firstChild) {
        const hint = document.createElement("p");
        hint.className = "toolshint";
        hint.append(label(document.createElement("span"), "newtab-tools-hint"), " ");
        const close = document.createElement("button");
        close.type = "button";
        close.className = "btn-quiet";
        label(close, "newtab-got-it");
        close.addEventListener("click", () => {
          hintClosed = true;
          hint.remove();
          send({ type: "hideToolsHint" });
        });
        hint.append(close);
        hintSlot.append(hint);
      }
      tiles.replaceChildren();
      for (const item of items) {
        if (tiles.childElementCount >= MAX_TILES) break;
        const tile = makeTile(item);
        if (tile) tiles.append(tile);
      }
      tiles.hidden = tiles.childElementCount === 0;
    },
  };
}

function makeTile(item: HistoryEntry): HTMLAnchorElement | null {
  let url: URL;
  try {
    url = new URL(item.url);
  } catch {
    return null;
  }
  if (url.protocol !== "https:" && url.protocol !== "http:") return null;
  const a = document.createElement("a");
  a.className = "tile lift";
  a.href = item.url;
  a.title = item.title || url.host;
  markData(a, "auto"); // the site's own title and address

  const icon = document.createElement("span");
  icon.className = "icon";
  const letter = document.createElement("span");
  letter.className = "letter";
  letter.textContent = (url.hostname.replace(/^www\./, "")[0] ?? "?").toUpperCase();
  const img = document.createElement("img");
  img.alt = "";
  img.src = `${url.protocol}//${url.host}/favicon.ico`;
  img.addEventListener("load", () => icon.classList.add("loaded"));
  img.addEventListener("error", () => img.remove());
  icon.append(letter, img);

  const label = document.createElement("span");
  label.className = "label";
  label.textContent = truncate(item.title.trim() || url.host, LABEL_MAX);
  const host = document.createElement("span");
  host.className = "host";
  host.textContent = url.host;

  a.append(icon, label, host);
  return a;
}
