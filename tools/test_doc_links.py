"""Tests of doc_links.py: python3 -m unittest discover tools"""
import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from doc_links import REQUIREMENTS, Family, definitions, main, scan

SPEC = "doc/functional/functional-specification.md"
OTHER = "doc/technical/api.md"
DEFINED = {REQUIREMENTS: {"RG-ARC-02": 1, "RG-ARC-04": 2, "EF-COL-01": 3, "EF-COL-04": 4, "ENF-05": 5, "RG-DEP-06a": 6}}
UP = "../functional/functional-specification.md"


def fixed(text, path=OTHER, defined=None):
    return scan(path, text, DEFINED if defined is None else defined)[0]


def messages(text, path=OTHER, defined=None):
    return [f"{line}: {message}" for line, message in scan(path, text, DEFINED if defined is None else defined)[1]]


class Definitions(unittest.TestCase):
    def test_a_definition_is_a_bold_identifier_at_the_start_of_an_item(self):
        text = '- <a id="rg-arc-02"></a>**RG-ARC-02** No overwriting.\n\n- <a id="enf-05"></a>**ENF-05 Operation**:\n'
        self.assertEqual(definitions(REQUIREMENTS, text), ({"RG-ARC-02": 1, "ENF-05": 3}, []))

    def test_a_citation_is_not_a_definition(self):
        text = "  - **RG-ARC-02** indented\nSee **RG-ARC-02**.\n| **RG-ARC-02** |\n# RG-ARC-02\n"
        self.assertEqual(definitions(REQUIREMENTS, text), ({}, []))

    def test_a_definition_inside_a_code_block_does_not_count(self):
        self.assertEqual(definitions(REQUIREMENTS, "```\n- **RG-ARC-02** example\n```\n"), ({}, []))

    def test_a_second_definition_is_reported_with_the_line_of_the_first(self):
        text = '- <a id="rg-arc-02"></a>**RG-ARC-02** one\n- <a id="rg-arc-02"></a>**RG-ARC-02** two\n'
        self.assertEqual(
            definitions(REQUIREMENTS, text), ({"RG-ARC-02": 1}, [(2, "RG-ARC-02 is already defined at line 1")])
        )


class Anchors(unittest.TestCase):
    def test_a_definition_gets_its_anchor_before_the_bold(self):
        text = "- **RG-ARC-02** No overwriting.\n- **ENF-05 Operation**:\n"
        self.assertEqual(
            fixed(text, SPEC),
            '- <a id="rg-arc-02"></a>**RG-ARC-02** No overwriting.\n- <a id="enf-05"></a>**ENF-05 Operation**:\n',
        )
        self.assertEqual(
            messages(text, SPEC),
            [
                '1: the definition of RG-ARC-02 has no anchor <a id="rg-arc-02"></a>',
                '2: the definition of ENF-05 has no anchor <a id="enf-05"></a>',
            ],
        )

    def test_a_wrong_anchor_is_replaced(self):
        text = '- <a id="rg-arc-2"></a>**RG-ARC-02** No overwriting.\n'
        self.assertEqual(fixed(text, SPEC), '- <a id="rg-arc-02"></a>**RG-ARC-02** No overwriting.\n')
        self.assertEqual(len(messages(text, SPEC)), 1)

    def test_the_rest_of_a_definition_line_is_linked_inside_the_document(self):
        text = '- <a id="rg-arc-02"></a>**RG-ARC-02** See `RG-ARC-04` (EF-COL-01).\n'
        self.assertEqual(
            fixed(text, SPEC),
            '- <a id="rg-arc-02"></a>**RG-ARC-02** See [`RG-ARC-04`](#rg-arc-04) ([EF-COL-01](#ef-col-01)).\n',
        )

    def test_a_definition_line_of_another_document_is_a_citation(self):
        self.assertEqual(fixed("- **RG-ARC-02** here\n"), f"- **[RG-ARC-02]({UP}#rg-arc-02)** here\n")


