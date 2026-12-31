# Documentation of D2R Save Manager

[← README](../README.md)

This page is the index of the documentation. Each document covers a single subject and is filed in a folder by nature.

| Folder | What it holds |
|---|---|
| [functional/](functional/) | what the application does, for its user |
| [technical/](technical/) | how the application is built |
| [development/](development/) | building, testing, releasing, writing the documentation |
| [installation/](installation/) | the Windows delivery |
| [procedures/](procedures/) | the manual procedures, one file each |
| [versions/](versions/) | what changed from one version to the next |

The folder `archive/` holds old documents that are no longer maintained.

## Where to start

| You want to | Read |
|---|---|
| use the application | [User guide](functional/user-guide.md) |
| know what the application does, requirement by requirement | [Functional specification](functional/functional-specification.md) |
| understand how the code is organised | [Overview](technical/overview.md), then [Architecture](technical/architecture.md) |
| call the API | [REST API](technical/api.md) and the [OpenAPI contract](technical/openapi.yaml) |
| build and test | [Development](development/development.md) and [Test strategy](development/testing.md) |
| follow a game patch | [Updating the game data after a D2R patch](procedures/game-data-update.md) |

## Functional

| Document | Subject |
|---|---|
| [User guide](functional/user-guide.md) | installation, getting started, usage, settings, troubleshooting and known limitations, with screenshots |
| [Functional specification](functional/functional-specification.md) | what the application does from the user's point of view, as numbered requirements (`EF-…` for a feature, `RG-…` for a rule, `ENF-…` for a quality requirement) |
| [Business rules](functional/business-rules.md) | the rules of the application and the rules of the game about items, each with its source |
| [Calculation engine](functional/calculation-engine.md) | how the numbers of the character sheet are computed: the layers, each calculation with its diagram and an example, every rule with its source |

The ideas, features and bugs to come are the tasks of the Backlog board, in the folder [backlog/](../backlog/) at the root of the repository.

## Technical

