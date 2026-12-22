import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { speedB } from "../shared/logo";

const uiRoot = resolve(__dirname, "..");
const brandCss = readFileSync(join(uiRoot, "shared/brand.css"), "utf8");

/** The value of a custom property in the first (light) :root block. */
function token(name: string): string {
  const m = brandCss.match(new RegExp(`--${name}:\\s*(#[0-9A-Fa-f]{6})`));
  if (!m) throw new Error(`--${name} not found`);
  return m[1].toUpperCase();
}

function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255).map((c) =>
    c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4,
  );
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

function cssFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (name === "node_modules" || name === "dist") return [];
    if (statSync(path).isDirectory()) return cssFiles(path);
    return name.endsWith(".css") ? [path] : [];
  });
}

describe("brand", () => {
  test("tokens match the spec", () => {
    const spec: Record<string, string> = {
      "brisk-teal": "#0FA38A",
      action: "#0B7F6C",
      pressed: "#086657",
      tint: "#E6F7F3",
      lime: "#C6F36A",
      ink: "#0B1220",
      graphite: "#151D2B",
      slate: "#2A3545",
      mist: "#DDE5EE",
      cloud: "#F6F8FA",
      white: "#FFFFFF",
      muted: "#5A6676",
      danger: "#C0392B",
      warning: "#B7791F",
      success: "#2E7D5B",
      "focus-light": "#0B7F6C",
      "focus-dark": "#C6F36A",
    };
    for (const [name, hex] of Object.entries(spec)) {
      expect(token(name), name).toBe(hex);
    }
  });

  test("text pairs meet contrast", () => {
    expect(contrast(token("ink"), token("cloud"))).toBeGreaterThanOrEqual(7);
    expect(contrast(token("muted"), token("white"))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(token("white"), token("action"))).toBeGreaterThanOrEqual(4.5);
    expect(contrast(token("mist"), token("graphite"))).toBeGreaterThanOrEqual(4.5);
  });

  test("no gradients", () => {
    for (const file of cssFiles(uiRoot)) {
      expect(readFileSync(file, "utf8"), file).not.toMatch(/gradient\(/);
    }
  });

  test("small logo has no notch", () => {
    expect(speedB(16).querySelector(".notch")).toBeNull();
    expect(speedB(48).querySelector(".notch")).not.toBeNull();
    expect(speedB(48).getAttribute("width")).toBe("48");
  });
});