class Citations(unittest.TestCase):
    def assert_fixed(self, text, expected, path=OTHER):
        self.assertEqual(fixed(text, path), expected)
        self.assertEqual(fixed(expected, path), expected, "a second run changes nothing")
        self.assertEqual(messages(expected, path), [])

    def test_plain_text_backticks_parentheses_and_bold(self):
        self.assert_fixed("See RG-ARC-02.\n", f"See [RG-ARC-02]({UP}#rg-arc-02).\n")
        self.assert_fixed("Refused (RG-ARC-02).\n", f"Refused ([RG-ARC-02]({UP}#rg-arc-02)).\n")
        self.assert_fixed("Refused (`RG-ARC-02`).\n", f"Refused ([`RG-ARC-02`]({UP}#rg-arc-02)).\n")
        self.assert_fixed("A **RG-ARC-02** rule\n", f"A **[RG-ARC-02]({UP}#rg-arc-02)** rule\n")
        self.assert_fixed("Suffix `RG-DEP-06a`\n", f"Suffix [`RG-DEP-06a`]({UP}#rg-dep-06a)\n")

    def test_an_unlinked_citation_is_reported(self):
        self.assertEqual(
            messages("ok\nSee `RG-ARC-02` and ENF-05.\n"),
            [f"2: RG-ARC-02 is not a link to {UP}#rg-arc-02", f"2: ENF-05 is not a link to {UP}#enf-05"],
        )

    def test_the_path_is_relative_to_the_citing_document(self):
        self.assert_fixed("RG-ARC-02\n", "[RG-ARC-02](doc/functional/functional-specification.md#rg-arc-02)\n", "README.md")
        self.assert_fixed("RG-ARC-02\n", "[RG-ARC-02](functional/functional-specification.md#rg-arc-02)\n", "doc/index.md")
        self.assert_fixed(
            "RG-ARC-02\n", "[RG-ARC-02](functional-specification.md#rg-arc-02)\n", "doc/functional/business-rules.md"
        )
        self.assert_fixed("See RG-ARC-02\n", "See [RG-ARC-02](#rg-arc-02)\n", SPEC)

    def test_ranges_and_lists_link_each_identifier_named(self):
        self.assert_fixed(
            "`EF-COL-01` to `EF-COL-04`, RG-ARC-02 / RG-ARC-04\n",
            f"[`EF-COL-01`]({UP}#ef-col-01) to [`EF-COL-04`]({UP}#ef-col-04), "
            f"[RG-ARC-02]({UP}#rg-arc-02) / [RG-ARC-04]({UP}#rg-arc-04)\n",
        )

    def test_table_cells(self):
        self.assert_fixed(
            "| No overwriting | `RG-ARC-02` |\n|---|---|\n| a | RG-ARC-04, ENF-05 |\n",
            f"| No overwriting | [`RG-ARC-02`]({UP}#rg-arc-02) |\n|---|---|\n"
            f"| a | [RG-ARC-04]({UP}#rg-arc-04), [ENF-05]({UP}#enf-05) |\n",
        )

    def test_what_is_never_touched_nor_reported(self):
        for text in [
            "```\nRG-ARC-02\n```\n",
            "  ```bash\n  echo RG-ARC-02\n  ```\n",
            "~~~\n`RG-ARC-02`\n~~~\n",
            "````\n```\nRG-ARC-02\n```\nRG-ARC-02\n````\n",
            "```mermaid\nflowchart TD\n  A[RG-ARC-02] --> B\n```\n",
            "## Accessibility (`ENF-05`)\n",
            "# RG-ARC-02\n",
            "`- **RG-ARC-02** text` and `RG-ARC-02 text` and ``a `RG-ARC-02` b``\n",
            "[Accessibility (`ENF-05`)](#accessibility-enf-05)\n",
            "[the rule RG-ARC-02](other.md)\n",
            "![RG-ARC-02](images/RG-ARC-02.png)\n",
            '<a href="x.html">RG-ARC-02</a> <img alt="RG-ARC-02" src="x.png"> <!-- RG-ARC-02 -->\n',
            "`EF-COL-*`, `EF-…`, `RG-` / `ENF-`, RG-EXP, RG-ARC-, XRG-ARC-02, RG-ARC-02X, TASK-12, rg-arc-02\n",
            "[x](https://example.org/RG-ARC-02)\n",
        ]:
            with self.subTest(text=text):
                self.assertEqual(scan(OTHER, text, DEFINED), (text, []))

    def test_the_text_after_a_code_block_is_linked_again(self):
        self.assert_fixed("```\nRG-ARC-02\n```\nRG-ARC-02\n", f"```\nRG-ARC-02\n```\n[RG-ARC-02]({UP}#rg-arc-02)\n")

    def test_an_identifier_never_defined_is_reported_and_left_as_it_is(self):
        text = "See `RG-ARC-99` and [RG-ARC-98](x.md).\n"
        self.assertEqual(fixed(text), text)
        self.assertEqual(
            messages(text),
            [f"1: RG-ARC-99 is not defined in {SPEC}", f"1: RG-ARC-98 is not defined in {SPEC}"],
        )


class Links(unittest.TestCase):
    def test_a_link_to_another_place_is_retargeted(self):
        for text in ["[RG-ARC-02](../functional/functional-specification.md)\n", "[`RG-ARC-02`](#rg-arc-02)\n"]:
            with self.subTest(text=text):
                self.assertEqual(len(messages(text)), 1)
                self.assertRegex(messages(text)[0], f"1: the link of RG-ARC-02 points to .*, not to {UP}#rg-arc-02")
                self.assertEqual(fixed(text), text.split("(")[0] + f"({UP}#rg-arc-02)\n")

    def test_the_title_of_a_link_is_kept(self):
        right = f'[RG-ARC-02]({UP}#rg-arc-02 "No overwriting")\n'
        self.assertEqual(scan(OTHER, right, DEFINED), (right, []))
        self.assertEqual(fixed('[RG-ARC-02](x.md "No overwriting")\n'), right)

    def test_an_anchor_that_does_not_exist_is_reported(self):
        text = f"[this rule]({UP}#rg-arc-77) and [a section]({UP}#45-item-description)\n"
        self.assertEqual(fixed(text), text)
        self.assertEqual(messages(text), [f"1: the anchor #rg-arc-77 does not exist in {SPEC}"])
        self.assertEqual(messages("[this rule](#rg-arc-77)\n", SPEC), [f"1: the anchor #rg-arc-77 does not exist in {SPEC}"])
        self.assertEqual(messages("[this rule](#rg-arc-77)\n"), [])

    def test_a_link_with_another_text_to_an_existing_anchor_is_fine(self):
        self.assertEqual(messages(f"[this rule]({UP}#rg-arc-02)\n"), [])


