"""The checks of the documents and of the coverage find what they are for."""

import importlib.util
import runpy
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]


def load(name):
    """A script by its file name."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), ROOT / f"scripts/{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class Pages(unittest.TestCase):
    """The checks of the documents."""

    def spoiled(self, script, old, new):
        """What a script says when README.md reads differently."""
        text = (ROOT / "README.md").read_text(encoding="utf-8")
        self.assertIn(old, text)
        return load(script).faults(text.replace(old, new, 1))

    def test_each_fault_of_a_readme_is_told(self):
        """Good as it stands; each fault is named."""
        self.assertEqual(self.spoiled("check-readme", "## Install", "## Install"), [])
        for old, new, told in (
            ("## Install", "## Set up", "order"),
            ("## Install", "{{INSTALL}}\n\n## Install", "template"),
            ("(SECURITY.md)", "(NOWHERE.md)", "NOWHERE.md"),
            ("(#install)", "(#instal)", "#instal"),
            ("https://cloudcdn.pro/", "https://example.org/", "cloudcdn.pro"),
        ):
            self.assertIn(told, " ".join(self.spoiled("check-readme", old, new)))

    def test_a_wrong_name_is_found_outside_code(self):
        """Beonux is written one way, and code keeps its own."""
        name = load("check-name")
        self.assertEqual([word[0] for word in name.wrong("Beonux beonux `beonux`")], ["beonux"])

    def test_each_fault_of_a_diagram_is_told(self):
        """A diagram of another kind, unfinished, dashed, or drawn with characters."""
        look = load("check-diagrams").faults
        self.assertEqual(len(list(look("```mermaid\npie\nstroke-dasharray\n```\n"))), 5)
        self.assertEqual(len(list(look("```mermaid\npie\n"))), 1)
        self.assertEqual(len(list(look("┌──┐"))), 1)

    def test_every_script_passes_here(self):
        """Run as the Makefile runs them."""
        for script in ("check-readme", "check-name", "check-diagrams"):
            with mock.patch.object(sys, "argv", [script]):
                try:
                    runpy.run_path(str(ROOT / f"scripts/{script}.py"), run_name="__main__")
                except SystemExit as end:
                    self.assertFalse(end.code, script)


class Folders(unittest.TestCase):
    """Programs that look at a whole folder, run on a small one."""

    def setUp(self):
        """An empty folder."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def run_here(self, script, *args):
        """Start a script in the small folder."""
        command = [sys.executable, str(ROOT / f"scripts/{script}.py"), *args]
        return subprocess.run(command, cwd=self.root, capture_output=True, text=True)

    def test_coverage_finds_a_line_that_never_runs(self):
        """A program that a test starts is measured, and one line that never runs is a fault."""
        (self.root / "tests").mkdir()
        (self.root / "tool.py").write_text("import sys\ndef more():\n    return 1\nprint(len(sys.argv))\n")
        (self.root / "tests/test_tool.py").write_text(
            "import subprocess, sys, unittest\nclass T(unittest.TestCase):\n"
            "    def test_it(self):\n        subprocess.run([sys.executable, 'tool.py'], check=True)\n"
        )
        subprocess.run(["git", "init", "-q", str(self.root)], check=True)
        subprocess.run(["git", "-C", str(self.root), "add", "."], check=True)
        for floor, status in (("100", 1), ("70", 0)):
            done = self.run_here("coverage", floor, str(self.root))
            self.assertEqual(done.returncode, status, done.stderr)
            self.assertIn("tool.py: 1 of 4 lines never run: [3]", done.stdout)

    def test_diagrams_need_the_standards_and_a_caption(self):
        """A wrong pin, then a page with a drawing made of characters."""
        (self.root / ".standards-version").write_text("latest\n")
        self.assertIn("needs a release", self.run_here("check-diagrams").stderr)
        (self.root / ".standards-version").write_text("v0.0.27\n" + "a" * 40 + "\n")
        (self.root / "page.md").write_text("┌──┐\n")
        self.assertIn("page.md: a box is drawn", self.run_here("check-diagrams").stderr)


if __name__ == "__main__":
    unittest.main()
