# D2R Save Manager

> Local save manager for **Diablo II: Resurrected**, on Windows. It comprises a Rust backend (`backend/`) and a Vue 3 / TypeScript front end (`frontend/`).
>
> The backend:
> - reads the `.d2s` saves and the `.d2i` shared stashes;
> - describes items as the game does (en or fr);
> - indexes them for search;
> - archives characters in folders invisible to the game;
> - backs up the saves.
>
> The Java backend of the versions before 1.0 is available on the `legacy` branch.

This file is the index of the technical documentation, to be read first by an LLM.

- Each link leads to a document in the [doc/](doc/) folder, devoted to a single subject.
- Documents are filed in a subfolder by nature: functional, technical, development, installation, procedures, versions.

## Documentation

### Functional ([doc/functional/](doc/functional/))

What the application does and what it will do.

- [Functional specification](doc/functional/functional-specification.md): what the application does from the user's point of view, as numbered requirements (`EF-…`, `RG-…`, `ENF-…`): scan, characters and their statistics, mules, stashes, items and their requirements, search, archiving, backups and git, settings, languages, scan history, inventory export, item move, limits.
- [User guide](doc/functional/user-guide.md): with screenshots (`doc/functional/images/user-guide/`): the interface at a glance, what the application does, installation, getting started, usage (search syntax, export, item move, archiving, backups and git, scans), settings, data folder and variables, troubleshooting, known limitations. Summarised by the README.
- [Business rules](doc/functional/business-rules.md): lossless archiving, folders, hidden potions, mules, saves backup and git, two languages, settings priority, known limits, item move (invariants, refusals and their API codes), required level, strength, dexterity and class, items described from the tables, ranges of the variable values, spare copies. Game rules about items with their source (game tables and columns, save format, outside sources).
- [Calculation engine](doc/functional/calculation-engine.md): how the numbers of the character sheet are computed, for a character and its mercenary. Layers of the engine, each value step by step (diagrams, examples), active items, life, resistances, defense, attack rating, damage, two weapons, advanced statistics, levels and formulas of the skills, selected skill, spells, passive skills, auras, skills with a duration, glossary, units, roundings, limits, how a rule is proven.
- **Backlog board** ([backlog/](backlog/)): one task per idea, feature, game check or refactoring.
  - Managed with the `backlog` CLI of Backlog.md.
  - Each task has a type (`feature`, `enhancement`, `bug`, `chore`, `docs`, `spike`, `task`, and the project's `refactor` and `game-check`) and domain labels (`backend`, `frontend`, `installer`, `docs`, `game-data`), set in `backlog/config.yml`.
  - Each task has acceptance criteria and a Definition of Done (project defaults in `backlog/config.yml`).
  - One milestone per release: `1.1` to `1.5` published, kept active so that `backlog browser` shows them, `1.6` next.
  - A delivered feature is a Done task: its description holds its goal, its plan the increments and their state, its notes the decisions, its final summary the release and the merge commit.
  - Commands: `backlog task list --plain`, `backlog task view TASK-n --plain`, `backlog board`.

### Technical ([doc/technical/](doc/technical/))

How the application is built.

- [Overview](doc/technical/overview.md): technologies, ports, storage, formats read, general flow.
- [Architecture](doc/technical/architecture.md): hexagonal architecture (diagram, table of the crates and their dependencies, architecture rules, translation files of the backend texts), crates and modules of `backend/`, front-end tree, scan cycle (cache, snapshot, revision, triggers), saves backup, HTTP.
- [Data model](doc/technical/data-model.md): JSON DTOs (`DescribedItem`, `ItemRecord`, `CharacterDetail`, `ItemPage`…), values of `location`, meaning of `x`/`y`, equipment slots.
- [REST API](doc/technical/api.md): `/api/*` routes (including saves backup `/api/backup`), parameters, error formats, search syntax.
- [OpenAPI contract](doc/technical/openapi.yaml): OpenAPI 3.1 contract of the API (routes, parameters, DTO schemas, error codes), checked against the API golden files. Copied into `backend/testdata/openapi.yaml`, identical.
- [Implementation of the business rules](doc/technical/rules-implementation.md): where each business rule is realised (crates, functions, types, fields and codes of the API), under the titles of the business rules. Being filled (Backlog task TASK-70).
- [Front end](doc/technical/frontend.md): Vue views and components, navigation, i18n. Two parts have their own file:
  - [Front end: character sheet](doc/technical/frontend-character-sheet.md): the sheet, its tabs (overview, character, mercenary, skills, quests, items), layout, free space of mules, backup mode;
  - [Front end: item move, buffer and favourite lists](doc/technical/frontend-item-move.md): selection, "Move to…" window, Transfer tab, move buffer, favourite lists, spare copies.
- [Interface design: character sheet](doc/technical/ui-design-character-sheet.md): section 7.3 of the interface design, the layout of the character sheet and of its tabs.
- [Shared base of the mockups](doc/design/common/README.md): what the mockups of `doc/design/` share: style layers, graphic components, fonts and textures with their licences, growth with the window; the table of the components. Once its screen is finished, a mockup keeps only its README. Its pages and its pictures are in the Git history, at the tag `1.10`.
- [Mockup of the Characters tab](doc/design/characters-tab-mockup/README.md): mockup E, the reference of the graphic base in the spirit of D2R (TASK-104) and of the new layout of the Characters tab (TASK-105): its text only.
- [Mockup of the Items tab](doc/design/items-tab-mockup/README.md): the reference of the new layout of the Items tab (TASK-117), made by its review (TASK-106): its text only.
- [Mockup of the Collection tab](doc/design/collection-tab-mockup/README.md): the reference of the new layout of the Collection tab (TASK-118), made by its review (TASK-107): its text only.
- [Mockup of the Transfer tab](doc/design/transfer-tab-mockup/README.md): the reference of the new layout of the Transfer tab (TASK-119), made by its review (TASK-108): its text only.
- [Mockup of the Backups tab](doc/design/backups-tab-mockup/README.md): the reference of the new layout of the Backups tab (TASK-121), made by its review (TASK-109): its text only.
- [Mockup of the Scans tab](doc/design/scans-tab-mockup/README.md): the reference of the new layout of the Scans tab (TASK-122), made by its review (TASK-110): its text only.
- [Mockup of the Settings window](doc/design/settings-window-mockup/README.md): the reference of the new layout of the Settings window (TASK-130), made by its review (TASK-124): its text only.
- [Mockup of the questions, the open lists and the tips](doc/design/dialogs-mockup/README.md): the look of the window of a question (confirmation, warning, question with a field), of the open list of a selector and of the tip of an icon button: its text only.
- [Mockup of the About window and of the new version notice](doc/design/about-window-mockup/README.md): the reference of the new layout of the About window and of the new version notice (TASK-128), made by its review (TASK-125): its text only.
- [Mockup of the Favourites sub-tab](doc/design/favourites-mockup/README.md): the reference of the new layout of the Favourites sub-tab of the Transfer tab (TASK-129), made by its review (TASK-126): its text only.
- [Mockup of the character sheet](doc/design/character-sheet-mockup/README.md): the reference of the new layout of the character sheet and of the shared stash sheet (TASK-131), made by its review (TASK-127): its text only.
- [Mockup of the item card](doc/design/item-card-mockup/README.md): the reference of the headers and of the favourite lists of the item card (TASK-257): two pictures, what it decides, its source.
- [Mockup of the two selected skills](doc/design/selected-skills-mockup/README.md): the reference of the Skills block of the character sheet (TASK-220): what it decides. Its text only.
- [Mockup of the blocks of the character sheet](doc/design/sheet-blocks-mockup/README.md): the reference of the framed blocks of the character sheet (TASK-231): what it decides. Its text only.
- [Mockup of the cards and of the rows of the characters](doc/design/character-card-mockup/README.md): the reference of the card and of the row of a character (TASK-236): what it decides, what the application changed since. Its text only.
- [Mockup of the overlay above the game](doc/design/overlay-mockup/README.md): a first sketch of the small window shown above the game, studied by TASK-148: its four states (at rest, search field, list of results, item card), static pages, screenshots, sources, open points. Nothing of it is built.
- [Mockup of the first version of the overlay](doc/design/overlay-v1-mockup/README.md): the reference of the overlay studied by TASK-148: a clickable page that works offline, a screenshot of each of its 23 states, what it decides (look, transparency, opacity setting), open points. The page of the overlay and its program exist. They were tried in the game.
- [Mockup of the trial of an item](doc/design/try-item-mockup/README.md): the reference of the trial of an item on a character (TASK-249): clickable pages that work offline, their screenshots, where a trial starts, the trial screen, its messages, open points. Nothing of it is built.
- [Mockup of the runeword workshop](doc/design/runeword-workshop-mockup/README.md): the reference of the runeword workshop (TASK-250): clickable pages that work offline, their screenshots, where the workshop opens, the card of a missing runeword, the groups, the choice of the base, the messages, open points. Nothing of it is built.
- [Mockup of the last finds](doc/design/last-finds-mockup/README.md): a draft **to be reworked**, not a reference: the user is not satisfied with it yet (TASK-232). Clickable pages that work offline, their screenshots, what they propose, open points. Nothing of it is built.
- [Study of the overlay above the game](doc/design/overlay-study.md): the reference to build the overlay (TASK-148): technology and licences compared, processes, windows, keyboard, measurements and test in the game, what exists and what is missing for each state of the mockup, new rules, waves and their tasks, open points, risks. The page of the overlay and its program exist. They were tried in the game.
- [Study of the crates of the tables and of the engine](doc/design/tables-and-engine-crates-study.md): the reference of the work of TASK-259 and TASK-258: the target, the order compared, the module by module boundary, the links to cut, the entry of the engine, the tests and the gates, one list of increments, risks.
- [Textured mockup of the Characters tab](doc/design/textured-mockup/README.md): the study of TASK-150: the Characters tab dressed with free textures (stone, metal, ornament band), in two variants. Its text only. It holds the sources and the licences of the textures, the contrast measures and the choices made. Variant B is built in the application: [ui-design.md, Textures](doc/technical/ui-design.md#textures) describes it.
- [Interface design](doc/technical/ui-design.md): visual and interaction design of the web interface: palette and meaning of each colour, typography, outlines and marks of the items, buttons, badges, screen layout, images, dialogs and messages, interaction patterns, accessibility.
- [Storage](doc/technical/storage.md): no database. Data folder, history files `history/scans.json` and `history/backups.json`, logs, what is not stored.
- [Configuration](doc/technical/configuration.md): properties (arguments, environment variables, defaults), `settings.json`, logs, single instance, notification-area icon.

### Development ([doc/development/](doc/development/))

Build, run and test.

- [Development](doc/development/development.md): Rust on Windows through `cargo.exe` from WSL, commands, running on a copy of the saves, screenshots of the user guide, `cargo xtask measure` / `compare`, the links of the identifiers (`tools/doc_links.py`), `groma lint` without the accepted findings (`tools/groma_lint.py`), CI and release.
- [Test strategy](doc/development/testing.md): TDD, coverage gates (`cargo llvm-cov`, Vitest) and mutation gates (`cargo-mutants`), gate on the layers of the modules of `d2r-app`, `cargo xtask verify`, gap ledgers (four files of the overlay in the Rust coverage ledger, the others empty), test conventions, orchestrated agents (Opus developers, Haiku 5.5 runners).
- [Release procedure](doc/development/release.md): versions and tags, patch releases `X.Y.Z` on a branch `X.Y.x`, the `release.sh` script (mechanical steps), documentation, version bump, full check by the runners, commit / tag / push, following `release.yml`, what to do if it fails, after the release.
- [Writing the documentation](doc/development/documentation.md): the three levels of documents (business, functional, technical), the form (lists, tables, sub-sections, diagrams), the keywords to explain, what the documentation does not hold (authors and dates of decisions, history, increment labels), the links from a requirement identifier, an error code of the API or a key of `settings.json` to its definition and the script that keeps them (`tools/doc_links.py`), the checks before a commit.

### Installation ([doc/installation/](doc/installation/))

Windows delivery only.

- [Windows delivery](doc/installation/windows-installer.md): the executables of the application, the overlay and WebView2 in the setup, launch at logon, single instance and clean stop, notification-area icon, git under the user's account, installer of the Rust binary, published with each release.

### Procedures ([doc/procedures/](doc/procedures/))

Manual procedures, one file each, followed by hand.

- [Extracting the data of the game](doc/procedures/game-data-extraction.md): the scripts `tools/game-data/extract.sh` and `compare.sh`, to run when a new version of the game is installed: folders asked, files obtained, reading the comparison, messages and what to do.
- [Updating the game data after a D2R patch](doc/procedures/game-data-update.md): entry point of every game change.
  - Impact of a game change by layer (backend, front / back interface, front end), with the procedure of each case and a symptom table.
  - Sources of the embedded game tables, and where each table is read (code, columns, key, format kept).
  - How an item is stored in a save.
  - What a patch changes and how it shows today, and what it does not change (item ids, favourites, move buffer).
  - General procedure after a patch (converting and comparing the tables).
  - Case 1: content in existing categories. Case 2: new base or new stat of a known kind (a new `descfunc`, the display function of a stat in `itemstatcost.txt`).
  - Item images of the front end, golden files, checks, documents to update, pitfalls, checklist.
- [Keeping the lists of what only exists in one kind of game](doc/procedures/collection-kind-only-lists.md): the two lists kept by hand, what only exists in Reign of the Warlock (left out of the collections of the Expansion) and what only exists in the Expansion (left out of those of Reign of the Warlock): format of the files, keys and English names, the clues for a new row, the user's approval, the tests that check the embedded lists, pitfalls, checklist.
- [Adding a new item type or category](doc/procedures/new-item-type.md): a new row of `itemtypes.txt` or a new category (Type facet chip, pictogram, export sheet), impact by layer, what an unknown type does today (Misc, not equippable, listed), steps with the tests to write first, checklist.
- [New item quality or per-item field](doc/procedures/new-item-quality-or-field.md): reading order and widths of the fields of an item, what an unknown quality does today, steps for a new quality and for a new saved field (read, describe, expose, show), contract, golden files, checklist.
- [New item location](doc/procedures/new-item-location.md): more or new stash tabs, bigger grids, a new equipment slot, storage page or section. Where locations live in each layer (grid sizes repeated in the front end), what an unknown location does today, steps per case, checklist.
- [Adding a character class, skills or skill trees](doc/procedures/new-class-or-skills.md): where class and skill data live (same index everywhere), what an unknown class, skill or mercenary does today, steps (tables, class codes and tree keys, modifiers, skill count, class-only items, mercenaries, front-end arrays and images), checklist.
- [Supporting a new save format version](doc/procedures/new-save-format.md): versions read today with their code branches, section offsets, `.d2i` tab header, what a version above 105 does today, steps (codec tables, header, items, stash, errors, graft, reference saves and golden files), checklist.
- [New game mode](doc/procedures/new-game-mode.md): a kind of game after Reign of the Warlock (its softcore and hardcore modes): facts to collect in the game, decisions to ask, where a kind is named in each layer, steps (reference saves, `GameKind`, texts, personal stash size, contract, front end), checks, pitfalls (keys never renamed, files without a suffix), checklist.
- [Adding a language](doc/procedures/new-language.md): what each of the two languages covers, decisions to ask first, steps for the backend (enum, translations, game string column), contract, golden files, front end (locales, class names, status icon patterns) and installer, what an unknown language code does today, checklist.
- [Manual test of the Windows installer](doc/procedures/installer-manual-test.md): to follow on a Windows test account after every change of `installer/windows/D2RSaveManager.iss`: prerequisites, how to read the user variable `D2R_SETTINGS_FILE` and the log, then the cases with their steps and expected results (pages and options, data folder page, refused folders, data move, silent installation, uninstallation, updates, game mode, overlay and WebView2), each with the requirement it checks.
- [Checking the values of the sheet in the game](doc/procedures/game-checks.md): how to compare the Character and Mercenary tabs with the game, what to write after a check, and the list of the checks still to do (skills with the present items, rules that need another item or character).

### Versions ([doc/versions/](doc/versions/))

What changed from one version to the next.

- [Version history](doc/versions/version-history.md): all the tagged versions, from the most recent to the oldest, with a summary of their commits (the README keeps only the last three).
- [Release notes](doc/versions/release-notes/): one file per version, named after its tag (`X.Y.md`): the new features and the bug fixes, published as the note of the GitHub release.

## Other documents

- [doc/index.md](doc/index.md): index of the documentation for humans, one table per folder (document, subject), linked from the README.
- [README.md](README.md): summary of the project for humans, sources and licences, last three versions (their release notes).
- [CLAUDE.md](CLAUDE.md): working instructions for Claude Code (mandatory rules, conventions, pitfalls).
- [backend/testdata/golden/README.md](backend/testdata/golden/README.md): the reference outputs (golden files) read by the Rust tests, their format, normalisations and update mode (`D2R_GOLDEN_UPDATE=1`).