class AnotherFamily(unittest.TestCase):
    def test_a_family_is_a_pattern_a_document_and_a_definition(self):
        codes = Family(
            name="API code",
            identifier=r"[A-Z]+(?:_[A-Z]+)+",
            document="doc/technical/api.md",
            definition=r"\| {anchor}`{identifier}` \|",
        )
        spec = "| `NOT_FOUND` | 404 |\n"
        defined = {codes: definitions(codes, spec)[0], REQUIREMENTS: DEFINED[REQUIREMENTS]}
        self.assertEqual(defined[codes], {"NOT_FOUND": 1})
        self.assertEqual(fixed(spec, "doc/technical/api.md", defined), '| <a id="not_found"></a>`NOT_FOUND` | 404 |\n')
        self.assertEqual(
            fixed("`NOT_FOUND` (RG-ARC-02)\n", "doc/index.md", defined),
            "[`NOT_FOUND`](technical/api.md#not_found) ([RG-ARC-02](functional/functional-specification.md#rg-arc-02))\n",
        )


class Main(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.write(SPEC, "# Spec\r\n\r\n- **RG-ARC-02** No overwriting (RG-ARC-04).\r\n- **RG-ARC-04** D2R.\r\n")
        self.write("README.md", "Résumé « RG-ARC-02 »\n\tkept  \nno final newline `RG-ARC-04`")
        self.write("doc/archive/old.md", "RG-ARC-02\n")
        self.write("doc/versions/history.md", "RG-ARC-02\n")
        self.write("doc/technical/openapi.yaml", "RG-ARC-02\n")

    def write(self, name, text):
        file = self.root / name
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(text.encode("utf-8"))

    def read(self, name):
        return (self.root / name).read_bytes().decode("utf-8")

    def run_main(self, *arguments):
        output = io.StringIO()
        with redirect_stdout(output):
            code = main(["--root", str(self.root), *arguments])
        return code, output.getvalue()

    def test_the_check_lists_file_line_and_message_and_changes_nothing(self):
        code, output = self.run_main()
        self.assertEqual(code, 1)
        self.assertIn("README.md:1: RG-ARC-02 is not a link to doc/functional/functional-specification.md#rg-arc-02\n", output)
        self.assertIn(f'{SPEC}:3: the definition of RG-ARC-02 has no anchor <a id="rg-arc-02"></a>\n', output)
        self.assertIn(f"{SPEC}:3: RG-ARC-04 is not a link to #rg-arc-04\n", output)
        self.assertIn("5 problems", output)
        self.assertNotIn("archive", output)
        self.assertNotIn("versions", output)
        self.assertNotIn("openapi", output)
        self.assertEqual(self.read("README.md"), "Résumé « RG-ARC-02 »\n\tkept  \nno final newline `RG-ARC-04`")

    def test_fix_keeps_every_other_byte_and_the_check_is_then_clean(self):
        self.assertEqual(self.run_main("--fix")[0], 0)
        self.assertEqual(
            self.read(SPEC),
            '# Spec\r\n\r\n- <a id="rg-arc-02"></a>**RG-ARC-02** No overwriting ([RG-ARC-04](#rg-arc-04)).\r\n'
            '- <a id="rg-arc-04"></a>**RG-ARC-04** D2R.\r\n',
        )
        target = "doc/functional/functional-specification.md"
        self.assertEqual(
            self.read("README.md"),
            f"Résumé « [RG-ARC-02]({target}#rg-arc-02) »\n\tkept  \nno final newline [`RG-ARC-04`]({target}#rg-arc-04)",
        )
        self.assertEqual(self.read("doc/archive/old.md"), "RG-ARC-02\n")
        before = self.read(SPEC)
        self.assertEqual(self.run_main("--fix"), (0, "0 problems\n"))
        self.assertEqual(self.read(SPEC), before)
        self.assertEqual(self.run_main(), (0, "0 problems\n"))

    def test_fix_reports_what_it_cannot_fix(self):
        self.write("llm.md", "RG-ARC-77\n")
        code, output = self.run_main("--fix")
        self.assertEqual(code, 1)
        self.assertEqual(output, f"llm.md:1: RG-ARC-77 is not defined in {SPEC}\n1 problem\n")

    def test_a_missing_defining_document_is_an_error(self):
        (self.root / SPEC).unlink()
        errors = io.StringIO()
        with redirect_stderr(errors):
            self.assertEqual(self.run_main()[0], 2)
        self.assertIn("functional-specification.md", errors.getvalue())


if __name__ == "__main__":
    unittest.main()
