"""Puts the Brisk icon into brisk.exe (Windows only).

brisk.exe is CEF's bootstrap.exe renamed, and it carries Windows' generic window icon, which
the title bar, the taskbar, Explorer and shortcuts all show. This replaces that icon group
with the brand PNGs in crates/brisk/assets/icon (PNG-compressed icon entries, Vista and later).

    python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe            # replace the icon
    python scripts/exe_icon.py C:/brisk-build/bundle/brisk.exe --check    # exit 1 unless it's Brisk's
    python scripts/exe_icon.py --ico release/tmp/brisk.ico                # an .ico for the installer

Run it after every bundle-cef-app run: that tool copies a fresh bootstrap.exe each time.
"""

import ctypes
import struct
import sys
from ctypes import wintypes
from pathlib import Path

ICON_DIR = Path(__file__).resolve().parent.parent / "crates" / "brisk" / "assets" / "icon"
SIZES = (16, 24, 32, 48, 64)
RT_ICON = 3
RT_GROUP_ICON = 14
LOAD_AS_DATAFILE = 0x00000002 | 0x00000020  # LOAD_LIBRARY_AS_DATAFILE | AS_IMAGE_RESOURCE

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.LoadLibraryExW.argtypes = [wintypes.LPCWSTR, wintypes.HANDLE, wintypes.DWORD]
k32.LoadLibraryExW.restype = ctypes.c_void_p
k32.FreeLibrary.argtypes = [ctypes.c_void_p]
k32.FindResourceExW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, wintypes.WORD]
k32.FindResourceExW.restype = ctypes.c_void_p
k32.LoadResource.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
k32.LoadResource.restype = ctypes.c_void_p
k32.LockResource.argtypes = [ctypes.c_void_p]
k32.LockResource.restype = ctypes.c_void_p
k32.SizeofResource.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
k32.SizeofResource.restype = wintypes.DWORD
NAME_CB = ctypes.WINFUNCTYPE(wintypes.BOOL, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p)
LANG_CB = ctypes.WINFUNCTYPE(wintypes.BOOL, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, wintypes.WORD, ctypes.c_void_p)
k32.EnumResourceNamesW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, NAME_CB, ctypes.c_void_p]
k32.EnumResourceLanguagesW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, LANG_CB, ctypes.c_void_p]
k32.BeginUpdateResourceW.argtypes = [wintypes.LPCWSTR, wintypes.BOOL]
k32.BeginUpdateResourceW.restype = ctypes.c_void_p
k32.UpdateResourceW.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, wintypes.WORD, ctypes.c_void_p, wintypes.DWORD]
k32.EndUpdateResourceW.argtypes = [ctypes.c_void_p, wintypes.BOOL]


def brand_pngs():
    """(size, png bytes) for each brand icon, checked against its IHDR."""
    out = []
    for size in SIZES:
        png = (ICON_DIR / f"brisk-{size}.png").read_bytes()
        w, h = struct.unpack(">II", png[16:24])
        if png[:8] != b"\x89PNG\r\n\x1a\n" or (w, h) != (size, size):
            raise SystemExit(f"brisk-{size}.png is not a {size}x{size} PNG")
        out.append((size, png))
    return out


def read_groups(exe):
    """{(group name, lang): [(icon id, icon bytes)]} for every icon group in `exe`."""
    h = k32.LoadLibraryExW(str(exe), None, LOAD_AS_DATAFILE)
    if not h:
        raise SystemExit(f"can't open {exe} (error {ctypes.get_last_error()})")
    try:
        names = []
        k32.EnumResourceNamesW(h, RT_GROUP_ICON, NAME_CB(lambda m, t, n, p: names.append(n) or True), None)
        groups = {}
        for name in names:
            if name is None or name >= 0x10000:
                raise SystemExit("named icon groups are not supported")
            langs = []
            k32.EnumResourceLanguagesW(h, RT_GROUP_ICON, name, LANG_CB(lambda m, t, n, l, p: langs.append(l) or True), None)
            for lang in langs:
                data = load(h, RT_GROUP_ICON, name, lang)
                _, _, count = struct.unpack_from("<HHH", data, 0)
                icons = []
                for i in range(count):
                    icon_id = struct.unpack_from("<H", data, 6 + i * 14 + 12)[0]
                    icons.append((icon_id, load(h, RT_ICON, icon_id, lang)))
                groups[(name, lang)] = icons
        return groups
    finally:
        k32.FreeLibrary(h)


