"""Refresh Brisk's built-in Shield lists (EasyList, EasyPrivacy, EasyList Spanish).

Run before a release:  python -I scripts/shield_snapshot.py

Downloads each list over HTTPS and writes it byte for byte into
crates/brisk/assets/lists/shield/, then writes NOTICE.txt with each list's name,
address, version and licence. It refuses to write a list that shrank below half its
current size. This runs at build time, never inside Brisk.
"""

import pathlib
import re
import sys
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "brisk" / "assets" / "lists" / "shield"
LISTS = [
    ("easylist.txt", "EasyList", "https://easylist.to/easylist/easylist.txt"),
    ("easyprivacy.txt", "EasyPrivacy", "https://easylist.to/easylist/easyprivacy.txt"),
    ("easylist-spanish.txt", "EasyList Spanish",
     "https://easylist-downloads.adblockplus.org/easylistspanish.txt"),
]
EASYLIST_LICENCE = (
    "EasyList, EasyPrivacy and EasyList Spanish are written by The EasyList authors\n"
    "(https://easylist.to/); each list's header points to the EasyList licence. They\n"
    "are dual licensed under the GNU General Public License version 3 and the Creative\n"
    "Commons Attribution-ShareAlike 3.0 Unported licence, at the user's choice.\n"
    "Brisk uses them under GPL-3.0. https://easylist.to/pages/licence.html\n"
)


def rule_count(text):
    return sum(1 for line in text.splitlines()
               if line.strip() and not line.startswith("!") and not line.startswith("["))


def header(text, key):
    m = re.search(rf"^!\s*{key}\s*:\s*(.+)$", text, re.MULTILINE | re.IGNORECASE)
    return m.group(1).strip() if m else "(not stated)"


def licence_lines(text):
    lines = [l for l in text.splitlines()[:40] if l.startswith("!")]
    return [l for l in lines if re.search(r"licen[cs]e|gpl|creative|cc[ -]by", l, re.IGNORECASE)]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    notice = ["Brisk Shield lists",
              "",
              "Brisk blocks ads and trackers with these filter lists. They ship unmodified as",
              "separate data files and are refreshed weekly from the addresses below.",
              ""]
    for file, name, url in LISTS:
        req = urllib.request.Request(url, headers={"User-Agent": "Brisk-list-snapshot"})
        with urllib.request.urlopen(req, timeout=60) as resp:
            data = resp.read()
        text = data.decode("utf-8")
        count = rule_count(text)
        target = OUT / file
        if target.exists():
            old = rule_count(target.read_text(encoding="utf-8"))
            if count * 2 < old:
                sys.exit(f"{name}: {count} rules, below half of the current {old}; not written")
        target.write_bytes(data)
        version = header(text, "Version")
        print(f"{name}: version {version}, last modified {header(text, 'Last modified')}, "
              f"{count} rules")
        lic = licence_lines(text)
        for line in lic:
            print(f"  licence line: {line}")
        notice += [f"{name} ({file})", f"  {url}", f"  Version {version}, {count} rules"]
        notice += [f"  Header: {line}" for line in lic] or ["  Header: no licence line"]
        notice.append("")
    notice.append(EASYLIST_LICENCE)
    (OUT / "NOTICE.txt").write_text("\n".join(notice), encoding="utf-8", newline="\n")
    print(f"Wrote {OUT / 'NOTICE.txt'}")


if __name__ == "__main__":
    main()
