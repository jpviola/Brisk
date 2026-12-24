"""The review of Brisk's translations: the owner's for Spanish, a native reviewer's for the rest.

    python -I scripts/l10n_review.py <path> [--reviewer <handle>]
                                     show what changed since the file's last review, then mark it
                                     reviewed today (by the owner, or by the reviewer named)
    python -I scripts/l10n_review.py --check         exit 1 naming each required (Spanish) file not
                                                     reviewed as it stands
    python -I scripts/l10n_review.py --write-status  rewrite ui/shared/l10n/status.txt and print
                                                     which languages ship
    python -I scripts/l10n_review.py --inno-defines  the ISCC /D defines of the shipped languages
    python -I scripts/l10n_review.py --readmes       the portable READMEs of the shipped languages

A mark is one line in data/l10n-reviewed.txt: "<path> <YYYY-MM-DD> sha256:<hex> [<reviewer>]"; a
line without a reviewer is the owner's. The hash covers the file's text and the English text it
translates, with CRLF read as LF, any byte-order mark and trailing whitespace at the end dropped.
So saving in Notepad keeps a mark, and any real change to the translation, or to the English it
translates, needs a new review.

A language ships when every file it uses (the catalogues of its chain, its installer file and its
README) has a current mark. English always ships. Spanish is required: a release bundle refuses a
missing or stale Spanish mark. Any other language without a current review is left out of a release.
The reviewer handle is public (the repository is), so a short handle or initials, never an email.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import re
import subprocess
import sys
from pathlib import Path
from typing import NamedTuple

MARKS = "data/l10n-reviewed.txt"
STATUS = "ui/shared/l10n/status.txt"
EN_FTL = "ui/shared/l10n/en.ftl"
EN_ISL = "installer/brisk-en.isl"
EN_README = "installer/README-portable.txt"
OWNER = "owner"
HANDLE = re.compile(r"^[A-Za-z0-9._-]{1,32}$")


class Language(NamedTuple):
    chain: list[str]  # catalogue codes, most specific first, without "en"
    isl: str  # installer messages
    readme: str  # portable README
    inno: str | None  # the [Languages] Name; None rides on its base's entry
    extra: tuple[str, ...] = ()  # other files it needs, each reviewed against itself


def _lang(chain: list[str], isl: str, readme: str, inno: str | None, extra: tuple[str, ...] = ()) -> Language:
    return Language(chain, f"installer/brisk-{isl}.isl", f"installer/README-portable-{readme}.txt", inno, extra)


# Every translation, in the language selector's order (English is the source, always shipped).
LANGUAGES: dict[str, Language] = {
    "es": _lang(["es"], "es", "es", "spanish"),
    "es-AR": _lang(["es-AR", "es"], "es", "es", None),
    "es-ES": _lang(["es-ES", "es"], "es", "es", None),
    "pt-BR": _lang(["pt-BR"], "pt-BR", "pt-BR", "brazilianportuguese"),
    "pt-PT": _lang(["pt-PT", "pt-BR"], "pt-PT", "pt-BR", "portuguese"),
    "fr": _lang(["fr"], "fr", "fr", "french"),
    "de": _lang(["de"], "de", "de", "german"),
    "it": _lang(["it"], "it", "it", "italian"),
    "ar": _lang(["ar"], "ar", "ar", "arabic"),
    "he": _lang(["he"], "he", "he", "hebrew"),
    "zh-Hans": _lang(["zh-Hans"], "zh-Hans", "zh-Hans", "chinesesimplified", extra=("installer/ChineseSimplified.isl",)),
    "ja": _lang(["ja"], "ja", "ja", "japanese"),
    "ko": _lang(["ko"], "ko", "ko", "korean"),
}

# A release is refused unless these are reviewed as they stand.
REQUIRED = ("es", "es-AR", "es-ES")


def files_for(code: str) -> list[str]:
    """The files a language uses: its chain's catalogues, its installer file, its README and any extra."""
    lang = LANGUAGES[code]
    found = [f"ui/shared/l10n/{c}.ftl" for c in lang.chain] + [lang.isl, lang.readme, *lang.extra]
    return list(dict.fromkeys(found))


def _english_source(rel: str) -> str:
    if rel.endswith(".ftl"):
        return EN_FTL
    return EN_ISL if rel.endswith(".isl") else EN_README


_EXTRA = {rel for lang in LANGUAGES.values() for rel in lang.extra}

# Each reviewed file and the English file it translates (an extra file stands for itself).
REVIEWED: dict[str, str] = {rel: rel if rel in _EXTRA else _english_source(rel)
                            for code in LANGUAGES for rel in files_for(code)}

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


