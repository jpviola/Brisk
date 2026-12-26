"""Tests for check_private_paths.py: python scripts/test_check_private_paths.py"""
import tempfile
import unittest
from pathlib import Path

import check_private_paths as c

HOME = r"C:\Users\ana"


class FindTest(unittest.TestCase):
    def hits(self, data):
        with tempfile.TemporaryDirectory() as d:
            sub = Path(d) / "sub"
            sub.mkdir()
            (sub / "x.dll").write_bytes(data)
            return [n for _, n in c.find(d, [HOME])]

    def test_every_spelling_is_found(self):
        for text in (r"C:\Users\ana\.cargo\a.rs", "c:/users/ANA/.cargo/a.rs", r"C:\\Users\\ana\\a.rs", r"C:\Users\ana/.local"):
            self.assertEqual(self.hits(b"\x00\x01" + text.encode() + b"\x00"), [1], text)
            self.assertEqual(self.hits(b"\x01" + text.encode("utf-16-le") + b"\x00\x00"), [1], text)

    def test_other_folders_are_fine(self):
        for text in (r"C:\brisk-build\cargo\a.rs", r"C:\Users\anabel\a.rs", "/home/runner/ana", r"C:\Users\Public"):
            self.assertEqual(self.hits(text.encode()), [], text)
            self.assertEqual(self.hits(text.encode("utf-16-le")), [], text)


if __name__ == "__main__":
    unittest.main()
