#!/usr/bin/env python3
"""Keeps the links of the documentation from an identifier to its definition.

Three families of identifiers: the requirements (functional-specification.md), the error codes of the API (api.md)
and the keys of settings.json (configuration.md).

Without argument, lists as `file:line: message` every identifier cited without a link to its definition, every link
to an anchor that does not exist, every identifier never defined, every definition without its anchor and every
identifier defined twice. With --fix, adds the missing anchors and links, then lists what is left.

Exit code: 0 without problem, 1 otherwise, 2 when a document, or a file that lists identifiers, cannot be read.
"""
import argparse
import posixpath
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
# Never updated (doc/development/documentation.md), so never linked nor checked.
EXCLUDED = ("doc/archive/", "doc/versions/")

ANCHOR = r'(?P<anchor>(?:<a id="[^"]*"></a>)?)'
# A code span, linked or not, and what joins two of them in a list.
SPAN = r"(?:\[`[^`]*`\]\([^)]*\)|`[^`]*`)"
SEPARATOR = r"(?:,|,?\s+(?:and|or|then)|\s+/)?\s+"
ANCHOR_ALONE = re.compile(r'<a id="[^"]*"></a>')
FENCE = re.compile(r"\s*(`{3,}|~{3,})(.*)")
HEADING = re.compile(r" {0,3}#{1,6}(\s|$)")
# What a line holds besides plain text: code spans, links and images, HTML elements. Only plain text and a code
# span that is exactly an identifier become links.
TOKEN = re.compile(
    r"""(?<!`)(?P<ticks>`+)(?!`)(?P<code>.+?)(?<!`)(?P=ticks)(?!`)
    |(?P<image>!)?\[(?P<text>(?:`[^`]*`|\[[^\]]*\]|[^\[\]])*?)\]
        \((?P<target>[^\s()]*(?:\([^\s()]*\)[^\s()]*)*)(?P<title>\s+"[^"]*")?\)
    |<a\b[^>]*>.*?</a>|<!--.*?-->|<[A-Za-z/][^>]*>""",
    re.VERBOSE,
)


@dataclass(frozen=True)
class Family:
    """Identifiers of one kind, all defined in the same document.

    `identifier` is the pattern of one identifier.

    `definition` is the pattern of the start of the line that defines one: `{anchor}` stands where its anchor goes,
    `{identifier}` where the identifier is. The script then adds the anchor. Without `definition`, the anchor is
    written by hand: a definition is the anchor followed at once by the identifier in a code span.

    `closed`: the pattern is loose, so only the identifiers defined count. Another word of the same shape is ignored.
    A citation is then a code span, never plain text, and a link written by hand is left alone.

    `listed`: a file of the repository and the function that reads from its text the identifiers to define.

    `ambiguous`: the identifiers that also name something else. One of them is a citation only in the `contexts`,
    or when `before` ends the text before it, or `after` starts the text after it, itself or through a list of code
    spans. Elsewhere it is left alone. A context is a document, or `document#Heading` for one of its sections."""

    name: str
    identifier: str
    document: str
    definition: str = None
    closed: bool = False
    listed: tuple = None
    ambiguous: frozenset = frozenset()
    contexts: tuple = ()
    before: str = None
    after: str = None

    def names(self, identifier, path, titles, before, after):
        """Whether the code span `identifier` is a citation, in the document `path`, under the headings `titles`,
        between the texts `before` and `after` of its line."""
        if identifier not in self.ambiguous or not {path, *(f"{path}#{title}" for title in titles)}.isdisjoint(self.contexts):
            return True
        return bool(
            re.search(rf"(?:{self.before})(?:{SPAN}{SEPARATOR})*$", before, re.IGNORECASE)
            or re.match(rf"(?:{SEPARATOR}{SPAN})*(?:{self.after})", after, re.IGNORECASE)
        )

    def anchor(self, identifier):
        return identifier.lower().replace("_", "-")

    def definition_pattern(self):
        identifier = f"(?P<id>{self.identifier})(?![A-Za-z0-9_])"
        if self.definition is None:
            return re.compile(f'<a id="[^"]*"></a>`{identifier}`')
        return re.compile(self.definition.format(anchor=ANCHOR, identifier=identifier))

    def target(self, path, identifier):
        """The link to the definition, as written in the document `path`."""
        file = "" if path == self.document else posixpath.relpath(self.document, posixpath.dirname(path))
        return f"{file}#{self.anchor(identifier)}"


