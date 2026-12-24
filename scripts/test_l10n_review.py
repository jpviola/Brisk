"""Tests for l10n_review.py: run with python -I -m unittest discover -s scripts -p "test_l10n*.py"."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import l10n_review  # noqa: E402

EN = "hello = Hello\nbye = Goodbye\nonly-en = Only in English\n"
ES = "hello = Hola\nbye = Adiós\nonly-en = Solo en inglés\n"
ES_AR = "hello = Hola, che\n"


class ReviewTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.write("ui/shared/l10n/en.ftl", EN)
        self.write("ui/shared/l10n/es.ftl", ES)
        self.write("ui/shared/l10n/es-AR.ftl", ES_AR)
        self.write("ui/shared/l10n/es-ES.ftl", "bye = Adiós, tío\n")
        self.write("installer/brisk-en.isl", "[CustomMessages]\nStartBrisk=Start Brisk\n")
        self.write("installer/brisk-es.isl", "[CustomMessages]\nStartBrisk=Iniciar Brisk\n")
        self.write("installer/README-portable.txt", "Brisk, portable copy\n")
        self.write("installer/README-portable-es.txt", "Brisk, copia portátil\n")
        self.write("data/l10n-reviewed.txt", "# header\n")

    def tearDown(self):
        self._tmp.cleanup()

    def write(self, rel, text, newline="\n"):
        path = self.root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.replace("\n", newline).encode("utf-8"))

    def problems(self):
        return l10n_review.check(self.root)

    def mark_all(self):
        for rel in l10n_review.REVIEWED:
            l10n_review.mark(self.root, rel, "2026-12-30")

    def test_all_marked_checks(self):
        self.mark_all()
        self.assertEqual(self.problems(), [])

    def test_mark_ignores_line_endings(self):
        self.mark_all()
        self.write("ui/shared/l10n/es.ftl", ES + "\n\n  ", newline="\r\n")
        self.write("ui/shared/l10n/en.ftl", EN, newline="\r\n")
        self.assertEqual(self.problems(), [])

    def test_mark_ignores_byte_order_mark(self):
        self.mark_all()
        self.write("installer/brisk-es.isl", "\ufeff[CustomMessages]\nStartBrisk=Iniciar Brisk\n", newline="\r\n")
        self.assertEqual(self.problems(), [])

    def test_spanish_edit_makes_mark_stale(self):
        self.mark_all()
        self.write("ui/shared/l10n/es-AR.ftl", "hello = Hola, chau\n")
        self.assertEqual([p for p, _ in self.problems()], ["ui/shared/l10n/es-AR.ftl"])

    def test_english_edit_makes_mark_stale(self):
        self.mark_all()
        self.write("ui/shared/l10n/en.ftl", EN.replace("Hello", "Hi there"))
        stale = [p for p, _ in self.problems()]
        self.assertIn("ui/shared/l10n/es.ftl", stale)
        self.assertIn("ui/shared/l10n/es-AR.ftl", stale)
        self.assertNotIn("ui/shared/l10n/es-ES.ftl", stale, "es-ES translates only bye")

    def test_installer_english_edit_makes_mark_stale(self):
        self.mark_all()
        self.write("installer/brisk-en.isl", "[CustomMessages]\nStartBrisk=Open Brisk\n")
        self.assertEqual([p for p, _ in self.problems()], ["installer/brisk-es.isl"])

    def test_missing_mark_fails_check(self):
        self.mark_all()
        lines = (self.root / "data/l10n-reviewed.txt").read_text(encoding="utf-8").splitlines()
        self.write("data/l10n-reviewed.txt", "\n".join(l for l in lines if "README-portable-es" not in l) + "\n")
        self.assertEqual(self.problems(), [("installer/README-portable-es.txt", "no reviewed mark")])

    def test_unrelated_english_edit_keeps_mark(self):
        self.mark_all()
        self.write("ui/shared/l10n/en.ftl", EN.replace("Only in English", "Just English"))
        stale = [p for p, _ in self.problems()]
        self.assertNotIn("ui/shared/l10n/es-AR.ftl", stale)
        self.assertIn("ui/shared/l10n/es.ftl", stale, "es translates only-en")

    def test_marking_again_replaces_the_line(self):
        self.mark_all()
        l10n_review.mark(self.root, "ui/shared/l10n/es.ftl", "2027-01-02")
        text = (self.root / "data/l10n-reviewed.txt").read_text(encoding="utf-8")
        self.assertEqual(text.count("ui/shared/l10n/es.ftl "), 1)
        self.assertIn("ui/shared/l10n/es.ftl 2027-01-02 sha256:", text)
        self.assertTrue(text.startswith("# header\n"), "the header stays")

    def test_multiline_message_is_one_counterpart(self):
        self.write("ui/shared/l10n/en.ftl", EN + "many =\n    { $n ->\n       *[other] { $n } things\n    }\n")
        self.write("ui/shared/l10n/es-ES.ftl", "many =\n    { $n ->\n       *[other] { $n } cosas\n    }\n")
        self.mark_all()
        self.write("ui/shared/l10n/en.ftl", EN + "many =\n    { $n ->\n       *[other] { $n } items\n    }\n")
        self.assertEqual([p for p, _ in self.problems()], ["ui/shared/l10n/es-ES.ftl"])


if __name__ == "__main__":
    unittest.main()