| Document | Subject |
|---|---|
| [Overview](technical/overview.md) | technologies, ports, storage, formats read, general flow |
| [Architecture](technical/architecture.md) | the crates and modules of the backend, the tree of the front end, the scan cycle |
| [Data model](technical/data-model.md) | the JSON objects of the API and the meaning of their fields |
| [REST API](technical/api.md) | the `/api/*` routes, their parameters, the error format, the search syntax |
| [OpenAPI contract](technical/openapi.yaml) | the OpenAPI 3.1 contract of the API |
| [Implementation of the business rules](technical/rules-implementation.md) | where the code realises each business rule, under the same titles |
| [Storage](technical/storage.md) | the data folder: settings, histories, logs |
| [Configuration](technical/configuration.md) | properties, environment variables, `settings.json` |
| [Front end](technical/frontend.md) | views, components, navigation, translations |
| [Front end: character sheet](technical/frontend-character-sheet.md) | the sheet of a character and its tabs |
| [Front end: item move, buffer and favourite lists](technical/frontend-item-move.md) | selection, "Move to…" window, Transfer tab, move buffer, favourite lists, spare copies |
| [Shared base of the mockups](design/common/README.md) | what the mockups share: style layers, graphic components, fonts and textures |
| [Mockup of the Characters tab](design/characters-tab-mockup/README.md) | what the mockup decided for the new look and the new Characters tab |
| [Mockup of the Items tab](design/items-tab-mockup/README.md) | what the mockup decided for the new Items tab |
| [Mockup of the Collection tab](design/collection-tab-mockup/README.md) | what the mockup decided for the new Collection tab |
| [Mockup of the Transfer tab](design/transfer-tab-mockup/README.md) | what the mockup decided for the new Transfer tab |
| [Mockup of the Backups tab](design/backups-tab-mockup/README.md) | what the mockup decided for the new Backups tab |
| [Mockup of the Scans tab](design/scans-tab-mockup/README.md) | what the mockup decided for the new Scans tab |
| [Mockup of the Settings window](design/settings-window-mockup/README.md) | what the mockup decided for the new Settings window |
| [Mockup of the questions, the open lists and the tips](design/dialogs-mockup/README.md) | what the mockup decided for the windows of a question, the open list of a selector and the tip of an icon button |
| [Mockup of the About window and the new version notice](design/about-window-mockup/README.md) | what the mockup decided for the new About window and the new version notice |
| [Mockup of the Favourites sub-tab](design/favourites-mockup/README.md) | what the mockup decided for the new Favourites sub-tab of the Transfer tab |
| [Mockup of the character sheet](design/character-sheet-mockup/README.md) | what the mockup decided for the new character sheet and the shared stash sheet |
| [Mockup of the item card](design/item-card-mockup/README.md) | the mockup kept as the reference of the headers of the item card |
| [Mockup of the two selected skills](design/selected-skills-mockup/README.md) | what the mockup decided for the Skills block of the character sheet |
| [Mockup of the blocks of the character sheet](design/sheet-blocks-mockup/README.md) | what the mockup decided for the framed blocks of the character sheet |
| [Mockup of the cards and the rows of the characters](design/character-card-mockup/README.md) | what the mockup decided for the card and the row of a character |
| [Mockup of the overlay above the game](design/overlay-mockup/README.md) | a first sketch of the small window shown above the game, in four states; nothing of it is built |
| [Mockup of the first version of the overlay](design/overlay-v1-mockup/README.md) | the reference of the overlay: a clickable page and a screenshot of each state. The page and the windows of the overlay exist. They were tried in the game |
| [Mockup of the trial of an item](design/try-item-mockup/README.md) | the reference of the trial of an item on a character: clickable pages and their screenshots. Nothing of it is built |
| [Mockup of the runeword workshop](design/runeword-workshop-mockup/README.md) | the reference of the runeword workshop: what can be made with the runes and the bases owned. Clickable pages and their screenshots. Nothing of it is built |
| [Mockup of the last finds](design/last-finds-mockup/README.md) | a draft to be reworked, not a reference: the last items found, and whether they are worth keeping. Clickable pages and their screenshots. Nothing of it is built |
| [Study of the overlay above the game](design/overlay-study.md) | how the overlay is to be built: technology, architecture, measurements, missing parts, risks. The windows of the overlay exist. They were tried in the game |
| [Study of the crates of the tables and of the engine](design/tables-and-engine-crates-study.md) | how to take the tables of the game and the calculation engine out of the backend into two crates: boundary, order, increments |
| [Textured mockup of the Characters tab](design/textured-mockup/README.md) | the study of the interface dressed with free textures, in two variants: sources, licences and contrast. Variant B is built: see [Textures](technical/ui-design.md#textures) |
| [Interface design](technical/ui-design.md) | colours and their meaning, typography, buttons, layout, interaction patterns |
| [Interface design: character sheet](technical/ui-design-character-sheet.md) | the layout of the character sheet and of its tabs |

## Development

| Document | Subject |
|---|---|
| [Development](development/development.md) | building and running, on Windows and from WSL, running on a copy of the saves, tools |
| [Test strategy](development/testing.md) | test-driven development, coverage and mutation gates, gate on the layers of the modules of `d2r-app`, test conventions, current figures |
| [Release procedure](development/release.md) | the steps of a release and the `release.sh` script |
| [Writing the documentation](development/documentation.md) | the rules every document follows, the links of the identifiers to their definitions |

## Installation

| Document | Subject |
|---|---|
| [Windows delivery](installation/windows-installer.md) | the executables of the application, the launch at logon, the installer, which also installs the overlay and offers WebView2 |

## Procedures

| Document | When to follow it |
|---|---|
| [Extracting the data of the game](procedures/game-data-extraction.md) | a new version of the game is installed: take out its tables and texts, and see what changed |
| [Updating the game data after a D2R patch](procedures/game-data-update.md) | after every game patch; the entry point of the other procedures |
| [Keeping the lists of what only exists in one kind of game](procedures/collection-kind-only-lists.md) | a patch adds uniques, set items or runewords: which ones the collections of the Expansion leave out, and which ones those of Reign of the Warlock leave out |
| [Adding a new item type or category](procedures/new-item-type.md) | the game adds a type or a category of items |
| [New item quality or per-item field](procedures/new-item-quality-or-field.md) | the game adds a quality, or a field saved with each item |
| [New item location](procedures/new-item-location.md) | the game adds stash tabs, bigger grids or an equipment slot |
| [Adding a character class, skills or skill trees](procedures/new-class-or-skills.md) | the game adds a class, skills or a mercenary |
| [Supporting a new save format version](procedures/new-save-format.md) | the game writes its saves in a new version |
| [New game mode](procedures/new-game-mode.md) | the game adds a kind of game, kept apart from the others like Reign of the Warlock |
| [Adding a language](procedures/new-language.md) | the application is translated into one more language |
| [Manual test of the Windows installer](procedures/installer-manual-test.md) | the script of the Windows setup changes: the cases to check by hand on a test account |
| [Checking the values of the sheet in the game](procedures/game-checks.md) | a character of the list is played: compare its values with the game |

## Versions

| Document | Subject |
|---|---|
| [Version history](versions/version-history.md) | every tagged version, newest first, with a summary of its changes |
| [Release notes](versions/release-notes/) | one file per version: its new features and bug fixes |
