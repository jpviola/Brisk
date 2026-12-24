"""The owner's review of Brisk's Spanish.

    python -I scripts/l10n_review.py <path>   show what changed since the file's last review,
                                              then mark it reviewed today
    python -I scripts/l10n_review.py --check  exit 1 naming each file not reviewed as it stands

A mark is one line in data/l10n-reviewed.txt: "<path> <YYYY-MM-DD> sha256:<hex>". The hash covers
the file's text and the English text it translates, with CRLF read as LF, any byte-order mark and
trailing whitespace at the end dropped. So saving in Notepad keeps a mark, and any real change to the Spanish, or to
the English it translates, needs a new review. A release bundle refuses a missing or stale mark.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import re
import subprocess
import sys
from pathlib import Path

MARKS = "data/l10n-reviewed.txt"
EN_FTL = "ui/shared/l10n/en.ftl"

# Each reviewed file and the English file it translates.
REVIEWED: dict[str, str] = {
    "ui/shared/l10n/es.ftl": EN_FTL,
    "ui/shared/l10n/es-AR.ftl": EN_FTL,
    "ui/shared/l10n/es-ES.ftl": EN_FTL,
    "installer/brisk-es.isl": "installer/brisk-en.isl",
    "installer/README-portable-es.txt": "installer/README-portable.txt",
}

MESSAGE = re.compile(r"^([a-zA-Z][a-zA-Z0-9_-]*)\s*=")


def normalise(text: str) -> str:
    return text.lstrip("\ufeff").replace("\r\n", "\n").rstrip()


def read(root: Path, rel: str) -> str:
    return normalise((root / rel).read_text(encoding="utf-8"))


def messages(ftl: str) -> dict[str, str]:
    """Fluent messages by id: the "id =" line and its indented continuation lines."""
    found: dict[str, str] = {}
    current: list[str] | None = None
    for line in ftl.split("\n"):
        m = MESSAGE.match(line)
        if m:
            current = [line.rstrip()]
            found[m.group(1)] = ""
            last = m.group(1)
        elif current is not None and line[:1] in (" ", "\t") and line.strip():
            current.append(line.rstrip())
        else:
            current = None
            continue
        found[last] = "\n".join(current)
    return found


def english_for(root: Path, rel: str) -> str:
    """The English a reviewed file translates: for a catalogue, only the messages it has."""
    english = read(root, REVIEWED[rel])
    if not rel.endswith(".ftl"):
        return english
    en = messages(english)
    return "\n".join(en.get(mid, "") for mid in messages(read(root, rel)))


def digest(root: Path, rel: str) -> str:
    joined = read(root, rel) + "\n\0\n" + english_for(root, rel)
    return hashlib.sha256(joined.encode("utf-8")).hexdigest()


def marks(root: Path) -> dict[str, tuple[str, str]]:
    """Path -> (date, hex) from the marks file."""
    found: dict[str, tuple[str, str]] = {}
    path = root / MARKS
    if not path.exists():
        return found
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) == 3 and not line.lstrip().startswith("#") and parts[2].startswith("sha256:"):
            found[parts[0]] = (parts[1], parts[2][len("sha256:"):])
    return found


def check(root: Path) -> list[tuple[str, str]]:
    """Every reviewed file whose mark is missing or stale, with the reason."""
    have = marks(root)
    problems = []
    for rel in REVIEWED:
        if rel not in have:
            problems.append((rel, "no reviewed mark"))
        elif have[rel][1] != digest(root, rel):
            problems.append((rel, f"changed since its review on {have[rel][0]}"))
    return problems


def mark(root: Path, rel: str, date: str) -> None:
    """Writes or replaces rel's line in the marks file; the header and other lines stay."""
    path = root / MARKS
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    lines = [l for l in lines if l.lstrip().startswith("#") or l.split()[:1] != [rel]]
    lines.append(f"{rel} {date} sha256:{digest(root, rel)}")
    path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


def show_changes(root: Path, rel: str) -> None:
    """Prints the Spanish and English lines changed since the last mark, or the whole file."""
    previous = marks(root).get(rel)
    files = [rel, REVIEWED[rel]]
    if previous:
        try:
            base = subprocess.run(
                ["git", "-C", str(root), "rev-list", "-1", f"--before={previous[0]} 23:59:59", "HEAD"],
                capture_output=True, text=True, check=True,
            ).stdout.strip()
            if base:
                diff = subprocess.run(
                    ["git", "-C", str(root), "diff", base, "--", *files],
                    capture_output=True, text=True, encoding="utf-8", check=True,
                ).stdout
                print(f"Changes since the review on {previous[0]}:\n")
                print(diff or "(no changes in git; the file differs only in your working copy)")
                return
        except (OSError, subprocess.CalledProcessError):
            pass
    print(f"{rel} (never reviewed): the whole file.\n")
    print(read(root, rel))


def main(argv: list[str]) -> int:
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("path", nargs="?", help="a reviewed file, for example ui/shared/l10n/es.ftl")
    parser.add_argument("--check", action="store_true", help="exit 1 if any mark is missing or stale")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    root = Path(args.root)
    if args.check:
        problems = check(root)
        for rel, why in problems:
            print(f"{rel}: the Spanish isn't reviewed (run python -I scripts/l10n_review.py {rel})")
            print(f"  {why}")
        return 1 if problems else 0
    if not args.path:
        parser.error("give a path or --check")
    rel = args.path.replace("\\", "/")
    if rel not in REVIEWED:
        parser.error(f"not a reviewed file: {rel} (one of: {', '.join(REVIEWED)})")
    show_changes(root, rel)
    today = datetime.date.today().isoformat()
    mark(root, rel, today)
    print(f"\nMarked {rel} as reviewed on {today}.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