REQUIREMENTS = Family(
    name="requirement",
    identifier=r"(?:EF|RG|ENF)(?:-[A-Z]+)?-[0-9]+[a-z]?",
    document="doc/functional/functional-specification.md",
    definition=r"- {anchor}\*\*{identifier}",
)


def openapi_error_codes(contract):
    """The error codes of the contract: the `enum` of its schema `ErrorCode`."""
    schema = re.search(r"^    ErrorCode:\n(?:      (?!enum:).*\n)*      enum:\n((?:        - .*\n)+)", contract, re.MULTILINE)
    return set(re.findall(r"- ([A-Z0-9_]+)", schema[1])) if schema else set()


API_CODES = Family(
    name="API error code",
    identifier=r"[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)+",
    document="doc/technical/api.md",
    closed=True,
    listed=("doc/technical/openapi.yaml", openapi_error_codes),
)


def settings_keys(store):
    """The keys of settings.json: those the store of the settings reads from the file."""
    return set(re.findall(r'\(&map, "(\w+)"\)', store))


SETTING_KEYS = Family(
    name="setting key",
    identifier=r"[a-z][A-Za-z0-9]*",
    document="doc/technical/configuration.md",
    closed=True,
    listed=("backend/crates/d2r-infra/src/json_settings_store.rs", settings_keys),
    # Also a field of another DTO of the API than the settings (openapi.yaml), or a word of the game.
    ambiguous=frozenset(
        ["savesDir", "language", "itemLanguage", "muleRegex", "datedCollections", "gameKind", "hardcore", "scanIntervalMinutes"]
    ),
    contexts=(
        "doc/technical/configuration.md",
        "doc/installation/windows-installer.md",
        "doc/procedures/installer-manual-test.md",
        "doc/technical/api.md#Settings",
    ),
    # "the setting `key`", "its settings (`key`", "`settings.json` (`key`", "in `settings.json` is `key`", and a row
    # of a table of DTO fields whose first cell is `Settings`.
    before=r"\bsettings?:?\s+\(?|`settings\.json`\s+(?:\(|is\s+)|^\|\s*`Settings`\s*\|\s*",
    # "`key` setting", "`key` in `settings.json`", "`key` lines of `settings.json`".
    after=r"\s+(?:settings?\b|(?:lines?\s+)?(?:in|of|from)\s+`settings\.json`)",
)
FAMILIES = (REQUIREMENTS, API_CODES, SETTING_KEYS)


def lines_and_headings(text):
    """(index, line without its line ending, line ending, titles of the headings above it) of every line outside a
    fenced code block. For a heading, the line and its ending are None, and the last title is its own."""
    fence, titles = None, {}
    for index, line in enumerate(text.split("\n")):
        body = line.removesuffix("\r")
        mark = FENCE.match(body)
        if fence:
            if mark and mark[1].startswith(fence) and not mark[2].strip():
                fence = None
        elif mark and not (mark[1][0] == "`" and "`" in mark[2]):
            fence = mark[1]
        elif HEADING.match(body):
            level = len(body.lstrip()) - len(body.lstrip().lstrip("#"))
            titles = {**{above: title for above, title in titles.items() if above < level}, level: body.strip().strip("#").strip()}
            yield index, None, None, tuple(titles.values())
        else:
            yield index, body, line[len(body) :], tuple(titles.values())


def prose_lines(text):
    """The lines outside a fenced code block and a heading."""
    return (line for line in lines_and_headings(text) if line[1] is not None)


