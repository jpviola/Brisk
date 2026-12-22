# Manual checklist (Windows 11)

Build: `npm run build` in `ui/`, then `. .\scripts\dev-env.ps1` and
`C:/brisk-build/tools/bin/bundle-cef-app.exe brisk -o C:/brisk-build/bundle`. Run
`C:/brisk-build/bundle/brisk.exe`. The development log is `C:/brisk-build/brisk.log`.

## Bridge and internal pages

Test page (`C:/brisk-build/manual/bridge-check.html`): it records `typeof window.brisk`, clicks a
link to `brisk://ui/` after 0.5 s, then goes to `https://example.com/?brisk=<type>` after 2 s.
Run with `brisk.exe --start-url=file:///C:/brisk-build/manual/bridge-check.html` (debug builds only).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Top bar renders from `brisk://ui/` | Tab row, address bar, back/forward/reload; log shows `ui message: Ready` and `load end 200 ... brisk://ui/` | Pass (dark theme followed Windows) |
| Typing in the address bar | Log shows `Suggest { text: "e" }`, `"ex"`, `"exa"` | Pass |
| `window.brisk` in web content | Log shows `https://example.com/?brisk=undefined` | Pass |
| Web page link to `brisk://ui/` | Log shows `blocked Content navigation to brisk://ui/`; page stays | Pass |
