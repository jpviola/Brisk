import type { AgeGroup, DnsChoice, FamilyChange, FamilyView, RustMessage, UiMessage } from "../shared/protocol";
import { createPinPad, pinRejectedText } from "../shared/pinpad";
import { lockup } from "../shared/logo";

// The same sentences as setup, with the same opening words in bold.
const AGES: { age: AgeGroup; label: string; rest: string }[] = [
  { age: "child", label: "A child under 13", rest: ": blocks harmful sites, social media, chat with strangers, dating, cults, esoteric and pseudo-science sites." },
  { age: "teen", label: "A teenager", rest: ": blocks harmful sites, chat with strangers, dating, cults, esoteric and pseudo-science sites." },
  { age: "adult", label: "Adults", rest: ": blocks harmful sites: pornography, drug and weapons sales, terrorism and hate." },
];

const DNS: { dns: DnsChoice; label: string; line: string }[] = [
  { dns: "cleanBrowsing", label: "CleanBrowsing Family", line: "Blocks pornography, and makes searches safe, at the network level. Recommended." },
  { dns: "cloudflare", label: "Cloudflare for Families", line: "Blocks pornography and known malware at the network level." },
  { dns: "off", label: "Off", line: "Uses this computer's usual network settings. Brisk's own list still applies." },
];

const LIMITS =
  "What Brisk can't do: it only protects browsing inside Brisk. A child who uses another browser bypasses it; " +
  "pairing it with Microsoft Family Safety (which can restrict a child's Windows account to approved apps) closes that gap. " +
  "Some harmful content on social media, image hosts and brand-new sites can get past domain filtering. " +
  "Lists of child sexual abuse sites are given only to vetted organisations, so Brisk can't include one; " +
  "its pornography list and the family network filter cover these sites. " +
  "A child who deletes Brisk's data folder resets the family settings: the filter comes back at its strictest, " +
  "but the next person to open Brisk sets the PIN. The family page shows the date settings were last reset, so a parent notices.";

const DATA_NOTE = "Deleting Brisk's data folder resets these settings and deletes notes, reminders and drawings.";

export interface FamilyPage {
  receive(msg: RustMessage): void;
}

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

const formatDate = (ms: number) =>
  new Date(ms).toLocaleDateString(undefined, { year: "numeric", month: "long", day: "numeric" });

/** The last 7 days ending today, as "YYYY-MM-DD" (local time). */
function lastSevenDays(now = new Date()): string[] {
  const days: string[] = [];
  for (let i = 6; i >= 0; i--) {
    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i);
    days.push(`${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`);
  }
  return days;
}

