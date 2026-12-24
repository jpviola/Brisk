import type { AgeGroup, DnsChoice, FamilyChange, FamilyView, RustMessage, UiMessage } from "../shared/protocol";
import { createPinPad, pinRejectedText } from "../shared/pinpad";
import { lockup } from "../shared/logo";
import { formatDate as formatIn, t, markData } from "../shared/l10n";
import { pageFlags } from "../shared/page-flags";

// The same sentences as setup, with the same opening words in bold.
const AGES: AgeGroup[] = ["child", "teen", "adult"];

/** The network filters: provider names are names (never translated); the lines are message ids. */
const DNS: { dns: DnsChoice; name: string | null; line: string }[] = [
  { dns: "cleanBrowsing", name: "CleanBrowsing Family", line: "family-dns-clean-line" },
  { dns: "cloudflare", name: "Cloudflare for Families", line: "family-dns-cloudflare-line" },
  { dns: "off", name: null, line: "family-dns-off-line" },
];

export interface FamilyPage {
  receive(msg: RustMessage): void;
}

const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string): HTMLElementTagNameMap[K] => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

const formatDate = (ms: number) => formatIn(ms, { year: "numeric", month: "long", day: "numeric" });

/** Text that is data (a site, a name from Rust): never translated, skipped by the pseudo check. */
const data = <E extends HTMLElement>(e: E): E => {
  markData(e, "ltr");
  return e;
};

/** The last 7 days ending today, as "YYYY-MM-DD" (local time). */
function lastSevenDays(now = new Date()): string[] {
  const days: string[] = [];
  for (let i = 6; i >= 0; i--) {
    const d = new Date(now.getFullYear(), now.getMonth(), now.getDate() - i);
    days.push(`${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`);
  }
  return days;
}

/**
 * The family page: a PIN pad, then every family setting. In a school room the school PIN
 * opens it read-only (the room's settings come from the school); in a room whose settings
 * can't be read there is no PIN, so it only says so.
 */
