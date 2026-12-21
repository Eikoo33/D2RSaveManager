# Writing the documentation

[← Index](../../llm.md)

The rules every change of the documentation follows, so that a reader finds one fact by scanning the headings and the first words of the bullets (Backlog task TASK-70).

## Scope

| Documents | Rules |
|---|---|
| `README.md`, `llm.md` and every file of `doc/`, except those below | all the rules of this page |
| `doc/functional/user-guide.md` | its own form: it is written for the user of the application |
| `doc/archive/`, `doc/versions/` | never updated |
| `CLAUDE.md` | not restructured; it keeps the date and the author of each working rule |

## Three levels of documents

Each fact lives in the document of its level. The other levels link to it and do not repeat it.

| Level | Documents | What it holds | What it never holds |
|---|---|---|---|
| business | [business-rules.md](../functional/business-rules.md) | the rule of the game or of the domain, true without the application, with its source: a game table and its columns, "save format", "D2R behaviour", "outside sources" | setting keys, API codes, trigger or result codes, DTO fields, crate or function names, repository paths, id formats, messages of the application |
| functional | [functional-specification.md](../functional/functional-specification.md), [ui-design.md](../technical/ui-design.md) for the visual choices | what the application does: the `EF-` / `RG-` / `ENF-` requirements, screens, messages in both languages, refusals named by their meaning | API codes, DTO fields, setting keys (a setting is named by its label in the interface), storage file names, game table columns, crate or function names |
| technical | `doc/technical/`, `doc/development/`, `doc/procedures/`, `doc/installation/` | code, API codes, DTO fields, setting keys, byte layouts, commands | a game rule or formula that the business rules hold: one line and a link instead |

How the levels are tied together:

- the technical details of a business rule are in [rules-implementation.md](../technical/rules-implementation.md), under the same title as the rule;
- [api.md](../technical/api.md) gives, for each API code, its meaning and the requirement it serves;
- [configuration.md](../technical/configuration.md) gives, for each setting key, its label in the interface;
- a passage that leaves a document leaves a link at its place.

## Form

The form follows the structure of the content, not its length.

| Content | Form |
|---|---|
| steps, an order | a numbered list |
| cases, conditions | a table of cases: case, what happens, requirement |
| items of the same kind that share attributes | a table |
| items of the same kind without attributes | a bullet list |
| distinct topics | titled sub-sections, one heading per rule or topic |
| one fact | a short paragraph |
| a flow, a sequence, a dependency graph | a Mermaid diagram, where it helps |

- One fact per sentence or per bullet.
- No long sentence chained with semicolons or nested parentheses.
- A list or a table is never made of unrelated facts.
- A table cell stays short: a cell that needs several sentences means the content is not a table.
- Blocks are separated by blank lines.

## Sentences

Sentences are short and plain. A reader understands each one at the first reading.

| Rule | Instead of | Write |
|---|---|---|
| one idea per sentence | a sentence that chains facts with ";", ":" or "and" | one sentence per fact |
| the subject, then the verb, at the start | a subject cut from its verb by an aside | the aside in a sentence of its own |
| no stacked relative clauses | "a list whose name a list of that mode already has" | "two lists can have the same name" |
| no long parenthesis | a parenthesis that holds a rule or several cases | a sentence, a list or a table |
| the active voice | "the file is read by the scan" | "the scan reads the file" |
| the same word for the same thing | "backup", then "copy", then "archive" for one thing | one word, everywhere in the document |

- Cases written in prose become a table. Steps become a numbered list.
- A sentence that is already plain is left as it is.
- A rewrite never changes a fact, an identifier, a figure nor a heading.

The agent `doc-reviewer` (`.claude/agents/doc-reviewer.md`) reviews the wording of one document at a time with these rules.

## Keywords

Every keyword is explained where it first appears in a section.

| Keyword | How it is explained |
|---|---|
| a game code (`poti`, `xyz`, `cm3`), a column of a game table (`carry1`, `op`), a statistic (`item_fasterattackrate`), a property code | its name in the game, checked in the game tables of `backend/crates/*/donnees/`; several together go in a table: code, name, what it is |
| a module, function, type, field or file of the code | what it does, taken from the code; several together go in a table: crate or folder, name, what it does |
| an API code, a setting key, an abbreviation | a few words next to it |

