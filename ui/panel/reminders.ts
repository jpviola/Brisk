import type { Reminder, RustMessage, UiMessage } from "../shared/protocol";
import { formatDate, t, markData } from "../shared/l10n";

/**
 * A `datetime-local` value ("2026-07-15T09:30") read as this computer's local time,
 * in UTC ms; null when it isn't one. A time inside a daylight-saving gap moves forward.
 */
export function localToUtcMs(value: string): number | null {
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})$/.exec(value);
  if (!m) return null;
  const [y, mo, d, h, mi] = m.slice(1).map(Number);
  const ms = new Date(y, mo - 1, d, h, mi).getTime();
  return Number.isNaN(ms) ? null : ms;
}

/** UTC ms as a `datetime-local` value in this computer's local time. */
export function utcMsToLocal(ms: number): string {
  const t = new Date(ms);
  const two = (n: number) => String(n).padStart(2, "0");
  return `${t.getFullYear()}-${two(t.getMonth() + 1)}-${two(t.getDate())}T${two(t.getHours())}:${two(t.getMinutes())}`;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  if (className) e.className = className;
  if (text) e.textContent = text;
  return e;
}

const WHEN: Intl.DateTimeFormatOptions = { weekday: "short", day: "numeric", month: "short", hour: "numeric", minute: "2-digit" };

type Group = "due" | "upcoming" | "done";
const HEADINGS: Record<Group, string> = { due: "reminders-due", upcoming: "reminders-upcoming", done: "reminders-done-heading" };

/** Reminders in the side panel: a form on top, then Missed or due, Upcoming and Done. */
export function setupReminders(root: HTMLElement, send: (m: UiMessage) => void) {
  const form = el("form", "reminder-form");
  form.noValidate = true;
  const titleLabel = el("label", "field-label");
  titleLabel.append(el("span", "", t("reminders-title-label")));
  const title = el("input", "reminder-title");
  title.type = "text";
  title.maxLength = 200;
  title.autocomplete = "off";
  titleLabel.append(title);
  const whenLabel = el("label", "field-label");
  whenLabel.append(el("span", "", t("reminders-when")));
  const when = el("input", "reminder-when");
  when.type = "datetime-local";
  whenLabel.append(when);
  const linkLabel = el("label", "check");
  const link = el("input", "link-page");
  link.type = "checkbox";
  linkLabel.append(link, " ", el("span", "", t("reminders-link-page")));
  const error = el("p", "reminder-error");
  error.setAttribute("role", "alert");
  error.hidden = true;
  const actions = el("div", "form-actions");
  const submit = el("button", "primary", t("reminders-add"));
  submit.type = "submit";
  const cancel = el("button", "cancel", t("common-cancel"));
  cancel.type = "button";
  cancel.hidden = true;
  actions.append(submit, cancel);
  form.append(titleLabel, whenLabel, linkLabel, error, actions);

  const groups = {} as Record<Group, { box: HTMLElement; list: HTMLUListElement }>;
  const lists = el("div", "reminder-lists");
  for (const g of ["due", "upcoming", "done"] as Group[]) {
    const box = el("div", `group group-${g}`);
    box.dataset.group = g;
    const list = el("ul", "reminder-list");
    box.append(el("h2", "", t(HEADINGS[g])), list);
    lists.append(box);
    groups[g] = { box, list };
  }
  root.replaceChildren(form, lists);

  /** The page the panel shows, for "Link this page". */
  let page: { url: string | null; title: string } = { url: null, title: "" };
  /** The reminder being edited in the form, if any. */
  let editing: number | null = null;
  /** An add or edit was sent and its answer hasn't come yet. */
  let waiting = false;
  let focused: number | null = null;

  const showError = (text: string) => {
    error.textContent = text;
    error.hidden = false;
  };
  const resetForm = () => {
    editing = null;
    title.value = "";
    when.value = "";
    link.checked = false;
    error.hidden = true;
    submit.textContent = t("reminders-add");
    cancel.hidden = true;
    linkLabel.hidden = page.url === null;
  };

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const dueMs = localToUtcMs(when.value);
    if (dueMs === null) {
      showError(t("reminders-pick-time"));
      return;
    }
    error.hidden = true;
    waiting = true;
    if (editing !== null) {
      send({ type: "updateReminder", id: editing, title: title.value, dueMs });
    } else {
      const attach = link.checked && page.url !== null;
      send({ type: "addReminder", title: title.value, dueMs, attach, url: attach ? page.url : null, pageTitle: attach ? page.title : "" });
    }
  });
  cancel.addEventListener("click", resetForm);

  const row = (r: Reminder) => {
    const li = el("li", "reminder");
    li.dataset.id = String(r.id);
    li.classList.toggle("focused", r.id === focused);
    const text = el("div", "reminder-text", r.title);
    markData(text, "auto");
    li.append(text);
    const meta = el("div", "reminder-meta");
    const time = el("time", "", formatDate(r.dueMs, WHEN));
    markData(time, "auto");
    meta.append(time);
    if (r.pageUrl) {
      const a = el("a", "page-link", r.pageTitle || r.pageUrl);
      // Usually the page's own title, in any language; a bare address still reads left to right.
      markData(a, "auto");
      a.href = r.pageUrl;
      a.addEventListener("click", (e) => {
        e.preventDefault();
        send({ type: "openUrl", url: r.pageUrl! });
      });
      meta.append(" · ", a);
    }
    const done = el("button", "done", t(r.done ? "reminders-not-done" : "reminders-mark-done"));
    done.type = "button";
    done.addEventListener("click", () => send({ type: "setReminderDone", id: r.id, done: !r.done }));
    const edit = el("button", "edit", t("common-edit"));
    edit.type = "button";
    edit.addEventListener("click", () => {
      editing = r.id;
      title.value = r.title;
      when.value = utcMsToLocal(r.dueMs);
      error.hidden = true;
      submit.textContent = t("common-save");
      cancel.hidden = false;
      linkLabel.hidden = true;
      title.focus();
    });
    const del = el("button", "delete", t("common-delete"));
    del.type = "button";
    del.addEventListener("click", () => {
      if (editing === r.id) resetForm();
      send({ type: "deleteReminder", id: r.id });
    });
    const buttons = el("div", "reminder-buttons");
    buttons.append(done, edit, del);
    li.append(meta, buttons);
    return li;
  };

  const render = (msg: Extract<RustMessage, { type: "reminders" }>) => {
    if (msg.focus !== null) focused = msg.focus;
    for (const g of ["due", "upcoming", "done"] as Group[]) {
      const items = msg[g];
      const { box, list } = groups[g];
      list.replaceChildren(...items.map(row));
      if (g === "upcoming" && items.length === 0) list.append(el("li", "empty", t("reminders-none")));
      box.hidden = g !== "upcoming" && items.length === 0;
    }
    if (msg.focus !== null) root.querySelector<HTMLElement>(`.reminder[data-id="${msg.focus}"]`)?.scrollIntoView?.({ block: "center" });
  };

  const receive = (msg: RustMessage) => {
    switch (msg.type) {
      case "activePage":
        page = { url: msg.url, title: msg.title };
        if (editing === null) linkLabel.hidden = page.url === null;
        break;
      case "reminders":
        if (waiting) {
          waiting = false;
          resetForm();
        }
        render(msg);
        break;
      case "reminderRefused":
        waiting = false;
        showError(msg.reason);
        break;
    }
  };

  resetForm();
  send({ type: "remindersReady" });
  return { receive };
}
