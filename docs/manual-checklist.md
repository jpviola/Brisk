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

## Tabs and navigation

Driven with mouse and keyboard input on a 150% display. Test page for `target=_blank`:
`C:/brisk-build/manual/blank-check.html` (a large link to `https://example.org/` with `target="_blank"`, then a tall block).

| Check | Expected | Result (2026-12-22) |
|---|---|---|
| Start / + button | A new tab shows `brisk://newtab/` (placeholder until Task 12) | Pass |
| Type `example.com` + Enter | example.com loads; tab shows "Example Domain"; Back enabled, Forward disabled | Pass |
| Type `rust lang` + Enter | `https://duckduckgo.com/?q=rust+lang&kp=1`; DuckDuckGo shows "Safe search: strict"; tab shows its favicon | Pass |
| Back, then Forward | Back returns to the new-tab page (favicon cleared), Forward becomes enabled and returns to the results | Pass |
| Click a `target=_blank` link | example.org opens in a new active tab right after the current one | Pass |
| Switch back to the first tab | Page is shown as left (no reload in the log) | Pass |
| Drag the second tab onto the first | Order swaps | Pass |
| Close tabs with × until none are left | Each closes; closing the last one closes the window, all browsers close and the process exits | Pass |
| A scripted `link.click()` on `target=_blank` without a user gesture | Chromium's popup blocker stops it (no tab) | Observed |
