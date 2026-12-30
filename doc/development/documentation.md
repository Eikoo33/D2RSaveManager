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
| business | [calculation-engine.md](../functional/calculation-engine.md) | the rules that compute the statistics, the damage, the skills and the auras of the character sheet: the layers of the engine, each calculation with its source, its examples and its degree of proof | the same as above. The rules on the items themselves are in business-rules.md |
| functional | [functional-specification.md](../functional/functional-specification.md), [ui-design.md](../technical/ui-design.md) for the visual choices | what the application does: the `EF-` / `RG-` / `ENF-` requirements, screens, messages in both languages, refusals named by their meaning | API codes, DTO fields, setting keys (a setting is named by its label in the interface), storage file names, game table columns, crate or function names |
| technical | `doc/technical/`, `doc/development/`, `doc/procedures/`, `doc/installation/` | code, API codes, DTO fields, setting keys, byte layouts, commands | a game rule or formula that the business rules or the calculation engine hold: one line and a link instead |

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
- Every citation of a requirement identifier, of an error code of the API or of a key of `settings.json` is a link to its definition. The section [Links of the identifiers](#links-of-the-identifiers) gives the rule.
- The procedures of `doc/procedures/` stay followable step by step, in the same order.

## Links of the identifiers

An identifier is defined once. Its definition carries an invisible anchor. Every other mention of the identifier is a link to that anchor.

### The families of identifiers

| Family | Example | Defined in | Where the anchor stands |
|---|---|---|---|
| requirements | `EF-…`, `RG-…`, `ENF-…` with a number | [functional-specification.md](../functional/functional-specification.md) | between the dash of the item and the bold identifier |
| error codes of the API | the `code` of an error answer | [api.md](../technical/api.md) | in a table cell, just before the code |
| keys of `settings.json` | the key of a setting | [configuration.md](../technical/configuration.md) | in the Key cell of the table of the settings, just before the key |

The anchor is an empty HTML element. Its `id` is the identifier in lower case. An underscore becomes a dash.

```markdown
- <a id="rg-arc-04"></a>**RG-ARC-04** The move is refused while D2R.exe is running.

| <a id="game-running"></a>`GAME_RUNNING` | 409 | D2R.exe is running |

| "Backup folder" | <a id="backupdir"></a>`backupDir` | the backup folder |
```

The properties `d2r.*` and the variables `D2R_*` are not identifiers of these families. They get no link.

### A new requirement

A new requirement is written without its anchor. The script adds it when it runs with `--fix`.

The script recognises a requirement only in this form:

- the line starts with `- `, without indentation;
- the bold identifier follows at once.

An indented item is not a definition. The script reads it as a citation.

### A new error code

The contract lists the error codes. The list is the `enum` of the schema `ErrorCode` in `openapi.yaml`. Each code of this list has one definition in `api.md`. The script cannot guess which row defines a code. So the writer adds the anchor by hand.

1. Choose the row that defines the code. The table below gives the rule.
2. Write the anchor just before the code span, in the cell of the code.
3. Run the script with `--fix`. It links the other mentions of the code.

| The code | The row that carries its anchor |
|---|---|
| has its own row in the table "Codes of the application" | that row |
| is a code of the HTTP layer | its first row in the table "Errors of the HTTP layer" |
| belongs to one route or one feature | its row in the error table of that section, the one that gives the status or the case |

The check reports a code of the contract without anchor. It also reports an anchor whose code the contract does not list.

### A new setting key

The store of the settings reads the keys of `settings.json`. This store is `JsonSettingsStore`, in `d2r-infra`. Each key it reads has one definition. The definition is the row of the key in the table of `configuration.md`. The heading of that table is "Settings editable in the interface (`settings.json`)".

1. Add the row of the key to that table.
2. Write the anchor just before the key, in the Key cell.
3. Check whether the key also names something else. The next section tells what to do then.
4. Run the script with `--fix`.

The check reports a key of the store without anchor. It also reports an anchor whose key the store does not read.

### A key that also names something else

Some keys are also the name of a field of another DTO of the API, or a word of the game. `gameKind` is a setting, and a field of a character. Such a key is ambiguous.

The script holds the list of the ambiguous keys. This list is `ambiguous`, in the family `SETTING_KEYS`. It holds eight keys:

| Ambiguous key | What else it names |
|---|---|
| `savesDir` | a field of the status and of a scan of the history |
| `language` | a field of the status and of a scan of the history, a module of `d2r-game-data` |
| `itemLanguage` | a field of the status and of a scan of the history |
| `muleRegex` | a field of the status, a function of the front end |
| `scanIntervalMinutes` | a field of the status |
| `datedCollections` | a field of the inspection and of the result of an import |
| `gameKind` | a field of a character, of a shared stash and of a game mode |
| `hardcore` | a field of a character, of a shared stash and of a game mode, a word of a file name |

The other keys are linked wherever they stand alone in a code span.

#### Where an ambiguous key is always linked

The script links every ambiguous key in these places. They are the `contexts` of the family `SETTING_KEYS`.

| Context | Why |
|---|---|
| `configuration.md` | the document only speaks of the settings |
| `windows-installer.md` | the document only speaks of the settings |
| `installer-manual-test.md` | the document only speaks of the settings |
| the section "Settings" of `api.md`, with its sub-sections | the fields of that section are the settings |

A new document that only speaks of the settings is added to `contexts` in the script. Otherwise its ambiguous keys stay without link.

The context of `api.md` is the exact heading "Settings". The check reports a context whose document or heading no longer exists. So a renamed heading is reported. The fix is to write the new heading in `contexts`.

#### Where an ambiguous key is linked by its neighbours

Elsewhere, the script links an ambiguous key only when the text next to it says it is the setting. Only spaces stand between the key and that text. Upper and lower case do not matter.

| What stands next to the key | Example |
|---|---|
| "setting" or "settings" just before the key | ``the setting `gameKind` `` |
| the same word followed by a colon | ``two settings: `language` `` |
| the same word, then an opening parenthesis | ``its settings (`language`)`` |
| "setting" or "settings" just after the key | ``the `datedCollections` setting`` |
| `settings.json`, then the key in parentheses | ``written in `settings.json` (`gameKind`)`` |
| `settings.json`, then "is", then the key | ``its key in `settings.json` is `datedCollections` `` |
| the key, then "in", "of" or "from", then `settings.json` | ``the value of `gameKind` in `settings.json` `` |
| the key, then "line" or "lines", then "in", "of" or "from", then `settings.json` | ``the `hardcore` line of `settings.json` `` |
| a first table cell `Settings`, then the key at the start of the next cell | ``\| `Settings` \| `gameKind` \| the mode \|`` |

A list of code spans counts as one key. The script links every ambiguous key of the list when one end of the list touches one of the texts above.

| What joins two code spans of a list | Example |
|---|---|
| a comma | ``the settings `gameKind`, `hardcore` `` |
| "and", "or" or "then", with or without a comma before | ``the `gameKind` and `hardcore` settings`` |
| a slash between spaces | ``the settings `language` / `itemLanguage` `` |

Anything else between two code spans breaks the list. A parenthesis after a key breaks it too.

Anywhere else, the script leaves the ambiguous key alone and reports nothing.

#### What the writer does

- To link an ambiguous key that the script leaves alone, write the link by hand. Or add the word "setting" next to the key.
- A new key that also names a field of another DTO goes into the list `ambiguous`.

### The citations

| Where the identifier is written | What it becomes |
|---|---|
| a code span that holds only the identifier | a link around the code span |
| plain text, in parentheses or not, for a requirement | a link, `[RG-ARC-04](…#rg-arc-04)` |
| a range or a list of identifiers | one link per identifier named |
| the document that defines the identifier | a link to the bare anchor, `#rg-arc-04` |
| another document | a link with the relative path of the defining document |

The identifier stays as it is in these places:

- a heading, because a heading never holds a link;
- a fenced code block and a Mermaid diagram, so a JSON example is never changed;
- a code span that holds more than the identifier;
- the text of a link to another place, for example an entry of a table of contents;
- the content of an HTML `<a>…</a>` element;
- an HTML comment;
- the alt text of an image;
- a family of requirements written with a wildcard, such as `EF-COF-*`.

The script recognises an error code or a setting key only in a code span. A word of the same shape that is not defined is not an identifier. The script ignores such a word. Examples:

- an environment variable;
- a constant;
- a status of the HTTP library;
- a field of a DTO.

The script leaves a link written by hand around an error code or a setting key as it is, wherever it points.

### The script

`tools/doc_links.py` keeps the anchors and the links in step. It reads `README.md`, `llm.md` and `doc/`. It skips `doc/archive/` and `doc/versions/`.

| Command | What it does |
|---|---|
| `python3 tools/doc_links.py` | lists the problems as `file:line: message` and changes no file |
| `python3 tools/doc_links.py --fix` | adds the missing anchors and links, then lists the problems it cannot fix |
| `python3 tools/doc_links.py --root <folder>` | works on another copy of the repository than the one of the script. `--fix` can be added |

The last line of the output is the count of the problems: `N problems`.

The check reports these problems:

| Problem | Fixed by `--fix` |
|---|---|
| an identifier cited without a link | yes |
| a link of a requirement that points to another place | yes |
| a requirement defined without its anchor | yes |
| an anchor whose `id` does not match the identifier that follows it | yes |
| a requirement cited but never defined | no |
| a link to the anchor of a requirement that does not exist | no |
| a link to the anchor of an error code or of a key that is no longer defined. The check sees it only when the text of the link is the code span of that identifier | no |
| a context of an ambiguous key whose document or heading no longer exists | no |
| an identifier defined twice | no |
| an error code of the contract, or a key of the store, without definition | no |
| an error code or a key defined that its list does not hold | no |

| Exit code | When |
|---|---|
| 0 | no problem |
| 1 | problems |
| 2 | a file cannot be read |

The script reads these files:

- the documents;
- `doc/technical/openapi.yaml`, for the list of the error codes;
- `backend/crates/d2r-infra/src/json_settings_store.rs`, for the list of the keys.

A family is one entry of `FAMILIES` in the script. The entry gives:

- the pattern of an identifier;
- the document that defines it;
- how the script recognises a definition;
- the file that lists the identifiers, when there is one.

## Checks before a commit

1. No fact is lost: read the removed words of `git diff --word-diff` on each document.
2. Every identifier is still there.
3. Every link and anchor resolves. `python3 tools/doc_links.py` reports no problem.
4. No prose line holds several facts chained with ";".
5. `doc/technical/openapi.yaml` and `backend/testdata/openapi.yaml` are identical (`cmp`).
