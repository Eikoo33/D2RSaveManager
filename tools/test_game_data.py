"""Tests of the scripts of game-data/: python3 -m unittest discover tools"""
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent / "game-data"
sys.path.insert(0, str(HERE))
from compare import compare_strings, compare_tables, key_of, main, read_table  # noqa: E402


def table(*rows):
    return read_table("\r\n".join("\t".join(row) for row in rows) + "\r\n")


class Tables(unittest.TestCase):
    OLD = table(("name", "code", "cost"), ("Cap", "cap", "10"), ("Skull Cap", "skp", "20"))

    def test_equal_tables_have_no_difference(self):
        self.assertEqual(compare_tables(self.OLD, self.OLD, "code"), [])

    def test_a_row_added_removed_or_changed_is_told_by_its_key(self):
        new = table(("name", "code", "cost"), ("Cap", "cap", "15"), ("Helm", "hlm", "30"))
        self.assertEqual(compare_tables(self.OLD, new, "code"), [
            "row removed: skp (name=Skull Cap, code=skp, cost=20)",
            "row added: hlm (name=Helm, code=hlm, cost=30)",
            "row changed: cap, cost: 10 -> 15",
        ])

    def test_a_column_added_or_removed_is_told(self):
        new = table(("name", "code", "weight"), ("Cap", "cap", "1"), ("Skull Cap", "skp", "2"))
        self.assertEqual(compare_tables(self.OLD, new, "code"),
                         ["column removed: cost", "columns the application does not have: weight"])

    def test_the_case_of_a_column_name_does_not_count(self):
        new = table(("Name", "Code", "Cost"), ("Cap", "cap", "10"), ("Skull Cap", "skp", "20"))
        self.assertEqual(compare_tables(self.OLD, new, "code"), [])

    def test_a_row_moved_shows_in_a_table_read_by_position(self):
        old, new = table(("name",), ("a",), ("b",)), table(("name",), ("b",), ("a",))
        self.assertEqual(compare_tables(old, new, "name"), [])
        self.assertEqual(compare_tables(old, new, "#"),
                         ["row changed: row 1, name: a -> b", "row changed: row 2, name: b -> a"])

    def test_a_key_met_twice_loses_no_row(self):
        old = table(("name", "v"), ("a", "1"), ("a", "2"))
        new = table(("name", "v"), ("a", "1"), ("a", "3"))
        self.assertEqual(compare_tables(old, new, "name"), ["row changed: a #2, v: 2 -> 3"])

    def test_the_separator_row_of_the_expansion_does_not_count_in_a_table_read_by_key(self):
        new = table(("name", "code", "cost"), ("Cap", "cap", "10"), ("Expansion", "", ""), ("Skull Cap", "skp", "20"))
        self.assertEqual(compare_tables(self.OLD, new, "code"), [])

    def test_the_key_depends_on_the_table(self):
        self.assertEqual(key_of("uniqueitems", ["index", "*id"]), "*id")
        self.assertEqual(key_of("magicprefix", ["name"]), "#")
        self.assertEqual(key_of("weapons", ["name", "code"]), "code")
        self.assertEqual(key_of("missiles", ["missile", "*id"]), "missile")


class Strings(unittest.TestCase):
    ONE = {"id": 1, "Key": "cap", "enUS": "Cap", "frFR": "Casque"}

    def test_a_text_changed_added_or_removed_is_told(self):
        old = [self.ONE, {"id": 2, "Key": "skp", "enUS": "Skull Cap", "frFR": "Calotte"}]
        new = [{**self.ONE, "enUS": "Hat", "deDE": "Kappe"}, {"id": 3, "Key": "hlm", "enUS": "Helm", "frFR": "Heaume"}]
        self.assertEqual(compare_strings(old, new, whole=True), [
            "text removed: skp", "text added: hlm (Helm)", "text changed: cap, enUS: Cap -> Hat"])

    def test_a_text_of_several_lines_stays_on_one_line(self):
        self.assertEqual(compare_strings([self.ONE], [{**self.ONE, "enUS": "Ca\np"}], whole=True),
                         ["text changed: cap, enUS: Cap -> Ca\\np"])

    def test_a_reduced_file_does_not_tell_the_texts_it_leaves_out(self):
        new = [self.ONE, {"id": 3, "Key": "hlm", "enUS": "Helm", "frFR": "Heaume"}]
        self.assertEqual(compare_strings([self.ONE], new, whole=False), [])


class Repository:
    """A repository and an extraction reduced to two tables per kind of game and one text file."""

    def __init__(self, folder):
        self.root, self.data = Path(folder) / "repo", Path(folder) / "3.5.1"
        core = "backend/crates/d2r-core/donnees"
        for path in (f"{core}/excel/reign-of-the-warlock/runes.txt", f"{core}/excel/expansion/runes.txt",
                     "backend/crates/d2r-game-data/donnees/codec/105/armor.txt",
                     "backend/crates/d2r-game-data/donnees/codec/105-expansion/armor.txt"):
            self.write(self.root / path, "Name\tcode\r\nEl\tr01\r\n")
        for path in ("excel/runes.txt", "excel/base/runes.txt", "excel/armor.txt", "excel/base/armor.txt"):
            self.write(self.data / path, "Name\tcode\r\nEl\tr01\r\n")
        self.write(self.root / core / "strings/ui.json", json.dumps([Strings.ONE]))
        self.write(self.data / "strings/ui.json", "\ufeff" + json.dumps([Strings.ONE]))

    @staticmethod
    def write(path, text):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(text.encode("utf-8"))


