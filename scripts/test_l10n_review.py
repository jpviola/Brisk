"""Tests for l10n_review.py: run with python -I -m unittest discover -s scripts -p "test_l10n*.py"."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import l10n_review  # noqa: E402

EN = "hello = Hello\nbye = Goodbye\nonly-en = Only in English\n"
ES = "hello = Hola\nbye = Adiós\nonly-en = Solo en inglés\n"
ES_AR = "hello = Hola, che\n"
EASTERN = ("ar", "he", "zh-Hans", "ja", "ko")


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
        # Stand-ins for the new languages' files.
        self.write("ui/shared/l10n/pt-BR.ftl", "hello = Olá\nbye = Tchau\nonly-en = Só em inglês\n")
        self.write("ui/shared/l10n/pt-PT.ftl", "bye = Adeus\n")
        for code in ("fr", "de", "it"):
            self.write(f"ui/shared/l10n/{code}.ftl", f"hello = {code}\nbye = {code}\nonly-en = {code}\n")
        for code in ("pt-BR", "pt-PT", "fr", "de", "it"):
            self.write(f"installer/brisk-{code}.isl", f"[CustomMessages]\nStartBrisk={code}\n")
        for code in ("pt-BR", "fr", "de", "it"):
            self.write(f"installer/README-portable-{code}.txt", f"Brisk {code}\n")
        for code in EASTERN:
            self.write(f"ui/shared/l10n/{code}.ftl", f"hello = {code}\nbye = {code}\nonly-en = {code}\n")
            self.write(f"installer/brisk-{code}.isl", f"[CustomMessages]\nStartBrisk={code}\n")
            self.write(f"installer/README-portable-{code}.txt", f"Brisk {code}\n")
        self.write("installer/ChineseSimplified.isl", "[LangOptions]\nLanguageName=zh\n")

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

    def mark_language(self, code, reviewer="owner"):
        for rel in l10n_review.files_for(code):
            l10n_review.mark(self.root, rel, "2026-12-30", reviewer=reviewer)

    def write_marks(self, *lines):
        self.write("data/l10n-reviewed.txt", "# header\n" + "".join(l + "\n" for l in lines))

    def marks_text(self):
        return (self.root / "data/l10n-reviewed.txt").read_text(encoding="utf-8")

    def run_cli(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = l10n_review.main([*args, "--root", str(self.root)])
        self.assertEqual(code, 0)
        return out.getvalue()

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

    def test_reviewer_is_recorded(self):
        l10n_review.mark(self.root, "ui/shared/l10n/es.ftl", "2027-01-02", reviewer="mb")
        self.assertTrue(self.marks_text().splitlines()[-1].endswith(" mb"))
        self.assertEqual(l10n_review.marks(self.root)["ui/shared/l10n/es.ftl"][2], "mb")

    def test_old_marks_without_reviewer_still_count(self):
        self.write_marks("ui/shared/l10n/es.ftl 2026-12-30 sha256:" + l10n_review.digest(self.root, "ui/shared/l10n/es.ftl"))
        self.assertEqual(l10n_review.marks(self.root)["ui/shared/l10n/es.ftl"][2], "owner")
        self.assertNotIn("ui/shared/l10n/es.ftl", [p for p, _ in self.problems()])

    def test_variant_ships_only_with_its_base(self):
        for rel in ("ui/shared/l10n/pt-PT.ftl", "installer/brisk-pt-PT.isl", "installer/README-portable-pt-BR.txt"):
            l10n_review.mark(self.root, rel, "2026-12-30", reviewer="jc")
        self.assertFalse(l10n_review.status(self.root)["pt-PT"])
        l10n_review.mark(self.root, "ui/shared/l10n/pt-BR.ftl", "2026-12-30", reviewer="jc")
        self.assertTrue(l10n_review.status(self.root)["pt-PT"])
        self.assertFalse(l10n_review.status(self.root)["pt-BR"], "pt-BR still lacks its own installer file")

    def test_check_covers_only_required_languages(self):
        for code in l10n_review.REQUIRED:
            self.mark_language(code)
        self.assertEqual(self.problems(), [])
        self.assertFalse(l10n_review.status(self.root)["fr"])

    def test_status_file_lists_every_language_in_order(self):
        lines = [l for l in l10n_review.status_text(self.root).splitlines() if not l.startswith("#")]
        self.assertEqual([l.split()[0] for l in lines], list(l10n_review.LANGUAGES))
        self.assertTrue(all(l.split()[1] == "draft" for l in lines))

    def test_marking_rewrites_the_status_file(self):
        self.mark_language("fr", reviewer="cd")
        status = (self.root / "ui/shared/l10n/status.txt").read_text(encoding="utf-8")
        self.assertIn("\nfr shipped\n", status)
        self.assertIn("\nde draft\n", status)

    def test_inno_defines_and_readmes_only_for_shipped(self):
        for code in l10n_review.REQUIRED:
            self.mark_language(code)
        self.assertEqual(self.run_cli("--inno-defines").split(), ["/DLangEs"])
        self.assertEqual(self.run_cli("--readmes").split(), ["installer/README-portable-es.txt"])
        self.mark_language("pt-PT")
        self.assertEqual(self.run_cli("--inno-defines").split(), ["/DLangEs", "/DLangPtPT"])

    def test_chinese_needs_the_vendored_inno_file(self):
        self.assertEqual(l10n_review.files_for("zh-Hans")[-1], "installer/ChineseSimplified.isl")

    def test_vendored_file_is_reviewed_against_itself(self):
        self.mark_language("zh-Hans")
        self.write("ui/shared/l10n/en.ftl", EN.replace("Hello", "Hi there"))
        self.assertNotIn("installer/ChineseSimplified.isl", [p for p, _ in l10n_review.problems_in(
            self.root, l10n_review.files_for("zh-Hans"))])
        self.write("installer/ChineseSimplified.isl", "[LangOptions]\nLanguageName=changed\n")
        self.assertIn("installer/ChineseSimplified.isl", [p for p, _ in l10n_review.problems_in(
            self.root, l10n_review.files_for("zh-Hans"))])

    def test_inno_defines_for_eastern_languages(self):
        for code in EASTERN:
            self.mark_language(code, reviewer="rv")
        self.assertEqual(self.run_cli("--inno-defines").split(),
                         ["/DLangAr", "/DLangHe", "/DLangZhHans", "/DLangJa", "/DLangKo"])

    def test_bad_reviewer_handle_is_refused(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            l10n_review.main(["ui/shared/l10n/es.ftl", "--reviewer", "a@b.example", "--root", str(self.root)])

    def test_repo_status_is_current(self):
        repo = Path(__file__).resolve().parent.parent
        self.assertEqual((repo / "ui/shared/l10n/status.txt").read_text(encoding="utf-8"), l10n_review.status_text(repo),
                         "run python -I scripts/l10n_review.py --write-status")


if __name__ == "__main__":
    unittest.main()