def load(h, rtype, name, lang):
    res = k32.FindResourceExW(h, rtype, name, lang)
    if not res:
        return b""
    return ctypes.string_at(k32.LockResource(k32.LoadResource(h, res)), k32.SizeofResource(h, res))


def update(exe, deletes, adds):
    """Deletes then adds resources: lists of (type, name, lang) and (type, name, lang, bytes)."""
    h = k32.BeginUpdateResourceW(str(exe), False)
    if not h:
        raise SystemExit(f"can't update {exe} (error {ctypes.get_last_error()}); is Brisk running?")
    ok = True
    for rtype, name, lang in deletes:
        ok &= bool(k32.UpdateResourceW(h, rtype, name, lang, None, 0))
    for rtype, name, lang, data in adds:
        buf = ctypes.create_string_buffer(data, len(data))
        ok &= bool(k32.UpdateResourceW(h, rtype, name, lang, buf, len(data)))
    if not ok or not k32.EndUpdateResourceW(h, not ok):
        raise SystemExit(f"updating {exe} failed (error {ctypes.get_last_error()})")


def set_icon(exe):
    groups = read_groups(exe)
    if not groups:
        raise SystemExit(f"{exe} has no icon group to replace")
    # Windows shows the first group (lowest id): Brisk's icon takes its name and language.
    name, lang = min(groups)
    deletes = [(RT_GROUP_ICON, n, l) for (n, l) in groups]
    deletes += [(RT_ICON, icon_id, l) for (n, l), icons in groups.items() for icon_id, _ in icons]
    pngs = brand_pngs()
    header = struct.pack("<HHH", 0, 1, len(pngs))
    entries = b"".join(
        struct.pack("<BBBBHHIH", size % 256, size % 256, 0, 0, 1, 32, len(png), i + 1)
        for i, (size, png) in enumerate(pngs)
    )
    adds = [(RT_ICON, i + 1, lang, png) for i, (_, png) in enumerate(pngs)]
    adds.append((RT_GROUP_ICON, name, lang, header + entries))
    update(exe, deletes, adds)


def is_brisk_icon(exe):
    groups = read_groups(exe)
    if len(groups) != 1:
        return False
    icons = next(iter(groups.values()))
    return sorted(data for _, data in icons) == sorted(png for _, png in brand_pngs())


def ico_bytes():
    """An .ico file holding the brand PNGs (PNG-compressed entries, Vista and later)."""
    pngs = brand_pngs()
    header = struct.pack("<HHH", 0, 1, len(pngs))
    offset = len(header) + 16 * len(pngs)
    entries, data = b"", b""
    for size, png in pngs:
        entries += struct.pack("<BBBBHHII", size, size, 0, 0, 1, 32, len(png), offset + len(data))
        data += png
    return header + entries + data


def main():
    args = sys.argv[1:]
    if len(args) == 2 and args[0] == "--ico":
        Path(args[1]).write_bytes(ico_bytes())
        print(f"{args[1]}: Brisk icon file written ({', '.join(str(s) for s in SIZES)} px)")
        return
    if not args or args[0].startswith("-"):
        raise SystemExit(__doc__)
    exe = Path(args[0])
    if "--check" in args:
        ok = is_brisk_icon(exe)
        print(f"{exe}: {'Brisk icon' if ok else 'not the Brisk icon'}")
        sys.exit(0 if ok else 1)
    set_icon(exe)
    if not is_brisk_icon(exe):
        raise SystemExit(f"{exe}: the icon didn't take")
    print(f"{exe}: Brisk icon set ({', '.join(str(s) for s in SIZES)} px)")


if __name__ == "__main__":
    main()