class Command(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.repo, self.lines = Repository(temp.name), []

    def run_compare(self):
        return main([str(self.repo.data), "--root", str(self.repo.root)], self.lines.append)

    def test_without_difference_the_exit_code_is_0(self):
        self.assertEqual(self.run_compare(), 0)
        self.assertIn("5 files compared, 0 different", self.lines[-1])

    def test_each_kind_of_game_is_compared_with_its_own_table(self):
        self.repo.write(self.repo.data / "excel/base/runes.txt", "Name\tcode\r\nEl\tr99\r\n")
        self.assertEqual(self.run_compare(), 1)
        self.assertIn("== excel/expansion/runes.txt", self.lines[0])
        self.assertIn("5 files compared, 1 different", self.lines[-1])

    def test_a_table_the_extraction_does_not_hold_is_a_difference(self):
        (self.repo.data / "excel/armor.txt").unlink()
        self.assertEqual(self.run_compare(), 1)
        self.assertIn("  the game no longer has this file", self.lines)

    def test_a_folder_that_is_not_an_extraction_is_an_error(self):
        self.assertEqual(main([str(self.repo.root), "--root", str(self.repo.root)], self.lines.append), 2)


class Extraction(unittest.TestCase):
    """extract.sh on a false game, with a false extractor (D2R_CASC_EXTRACT)."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        self.game, self.copy, self.out = (self.folder / name for name in ("game", "copy", "out"))
        Repository.write(self.game / "Data/data/data.000", "archive")
        Repository.write(self.game / ".build.info", "Branch!STRING:0|Active!DEC:1|Version!STRING:0|Product!STRING:0\n"
                                                    "eu|0|3.4.9|osi\nus|1|3.5.1|osi\n")
        self.extractor('mkdir -p "$2/excel/base" "$2/strings"; cat "$1/Data/data/data.000" > "$2/excel/runes.txt"')

    def extractor(self, body):
        path = self.folder / "extractor.sh"
        path.write_text(f"#!/bin/sh\nset -e\n{body}\n")
        path.chmod(0o755)
        self.env = {**os.environ, "D2R_CASC_EXTRACT": str(path)}

    def run_extract(self, *args, answers=""):
        return subprocess.run(["bash", str(HERE / "extract.sh"), "--no-compare", *args], input=answers,
                              capture_output=True, text=True, env=self.env)

    def with_folders(self):
        return self.run_extract("--game", str(self.game), "--copy", str(self.copy), "--out", str(self.out))

    def test_the_files_go_into_a_folder_named_after_the_version_of_the_game(self):
        result = self.with_folders()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.out / "3.5.1/excel/runes.txt").read_text(), "archive")
        manifest = (self.out / "3.5.1/manifest.txt").read_text()
        self.assertIn("version 3.5.1", manifest)
        self.assertIn("excel/runes.txt", manifest)

    def test_the_folders_are_asked_when_they_are_not_given(self):
        result = self.run_extract("--game", str(self.game), answers=f"{self.copy}\n{self.out}\n")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue((self.out / "3.5.1/manifest.txt").exists())

    def test_an_empty_answer_stops_without_writing(self):
        result = self.run_extract("--game", str(self.game), answers="")
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.copy.exists())

    def test_the_copy_is_deleted_and_the_other_files_of_its_folder_stay(self):
        Repository.write(self.copy / "mine.txt", "mine")
        self.with_folders()
        self.assertEqual([p.name for p in self.copy.iterdir()], ["mine.txt"])
        self.assertTrue((self.game / "Data/data/data.000").exists())

    def test_the_copy_is_deleted_when_the_extraction_fails(self):
        self.extractor("exit 3")
        result = self.with_folders()
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(list(self.copy.iterdir()), [])
        self.assertEqual(list(self.out.iterdir()), [])

    def test_a_folder_of_the_same_name_that_the_script_did_not_create_is_never_deleted(self):
        Repository.write(self.copy / "d2r-game-copy/mine.txt", "mine")
        result = self.with_folders()
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue((self.copy / "d2r-game-copy/mine.txt").exists())

    def test_the_copy_left_by_an_interrupted_run_is_replaced(self):
        Repository.write(self.copy / "d2r-game-copy/.made-by-extract-sh", "")
        Repository.write(self.copy / "d2r-game-copy/Data/old", "old")
        self.assertEqual(self.with_folders().returncode, 0)
        self.assertEqual(list(self.copy.iterdir()), [])

    def test_a_version_already_extracted_is_not_overwritten(self):
        Repository.write(self.out / "3.5.1/manifest.txt", "before")
        result = self.with_folders()
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.out / "3.5.1/manifest.txt").read_text(), "before")

    def test_a_folder_inside_the_game_is_refused(self):
        for copy, out in ((self.game / "copy", self.out), (self.copy, self.game / "Data/out")):
            result = self.run_extract("--game", str(self.game), "--copy", str(copy), "--out", str(out))
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("inside the game folder", result.stderr)
        self.assertEqual(sorted(p.name for p in self.game.iterdir()), [".build.info", "Data"])

    def test_a_folder_that_is_not_the_game_is_refused(self):
        result = self.run_extract("--game", str(self.folder), "--copy", str(self.copy), "--out", str(self.out))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(".build.info", result.stderr)


if __name__ == "__main__":
    unittest.main()