/** The family page: a PIN pad, then every family setting. */
export function setupFamily(root: HTMLElement, send: (m: UiMessage) => void): FamilyPage {
  let token: string | null = null;

  const change = (c: FamilyChange) => {
    if (token) send({ type: "updateFamily", token, change: c });
  };

  function frame(): HTMLElement {
    root.replaceChildren();
    const main = el("main", "family");
    const brand = el("div", "brand");
    brand.append(lockup(32));
    main.append(brand);
    root.append(main);
    return main;
  }

  function locked(message: string | null) {
    token = null;
    const main = frame();
    main.classList.add("locked");
    main.append(el("h1", undefined, "Family settings"), el("p", "lead", "Enter the parent PIN."));
    const error = el("p", "error", message ?? "");
    error.setAttribute("role", "alert");
    main.append(error, createPinPad((pin) => send({ type: "unlockFamily", pin }), "Parent PIN"));
    main.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  function section(main: HTMLElement, title: string): HTMLElement {
    const s = el("section", "card");
    s.append(el("h2", undefined, title));
    main.append(s);
    return s;
  }

  function radio(
    name: string,
    value: string,
    checked: boolean,
    label: string,
    line: string | undefined,
    onPick: (value: string) => void,
    rest = "",
  ): HTMLLabelElement {
    const l = el("label", "choice");
    const input = el("input");
    input.type = "radio";
    input.name = name;
    input.value = value;
    input.checked = checked;
    input.addEventListener("change", () => {
      if (input.checked) onPick(value);
    });
    const text = el("span", "choice-text");
    const head = el("span", "choice-head");
    head.append(el("strong", undefined, label), rest);
    text.append(head);
    if (line) text.append(el("span", "line", line));
    l.append(input, text);
    return l;
  }

  function siteList(
    s: HTMLElement,
    sites: string[],
    add: (d: string) => FamilyChange,
    placeholder: string,
    removeChange: (d: string) => FamilyChange = (domain) => ({ type: "remove", domain }),
  ) {
    const ul = el("ul", "sites");
    for (const d of sites) {
      const li = el("li");
      const remove = el("button", "btn-quiet remove", "Remove");
      remove.type = "button";
      remove.setAttribute("aria-label", `Remove ${d}`);
      remove.addEventListener("click", () => change(removeChange(d)));
      li.append(el("span", "site", d), remove);
      ul.append(li);
    }
    if (sites.length === 0) ul.append(el("li", "empty", "None"));
    const form = el("form", "add");
    const input = el("input", "field");
    input.type = "text";
    input.placeholder = placeholder;
    input.setAttribute("aria-label", placeholder);
    input.spellcheck = false;
    input.autocomplete = "off";
    const button = el("button", "btn-primary", "Add");
    button.type = "submit";
    form.append(input, button);
    form.addEventListener("submit", (e) => {
      e.preventDefault();
      const d = input.value.trim();
      if (d) change(add(d));
    });
    s.append(ul, form);
  }

  function unlocked(v: FamilyView) {
    const main = frame();
    main.append(el("h1", undefined, "Family settings"));

    // Who uses this computer.
    const ageCard = section(main, "Who uses this computer");
    const ages = el("div", "choices");
    const confirm = el("div", "confirm");
    confirm.hidden = true;
    const askAge = (value: string) => {
      const picked = value as AgeGroup;
      confirm.hidden = false;
      confirm.replaceChildren(el("p", undefined, "This resets the social site and kinds of site switches. Continue?"));
      const ok = el("button", "ok btn-primary", "Continue");
      const cancel = el("button", "cancel btn-quiet", "Cancel");
      ok.type = cancel.type = "button";
      ok.addEventListener("click", () => {
        confirm.hidden = true;
        change({ type: "setAgeGroup", ageGroup: picked });
      });
      cancel.addEventListener("click", () => {
        confirm.hidden = true;
        ages.querySelectorAll<HTMLInputElement>('input[name="age"]').forEach((i) => (i.checked = i.value === v.ageGroup));
      });
      confirm.append(ok, cancel);
    };
    for (const a of AGES) ages.append(radio("age", a.age, v.ageGroup === a.age, a.label, undefined, askAge, a.rest));
    ageCard.append(ages, confirm);

    // Social sites.
    const social = section(main, "Social sites");
    social.append(el("p", "lead", "Turn on only the sites this computer may use."));
    const switches = el("div", "switches");
    for (const s of v.social) {
      const l = el("label", "switch");
      const input = el("input", "social");
      input.type = "checkbox";
      input.dataset.id = s.id;
      input.checked = s.on;
      input.addEventListener("change", () => change({ type: "setSocial", siteId: s.id, on: input.checked }));
      l.append(input, el("span", undefined, s.label));
      switches.append(l);
    }
    social.append(switches);

    // Kinds of sites.
    const kinds = section(main, "Kinds of sites");
    kinds.append(el("p", "lead", "Turn on only the kinds of site this computer may use."));
    const kindSwitches = el("div", "switches");
    for (const k of v.kinds) {
      const l = el("label", "switch");
      const input = el("input", "kind");
      input.type = "checkbox";
      input.dataset.id = k.id;
      input.checked = k.on;
      input.addEventListener("change", () => change({ type: "setKind", kind: k.id, on: input.checked }));
      l.append(input, el("span", undefined, k.label));
      kindSwitches.append(l);
    }
    kinds.append(kindSwitches);

    // DNS.
    const dns = section(main, "Network filter (DNS)");
    const dnsChoices = el("div", "choices");
    for (const d of DNS) {
      dnsChoices.append(radio("dns", d.dns, v.dns === d.dns, d.label, d.line, (value) => change({ type: "setDns", dns: value as DnsChoice })));
    }
    dns.append(dnsChoices, el("p", "line footnote", "A change of network filter applies the next time Brisk starts."));

    // Local blocking.
    const local = section(main, "Brisk's harmful-site lists");
    const ll = el("label", "switch");
    const localInput = el("input", "local");
    localInput.type = "checkbox";
    localInput.checked = v.localBlocking;
    localInput.addEventListener("change", () => change({ type: "setLocalBlocking", on: localInput.checked }));
    ll.append(localInput, el("span", undefined, "Block sites on Brisk's lists of harmful sites"));
    local.append(ll);

    // Shield: ads and trackers.
    const ads = section(main, "Ads and trackers");
    const al = el("label", "switch");
    const adsInput = el("input", "shield");
    adsInput.type = "checkbox";
    adsInput.checked = v.shieldOn;
    adsInput.addEventListener("change", () => change({ type: "setShield", on: adsInput.checked }));
    al.append(adsInput, el("span", undefined, "Block ads and trackers"));
    ads.append(al, el("h3", "subhead", "Sites where ads are allowed"));
    siteList(
      ads,
      v.adsAllowed,
      (domain) => ({ type: "allowAds", domain }),
      "Add a site, like news.example",
      (domain) => ({ type: "removeAds", domain }),
    );

    // Allowed and blocked sites.
    siteList(section(main, "Always allowed"), v.allowed, (domain) => ({ type: "allow", domain }), "Add a site, like school.example");
    siteList(section(main, "Always blocked"), v.blocked, (domain) => ({ type: "block", domain }), "Add a site, like games.example");

    // Change PIN.
    const pin = section(main, "Change PIN");
    const pinNote = el("p", "line", "Enter a new PIN of 4 to 6 digits.");
    pinNote.setAttribute("role", "status");
    pin.append(
      pinNote,
      createPinPad((newPin) => {
        if (token) send({ type: "changePin", token, newPin });
      }, "New PIN"),
    );

    // Blocked pages per day.
    const stats = section(main, "Blocked pages, last 7 days");
    const counts = new Map(v.blocksPerDay);
    const days = lastSevenDays();
    const max = Math.max(1, ...days.map((d) => counts.get(d) ?? 0));
    const bars = el("div", "bars");
    for (const d of days) {
      const n = counts.get(d) ?? 0;
      const bar = el("div", "bar");
      bar.title = `${d}: ${n}`;
      const fill = el("span", "fill");
      fill.style.height = `${Math.round((n / max) * 100)}%`;
      bar.append(el("span", "count", String(n)), fill, el("span", "day", d.slice(8)));
      bars.append(bar);
    }
    stats.append(bars);

    // Dates, limits and the data-folder note.
    const about = section(main, "About these settings");
    if (v.lastResetMs !== null) about.append(el("p", "date", `Settings set up: ${formatDate(v.lastResetMs)}`));
    about.append(el("p", "date", `List updated: ${v.listUpdatedMs !== null ? formatDate(v.listUpdatedMs) : "not yet"}`));
    about.append(el("p", "limits", LIMITS), el("p", "note", DATA_NOTE));
  }

  locked(null);

  return {
    receive(msg) {
      switch (msg.type) {
        case "familyUnlocked": {
          const y = window.scrollY;
          token = msg.token;
          unlocked(msg.view);
          if (y) window.scrollTo(0, y);
          break;
        }
        case "pinRejected":
          locked(pinRejectedText(msg.retryAtMs));
          break;
        case "pinSet": {
          const note = root.querySelector('.card [role="status"]');
          if (note) note.textContent = "PIN changed.";
          break;
        }
      }
    },
  };
}
