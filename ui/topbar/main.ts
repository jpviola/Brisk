import { onMessage, send } from "../shared/bridge";
import type { RustMessage, Tab, TabId, UiMessage } from "../shared/protocol";
import { initialState, reduce, type AbEvent } from "./addressbar";
import { setupFindBar } from "./findbar";
import { renderTabs } from "./tabstrip";
import { speedB } from "../shared/logo";
import { setupMenu } from "./menu";
import { setupTools } from "./tools";

const BAR_HEIGHT = 76;
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const address = $<HTMLInputElement>("address");
const list = $<HTMLUListElement>("suggestions");
const tabsRoot = $<HTMLDivElement>("tabs");
const back = $<HTMLButtonElement>("back");
const forward = $<HTMLButtonElement>("forward");
const reload = $<HTMLButtonElement>("reload");

$("logo").append(speedB(20));

let tabs: Tab[] = [];
let activeId: TabId | null = null;
let ab = initialState("");
let lastHeight = BAR_HEIGHT;

/** The new-tab page shows an empty address bar. */
const shownUrl = (url: string) => (url.startsWith("brisk://newtab") ? "" : url);

function dispatch(ev: AbEvent) {
  const r = reduce(ab, ev);
  ab = r.state;
  r.effects.forEach(send);
  renderAddressBar();
}

function renderAddressBar() {
  if (address.value !== ab.text) address.value = ab.text;
  const show = ab.open && ab.items.length > 0;
  list.hidden = !show;
  list.replaceChildren(
    ...(show ? ab.items : []).map((item, i) => {
      const li = document.createElement("li");
      li.setAttribute("role", "option");
      li.classList.toggle("highlighted", i === ab.highlighted);
      li.setAttribute("aria-selected", String(i === ab.highlighted));
      const kind = document.createElement("span");
      kind.className = "kind";
      kind.textContent = item.kind === "tab" ? "⧉" : item.kind === "search" ? "⌕" : "↺";
      const title = document.createElement("span");
      title.className = "title";
      title.textContent = item.title || item.url;
      const url = document.createElement("span");
      url.className = "url";
      url.textContent = item.kind === "search" ? "" : item.url;
      li.append(kind, title, url);
      // mousedown, so the address bar doesn't lose focus first.
      li.addEventListener("mousedown", (e) => {
        e.preventDefault();
        ab = { ...ab, highlighted: i };
        dispatch({ kind: "key", key: "Enter" });
        address.blur();
      });
      return li;
    }),
  );
  updateHeight();
}

const menu = $<HTMLUListElement>("menu");

/** The overlay grows to fit the open suggestion list or menu. */
function updateHeight() {
  const height = BAR_HEIGHT + (list.hidden ? 0 : list.offsetHeight) + (menu.hidden ? 0 : menu.offsetHeight);
  if (height !== lastHeight) {
    lastHeight = height;
    send({ type: "setUiHeight", px: height });
  }
}

function renderNav() {
  const t = tabs.find((x) => x.id === activeId);
  back.disabled = !t?.canGoBack;
  forward.disabled = !t?.canGoForward;
  reload.textContent = t?.loading ? "×" : "↻";
  reload.title = t?.loading ? "Stop (Esc)" : "Reload (F5)";
  reload.setAttribute("aria-label", t?.loading ? "Stop" : "Reload");
}

function render() {
  renderTabs(tabsRoot, tabs, activeId, send);
  renderNav();
  const t = tabs.find((x) => x.id === activeId);
  dispatch({ kind: "urlChanged", url: shownUrl(t?.url ?? "") });
  tools.editPdf(t?.isPdf ?? false);
}

const find = setupFindBar(send);
const tools = setupTools($("tools"), send);

onMessage((msg: RustMessage) => {
  switch (msg.type) {
    case "state":
      tabs = msg.tabs;
      activeId = msg.activeTabId;
      render();
      break;
    case "tabUpdated":
      tabs = tabs.map((t) => (t.id === msg.tab.id ? msg.tab : t));
      render();
      break;
    case "suggestions":
      dispatch({ kind: "suggestions", text: msg.text, items: msg.items });
      break;
    case "focusAddressBar":
      address.focus();
      address.select();
      break;
    case "showFind":
      find.show();
      break;
    case "findResult":
      find.result(msg.count, msg.activeIndex);
      break;
    case "reminderBadge":
      tools.reminderBadge(msg.count);
      break;
    case "panelState":
      tools.panelState(msg.open);
      break;
    case "mostVisited":
      break;
  }
});

address.addEventListener("focus", () => {
  address.select();
  dispatch({ kind: "focus" });
});
address.addEventListener("input", () => dispatch({ kind: "input", text: address.value }));
address.addEventListener("keydown", (e) => {
  if (["ArrowDown", "ArrowUp", "Enter", "Escape"].includes(e.key)) {
    if (e.key !== "Escape" || ab.open) e.preventDefault();
    dispatch({ kind: "key", key: e.key });
    if (e.key === "Enter") address.blur();
  }
});
address.addEventListener("blur", () => {
  if (ab.open) dispatch({ kind: "key", key: "Escape" });
});

const click = (el: HTMLElement, msg: () => UiMessage) => el.addEventListener("click", () => send(msg()));
click(back, () => ({ type: "back" }));
click(forward, () => ({ type: "forward" }));
click(reload, () => (tabs.find((t) => t.id === activeId)?.loading ? { type: "stop" } : { type: "reload" }));
click($("newtab"), () => ({ type: "newTab" }));
setupMenu($("menubutton"), menu, send, updateHeight);

send({ type: "ready" });
