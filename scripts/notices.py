"""Writes THIRD-PARTY-NOTICES.txt: the licences of everything a Brisk release ships.

Usage (from the repo root, with CEF_PATH set as for cargo):
    python scripts/notices.py [--pdfium C:/brisk-build/pdfium] [--out THIRD-PARTY-NOTICES.txt]
    python3 scripts/notices.py --target x86_64-unknown-linux-gnu --pdfium ~/.local/share/pdfium --out FILE

It reads the Rust crates linked into brisk.exe from `cargo metadata`, the npm
packages bundled into the interface from `npm ls --omit=dev`, and the licence
files of PDFium from its download. Each licence text appears once, followed by
the packages it covers.
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WINDOWS_TARGET = "x86_64-pc-windows-msvc"
LINUX_TARGET = "x86_64-unknown-linux-gnu"
TARGET = WINDOWS_TARGET  # set from --target in main()
LICENSE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE|COPYRIGHT)([-_.].*)?$", re.I)

CEF_LICENSE = """\
Copyright (c) 2008-2020 Marshall A. Greenblatt. Portions Copyright (c)
2006-2009 Google Inc. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google Inc. nor the name Chromium Embedded
Framework nor the names of its contributors may be used to endorse
or promote products derived from this software without specific prior
written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
"""

# Excalidraw's drawing fonts, copied into the interface by vite.config.ts.
# The npm package carries no licence files for them; these are their published licences.
EXCALIDRAW_FONTS = [
    ("Virgil, Excalifont", "Excalidraw contributors", "SIL Open Font License 1.1"),
    ("Assistant", "The Assistant Project Authors", "SIL Open Font License 1.1"),
    ("Cascadia Code", "Microsoft Corporation", "SIL Open Font License 1.1"),
    ("Comic Shanns", "Shannon Miwa and contributors", "MIT"),
    ("Liberation Sans", "Red Hat, Inc.", "SIL Open Font License 1.1"),
    ("Lilita One", "Juan Montoreano", "SIL Open Font License 1.1"),
    ("Nunito", "The Nunito Project Authors", "SIL Open Font License 1.1"),
    ("Xiaolai", "lxgw (Xiaolai SC, based on Kose)", "SIL Open Font License 1.1"),
]


def run(cmd, cwd):
    # `npm ls` exits 1 when an override in package.json leaves a version outside the
    # range a package asks for; its JSON is still complete, so only an empty answer fails.
    done = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, encoding="utf-8",
                          shell=(os.name == "nt" and cmd[0] == "npm"))
    if done.returncode and not (cmd[0] == "npm" and done.stdout.strip()):
        sys.exit(f"{' '.join(cmd)} failed:\n{done.stderr}")
    return done.stdout


def license_texts(folder: Path):
    """The licence files at the top of a package folder, as (name, text) pairs."""
    out = []
    if not folder.is_dir():
        return out
    for f in sorted(folder.iterdir()):
        if f.is_file() and LICENSE_FILE.match(f.name):
            out.append((f.name, f.read_text(encoding="utf-8", errors="replace").strip()))
    return out


def rust_packages():
    meta = json.loads(run(["cargo", "metadata", "--format-version", "1",
                           "--filter-platform", TARGET], ROOT))
    pkgs = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    workspace = set(meta["workspace_members"])
    start = next(i for i in workspace if pkgs[i]["name"] == "brisk")
    seen, todo = set(), [start]
    while todo:
        cur = todo.pop()
        if cur in seen:
            continue
        seen.add(cur)
        for dep in nodes[cur]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    out = []
    for pid in seen - workspace:
        p = pkgs[pid]
        # Procedural macros run at build time; none of their code is in brisk.exe.
        if all("proc-macro" in t["kind"] for t in p["targets"]):
            continue
        out.append({
            "name": p["name"], "version": p["version"],
            "license": p.get("license") or "see licence text",
            "url": p.get("repository") or "",
            "texts": license_texts(Path(p["manifest_path"]).parent),
        })
    return sorted(out, key=lambda x: (x["name"], x["version"]))


def npm_packages():
    ui = ROOT / "ui"
    tree = json.loads(run(["npm", "ls", "--omit=dev", "--all", "--json", "--long"], ui))
    found = {}

    def walk(deps):
        for name, d in (deps or {}).items():
            key = (name, d.get("version", "?"))
            if key not in found:
                found[key] = d
                walk(d.get("dependencies"))

    walk(tree.get("dependencies"))
    out = []
    for (name, version), d in found.items():
        folder = Path(d.get("path") or ui / "node_modules" / name)
        pj = folder / "package.json"
        info = json.loads(pj.read_text(encoding="utf-8")) if pj.exists() else {}
        lic = info.get("license")
        if isinstance(lic, dict):
            lic = lic.get("type")
        repo = info.get("repository")
        if isinstance(repo, dict):
            repo = repo.get("url")
        out.append({"name": name, "version": version, "license": lic or "see licence text",
                    "url": repo or info.get("homepage") or "", "texts": license_texts(folder)})
    # Allo is a devDependency for npm, but its font files ship in the interface.
    allo = ui / "node_modules" / "allo-font"
    info = json.loads((allo / "package.json").read_text(encoding="utf-8"))
    out.append({"name": "allo-font", "version": info["version"], "license": "OFL-1.1",
                "url": "https://github.com/joshpuckett/allo", "texts": license_texts(allo)})
    return sorted(out, key=lambda x: (x["name"], x["version"]))


def key_of(text):
    return hashlib.sha1(re.sub(r"\s+", " ", text).strip().lower().encode()).hexdigest()


def grouped(packages):
    """Unique licence texts, each with the packages that carry it, plus packages with none."""
    groups, order, bare = {}, [], []
    for p in packages:
        if not p["texts"]:
            bare.append(p)
        for _, text in p["texts"]:
            k = key_of(text)
            if k not in groups:
                groups[k] = (text, [])
                order.append(k)
            label = f'{p["name"]} {p["version"]}'
            if label not in groups[k][1]:
                groups[k][1].append(label)
    return [groups[k] for k in order], bare


def package_list(packages):
    return "\n".join(f'  {p["name"]} {p["version"]}  ({p["license"]})  {p["url"]}'.rstrip()
                     for p in packages)


def section(title):
    return f"\n\n{'=' * 78}\n{title}\n{'=' * 78}\n"


def texts_block(packages):
    groups, bare = grouped(packages)
    parts = []
    for text, labels in groups:
        parts.append("-" * 78 + "\nUsed by: " + ", ".join(labels) + "\n\n" + text + "\n")
    if bare:
        parts.append("-" * 78 + "\nThese packages carry no licence file of their own; they are "
                     "used under the licence named beside them, whose standard text appears "
                     "above:\n" + package_list(bare) + "\n")
    return "\n".join(parts)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pdfium", default="C:/brisk-build/pdfium")
    ap.add_argument("--out", default=str(ROOT / "THIRD-PARTY-NOTICES.txt"))
    ap.add_argument("--target", default=WINDOWS_TARGET, choices=[WINDOWS_TARGET, LINUX_TARGET])
    args = ap.parse_args()
    global TARGET
    TARGET = args.target
    linux = TARGET == LINUX_TARGET
    # The Linux package ships the app as brisk and PDFium as libpdfium.so, and no Inno Setup.
    exe, pdfium_lib = ("brisk", "libpdfium.so") if linux else ("brisk.exe", "pdfium.dll")

    rust = rust_packages()
    npm = npm_packages()
    pdfium = Path(args.pdfium)
    pdfium_texts = license_texts(pdfium) + [
        (f.name, f.read_text(encoding="utf-8", errors="replace").strip())
        for f in sorted((pdfium / "licenses").glob("*"))
        if f.is_file() and f.suffix in (".txt", ".md", ".ijg")
    ]
    if not pdfium_texts:
        sys.exit(f"No PDFium licence files in {pdfium}")

    out = ["Brisk: third-party notices",
           "",
           "Brisk includes the software listed below. Each part keeps its own licence.",
           "Contents: 1. Chromium Embedded Framework and Chromium  2. PDFium",
           "3. The HaGeZi blocklist  4. Fonts  5. Interface libraries (npm)  6. Rust crates",
           "7. Open blocklists and the Brisk blocked-sites list",
           "8. EasyList, EasyPrivacy and EasyList Spanish"]
    if not linux:
        out.append("9. Inno Setup Simplified Chinese messages")

    out.append(section("1. Chromium Embedded Framework (CEF) and Chromium"))
    out.append("Brisk is built on CEF (https://bitbucket.org/chromiumembedded/cef), BSD-3-Clause:\n")
    out.append(CEF_LICENSE)
    out.append("\nChromium and the libraries it includes are listed with their licences in "
               f"CREDITS.html, next to {exe}.\n")

    out.append(section(f"2. PDFium (the PDF tools' engine, {pdfium_lib})"))
    out.append("PDFium, chromium/8218 build from https://github.com/bblanchon/pdfium-binaries.\n"
               "PDFium itself is BSD-3-Clause; the libraries it includes follow.\n")
    for name, text in pdfium_texts:
        out.append("-" * 78 + f"\n{name}\n\n{text}\n")

    out.append(section("3. The HaGeZi NSFW blocklist"))
    out.append("blocklist-snapshot.txt is the HaGeZi NSFW DNS blocklist "
               "(https://github.com/hagezi/dns-blocklists), GPL-3.0. It ships unmodified as a "
               f"separate data file; see blocklist-NOTICE.txt next to {exe}.\n")

    out.append(section("4. Fonts"))
    out.append("Allo (the interface font): SIL Open Font License 1.1; its full text is in "
               "section 5 under allo-font.\n\nExcalidraw's drawing fonts, in the drawing board:\n")
    for fam, owner, lic in EXCALIDRAW_FONTS:
        out.append(f"  {fam}  Copyright (c) {owner}  ({lic})")
    out.append("\nThe SIL Open Font License 1.1: https://openfontlicense.org/open-font-license-official-text/"
               "\nThe MIT licence text appears in section 5.\n")

    out.append(section("5. Interface libraries (npm)"))
    out.append(package_list(npm) + "\n")
    out.append(texts_block(npm))

    out.append(section(f"6. Rust crates linked into {exe}"))
    out.append(package_list(rust) + "\n")
    out.append(texts_block(rust))

    out.append(section("7. Open blocklists and the Brisk blocked-sites list"))
    out.append((ROOT / "crates/brisk/assets/lists/open/NOTICE.txt").read_text(encoding="utf-8"))

    out.append(section("8. EasyList, EasyPrivacy and EasyList Spanish"))
    out.append((ROOT / "crates/brisk/assets/lists/shield/NOTICE.txt").read_text(encoding="utf-8"))

    if not linux:
        out.append(section("9. Inno Setup Simplified Chinese messages"))
        out.append((ROOT / "installer/ChineseSimplified-NOTICE.txt").read_text(encoding="utf-8"))

    Path(args.out).write_text("\n".join(out).rstrip() + "\n", encoding="utf-8", newline="\n")
    print(f"Wrote {args.out}: {len(rust)} Rust crates, {len(npm)} npm packages, "
          f"{len(pdfium_texts)} PDFium licence files")


if __name__ == "__main__":
    main()