- A list of bare keywords is never acceptable.
- An explanation is never invented: it is checked in the repository. A keyword that cannot be explained from the repository is reported to the user.

## What the documentation does not hold

| Not written | Example | What stays |
|---|---|---|
| the author and the date of a decision | "(user decision, 2026-12-11)", "orchestrator choice", a quoted request | the rule, stated as a fact |
| the history | "Formerly…", "it replaced…", "delivered on…", "since…", "Bug fixed on…" | the current state |
| the increment labels of the development | "S6", "9ak", "TASK-26 F10" | the feature name and the Backlog task id |
| line numbers | "line ~340" | the name of the function, type or test |

What is kept on purpose:

- "a choice of the application, not a rule of the game", "hypothesis", "known limit", "to be confirmed in the game";
- the date of a check ("checked in the game on 2026-12-14", "Read from the code (2026-12-17)"), of a measurement and of a source commit;
- a requirement marked *Removed* or *Withdrawn*, on one line, so that its identifier is not reused;
- a question to ask the user inside a procedure ("this is a user decision: ask").

The decisions and their dates are in the Backlog tasks; the history is in git.

## Headings, links and identifiers

- A heading that other files link to is not renamed. Before renaming one, search the repository for its anchor.
- Two headings of a document never have the same text: a repeated sub-heading names its screen or its topic ("Card column of the Items tab").
- Every relative link and anchor resolves.
- A long document starts with a table of contents. A part that outgrows it gets its own file, named after the document (`frontend-character-sheet.md`); the document keeps the heading, followed by a link.
- An `EF-` / `RG-` / `ENF-` identifier is never renumbered. In the functional specification it is bold, at the start of its own item.
- Every citation of a requirement identifier is a link to its definition. The section [Links of the identifiers](#links-of-the-identifiers) gives the rule.
- The procedures of `doc/procedures/` stay followable step by step, in the same order.

## Links of the identifiers

A requirement is defined once, in [functional-specification.md](../functional/functional-specification.md). Its definition carries an invisible anchor. Every other mention of its identifier is a link to that anchor.

### The definition and its anchor

The anchor is an empty HTML element. It stands between the dash of the item and the bold identifier. Its `id` is the identifier in lower case.

```markdown
- <a id="rg-arc-04"></a>**RG-ARC-04** The move is refused while D2R.exe is running.
```

A new requirement is written without its anchor. The script adds it.

### The citations

| Where the identifier is written | What it becomes |
|---|---|
| plain text, in parentheses or not | a link, `[RG-ARC-04](…#rg-arc-04)` |
| a code span that holds only the identifier | a link around the code span |
| a range or a list of identifiers | one link per identifier named |
| the functional specification itself | a link to the bare anchor, `#rg-arc-04` |
| another document | a link with the relative path of the functional specification |

The identifier stays plain text in these places:

- a heading, because a heading never holds a link;
- a fenced code block and a Mermaid diagram;
- a code span that holds more than the identifier;
- the text of a link to another place, for example an entry of a table of contents;
- a family of identifiers written with a wildcard, such as `EF-COF-*`.

### The script

`tools/doc_links.py` keeps the anchors and the links in step. It reads `README.md`, `llm.md` and `doc/`. It skips `doc/archive/` and `doc/versions/`.

| Command | What it does |
|---|---|
| `python3 tools/doc_links.py` | lists the problems as `file:line: message` and changes no file |
| `python3 tools/doc_links.py --fix` | adds the missing anchors and links, then lists the problems it cannot fix |

The check reports these problems:

| Problem | Fixed by `--fix` |
|---|---|
| an identifier cited without a link | yes |
| a link of an identifier that points to another place | yes |
| a definition without its anchor | yes |
| an identifier cited but never defined | no |
| a link to the anchor of an identifier that does not exist | no |
| an identifier defined twice | no |

The exit code is 0 without problem, 1 with problems, and 2 when a document cannot be read.

The script handles one family of identifiers today, the requirements. A family is one entry of `FAMILIES` in the script. It gives the pattern of an identifier, the document that defines it and the pattern of a definition.

## Checks before a commit

1. No fact is lost: read the removed words of `git diff --word-diff` on each document.
2. Every identifier is still there.
3. Every link and anchor resolves. `python3 tools/doc_links.py` reports no problem.
4. No prose line holds several facts chained with ";".
5. `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` are identical (`cmp`).
