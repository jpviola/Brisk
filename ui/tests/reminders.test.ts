// Local times below are New York times; Node reads TZ when a Date is first made.
process.env.TZ = "America/New_York";

import { localToUtcMs, setupReminders } from "../panel/reminders";
import type { Reminder, UiMessage } from "../shared/protocol";

const HOUR = 3_600_000;

function reminder(over: Partial<Reminder> = {}): Reminder {
  return { id: 1, title: "Homework", dueMs: Date.UTC(2030, 0, 1, 12), pageUrl: null, pageTitle: "", done: false, createdMs: 0, ...over };
}

function reminders() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const r = setupReminders(root, (m) => sent.push(m));
  r.receive({ type: "activePage", url: "https://a.test/x#top", title: "Page X" });
  const title = root.querySelector<HTMLInputElement>("input.reminder-title")!;
  const when = root.querySelector<HTMLInputElement>("input[type=datetime-local]")!;
  const link = root.querySelector<HTMLInputElement>("input.link-page")!;
  const add = root.querySelector<HTMLFormElement>("form.reminder-form")!;
  return { root, r, sent, title, when, link, add };
}

test("local time converts to utc ms", () => {
  // Winter: New York is UTC-5.
  expect(localToUtcMs("2026-01-15T09:30")).toBe(Date.UTC(2026, 0, 15, 14, 30));
  // Summer: UTC-4.
  expect(localToUtcMs("2026-07-15T09:30")).toBe(Date.UTC(2026, 6, 15, 13, 30));
  // Across the March change, the same wall-clock hour is an hour closer in UTC.
  expect(localToUtcMs("2026-03-09T09:00")! - localToUtcMs("2026-03-07T09:00")!).toBe(48 * HOUR - HOUR);
  expect(localToUtcMs("")).toBeNull();
  expect(localToUtcMs("tomorrow")).toBeNull();
});

test("announces itself when ready", () => {
  const { sent } = reminders();
  expect(sent).toEqual([{ type: "remindersReady" }]);
});

test("add sends title, utc time and the linked page", () => {
  const { sent, title, when, link, add } = reminders();
  title.value = "  Study for the test ";
  when.value = "2026-07-15T09:30";
  link.checked = true;
  add.requestSubmit();
  expect(sent[1]).toEqual({
    type: "addReminder",
    title: "  Study for the test ",
    dueMs: Date.UTC(2026, 6, 15, 13, 30),
    attach: true,
    url: "https://a.test/x#top",
    pageTitle: "Page X",
  });
});

test("refused shows reason", () => {
  const { root, r, sent, title, when, add } = reminders();
  title.value = "Late";
  when.value = "2020-01-01T08:00";
  add.requestSubmit();
  expect(sent[1]).toMatchObject({ type: "addReminder", title: "Late" });
  r.receive({ type: "reminderRefused", reason: "Pick a time later than now." });
  const error = root.querySelector<HTMLElement>(".reminder-error")!;
  expect(error.hidden).toBe(false);
  expect(error.textContent).toBe("Pick a time later than now.");
  // The form keeps what was typed so it can be fixed.
  expect(title.value).toBe("Late");
  // The next list update after a good add clears the form and the message.
  when.value = "2030-01-01T08:00";
  add.requestSubmit();
  r.receive({ type: "reminders", due: [], upcoming: [reminder({ title: "Late" })], done: [], focus: null });
  expect(error.hidden).toBe(true);
  expect(title.value).toBe("");
});

test("missing time is caught before sending", () => {
  const { root, sent, title, add } = reminders();
  title.value = "No time";
  add.requestSubmit();
  expect(sent).toHaveLength(1);
  expect(root.querySelector(".reminder-error")!.textContent).toBe("Pick a date and time.");
});

