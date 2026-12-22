import { tabLabel, truncate } from "../shared/format";
import { tab } from "./helpers";

test("empty title shows host", () => {
  expect(tabLabel(tab({ title: "", url: "https://news.ycombinator.com/item?id=1" }))).toBe("news.ycombinator.com");
});

test("newtab label", () => {
  expect(tabLabel(tab({ title: "", url: "brisk://newtab/" }))).toBe("New tab");
});

test("truncate long title", () => {
  const out = truncate("x".repeat(500), 60);
  expect(Array.from(out).length).toBe(60);
  expect(out.endsWith("…")).toBe(true);
});

test("emoji title kept intact", () => {
  const out = truncate("😀".repeat(10), 5);
  expect(Array.from(out)).toEqual(["😀", "😀", "😀", "😀", "…"]);
});