def marks(root: Path) -> dict[str, tuple[str, str, str]]:
    """Path -> (date, hex, reviewer) from the marks file; a line without a reviewer is the owner's."""
    found: dict[str, tuple[str, str, str]] = {}
    path = root / MARKS
    if not path.exists():
        return found
    for line in path.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) in (3, 4) and not line.lstrip().startswith("#") and parts[2].startswith("sha256:"):
            reviewer = parts[3] if len(parts) == 4 else OWNER
            found[parts[0]] = (parts[1], parts[2][len("sha256:"):], reviewer)
    return found


def problems_in(root: Path, files: list[str]) -> list[tuple[str, str]]:
    """Each of `files` whose mark is missing or stale (or whose file is missing), with the reason."""
    have = marks(root)
    problems = []
    for rel in files:
        if not (root / rel).exists():
            problems.append((rel, "the file is missing"))
        elif rel not in have:
            problems.append((rel, "no reviewed mark"))
        elif have[rel][1] != digest(root, rel):
            problems.append((rel, f"changed since its review on {have[rel][0]}"))
    return problems


def check(root: Path) -> list[tuple[str, str]]:
    """Every file of a required language whose mark is missing or stale, with the reason."""
    files = list(dict.fromkeys(rel for code in REQUIRED for rel in files_for(code)))
    return problems_in(root, files)


def status(root: Path) -> dict[str, bool]:
    """Language code -> shipped: every file it uses has a current mark."""
    return {code: not problems_in(root, files_for(code)) for code in LANGUAGES}


def status_text(root: Path) -> str:
    """The contents of ui/shared/l10n/status.txt, which Brisk reads to hide drafts in a release."""
    head = (
        "# Generated by scripts/l10n_review.py from data/l10n-reviewed.txt. Do not edit.\n"
        "# <code> shipped|draft: shipped means every file the language uses has a current review.\n"
    )
    return head + "".join(f"{code} {'shipped' if ok else 'draft'}\n" for code, ok in status(root).items())


def write_status(root: Path) -> None:
    path = root / STATUS
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(status_text(root).encode("utf-8"))


def inno_id(code: str) -> str:
    """"pt-BR" -> "PtBR", "fr" -> "Fr": the part after "Lang" in an ISCC define."""
    return "".join(part[:1].upper() + part[1:] for part in code.split("-"))


def mark(root: Path, rel: str, date: str, reviewer: str = OWNER) -> None:
    """Writes or replaces rel's line in the marks file (the header and other lines stay), then
    rewrites the status file."""
    path = root / MARKS
    lines = path.read_text(encoding="utf-8").splitlines() if path.exists() else []
    lines = [l for l in lines if l.lstrip().startswith("#") or l.split()[:1] != [rel]]
    line = f"{rel} {date} sha256:{digest(root, rel)}"
    lines.append(line if reviewer == OWNER else f"{line} {reviewer}")
    path.write_bytes(("\n".join(lines) + "\n").encode("utf-8"))
    write_status(root)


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
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("path", nargs="?", help="a reviewed file, for example ui/shared/l10n/es.ftl")
    parser.add_argument("--check", action="store_true", help="exit 1 if a required (Spanish) mark is missing or stale")
    parser.add_argument("--write-status", action="store_true", help="rewrite the status file and print what ships")
    parser.add_argument("--inno-defines", action="store_true", help="print the ISCC defines of the shipped languages")
    parser.add_argument("--readmes", action="store_true", help="print the portable READMEs of the shipped languages")
    parser.add_argument("--reviewer", default=OWNER, help="the reviewer's public handle or initials (default: owner)")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent), help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    root = Path(args.root)
    if args.check:
        problems = check(root)
        for rel, why in problems:
            print(f"{rel}: the Spanish isn't reviewed (run python -I scripts/l10n_review.py {rel})")
            print(f"  {why}")
        return 1 if problems else 0
    shipped = [code for code, ok in status(root).items() if ok]
    if args.write_status:
        write_status(root)
        print("Shipping: " + ", ".join(["en", *shipped]))
        left = [code for code in LANGUAGES if code not in shipped]
        print("Left out (no current review): " + (", ".join(left) or "none"))
        return 0
    if args.inno_defines:
        for code in shipped:
            if LANGUAGES[code].inno:
                print(f"/DLang{inno_id(code)}")
        return 0
    if args.readmes:
        for readme in dict.fromkeys(LANGUAGES[code].readme for code in shipped):
            print(readme)
        return 0
    if not args.path:
        parser.error("give a path, --check, --write-status, --inno-defines or --readmes")
    if not HANDLE.match(args.reviewer):
        parser.error("--reviewer takes a short public handle or initials (letters, digits, . _ -), never an email")
    rel = args.path.replace("\\", "/")
    if rel not in REVIEWED:
        parser.error(f"not a reviewed file: {rel} (one of: {', '.join(REVIEWED)})")
    show_changes(root, rel)
    today = datetime.date.today().isoformat()
    mark(root, rel, today, reviewer=args.reviewer)
    who = "" if args.reviewer == OWNER else f" by {args.reviewer}"
    print(f"\nMarked {rel} as reviewed on {today}{who}.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
