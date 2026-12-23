import { setupPanel } from "../panel/panel";
import type { UiMessage } from "../shared/protocol";

function panel() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const p = setupPanel(root, (m) => sent.push(m));
  return { root, p, sent };
}

test("announces itself when ready", () => {
  const { sent } = panel();
  expect(sent).toEqual([{ type: "remindersReady" }, { type: "panelReady" }]);
});

test("shows notes or reminders per PanelState", () => {
  const { root, p } = panel();
  const notes = root.querySelector<HTMLElement>("[data-tool=notes]")!;
  const reminders = root.querySelector<HTMLElement>("[data-tool=reminders]")!;
  p.receive({ type: "panelState", open: "notes" });
  expect(notes.hidden).toBe(false);
  expect(reminders.hidden).toBe(true);
  expect(root.querySelector("h1")!.textContent).toBe("Notes");
  p.receive({ type: "panelState", open: "reminders" });
  expect(notes.hidden).toBe(true);
  expect(reminders.hidden).toBe(false);
  expect(root.querySelector("h1")!.textContent).toBe("Reminders");
});

test("ActivePage updates header", () => {
  const { root, p } = panel();
  p.receive({ type: "activePage", url: "https://www.example.com/a?b=1", title: "Example page" });
  expect(root.querySelector(".page-title")!.textContent).toBe("Example page");
  expect(root.querySelector(".page-site")!.textContent).toBe("www.example.com");
  p.receive({ type: "activePage", url: "https://untitled.test/", title: "" });
  expect(root.querySelector(".page-title")!.textContent).toBe("https://untitled.test/");
  p.receive({ type: "activePage", url: "brisk://newtab/", title: "New tab" });
  expect(root.querySelector(".page-title")!.textContent).toBe("New tab");
  expect(root.querySelector(".page-site")!.textContent).toBe("");
  p.receive({ type: "activePage", url: null, title: "" });
  expect(root.querySelector(".page-title")!.textContent).toBe("");
});
