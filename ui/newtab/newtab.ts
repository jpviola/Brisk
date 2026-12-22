import type { HistoryEntry, UiMessage } from "../shared/protocol";
import { truncate } from "../shared/format";
import { lockup } from "../shared/logo";

const MAX_TILES = 8;
const LABEL_MAX = 24;

export interface NewtabPage {
  mostVisited(items: HistoryEntry[]): void;
}

/** Builds the new-tab page in `root`: a search box and up to 8 most-visited tiles. */
export function setupNewtab(root: HTMLElement, send: (m: UiMessage) => void): NewtabPage {
  root.innerHTML = `
    <main class="newtab">
      <div class="brand"></div>
      <form class="searchform" role="search">
        <input class="search" type="text" name="q" spellcheck="false" autocomplete="off" autofocus
               placeholder="Search or type a web address" aria-label="Search or type a web address" />
      </form>
      <nav class="tiles" aria-label="Most visited" hidden></nav>
    </main>`;
  root.querySelector(".brand")!.append(lockup(40));
  const form = root.querySelector("form")!;
  const input = root.querySelector<HTMLInputElement>("input.search")!;
  const tiles = root.querySelector<HTMLElement>(".tiles")!;

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (text) send({ type: "navigate", input: text });
  });

  return {
    mostVisited(items) {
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
  a.className = "tile";
  a.href = item.url;
  a.title = item.title || url.host;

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
