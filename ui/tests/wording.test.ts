import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const uiRoot = resolve(__dirname, "..");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (["node_modules", "tests", "dist"].includes(name)) return [];
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(ts|html)$/.test(name) ? [path] : [];
  });
}

test("no page says adult site", () => {
  const files = sources(uiRoot);
  expect(files.length).toBeGreaterThan(10);
  for (const file of files) {
    expect(readFileSync(file, "utf8"), file).not.toMatch(/adult[ -](sites?|content|lists?)/i);
  }
});
