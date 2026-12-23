import { setupTools } from "../topbar/tools";
import type { UiMessage } from "../shared/protocol";

function tools() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  const t = setupTools(root, (m) => sent.push(m));
  const button = (label: string) => root.querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`)!;
  return { root, t, sent, button };
}

test("tool buttons send TogglePanel and OpenTool", () => {
  const { sent, button } = tools();
  for (const label of ["Notes", "Reminders", "Draw", "PDF"]) {
    expect(button(label).title).toBe(label);
    expect(button(label).querySelector("svg")).not.toBeNull();
    button(label).click();
  }
  expect(sent).toEqual([
    { type: "togglePanel", tool: "notes" },
    { type: "togglePanel", tool: "reminders" },
    { type: "openTool", tool: "draw" },
    { type: "openTool", tool: "pdf" },
  ]);
});

test("selected state follows PanelState", () => {
  const { t, button } = tools();
  const pressed = (label: string) => button(label).getAttribute("aria-pressed");
  expect([pressed("Notes"), pressed("Reminders")]).toEqual(["false", "false"]);
  t.panelState("notes");
  expect(button("Notes").classList.contains("selected")).toBe(true);
  expect([pressed("Notes"), pressed("Reminders")]).toEqual(["true", "false"]);
  t.panelState("reminders");
  expect([pressed("Notes"), pressed("Reminders")]).toEqual(["false", "true"]);
  t.panelState(null);
  expect([pressed("Notes"), pressed("Reminders")]).toEqual(["false", "false"]);
  expect(button("Draw").hasAttribute("aria-pressed")).toBe(false);
});

test("reminders badge shows the missed or due count", () => {
  const { t, button } = tools();
  const reminders = button("Reminders");
  const badge = () => reminders.querySelector<HTMLElement>(".badge")!;
  expect(badge().hidden).toBe(true);
  t.reminderBadge(3);
  expect(badge().hidden).toBe(false);
  expect(badge().textContent).toBe("3");
  expect(reminders.getAttribute("aria-label")).toBe("Reminders, 3 missed or due");
  t.reminderBadge(120);
  expect(badge().textContent).toBe("99+");
  t.reminderBadge(0);
  expect(badge().hidden).toBe(true);
  expect(reminders.getAttribute("aria-label")).toBe("Reminders");
});

test("edit pdf button shows only for pdf tabs", () => {
  const { root, t, sent } = tools();
  const b = root.querySelector<HTMLButtonElement>("button.edit-pdf")!;
  expect(b.hidden).toBe(true);
  t.editPdf(true);
  expect(b.hidden).toBe(false);
  expect(b.textContent).toBe("Edit PDF");
  b.click();
  expect(sent.at(-1)).toEqual({ type: "editPdf" });
  t.editPdf(false);
  expect(b.hidden).toBe(true);
});