def missing_contexts(family, root, names):
    """The contexts of the family that name a document, or a heading of a document, that does not exist."""
    problems = []
    for context in sorted(family.contexts):
        document, _, heading = context.partition("#")
        reason = None
        if document not in names:
            reason = "no such document"
        elif heading and not any(line is None and titles[-1] == heading for _, line, _, titles in lines_and_headings(read(root, document))):
            reason = f'no heading "{heading}"'
        if reason:
            problems.append((document, 1, f"{reason}: a context of the {family.name} family in tools/doc_links.py names it"))
    return problems


def definitions(family, text):
    """The identifiers the text defines, each with its line number, and the second definitions as problems."""
    pattern = family.definition_pattern()
    found, problems = {}, []
    for index, line, _, _ in prose_lines(text):
        for match in pattern.finditer(line) if family.definition is None else filter(None, [pattern.match(line)]):
            if match["id"] in found:
                problems.append((index + 1, f"{match['id']} is already defined at line {found[match['id']]}"))
            else:
                found[match["id"]] = index + 1
    return found, problems


def scan(path, text, defined):
    """The text of the document `path` with its anchors and links fixed, and the problems of the text as given:
    (line number, message). `defined` gives, for each family, its identifiers defined."""
    families = list(defined)
    citation = re.compile(
        "(?<![A-Za-z0-9_-])(?:" + "|".join(family.identifier for family in families if not family.closed) + ")(?![A-Za-z0-9_])"
    )
    exact = [re.compile(family.identifier) for family in families]
    problems = []

    def family_of(identifier):
        """The family of an identifier. A closed family only knows the identifiers defined."""
        for family, pattern in zip(families, exact):
            if pattern.fullmatch(identifier) and (identifier in defined[family] or not family.closed):
                return family
        return None

    def cited(number, identifier, written, target=None):
        """A citation, written as plain text or code (`target` None) or as the text of a link to `target`."""
        family = family_of(identifier)
        if identifier not in defined[family]:
            problems.append((number, f"{identifier} is not defined in {family.document}"))
            return None
        expected = family.target(path, identifier)
        if target is None:
            problems.append((number, f"{identifier} is not a link to {expected}"))
        elif target != expected:
            problems.append((number, f"the link of {identifier} points to {target}, not to {expected}"))
        return f"[{written}]({expected})"

    def linked(number, target):
        """A link whose text is not an identifier: its anchor must exist when it names an identifier."""
        file, _, fragment = target.partition("#")
        if re.match(r"[A-Za-z][A-Za-z0-9+.-]*:", file):
            return
        document = posixpath.normpath(posixpath.join(posixpath.dirname(path), unquote(file))) if file else path
        for family in families:
            if family.closed or document != family.document:
                continue
            if not re.fullmatch(family.identifier, fragment, re.IGNORECASE):
                continue
            if fragment not in {family.anchor(identifier) for identifier in defined[family]}:
                problems.append((number, f"the anchor #{fragment} does not exist in {family.document}"))

    def plain(number, part):
        if all(family.closed for family in families):
            return part
        return citation.sub(lambda match: cited(number, match[0], match[0]) or match[0], part)

    def token(number, match):
        whole = match[0]
        if match["code"] is not None:
            family = family_of(match["code"])
            before, after = match.string[: match.start()], match.string[match.end() :]
            if not family or not family.names(match["code"], path, titles, before, after):
                return whole
            return cited(number, match["code"], whole) or whole
        if match["text"] is None or match["image"]:
            return whole
        identifier = match["text"].strip("`")
        family = family_of(identifier) if match["text"] in (identifier, f"`{identifier}`") else None
        if family and not family.closed:
            link = cited(number, identifier, match["text"], match["target"])
            return link[:-1] + (match["title"] or "") + ")" if link else whole
        if not family:
            linked(number, match["target"])
            removed(number, match["text"], match["target"])
        return whole

    def removed(number, text, target):
        """A link whose text is a code span of the shape of a closed family, to the anchor that identifier would
        have: the identifier is no longer defined, so the anchor is gone."""
        for family, pattern in zip(families, exact):
            if family.closed and text[:1] == text[-1:] == "`" and pattern.fullmatch(text[1:-1]):
                if target == family.target(path, text[1:-1]):
                    problems.append((number, f"the anchor #{family.anchor(text[1:-1])} does not exist in {family.document}"))

    def anchored(number, anchor, match):
        """The right anchor when `match` is a code span that the anchor before it makes a definition, else None."""
        family = family_of(match["code"]) if match["code"] is not None else None
        if not family or family.definition is not None or path != family.document:
            return None
        expected = f'<a id="{family.anchor(match["code"])}"></a>'
        if anchor != expected:
            problems.append((number, f"the anchor of {match['code']} is not {expected}"))
        return expected

    def inline(number, part):
        result, end, before = [], 0, None
        for match in TOKEN.finditer(part):
            anchor = anchored(number, before[0], match) if before and before.end() == match.start() else None
            if anchor:
                result[-1:] = [anchor, match[0]]
            else:
                result += [plain(number, part[end : match.start()]), token(number, match)]
            end, before = match.end(), match if ANCHOR_ALONE.fullmatch(match[0]) else None
        return "".join(result) + plain(number, part[end:])

    def definition(number, line):
        """The line with the anchor of the identifier it defines, or None when it defines none."""
        for family in families:
            match = family.definition_pattern().match(line) if path == family.document and family.definition else None
            if match:
                anchor = f'<a id="{family.anchor(match["id"])}"></a>'
                if match["anchor"] != anchor:
                    problems.append((number, f"the definition of {match['id']} has no anchor {anchor}"))
                start, end = match.span("anchor")
                return line[:start] + anchor + line[end : match.end()] + inline(number, line[match.end() :])
        return None

    lines = text.split("\n")
    for index, line, ending, titles in prose_lines(text):
        fixed = definition(index + 1, line)
        lines[index] = (inline(index + 1, line) if fixed is None else fixed) + ending
    return "\n".join(lines), problems