export function setupFamily(root: HTMLElement, send: (m: UiMessage) => void): FamilyPage {
  let token: string | null = null;
  const { linux, room } = pageFlags();
  const inRoom = room !== "home";

  const change = (c: FamilyChange) => {
    if (token && !inRoom) send({ type: "updateFamily", token, change: c });
  };

  const roomNote = () => el("p", "room-note lead", t(room === "unreadable" ? "family-school-unreadable" : "family-school-managed"));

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
    main.append(el("h1", undefined, t("family-title")));
    if (room === "unreadable") {
      main.append(roomNote());
      return;
    }
    main.append(el("p", "lead", t(inRoom ? "family-enter-pin-school" : "family-enter-pin")));
    const error = el("p", "error", message ?? "");
    error.setAttribute("role", "alert");
    main.append(error, createPinPad((pin) => send({ type: "unlockFamily", pin }), inRoom ? "pin-label-school" : "family-pin-label"));
    main.querySelector<HTMLInputElement>("input.pin")!.focus();
  }

  function section(main: HTMLElement, titleId: string): HTMLElement {
    const s = el("section", "card");
    s.append(el("h2", undefined, t(titleId)));
    main.append(s);
    return s;
  }

  function radio(
    name: string,
    value: string,
    checked: boolean,
    label: HTMLElement,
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
    head.append(label, rest);
    text.append(head);
    if (line) text.append(el("span", "line", line));
    l.append(input, text);
    return l;
  }

  function siteList(
    s: HTMLElement,
    sites: string[],
    add: (d: string) => FamilyChange,
    placeholderId: string,
    removeChange: (d: string) => FamilyChange = (domain) => ({ type: "remove", domain }),
  ) {
    const ul = el("ul", "sites");
    for (const d of sites) {
      const li = el("li");
      const remove = el("button", "btn-quiet remove", t("family-remove"));
      remove.type = "button";
      remove.setAttribute("aria-label", t("family-remove-site", { site: d }));
      remove.addEventListener("click", () => change(removeChange(d)));
      li.append(data(el("span", "site", d)), remove);
      ul.append(li);
    }
    if (sites.length === 0) ul.append(el("li", "empty", t("family-none")));
    const form = el("form", "add");
    const input = el("input", "field");
    input.type = "text";
    input.placeholder = t(placeholderId);
    input.setAttribute("aria-label", input.placeholder);
    input.spellcheck = false;
    input.autocomplete = "off";
    // A domain reads left to right, also on an Arabic or Hebrew page.
    input.dir = "ltr";
    const button = el("button", "btn-primary", t("family-add"));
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
    main.append(el("h1", undefined, t("family-title")));
    if (inRoom) main.append(roomNote());

    // Who uses this computer.
    const ageCard = section(main, "family-who");
    const ages = el("div", "choices");
    const confirm = el("div", "confirm");
    confirm.hidden = true;
    const askAge = (value: string) => {
      const picked = value as AgeGroup;
      confirm.hidden = false;
      confirm.replaceChildren(el("p", undefined, t("family-age-confirm")));
      const ok = el("button", "ok btn-primary", t("family-continue"));
      const cancel = el("button", "cancel btn-quiet", t("common-cancel"));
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
    for (const a of AGES) ages.append(radio("age", a, v.ageGroup === a, el("strong", undefined, t(`age-${a}`)), undefined, askAge, t(`age-${a}-rest`)));
    ageCard.append(ages, confirm);

    // Social sites.
    const social = section(main, "family-social");
    social.append(el("p", "lead", t("family-social-lead")));
    const switches = el("div", "switches");
    for (const s of v.social) {
      const l = el("label", "switch");
      const input = el("input", "social");
      input.type = "checkbox";
      input.dataset.id = s.id;
      input.checked = s.on;
      input.addEventListener("change", () => change({ type: "setSocial", siteId: s.id, on: input.checked }));
      l.append(input, data(el("span", undefined, s.label)));
      switches.append(l);
    }
    social.append(switches);

    // Kinds of sites.
    const kinds = section(main, "family-kinds");
    kinds.append(el("p", "lead", t("family-kinds-lead")));
    const kindSwitches = el("div", "switches");
    for (const k of v.kinds) {
      const l = el("label", "switch");
      const input = el("input", "kind");
      input.type = "checkbox";
      input.dataset.id = k.id;
      input.checked = k.on;
      input.addEventListener("change", () => change({ type: "setKind", kind: k.id, on: input.checked }));
      // Rust sends the kind's label already in the page's language.
      l.append(input, data(el("span", undefined, k.label)));
      kindSwitches.append(l);
    }
    kinds.append(kindSwitches);

    // DNS.
    const dns = section(main, "family-dns");
    const dnsChoices = el("div", "choices");
    for (const d of DNS) {
      const name = d.name === null ? el("strong", undefined, t("family-dns-off")) : data(el("strong", undefined, d.name));
      dnsChoices.append(radio("dns", d.dns, v.dns === d.dns, name, t(d.line), (value) => change({ type: "setDns", dns: value as DnsChoice })));
    }
    dns.append(dnsChoices, el("p", "line footnote", t("family-dns-footnote")));

    // Local blocking.
    const local = section(main, "family-lists");
    const ll = el("label", "switch");
    const localInput = el("input", "local");
    localInput.type = "checkbox";
    localInput.checked = v.localBlocking;
    localInput.addEventListener("change", () => change({ type: "setLocalBlocking", on: localInput.checked }));
    ll.append(localInput, el("span", undefined, t("family-lists-switch")));
    local.append(ll);

    // Shield: ads and trackers.
    const ads = section(main, "family-ads");
    const al = el("label", "switch");
    const adsInput = el("input", "shield");
    adsInput.type = "checkbox";
    adsInput.checked = v.shieldOn;
    adsInput.addEventListener("change", () => change({ type: "setShield", on: adsInput.checked }));
    al.append(adsInput, el("span", undefined, t("family-ads-switch")));
    ads.append(al, el("h3", "subhead", t("family-ads-allowed")));
    siteList(
      ads,
      v.adsAllowed,
      (domain) => ({ type: "allowAds", domain }),
      "family-ads-placeholder",
      (domain) => ({ type: "removeAds", domain }),
    );

    // Allowed and blocked sites.
    siteList(section(main, "family-allowed"), v.allowed, (domain) => ({ type: "allow", domain }), "family-allowed-placeholder");
    siteList(section(main, "family-blocked"), v.blocked, (domain) => ({ type: "block", domain }), "family-blocked-placeholder");

    // Change PIN (a room's PIN is the school's, set in the room file).
    if (!inRoom) {
      const pin = section(main, "family-change-pin");
      const pinNote = el("p", "line", t("family-new-pin-line"));
      pinNote.setAttribute("role", "status");
      pin.append(
        pinNote,
        createPinPad((newPin) => {
          if (token) send({ type: "changePin", token, newPin });
        }, "family-new-pin-label"),
      );
    }

    // Blocked pages per day.
    const stats = section(main, "family-stats");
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
    const about = section(main, "family-about");
    if (v.lastResetMs !== null) about.append(el("p", "date", t("family-set-up", { date: formatDate(v.lastResetMs) })));
    about.append(
      el("p", "date", v.listUpdatedMs !== null ? t("family-list-updated", { date: formatDate(v.listUpdatedMs) }) : t("family-list-not-yet")),
    );
    about.append(el("p", "limits", t(linux ? "family-limits-linux" : "family-limits")));
    // In a room, deleting the data folder doesn't reset the school's settings.
    if (!inRoom) about.append(el("p", "note", t("family-data-note")));

    // A room's settings are only to read: nothing to add, remove or switch.
    if (inRoom) {
      main.querySelectorAll("form.add, button.remove, .confirm").forEach((e) => e.remove());
      main.querySelectorAll<HTMLInputElement>("input").forEach((i) => (i.disabled = true));
    }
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
          if (note) note.textContent = t("family-pin-changed");
          break;
        }
      }
    },
  };
}
