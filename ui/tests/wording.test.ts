import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const uiRoot = resolve(__dirname, "..");

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (["node_modules", "tests", "dist"].includes(name)) return [];
    if (statSync(path).isDirectory()) return sources(path);
    return /\.(ts|html|ftl)$/.test(name) ? [path] : [];
  });
}

test("no page says adult site", () => {
  const files = sources(uiRoot);
  expect(files.length).toBeGreaterThan(10);
  for (const file of files) {
    expect(readFileSync(file, "utf8"), file).not.toMatch(/adult[ -](sites?|content|lists?)/i);
  }
  expect(files.some((f) => f.endsWith("en.ftl")), "the catalogues are checked too").toBe(true);
});

test("no Spanish page says adult site either", () => {
  for (const file of sources(uiRoot).filter((f) => /es(-AR|-ES)?\.ftl$/.test(f))) {
    expect(readFileSync(file, "utf8"), file).not.toMatch(/sitios? (para|de) adultos|contenido (para )?adultos/i);
  }
});
