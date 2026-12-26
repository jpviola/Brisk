// Checks on every catalogue file in ui/shared/l10n, so a new language is covered when its file lands.

const files = import.meta.glob("../shared/l10n/*.ftl", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** The word for "safe" the Lens badge must never use, by the code's language part. */
const NEVER: Record<string, RegExp> = {
  en: /safe/,
  es: /segur|safe/,
  pt: /segur|safe/,
  fr: /sûr|sans danger|safe/,
  de: /sicher|safe/,
  it: /sicur|safe/,
  ar: /آمن|safe/,
  he: /בטוח|safe/,
  zh: /安全|safe/,
  ja: /安全|safe/,
  ko: /안전|safe/,
};

/** Message id -> its text (the "id =" line and its indented continuation), lowercased. */
function lensMessages(ftl: string): [string, string][] {
  const found: [string, string][] = [];
  let current: [string, string] | undefined;
  for (const line of ftl.replace(/\r\n/g, "\n").split("\n")) {
    const m = /^([a-zA-Z][\w-]*)\s*=(.*)$/.exec(line);
    if (m) {
      current = m[1].startsWith("lens-") ? [m[1], m[2]] : undefined;
      if (current) found.push(current);
    } else if (current && /^\s+\S/.test(line)) {
      current[1] += " " + line.trim();
    } else {
      current = undefined;
    }
  }
  return found.map(([id, text]) => [id, text.toLowerCase()]);
}

/** Catalogues that hold only their differences from a base catalogue. */
const VARIANTS = ["es-AR", "es-ES", "pt-PT"];

const codes = Object.keys(files).map((path) => path.replace(/^.*\/(.+)\.ftl$/, "$1"));

test("the catalogue files are found", () => {
  expect(codes).toEqual(expect.arrayContaining(["en", "es", "es-AR", "es-ES"]));
});

test.each(codes)("no Lens message in %s.ftl says safe", (code) => {
  const never = NEVER[code.split("-")[0]];
  expect(never, `no never-word for ${code}: add one to NEVER`).toBeDefined();
  const messages = lensMessages(files[`../shared/l10n/${code}.ftl`]);
  // Variants hold only their differences; a complete catalogue has every Lens message.
  if (!VARIANTS.includes(code)) expect(messages.length).toBeGreaterThan(5);
  for (const [id, text] of messages) expect(text, `${code}.ftl ${id}`).not.toMatch(never);
});

/** Messages for Linux and school rooms (docs/superpowers/plans/2026-12-24-brisk-linux-schools.md, Task 3). */
const LINUX_AND_ROOM_IDS = [
  "lang-follow-system",
  "rust-pdf-no-downloads",
  "family-limits-linux",
  "blocked-ask-teacher",
  "blocked-lead-teacher",
  "blocked-allow-today",
  "pin-label-school",
  "family-enter-pin-school",
  "family-school-managed",
  "family-school-unreadable",
  "pin-room-hint",
  "school-file-age",
  "school-file-pin",
  "school-file-pin-again",
  "school-file-pin-mismatch",
  "school-file-pin-invalid",
  "school-file-written",
  "school-file-cant-write",
];

test.each(codes.filter((c) => c !== "en"))("linux_and_room_messages_exist_everywhere: %s", async (code) => {
  const { initL10n, t, currentLang } = await import("../shared/l10n");
  const args = { path: "/tmp/s.json", error: "denied" };
  initL10n("en");
  const english = Object.fromEntries(LINUX_AND_ROOM_IDS.map((id) => [id, t(id, args)]));
  initL10n(code);
  expect(currentLang()).toBe(code);
  for (const id of LINUX_AND_ROOM_IDS) {
    const text = t(id, args);
    expect(text, `${code}: ${id}`).not.toBe(english[id]);
    expect(text, `${code}: ${id}`).not.toBe(id);
  }
  initL10n("en");
});

test("the Downloads message no longer names Windows", async () => {
  const { initL10n, t } = await import("../shared/l10n");
  initL10n("en");
  expect(t("rust-pdf-no-downloads")).not.toMatch(/Windows/);
});
