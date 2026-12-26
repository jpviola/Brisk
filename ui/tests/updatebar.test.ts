import { setupUpdateBar } from "../topbar/updatebar";
import type { RustMessage, UiMessage } from "../shared/protocol";

function make() {
  const root = document.createElement("div");
  root.hidden = true;
  const sent: UiMessage[] = [];
  let resizes = 0;
  const bar = setupUpdateBar(root, (m) => sent.push(m), () => resizes++);
  const buttons = () => [...root.querySelectorAll("button")];
  const press = (label: string) => buttons().find((b) => b.textContent === label)!.click();
  return { root, sent, bar, buttons, press, resizes: () => resizes };
}

const available = (portable = false): RustMessage => ({ type: "updateAvailable", version: "0.2.0", notes: "Faster tabs.", portable });

test("available shows version, notes and two buttons", () => {
  const t = make();
  expect(t.bar.receive(available())).toBe(true);
  expect(t.root.hidden).toBe(false);
  expect(t.root.textContent).toContain("Brisk 0.2.0 is ready.");
  expect(t.root.textContent).toContain("Faster tabs.");
  expect(t.buttons().map((b) => b.textContent)).toEqual(["Update now", "Later"]);
});

test("update now sends updateNow", () => {
  const t = make();
  t.bar.receive(available());
  t.press("Update now");
  expect(t.sent).toEqual([{ type: "updateNow" }]);
});

test("later sends updateLater and hides the bar", () => {
  const t = make();
  t.bar.receive(available());
  t.press("Later");
  expect(t.sent).toEqual([{ type: "updateLater" }]);
  expect(t.root.hidden).toBe(true);
});

test("progress shows the percent", () => {
  const t = make();
  t.bar.receive(available());
  t.bar.receive({ type: "updateProgress", percent: 45 });
  expect(t.root.hidden).toBe(false);
  expect(t.root.textContent).toBe("Downloading the update… 45%");
  expect(t.buttons()).toHaveLength(0);
});

test("installing shows the administrator line", () => {
  const t = make();
  t.bar.receive({ type: "updateInstalling" });
  expect(t.root.textContent).toBe("Windows will ask for an administrator's permission to install it.");
  expect(t.buttons()).toHaveLength(0);
});

test("failure shows close", () => {
  const t = make();
  t.bar.receive(available());
  t.bar.receive({ type: "updateFailed" });
  expect(t.root.textContent).toContain("The update couldn't be downloaded. Brisk will try again later.");
  expect(t.buttons().map((b) => b.textContent)).toEqual(["Close"]);
  t.press("Close");
  expect(t.root.hidden).toBe(true);
  expect(t.sent).toEqual([]);
});

test("portable shows download", () => {
  const t = make();
  t.bar.receive(available(true));
  expect(t.root.textContent).toContain("Brisk 0.2.0 is ready.");
  expect(t.buttons().map((b) => b.textContent)).toEqual(["Download", "Later"]);
  t.press("Download");
  expect(t.sent).toEqual([{ type: "updateDownload" }]);
  expect(t.root.hidden).toBe(true);
});

test("resize is called on every show and hide", () => {
  const t = make();
  t.bar.receive(available());
  expect(t.resizes()).toBe(1);
  t.press("Later");
  expect(t.resizes()).toBe(2);
});

test("other messages are not handled", () => {
  const t = make();
  expect(t.bar.receive({ type: "showFind" })).toBe(false);
  expect(t.root.hidden).toBe(true);
});
