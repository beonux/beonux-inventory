# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""What is installed, the manual page, the completions and the Rust code: each check finds its fault."""

import contextlib
import importlib.util
import io
import json
import runpy
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
HELP = "Usage: tool [WORD]...\n\n  --most NUMBER  the most\n  --help  this help\n"


def load(name):
    """A script of this repository as a module."""
    spec = importlib.util.spec_from_file_location(name, ROOT / "scripts" / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


install, manual, completions, rust = map(load, ("check_install", "check_manual", "check_completions", "check_rust_complexity"))


def ended(stdout="", stderr="", code=0):
    """What a program leaves behind."""
    return subprocess.CompletedProcess([], code, stdout, stderr)


class ProgramTests(unittest.TestCase):
    """A small tool stands for the program."""

    def setUp(self):
        """Every test has a folder of its own."""
        self.folder = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.said = self.enterContext(contextlib.redirect_stdout(io.StringIO()))

    def answer(self, module, *words, **parts):
        """The end of a script that is called with these words, while parts of it are replaced."""
        self.enterContext(mock.patch("sys.argv", ["script", *map(str, words)]))
        for name, value in parts.items():
            self.enterContext(mock.patch.object(module, name, value))
        return module.main()

    def test_a_file_too_many_and_one_too_few_are_both_named(self):
        """The table in the documentation decides."""
        page = "## What is installed\n\n| `/usr/bin/tool` | It |\n| `/usr/share/a` | Page |\n\n## Next\n\n| `/usr/b` | No |\n"
        (self.folder / "usr/bin").mkdir(parents=True)
        for name in ("tool", "other"):
            (self.folder / "usr/bin" / name).touch()
        self.assertEqual(install.differences(self.folder, page), ["missing: /usr/share/a", "not in docs/PACKAGING.md: /usr/bin/other"])

    def test_a_wrong_installation_stops_before_the_program_is_asked(self):
        """Nothing was installed here, so all seven files are missing."""
        with mock.patch.object(subprocess, "run", return_value=ended()) as run:
            self.assertEqual(self.answer(install), 1)
        run.assert_called_once()
        self.assertEqual(self.said.getvalue().count("missing: /usr/"), 7)

    def test_a_right_installation_ends_like_the_worst_question_to_its_program(self):
        """The page and the completions are both asked."""
        with mock.patch.object(subprocess, "run", side_effect=[ended(), ended(code=1), ended()]):
            self.assertEqual(self.answer(install, differences=lambda *_: [], left_over=lambda *_: []), 1)

    def test_a_file_that_stays_after_the_removal_stops_the_check(self):
        """Its name is said."""
        with mock.patch.object(subprocess, "run", return_value=ended()):
            self.assertEqual(self.answer(install, differences=lambda *_: [], left_over=lambda *_: ["make uninstall left: /a"]), 1)
        self.assertIn("make uninstall left: /a", self.said.getvalue())

    def test_a_removal_that_does_nothing_or_too_much_is_named(self):
        """Our file has to go, and the one beside it has to stay."""
        ours = self.folder / "usr/bin/beonux-inventory"
        ours.parent.mkdir(parents=True)
        ours.touch()
        with mock.patch.object(subprocess, "run", return_value=ended()):
            self.assertEqual(install.left_over(self.folder), ["make uninstall left: /usr/bin/beonux-inventory"])
        with mock.patch.object(subprocess, "run", side_effect=lambda *_, **__: [path.unlink() for path in ours.parent.iterdir()]):
            self.assertEqual(install.left_over(self.folder), ["make uninstall took a file that is not ours"])

    def test_a_page_that_lacks_an_option_is_named(self):
        """So is one that has an option too many, and a layout that groff dislikes."""
        page = self.folder / "tool.1"
        page.write_text('.\\" A note\n.B \\-\\-least\n.B \\-\\-help\n', encoding="utf-8")
        with (
            mock.patch.object(subprocess, "run", side_effect=[ended(stderr="bad line\n"), ended(HELP)]),
            mock.patch.object(manual.shutil, "which", return_value="groff"),
        ):
            self.assertEqual(self.answer(manual, page, "tool"), 1)
        for words in ("layout: bad line", "the help has --most, the page does not", "the page has --least, the help does not"):
            self.assertIn(words, self.said.getvalue())

    def test_a_page_like_the_help_passes_also_without_groff(self):
        """Then the script says that nobody looked at the layout."""
        page = self.folder / "tool.1"
        page.write_text(".B \\-\\-most\n.B \\-\\-help\n", encoding="utf-8")
        with (
            mock.patch.object(subprocess, "run", return_value=ended(HELP)),
            mock.patch.object(manual.shutil, "which", return_value=None),
        ):
            self.assertEqual(self.answer(manual, page, "tool"), 0)
        self.assertIn("the layout was not checked", self.said.getvalue())

    def test_a_program_without_help_stops_the_comparison(self):
        """There is nothing to compare the page with."""
        with mock.patch.object(subprocess, "run", return_value=ended(code=2)), self.assertRaisesRegex(SystemExit, "ends with 2"):
            manual.help_of("tool", "--help")

    def test_each_shell_that_offers_something_else_is_named(self):
        """One lacks an option, one has too many, and one cannot be read."""
        for name, text in (
            ("tool.bash", "compgen -W '--most' -- x"),
            ("tool.fish", "complete -c tool -l most -l help -l least -d 'x -l y'\n"),
            ("_tool", "    '--most[x]' \\\n    '--help[x]'\n"),
        ):
            (self.folder / name).write_text(text, encoding="utf-8")
        with (
            mock.patch.object(completions.shutil, "which", lambda shell: shell == "zsh"),
            mock.patch.object(subprocess, "run", side_effect=[ended(HELP), ended(stderr="line 1", code=1)]),
        ):
            self.assertEqual(self.answer(completions, "/bin/tool", FOLDER=self.folder), 1)
        for words in ("tool.bash has no --help", "tool.fish offers --least", "_tool zsh says: line 1", "tool.fish: not read by fish"):
            self.assertIn(words, self.said.getvalue())

    def test_a_function_and_a_file_that_are_too_much_are_named(self):
        """A function inside of another part is found, and so is a file that nobody measured."""
        (self.folder / "long.rs").write_text("\n" * 501, encoding="utf-8")
        (self.folder / "lost.rs").write_text("fn a() {}\n", encoding="utf-8")
        easy = {"cyclomatic": {"sum": 1}, "cognitive": {"sum": 0}, "halstead": {"difficulty": None}, "loc": {"sloc": 3}}
        inner = {"kind": "function", "name": "f", "start_line": 9, "metrics": easy | {"cyclomatic": {"sum": 55}}, "spaces": []}
        page = {"name": "long.rs", "spaces": [{"kind": "impl", "name": "A", "metrics": easy, "spaces": [inner]}]}
        with mock.patch.object(subprocess, "run", side_effect=[ended("long.rs\nlost.rs\ngone.rs\n"), ended(json.dumps(page) + "\n")]):
            self.assertEqual(self.answer(rust, ROOT=self.folder), 1)
        faults = ["lost.rs: not measured", "long.rs:9: f: cyclomatic 55, at most 10", "long.rs: 501 lines, at most 500"]
        self.assertEqual(self.said.getvalue().splitlines(), faults)

    def test_each_script_starts_from_the_command_line(self):
        """Without git, make and a program none of them can end well."""
        for name in ("check_install", "check_manual", "check_completions", "check_rust_complexity"):
            with (
                self.subTest(name=name),
                mock.patch("sys.argv", [name, "man/beonux-inventory.1", "tool"]),
                mock.patch.object(subprocess, "run", side_effect=OSError),
                self.assertRaises(OSError),
            ):
                runpy.run_path(str(ROOT / "scripts" / f"{name}.py"), run_name="__main__")


if __name__ == "__main__":
    unittest.main()
