#!/usr/bin/env python3
"""Lists what a new version of the game changed against the tables and texts embedded in the application.

Usage: compare.sh EXTRACTION [--root REPOSITORY]
EXTRACTION: a folder written by extract.sh (excel/, excel/base/, strings/).

Every embedded file is compared, on the columns it has. Exit code: 0 no difference, 1 differences,
2 a folder that cannot be read.
"""
import argparse
import json
import sys
from pathlib import Path

CORE = "backend/crates/d2r-core/donnees"
CODEC = "backend/crates/d2r-game-data/donnees/codec"
# embedded folder, its name in the report, folder of the extraction
TABLES = [
    (f"{CORE}/excel/reign-of-the-warlock", "excel/reign-of-the-warlock", "excel"),
    (f"{CORE}/excel/expansion", "excel/expansion", "excel/base"),
    (f"{CODEC}/105", "codec/105", "excel"),
    (f"{CODEC}/105-expansion", "codec/105-expansion", "excel/base"),
]
# "#": the saves, or the code, name a row by its position, or no column names it alone
KEYS = {"uniqueitems": "*id", "setitems": "*id", "magicprefix": "#", "magicsuffix": "#", "automagic": "#",
        "rareprefix": "#", "raresuffix": "#", "lowqualityitems": "#", "hireling": "#"}
# files that keep only a part of the texts of the game
REDUCED_STRINGS = {"quests", "levels"}


def read_table(text):
    """The header, in lower case, and the rows that are not blank."""
    lines = text.lstrip("\ufeff").replace("\r", "").split("\n")
    header = [name.strip().lower() for name in lines[0].split("\t")]
    rows = [[cell.strip() for cell in line.split("\t")] for line in lines[1:] if line.strip()]
    return header, [row + [""] * (len(header) - len(row)) for row in rows]


def key_of(table, header):
    return KEYS.get(table) or ("code" if "code" in header else header[0])


def keyed(table, key, names):
    """The cells of `names` of each row, by its key. A key met again is numbered."""
    header, rows = table
    at = [header.index(name) for name in names]
    seen, result = {}, {}
    for position, row in enumerate(rows, 1):
        if key == "#":
            name = f"row {position}"
        elif row[0] == "Expansion" and not any(row[1:]):
            continue  # separator row
        else:
            name = row[header.index(key)] or f"(no {key}) {row[0]}"
        seen[name] = seen.get(name, 0) + 1
        result[name if seen[name] == 1 else f"{name} #{seen[name]}"] = [row[i] for i in at]
    return result


def compare_tables(old, new, key):
    """The differences between two tables, on the columns of the old one."""
    old_header, new_header = [name for name in old[0] if name], [name for name in new[0] if name]
    lines = [f"column removed: {name}" for name in old_header if name not in new_header]
    added = [name for name in new_header if name not in old_header]
    if added:
        lines.append(f"columns the application does not have: {', '.join(added)}")
    if key != "#" and key not in new_header:
        return lines + [f"rows not compared: the key column {key} is missing"]
    names = [name for name in old_header if name in new_header]
    before, after = keyed(old, key, names), keyed(new, key, names)

    def filled(cells):
        return ", ".join(f"{name}={cell}" for name, cell in zip(names, cells) if cell)

    lines += [f"row removed: {k} ({filled(before[k])})" for k in before if k not in after]
    lines += [f"row added: {k} ({filled(after[k])})" for k in after if k not in before]
    lines += [f"row changed: {k}, {name}: {a or '(empty)'} -> {b or '(empty)'}"
              for k in before if k in after for name, a, b in zip(names, before[k], after[k]) if a != b]
    return lines


def compare_strings(old, new, whole):
    """The differences between two text files, on the fields of the old one. `whole`: the old one keeps every text."""
    def by_key(entries):
        return {(entry["id"], entry["Key"]): entry for entry in entries}

    before, after = by_key(old), by_key(new)
    lines = [f"text removed: {k[1]}" for k in before if k not in after]
    if whole:
        lines += [f"text added: {k[1]} ({after[k].get('enUS')})" for k in after if k not in before]
    lines += [f"text changed: {k[1]}, {field}: {entry[field]} -> {after[k].get(field)}"
              for k, entry in before.items() if k in after for field in entry if entry[field] != after[k].get(field)]
    return [line.replace("\n", "\\n") for line in lines]


def compare_files(old, new):
    if not new.is_file():
        return ["the game no longer has this file"]
    before, after = (path.read_text(encoding="utf-8-sig", errors="surrogateescape") for path in (old, new))
    if old.suffix == ".json":
        return compare_strings(json.loads(before), json.loads(after), old.stem not in REDUCED_STRINGS)
    before, after = read_table(before), read_table(after)
    return compare_tables(before, after, key_of(old.stem, before[0]))


def main(argv, out=print):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("extraction", type=Path)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args(argv)
    if not (args.extraction / "excel").is_dir():
        out(f"{args.extraction}: no excel folder, this is not an extraction of extract.sh")
        return 2
    pairs = [(old, f"{name}/{old.name}", args.extraction / source / old.name)
             for folder, name, source in TABLES for old in sorted((args.root / folder).glob("*.txt"))]
    pairs += [(old, f"strings/{old.name}", args.extraction / "strings" / old.name)
              for old in sorted((args.root / CORE / "strings").glob("*.json"))]
    if not pairs:
        out(f"{args.root}: no embedded table found")
        return 2
    different = 0
    for old, name, new in pairs:
        lines = compare_files(old, new)
        if lines:
            different += 1
            out(f"== {name}")
            for line in lines:
                out(f"  {line}")
    out(f"{len(pairs)} files compared, {different} different")
    return 1 if different else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(errors="backslashreplace")
    sys.exit(main(sys.argv[1:]))
