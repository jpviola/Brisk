import { onMessage, send } from "../shared/bridge";
import type { RustMessage, Tab, TabId, UiMessage } from "../shared/protocol";
import { initialState, reduce, type AbEvent } from "./addressbar";
import { setupFindBar } from "./findbar";
import { renderTabs } from "./tabstrip";
import { speedB } from "../shared/logo";
import { setupMenu } from "./menu";
import { setupTools } from "./tools";
import { setupLens } from "./lens";
import { setupUpdateBar } from "./updatebar";
import { setupAdsPin } from "./adspin";
import { labelAttr, setLang, startPage } from "../shared/l10n";

startPage();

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
      // Page titles, addresses and Rust's "Search for …" (already in the interface language).
      li.setAttribute("data-l10n-data", "");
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
const lensButton = $<HTMLButtonElement>("lens");
const lensPop = $<HTMLDivElement>("lenspop");
/** Space below the Lens popover inside the overlay. */
const POP_GAP = 8;
const updateBar = setupUpdateBar($("updatebar"), send, () => updateHeight());
const adsPin = setupAdsPin($("adspop"), send, () => updateHeight());

/** The overlay grows to fit the update bar and the open suggestion list, menu or Lens popover. */
function updateHeight() {
  const updateH = updateBar.height();
  document.documentElement.style.setProperty("--update-h", `${updateH}px`);
  const height =
    BAR_HEIGHT +
    updateH +
    (list.hidden ? 0 : list.offsetHeight) +
    (menu.hidden ? 0 : menu.offsetHeight) +
    (lensPop.hidden ? 0 : lensPop.offsetHeight + POP_GAP) +
    (adsPin.height() === 0 ? 0 : adsPin.height() + POP_GAP);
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
  labelAttr(reload, "title", t?.loading ? "topbar-stop-title" : "topbar-reload-title");
  labelAttr(reload, "aria-label", t?.loading ? "topbar-stop" : "topbar-reload");
}

let lensTab: TabId | null = null;

/** The badge follows the active tab; hidden while the address is being edited. */
function renderLens() {
  if (activeId !== lensTab) {
    lensTab = activeId;
    lens.close();
    adsPin.close();
  }
  const t = tabs.find((x) => x.id === activeId);
  lens.show(t?.lens, t?.url ?? "", ab.open || document.activeElement === address);
}

function render() {
  renderTabs(tabsRoot, tabs, activeId, send);
  renderNav();
  const t = tabs.find((x) => x.id === activeId);
  dispatch({ kind: "urlChanged", url: shownUrl(t?.url ?? "") });
  tools.editPdf(t?.isPdf ?? false);
  renderLens();
  menuCtl.setTab(t ? { url: t.url, shield: t.shield } : null);
}

const find = setupFindBar(send);
const tools = setupTools($("tools"), send);
const lens = setupLens(lensButton, lensPop, send, () => {
  lensPop.style.left = `${Math.max(8, lensButton.getBoundingClientRect().left - 8)}px`;
  updateHeight();
});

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
    case "language":
      // Relabels in place: open menus, popovers and a half-typed PIN stay as they are.
      setLang(msg.lang);
      menuCtl.setLanguage(msg.choice);
      lens.relabel();
      updateBar.relabel();
      render();
      updateHeight();
      break;
    default:
      if (!adsPin.receive(msg)) updateBar.receive(msg);
  }
});

address.addEventListener("focus", () => {
  address.select();
  dispatch({ kind: "focus" });
  renderLens();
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
  renderLens();
});

const click = (el: HTMLElement, msg: () => UiMessage) => el.addEventListener("click", () => send(msg()));
click(back, () => ({ type: "back" }));
click(forward, () => ({ type: "forward" }));
click(reload, () => (tabs.find((t) => t.id === activeId)?.loading ? { type: "stop" } : { type: "reload" }));
click($("newtab"), () => ({ type: "newTab" }));
const menuCtl = setupMenu($("menubutton"), menu, send, updateHeight, (site) => adsPin.show(site));

send({ type: "ready" });
