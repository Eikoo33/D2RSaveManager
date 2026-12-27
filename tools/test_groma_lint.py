"""Tests of groma_lint.py: python3 -m unittest discover tools"""
import unittest

from groma_lint import LedgerError, compare, lint_output, parse_findings, parse_ledger

OUTPUT = """first  src/a.rs:10
  possible duplicates:
    second  src/b.rs:20
    third  src/b.rs:30
  not identical
choose  src/C.vue:5
  possible duplicates:
    choose  src/D.vue:6
"""


def keys(*names):
    return frozenset(names)


class LintOutput(unittest.TestCase):
    def test_groma_exits_with_0_without_finding_and_1_with_some(self):
        self.assertEqual(lint_output(0, "", ""), "")
        self.assertEqual(lint_output(1, OUTPUT, ""), OUTPUT)

    def test_a_failure_is_never_read_as_findings(self):
        for code, output, errors in [(2, "", ""), (1, "", ""), (1, OUTPUT, "vue: VUE_SOURCE_INVALID"), (0, "", "vue: no")]:
            with self.subTest(code=code, errors=errors), self.assertRaisesRegex(ValueError, "groma lint failed.*" + errors):
                lint_output(code, output, errors)


class ParseFindings(unittest.TestCase):
    def test_reads_every_function_of_each_finding_with_its_line(self):
        self.assertEqual(
            parse_findings(OUTPUT),
            [
                {"src/a.rs first": 10, "src/b.rs second": 20, "src/b.rs third": 30},
                {"src/C.vue choose": 5, "src/D.vue choose": 6},
            ],
        )

    def test_refuses_a_line_it_does_not_know(self):
        with self.assertRaisesRegex(ValueError, "something new"):
            parse_findings(OUTPUT + "something new\n")

    def test_no_output_is_no_finding(self):
        self.assertEqual(parse_findings(""), [])


class ParseLedger(unittest.TestCase):
    def test_reads_the_functions_and_ignores_comments_and_blank_lines(self):
        text = "# comment\n\nsrc/a.rs first + src/b.rs second | other role\n"
        self.assertEqual(parse_ledger(text), [keys("src/a.rs first", "src/b.rs second")])

    def test_two_functions_of_one_name_in_one_file_are_one_key(self):
        text = "src/a.rs new + src/a.rs new | two types, one constructor each\n"
        self.assertEqual(parse_ledger(text), [keys("src/a.rs new")])

    def test_refuses_a_line_without_reason_or_with_one_function(self):
        for line in ["src/a.rs first + src/b.rs second", "src/a.rs first + src/b.rs second | ", "src/a.rs first | why"]:
            with self.subTest(line), self.assertRaisesRegex(LedgerError, "line 1"):
                parse_ledger(line)


class Compare(unittest.TestCase):
    findings = parse_findings(OUTPUT)
    three = keys("src/a.rs first", "src/b.rs second", "src/b.rs third")
    choose = keys("src/C.vue choose", "src/D.vue choose")

    def test_accepted_findings_leave_nothing(self):
        self.assertEqual(compare(self.findings, [self.three, self.choose]), ([], []))

    def test_a_finding_outside_the_ledger_is_new(self):
        self.assertEqual(compare(self.findings, [self.three]), ([self.findings[1]], []))

    def test_a_function_joining_an_accepted_group_makes_the_finding_new(self):
        pair = keys("src/a.rs first", "src/b.rs second")
        new, stale = compare(self.findings, [pair, self.choose])
        self.assertEqual(new, [self.findings[0]])
        self.assertEqual(stale, [(pair, pair)])

    def test_a_group_no_longer_reported_is_stale(self):
        self.assertEqual(compare(self.findings[:1], [self.three, self.choose]), ([], [(self.choose, self.choose)]))

    def test_a_function_no_longer_reported_is_stale_in_its_group(self):
        four = self.three | {"src/z.rs gone"}
        self.assertEqual(compare(self.findings, [four, self.choose]), ([], [(four, keys("src/z.rs gone"))]))


if __name__ == "__main__":
    unittest.main()