def documents(root):
    """The documents kept in step, as paths relative to the root."""
    names = ["README.md", "llm.md"] + sorted(file.relative_to(root).as_posix() for file in (root / "doc").rglob("*.md"))
    return [name for name in names if not name.startswith(EXCLUDED) and (root / name).is_file()]


def read(root, name):
    return (root / name).read_bytes().decode("utf-8")


def main(arguments=None, families=FAMILIES):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--fix", action="store_true", help="add the missing anchors and links")
    parser.add_argument("--root", type=Path, default=ROOT, help="the repository (default: the one of this script)")
    options = parser.parse_args(arguments)
    root = options.root
    try:
        defined, problems = {}, []
        for family in families:
            defined[family], found = definitions(family, read(root, family.document))
            if family.listed:
                file, identifiers = family.listed
                listed = identifiers(read(root, file))
                found += [
                    (1, f'{identifier} of {file} has no definition: write <a id="{family.anchor(identifier)}"></a> before its code span')
                    for identifier in sorted(listed - defined[family].keys())
                ]
                found += [
                    (line, f"{identifier} is defined, but {file} does not list it")
                    for identifier, line in defined[family].items()
                    if identifier not in listed
                ]
            problems += [(family.document, line, message) for line, message in found]
            problems += missing_contexts(family, root, documents(root))
        for name in documents(root):
            text = read(root, name)
            fixed, found = scan(name, text, defined)
            if options.fix and fixed != text:
                (root / name).write_bytes(fixed.encode("utf-8"))
                found = scan(name, fixed, defined)[1]
            problems += [(name, line, message) for line, message in found]
    except (OSError, UnicodeDecodeError) as error:
        print(error, file=sys.stderr)
        return 2
    for name, line, message in sorted(problems, key=lambda problem: problem[:2]):
        print(f"{name}:{line}: {message}")
    print(f"{len(problems)} problem{'' if len(problems) == 1 else 's'}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