test("lists render in three groups", () => {
  const { root, r } = reminders();
  r.receive({
    type: "reminders",
    due: [reminder({ id: 1, title: "Missed one" })],
    upcoming: [reminder({ id: 2, title: "Soon" }), reminder({ id: 3, title: "Later", pageUrl: "https://a.test/y", pageTitle: "Page Y" })],
    done: [reminder({ id: 4, title: "Finished", done: true })],
    focus: null,
  });
  const group = (name: string) => root.querySelector<HTMLElement>(`[data-group=${name}]`)!;
  expect(group("due").querySelector("h2")!.textContent).toBe("Missed or due");
  expect(group("upcoming").querySelector("h2")!.textContent).toBe("Upcoming");
  expect(group("done").querySelector("h2")!.textContent).toBe("Done");
  const titles = (name: string) => [...group(name).querySelectorAll(".reminder-text")].map((e) => e.textContent);
  expect(titles("due")).toEqual(["Missed one"]);
  expect(titles("upcoming")).toEqual(["Soon", "Later"]);
  expect(titles("done")).toEqual(["Finished"]);
  expect(group("upcoming").querySelector(".page-link")!.textContent).toBe("Page Y");
  // An empty group is left out entirely, apart from Upcoming, which says so.
  r.receive({ type: "reminders", due: [], upcoming: [], done: [], focus: null });
  expect(group("due").hidden).toBe(true);
  expect(group("done").hidden).toBe(true);
  expect(group("upcoming").querySelector(".empty")!.textContent).toBe("No reminders coming up.");
});

test("row buttons send done, delete and open", () => {
  const { root, r, sent } = reminders();
  r.receive({ type: "reminders", due: [reminder({ id: 5, pageUrl: "https://a.test/y", pageTitle: "Page Y" })], upcoming: [], done: [], focus: null });
  const row = root.querySelector<HTMLElement>('.reminder[data-id="5"]')!;
  row.querySelector<HTMLButtonElement>("button.done")!.click();
  row.querySelector<HTMLButtonElement>("button.delete")!.click();
  row.querySelector<HTMLAnchorElement>(".page-link")!.click();
  expect(sent.slice(1)).toEqual([
    { type: "setReminderDone", id: 5, done: true },
    { type: "deleteReminder", id: 5 },
    { type: "openUrl", url: "https://a.test/y" },
  ]);
});

test("edit loads the reminder into the form and saves it", () => {
  const { root, r, sent, title, when, add } = reminders();
  const due = Date.UTC(2030, 0, 1, 17, 45);
  r.receive({ type: "reminders", due: [], upcoming: [reminder({ id: 8, title: "Piano", dueMs: due })], done: [], focus: null });
  root.querySelector<HTMLButtonElement>('.reminder[data-id="8"] button.edit')!.click();
  expect(title.value).toBe("Piano");
  expect(when.value).toBe("2030-01-01T12:45");
  title.value = "Piano lesson";
  add.requestSubmit();
  expect(sent[1]).toEqual({ type: "updateReminder", id: 8, title: "Piano lesson", dueMs: due });
});

test("focus highlights reminder", () => {
  const { root, r } = reminders();
  const list = { type: "reminders" as const, due: [reminder({ id: 1 })], upcoming: [reminder({ id: 2 })], done: [] };
  r.receive({ ...list, focus: 2 });
  const row = (id: number) => root.querySelector<HTMLElement>(`.reminder[data-id="${id}"]`)!;
  expect(row(2).classList.contains("focused")).toBe(true);
  expect(row(1).classList.contains("focused")).toBe(false);
  // A later update without focus keeps the highlight on the same reminder.
  r.receive({ ...list, focus: null });
  expect(row(2).classList.contains("focused")).toBe(true);
});

test("reminder_times_use_the_chosen_language", async () => {
  const { formatDate, initL10n } = await import("../shared/l10n");
  initL10n("es-AR");
  try {
    const { root, r } = reminders();
    const due = Date.UTC(2030, 0, 1, 12);
    r.receive({ type: "reminders", due: [reminder({ dueMs: due })], upcoming: [], done: [], focus: null });
    const time = root.querySelector(".reminder time")!.textContent;
    expect(time).toBe(formatDate(due, { weekday: "short", day: "numeric", month: "short", hour: "numeric", minute: "2-digit" }));
    expect(time).toMatch(/ene/);
  } finally {
    initL10n("en");
  }
});

test("a page link lets its title choose its direction", () => {
  const { root, r } = reminders();
  r.receive({ type: "reminders", due: [reminder({ id: 5, pageUrl: "https://a.test/y", pageTitle: "חדשות - ynet" })], upcoming: [], done: [], focus: null });
  expect(root.querySelector(".page-link")!.getAttribute("dir")).toBe("auto");
});
