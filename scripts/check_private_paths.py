"""Fails when files about to be released contain this computer's personal folder paths.

    python -I scripts/check_private_paths.py FOLDER

Compilers write source paths into programs, and under C:/Users they carry the Windows user
name. Looks in every file for the user's folder and the repository's, with either slash,
doubled backslashes, any letter case, as plain text and as UTF-16. Exit 1 names each file.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def pattern(folders):
    """One bytes regex matching any of `folders`, however a compiler spells its path."""
    forms = []
    for folder in folders:
        # Without the drive: "Users\\name" also covers C:, c: and /c/.
        parts = [p for p in re.split(r"[\\/]+", str(folder)) if p and not p.endswith(":")]
        for codec in ("utf-8", "utf-16-le"):
            slash = b"(?:" + b"|".join(re.escape(s.encode(codec)) for s in ("\\\\", "\\", "/")) + b")"
            end = rb"(?![A-Za-z0-9_-])" if codec == "utf-8" else rb"(?![A-Za-z0-9_-]\x00)"
            forms.append(slash.join(re.escape(p.encode(codec)) for p in parts) + end)
    return re.compile(b"|".join(forms), re.IGNORECASE)


def find(folder, folders):
    """(file, number of paths) for every file under `folder` that holds one."""
    rx = pattern(folders)
    hits = []
    for path in sorted(Path(folder).rglob("*")):
        if path.is_file():
            n = sum(1 for _ in rx.finditer(path.read_bytes()))
            if n:
                hits.append((path, n))
    return hits


def main():
    if len(sys.argv) != 2 or not Path(sys.argv[1]).is_dir():
        print("usage: python -I scripts/check_private_paths.py FOLDER")
        return 2
    hits = find(sys.argv[1], [Path.home(), ROOT])
    for path, n in hits:
        print(f"{path}: {n} personal folder path(s)")
    if hits:
        print("Not releasable: these files show this computer's user name or folders.")
        return 1
    print("No personal folder paths.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
