"""web/parts_list.py: a list with holes is refused, and what a person reads is right in both languages."""

import contextlib
import copy
import importlib.util
import io
import json
import runpy
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "web" / "parts_list.py"
SAMPLE = ROOT / "tests" / "inventory.json"
spec = importlib.util.spec_from_file_location("parts_list", SCRIPT)
parts_list = importlib.util.module_from_spec(spec)
spec.loader.exec_module(parts_list)


def refusal(change):
    """What the program says about the sample after one change, or nothing."""
    inventory = json.loads(SAMPLE.read_text(encoding="utf-8"))
    change(inventory)
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder, "inventory.json")
        file.write_text(json.dumps(inventory), encoding="utf-8")
        try:
            parts_list.read_inventory(file)
        except ValueError as fault:
            return str(fault)
    return ""


def made(language):
    """The parts of the sample in one language, by their id."""
    entries = parts_list.make_list(parts_list.read_inventory(SAMPLE), language)["parts"]
    return {part["id"]: part for part in entries}


class Refusals(unittest.TestCase):
    """What stops the work."""

    def test_the_sample_is_accepted(self):
        self.assertEqual(refusal(lambda inventory: None), "")

    def test_a_newer_format_is_refused(self):
        self.assertIn("format 2", refusal(lambda inventory: inventory.update(format=2)))

    def test_a_part_without_a_needed_field_is_refused(self):
        for name in parts_list.NEEDED[1:]:
            with self.subTest(name):
                self.assertIn(name, refusal(lambda inventory, name=name: inventory["parts"][0].pop(name)))

    def test_an_empty_licence_is_refused(self):
        self.assertIn("incomplete", refusal(lambda inventory: inventory["parts"][0].update(licence="")))

    def test_a_part_that_says_nothing_is_refused(self):
        self.assertIn("incomplete", refusal(lambda inventory: inventory["parts"][0].update(what={}, inside=[])))

    def test_an_unknown_kind_is_refused(self):
        self.assertIn("unknown kind", refusal(lambda inventory: inventory["parts"][0].update(kind="toy")))

    def test_an_id_that_occurs_twice_is_refused(self):
        self.assertIn("twice", refusal(lambda inventory: inventory["parts"].append(copy.deepcopy(inventory["parts"][0]))))

    def test_an_address_that_runs_a_script_is_refused(self):
        self.assertIn("address", refusal(lambda inventory: inventory["parts"][0].update(source="javascript:alert(1)")))


class Words(unittest.TestCase):
    """What a person reads."""

    def test_french_names_stand_on_the_french_page_only(self):
        self.assertEqual(made("fr")["package/beonux-preview"]["name"], "Aperçu")
        self.assertEqual(made("en")["package/beonux-preview"]["name"], "Preview")

    def test_an_english_sentence_on_the_french_page_is_marked(self):
        self.assertTrue(made("fr")["package/nss"]["foreign"])
        self.assertFalse(made("en")["package/nss"]["foreign"])

    def test_a_library_says_which_program_it_is_inside(self):
        self.assertEqual(made("en")["library/poppler-rs/0.26.0"]["what"], "A library inside Preview.")
        self.assertIn("Aperçu", made("fr")["library/poppler-rs/0.26.0"]["what"])

    def test_the_author_of_a_library_is_named(self):
        self.assertEqual(made("en")["library/itoa/1.0.11"]["author"], "David Tolnay")

    def test_everyday_words_may_come_as_a_list(self):
        self.assertEqual(parts_list.spoken({"en": ["one", "two"]}, "en"), "one two")

    def test_our_parts_come_before_the_others(self):
        ours = [part["ours"] for part in parts_list.in_order(json.loads(SAMPLE.read_text(encoding="utf-8"))["parts"])]
        self.assertEqual(ours, sorted(ours, reverse=True))

    def test_both_languages_have_the_same_labels(self):
        words = parts_list.read_words()
        self.assertEqual(words["en"].keys(), words["fr"].keys())
        for group in ("kinds", "families"):
            self.assertEqual(words["en"][group].keys(), words["fr"][group].keys())


class Families(unittest.TestCase):
    """Which group a licence is found in."""

    def test_an_expression_names_each_of_its_families(self):
        self.assertEqual(
            parts_list.families_in("GPL-2.0-only WITH Linux-syscall-note OR (MIT AND LGPL-2.1-or-later)"), ["all", "open", "part"]
        )

    def test_a_licence_nobody_knows_has_its_own_terms(self):
        self.assertEqual(parts_list.families_in("LicenseRef-Fraunhofer"), ["own"])

    def test_the_words_custom_and_licenseref_are_looked_through(self):
        self.assertEqual(parts_list.families_in("custom:ISC AND LicenseRef-PublicDomain"), ["open"])


class Program(unittest.TestCase):
    """The program as a person starts it."""

    def test_the_list_is_written_as_json(self):
        said = io.StringIO()
        with (
            mock.patch.object(sys, "argv", [str(SCRIPT), str(SAMPLE), "fr"]),
            contextlib.redirect_stdout(said),
            self.assertRaises(SystemExit) as end,
        ):
            runpy.run_path(str(SCRIPT), run_name="__main__")
        self.assertEqual(end.exception.code, 0)
        self.assertEqual(len(json.loads(said.getvalue())["parts"]), 73)


if __name__ == "__main__":
    unittest.main()
