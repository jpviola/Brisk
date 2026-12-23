import { setupSetup } from "../setup/setup";
import type { UiMessage } from "../shared/protocol";
import { enterPin } from "./pin-helpers";

function page() {
  const sent: UiMessage[] = [];
  const root = document.createElement("div");
  const p = setupSetup(root, (m) => sent.push(m));
  return { root, sent, p };
}

test("age cards carry the spec copy", () => {
  const { root } = page();
  const text = root.textContent!;
  expect(text).toContain("A child under 13: blocks harmful sites, social media, chat with strangers, dating, cults, esoteric and pseudo-science sites.");
  expect(text).toContain("A teenager: blocks harmful sites, chat with strangers, dating, cults, esoteric and pseudo-science sites.");
  expect(text).toContain("Adults: blocks harmful sites: pornography, drug and weapons sales, terrorism and hate.");
});

test("age then pin sends setPin with ageGroup", () => {
  const { root, sent } = page();
  root.querySelector<HTMLButtonElement>('button.age[data-age="teen"]')!.click();
  enterPin(root, "2468");
  expect(sent).toEqual([]);
  enterPin(root, "2468");
  expect(sent).toEqual([{ type: "setPin", pin: "2468", ageGroup: "teen" }]);
});

test("mismatched pins show error and send nothing", () => {
  const { root, sent } = page();
  root.querySelector<HTMLButtonElement>('button.age[data-age="child"]')!.click();
  enterPin(root, "1111");
  enterPin(root, "2222");
  expect(sent).toEqual([]);
  expect(root.querySelector(".error")!.textContent).toContain("don't match");
  enterPin(root, "3333");
  enterPin(root, "3333");
  expect(sent).toEqual([{ type: "setPin", pin: "3333", ageGroup: "child" }]);
});

const PORTABLE_NOTE = "Portable copy: for adults and teachers. For a child, install Brisk and use Microsoft Family Safety.";

test("portable setup shows the note", () => {
  const root = document.createElement("div");
  setupSetup(root, () => {}, true);
  expect(root.querySelector(".portable-note")?.textContent).toBe(PORTABLE_NOTE);
});

test("installed setup has no note", () => {
  const { root } = page();
  expect(root.querySelector(".portable-note")).toBeNull();
  expect(root.textContent).not.toContain("Portable copy");
});
