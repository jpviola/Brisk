"""Refresh Brisk's built-in UT1 blacklists (Universite Toulouse Capitole, CC BY-SA 4.0).

Run before a release:  python -I scripts/ut1_snapshot.py

Downloads four category archives from the university's official site into a new
temporary folder, takes only each archive's <category>/domains file, and writes
crates/brisk/assets/lists/open/ut1-<category>.txt with a credit header. It refuses to
write a list that shrank below half its current size. Plain HTTP is the site's own
download method; this runs at build time, never inside Brisk.
"""

import datetime
import pathlib
import re
import sys
import tarfile
import tempfile
import urllib.request

CATEGORIES = ["sect", "agressif", "dangerous_material", "astrology"]
URL = "http://dsi.ut-capitole.fr/blacklists/download/{cat}.tar.gz"
ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates" / "brisk" / "assets" / "lists" / "open"
LICENCE = "CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/)"


def count_domains(text):
    return sum(1 for line in text.splitlines() if line.strip() and not line.startswith("#"))


def fetch(cat, work):
    url = URL.format(cat=cat)
    archive = work / f"{cat}.tar.gz"
    request = urllib.request.Request(url, headers={"User-Agent": "Brisk-build (+https://github.com/jpviola/Brisk)"})
    with urllib.request.urlopen(request, timeout=60) as response, open(archive, "wb") as f:
        f.write(response.read(20 * 1024 * 1024))
    with tarfile.open(archive, "r:gz") as tar:
        member = tar.getmember(f"{cat}/domains")
        if not member.isfile():
            raise SystemExit(f"{cat}: {cat}/domains is not a file")
        data = tar.extractfile(member).read().decode("utf-8", "replace")
    domains = sorted({line.strip().lower() for line in data.splitlines() if re.fullmatch(r"[a-z0-9.-]+\.[a-z][a-z0-9-]*", line.strip().lower())})
    return url, domains


def main():
    today = datetime.date.today().isoformat()
    with tempfile.TemporaryDirectory(prefix="brisk-ut1-") as tmp:
        work = pathlib.Path(tmp)
        for cat in CATEGORIES:
            url, domains = fetch(cat, work)
            path = OUT / f"ut1-{cat}.txt"
            if path.exists():
                current = count_domains(path.read_text(encoding="utf-8"))
                if len(domains) * 2 < current:
                    raise SystemExit(f"{cat}: {len(domains)} domains, under half of the current {current}; not written")
            header = (
                f"# UT1 blacklists, category {cat}, Universite Toulouse Capitole (Fabrice Prigent), {LICENCE}\n"
                f"# fetched {today} from {url}\n"
            )
            path.write_text(header + "\n".join(domains) + "\n", encoding="utf-8", newline="\n")
            print(f"{cat}: {len(domains)} domains")
    notice = OUT / "NOTICE.txt"
    if notice.exists():
        text = notice.read_text(encoding="utf-8")
        text = re.sub(r"UT1 lists fetched \d{4}-\d{2}-\d{2}", f"UT1 lists fetched {today}", text)
        notice.write_text(text, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    sys.exit(main())
