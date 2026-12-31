# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""The program that writes the letters for the Rust library."""

import contextlib
import importlib.util
import io
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "make_letters.py"
SPEC = importlib.util.spec_from_file_location("make_letters", SCRIPT)
letters = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(letters)


class TestLetters(unittest.TestCase):
    """A file of its own, so that the real one stays."""

    def answer(self, file: Path, *words: str) -> tuple[int, str]:
        """The result of a call for this file."""
        said = io.StringIO()
        with (
            mock.patch.object(letters, "FILE", file),
            mock.patch.object(sys, "argv", ["make_letters.py", *words]),
            contextlib.redirect_stdout(said),
        ):
            return letters.main(), said.getvalue()

    def test_a_written_file_is_compared_with_unicode(self) -> None:
        """What was written passes, a changed letter fails, and other Unicode data cannot be compared."""
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "letters.rs"
            self.assertEqual(self.answer(file), (0, ""))
            text = file.read_text()
            self.assertIn("('\\u{e9}', b'e')", text)
            self.assertEqual(self.answer(file, "--check"), (0, "letters: as Unicode has them\n"))
            file.write_text(text.replace("('\\u{e9}', b'e')", "('\\u{e9}', b'f')"))
            self.assertEqual(self.answer(file, "--check")[0], 1)
            file.write_text(text.replace(letters.unicodedata.unidata_version, "1.0.0"))
            code, said = self.answer(file, "--check")
            self.assertEqual(code, 0)
            self.assertIn("nobody compared", said)

    def test_an_older_python_does_not_replace_newer_tables(self) -> None:
        """On 31 December 2026 one did, and seventeen runs of marks were gone."""
        with tempfile.TemporaryDirectory() as folder:
            file = Path(folder) / "letters.rs"
            self.answer(file)
            newer = file.read_text().replace(letters.unicodedata.unidata_version, "99.0.0")
            file.write_text(newer)
            code, said = self.answer(file)
            self.assertEqual((code, file.read_text()), (1, newer))
            self.assertIn("nothing was written", said)

    def test_the_file_of_the_library_is_not_changed_by_hand(self) -> None:
        """The program as the gate calls it."""
        with (
            mock.patch.object(sys, "argv", [str(SCRIPT), "--check"]),
            contextlib.redirect_stdout(io.StringIO()),
            self.assertRaises(SystemExit) as end,
        ):
            runpy.run_path(str(SCRIPT), run_name="__main__")
        self.assertEqual(end.exception.code, 0)


if __name__ == "__main__":
    unittest.main()
