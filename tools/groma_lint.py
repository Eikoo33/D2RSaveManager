#!/usr/bin/env python3
"""Runs `groma lint` and shows only the findings that tools/groma-accepted.txt does not accept.

Exit code: 0 without new finding nor stale line, 1 otherwise, 2 when groma or the list cannot be read.
"""
import re
import subprocess
import sys
from pathlib import Path

LEDGER = Path(__file__).with_name("groma-accepted.txt")
FUNCTION = re.compile(r"(\s*)(\S+)\s+(\S+):(\d+)")


class LedgerError(Exception):
    pass


def lint_output(code, output, errors):
    """The findings printed by groma, which exits with 1 when it has some. A scanner that fails writes
    to the error output and leaves its files out: the findings are then incomplete, so refused."""
    if code > 1 or errors.strip() or (code == 1 and not output.strip()):
        raise ValueError(f"groma lint failed (exit code {code}): {errors.strip()}")
    return output


def parse_findings(output):
    """One dictionary per finding: "<file> <function>" -> line."""
    findings = []
    for line in output.splitlines():
        if line.strip() in ("", "possible duplicates:", "not identical"):
            continue
        match = FUNCTION.fullmatch(line)
        if not match:
            raise ValueError(f"unknown line in the output of groma lint: {line}")
        indent, name, file, number = match.groups()
        if not indent:
            findings.append({})
        findings[-1][f"{file} {name}"] = int(number)
    return findings


def parse_ledger(text):
    """The group of functions of each accepted finding."""
    groups = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        functions, _, reason = line.partition("|")
        names = [function.strip() for function in functions.split("+")]
        group = frozenset(names)
        # Two functions of one name in one file make one key, like in the findings.
        if len(names) < 2 or "" in names or not reason.strip():
            raise LedgerError(f"line {number}: expected `<file> <function> + <file> <function> | <reason>`")
        groups.append(group)
    return groups


def compare(findings, accepted):
    """The new findings, and the stale groups with the functions to remove from each."""
    new, used = [], {group: set() for group in accepted}
    for finding in findings:
        group = next((group for group in accepted if finding.keys() <= group), None)
        if group is None:
            new.append(finding)
        else:
            used[group].update(finding)
    return new, [(group, group - seen) for group, seen in used.items() if group != seen]


def main():
    try:
        lint = subprocess.run(
            ["groma", "lint", "--max-count", "10000"], capture_output=True, text=True, cwd=LEDGER.parent.parent
        )
        findings = parse_findings(lint_output(lint.returncode, lint.stdout, lint.stderr))
        new, stale = compare(findings, parse_ledger(LEDGER.read_text(encoding="utf-8")))
    except (OSError, ValueError, LedgerError) as error:
        print(error, file=sys.stderr)
        return 2
    for finding in new:
        print("new finding:")
        for function, number in finding.items():
            file, name = function.rsplit(" ", 1)
            print(f"  {name}  {file}:{number}")
    for group, gone in stale:
        print(f"{'line to remove' if group == gone else 'line to trim'} in {LEDGER.name}, no longer reported:")
        for function in sorted(gone):
            print(f"  {function}")
    print(f"{len(findings)} findings, {len(findings) - len(new)} accepted, {len(new)} new, {len(stale)} stale lines")
    return 1 if new or stale else 0


if __name__ == "__main__":
    sys.exit(main())
