# D2R Save Manager — v1.1

Local save manager for **Diablo II: Resurrected**, on Windows.

It reads your characters and your shared stashes, and lets you:
- find any item in a few keystrokes;
- put away the characters you no longer play, with no risk to your saves;
- back up your saves automatically, with an optional push to a git repository.

The application runs entirely on your machine, in your browser, and only listens on `127.0.0.1`. **It never modifies the content of a save**, with one exception you trigger yourself, the **item move**: it only changes where an item lies, after a safety copy, never while the game is running. Otherwise it reads, moves (archiving) and copies (backup) the saves, nothing more.

## Contents

- [What the application does](#what-the-application-does)
- [Installation](#installation)
- [Getting started](#getting-started)
- [Usage](#usage)
- [Settings and data](#settings-and-data)
- [Known limitations](#known-limitations)
- [Development](#development)
- [Migration to Rust](#migration-to-rust)
- [Documentation](#documentation)
- [Version history](#version-history)
- [Sources and licences](#sources-and-licences)

## What the application does

The full, numbered list of requirements is in the [functional specification](doc/functional/functional-specification.md).

**Characters**
- **Cards:** class portrait and colour, level, Hardcore (and dead), Ladder, Reign of the Warlock, number of items, date last played, gold carried and gold in the personal stash.
- **Filters and sorting:** filter by class and by name, sort by name, level or date.
- **Character sheet:** items grouped by location (equipment, mercenary, inventory, belt, cube, stash, corpse, golem).
- **In-game layout:** equipment doll with both weapon sets, mercenary, 10 × 4 inventory with the Horadric Cube right below it (when the character owns one), and 10 × 10 personal stash. Each item is shown at its real size and position.
- **Statistics:** at the top of the sheet, the character's attributes, life, mana and stamina, unused points, resistances for Normal, Nightmare and Hell, and speeds, magic and gold find and damage reductions, each **base** and **with its items** (the weapon set displayed, set bonuses, runewords and socketed items included); the same for its mercenary. Hovering a value shows where it comes from, item by item.
- **Mules:** a character whose name matches a configurable pattern (`^(Mule|Toto)` by default) is a mule. It is listed separately, and its sheet shows its free space: the free cells, and how many items of each size (1×1 to 2×4) still fit. The **Room for** filter finds the mules where an item of a given size still fits.

**Shared stashes**
- **Cards:** every `.d2i`, including those in archive folders, with the number of runes, gems, materials, uniques, set items and runewords, and the gold.
- **Content:** tabs numbered as in the game, with their grid. The Reign of the Warlock materials tab is shown as three tabs, **Runes** (El to Zod), **Gems** and **Materials**, with the quantity of each stack.

**Items**
- **Index:** every item of every save, active and archived characters, mercenaries and shared stashes included. Potions are never listed or counted. Those of the inventory, personal stash and cube are drawn with their image in the layouts, show their card when selected and can be moved like any item (never to a shared stash nor into the buffer); those of the belt stay hatched cells.
- **Description as in the game:**
  - name, base type and tier;
  - defence, durability, quantity, and the requirements as the game computes them: class, dexterity, strength and level (on a character's sheet, in red when the character or its mercenary does not meet them);
  - properties and set bonuses;
  - socketed items, ethereal, sockets;
  - runes of a runeword;
  - inventory size.
- **Real images:**
  - runes, gems, materials, weapons, armour, charms, rings, amulets and jewels, in the variant the game gave each copy;
  - own image of the uniques and set items that have one;
  - otherwise, a pictogram tinted by quality.
- **Full-text search** with facets (quality, type, base type, location, ethereal, in the move buffer, sockets, owner), sorting and pagination. Copies of the same unique, set item or runeword are grouped on one row.
- **Full export of the inventory** from the Items tab, as CSV files (in a zip), JSON or an Excel workbook: every item of every character and stash, archived ones included, sorted into sheets by type.
- **Status icons in the lists:** ethereal, sockets, resistances, damage, speeds, life, mana, gold and magic find… They let you compare charms and jewellery without opening their card.
- **Sets and uniques:** under a set item's card, every item of the set and who owns it. Under a unique, all its copies and where they are.
- **Navigation:** a character or stash name is clickable everywhere and opens its sheet on the item concerned. Selection also works with the keyboard (↑ ↓).

**Moving items**
- **Between characters and shared stashes**, or inside one save (inventory, personal stash, cube, equipment, mercenary, normal stash tabs): the item leaves its place and appears at its destination, unchanged; it is never copied.
- **Three ways:** pick items with their checkbox and use **Move to…**, which previews where they will land; drag and drop in the **Transfer** tab, two owners side by side; or the **move buffer**, which keeps items aside to drop them later.
- **Safeguards:** refused while the game is running (cannot be forced); a safety copy (`.bak`) of each rewritten save, all or nothing; warnings (class, level, strength, dexterity) and the game's rules (free room, equipment slots, one Annihilus / Torch / Gheed's per inventory…) checked before anything is written.

**Archiving**
- **Archive folders:** these are the subfolders of the saves folder. The game does not see the characters they contain.
- **Moving:** by drag and drop or through the "Move to…" menu. All the files of a character move together.
- **Safeguards:**
  - refused while the game is running, with an option to force;
  - no file is ever overwritten;
  - every check is made before the first move;
  - rollback to the initial state on error.

**Backups and scans**
- **Dated backups (`YYYYMMDD`):** at startup, while playing, daily at a fixed time or on demand. Only new or modified files are copied, and nothing is ever deleted. After the backup, a commit and push of the saves folder are possible if it is a git repository.
- **Scans:** at startup, every 10 minutes (configurable) and continuously while the game is running. A saved game shows up within 2 to 4 seconds, and the interface reloads by itself.
- **History:** backups and scans each have their own history, viewable in the interface.

**Languages**
- **Two independent settings, in French or English:** the interface language (French by default) and the item language (English by default, as in the game). Item texts come from the game's language files.

## Installation

### Windows: the installer

The installer of the Rust backend (`D2RSaveManager-setup-<version>.exe`) installs the application for the current user, without administrator rights, starts it at session logon with a notification-area icon, and bundles git (MinGit): there is nothing else to install. The Start menu shortcut opens the interface; installing an update or uninstalling stops the running application first. No release of it is published yet: the releases on [GitHub](https://github.com/Eikoo33/D2RSaveManager/releases) (up to 0.17) install the former backend, as a Windows service. To build it yourself: `installer/windows/build.sh`. Details: [windows-installer.md](doc/installation/windows-installer.md).

### From source

Requirements, on Windows: the Rust toolchain (rustup; the version is pinned in `backend/rust-toolchain.toml`), Visual Studio Build Tools (C++), and **Node.js 20+**.

```bat
start.cmd
```
or, from WSL, `./start.sh`. The script builds what is missing or out of date (the Rust release build, the front-end dependencies and `npm run build`), then starts the server in the console on your real data, on port 8080. Variables: `D2R_SAVES_DIR` (saves folder), `D2R_PORT`, `REBUILD=1` (rebuild the front end); extra arguments are passed to the server. `node_modules` is specific to the system that installed it: if you switch between `start.cmd` and `start.sh`, delete it first.

Then open http://127.0.0.1:8080/. The backend serves the interface and the API on a single port, listening on `127.0.0.1` only, shows an icon in the notification area and stops with Ctrl+C or Quit in the icon menu. `d2r-save-manager.exe`, built alongside, is the same program without a console, for the launch at logon. A second launch only opens the interface of the running one.

## Getting started

1. **Saves folder.** It is found automatically (`%USERPROFILE%\Saved Games\Diablo II Resurrected`). Otherwise, choose it in ⚙ Settings.
2. **Languages.** Also in ⚙ Settings: interface language and item language. Search uses the item language: search for `"all resistances"` in English, `"toutes les résistances"` in French.
3. **Mules.** If your mules are named neither "Mule…" nor "Toto…", adjust the mule pattern in ⚙ Settings. An empty pattern turns the separation off.
4. **Backups.** In the **Backups** tab, enable backups and choose a backup folder **outside** the saves folder.

## Usage

### Searching for an item

| Example | Meaning |
|---|---|
| `harlequin` | items with a word starting with "harlequin" (accents and case ignored) |
| `fire resist` | both terms (AND) |
| `ber \| jah` | either one (OR) |
| `ring -magic` | excludes "magic" |
| `"faster run/walk"` | exact phrase |

Search covers:
- the name, base type and quality;
- the properties, set bonuses included;
- socketed items;
- the owner, its location, its class and its archive folder.

The facets, on the left, narrow the result and give the number of items for each value. When the **Charms** type is selected, a row of sub-filters separates small, large and grand charms.

### Exporting the inventory

In the Items tab, **Full export** downloads the whole inventory, whatever the search and the filters: choose CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`). The items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials. Each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item. Potions, scrolls, tomes, arrows, bolts, the Horadric Cube and the Key are left out.

### Moving items

- **Move to…**: tick the items in the list of a character or shared stash sheet, then **Move to…** in the selection bar. Choose the owner and the place (inventory, personal stash, cube, equipment, mercenary or a stash tab): the window draws the destination with the arriving items outlined in cyan. Drag an arriving item to another cell or slot, or an item already there to make room; click a tile to leave an item out. **Move** moves every item that has no warning; the others stay in place, with their reason.
- **Transfer tab**: choose an owner in each of the two panels, then drag an item onto a cell or a slot. While dragging, the cells it would take are outlined in white, in red when it does not fit. Hover an item to see its card in the right-hand column.
- **Buffer**: the buffer button at the end of an item's row (sheets and Items tab) puts it in the buffer, or takes it out; in the Transfer tab, an item can also be dropped on the buffer panel. The item stays in its save until you drag it from the buffer onto a grid. **In the buffer only**, in the options of the Items tab, lists what it holds.
- **Warnings**: a move refused by the game's rules or with a warning (class, level, strength, dexterity) is not made, and the reason is shown. Quit the game before moving items.

### Archiving a character

Drag one or more cards (Shift+click for a range) onto a folder, or use "Move to…". To put a character back into the game, drop it on "Active characters". Folders are created, renamed and deleted from the left bar; only an empty folder can be deleted.

A character `Name` is made of the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… These are the files that move. Loot filters (`.fltr`), shared by all characters, stay in place.

### Backing up the saves, with git

Each backup goes to `<backup folder>/YYYYMMDD`. Backups made on the same day update the same folder, and each file is written entirely or not at all. Hidden folders (`.git`) are ignored, and so are the `.bak` and `.tmp` files (safety copies of the item move): they are neither copied nor committed.

The saves folder can be a git repository. With the git option, its changes are then committed after each automatic backup, and pushed if the branch tracks a remote branch.
- **Commit message:** it can be edited. `{date}`, `{time}` and `{trigger}` are replaced in it. The default message follows the interface language (`D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French); a message you wrote yourself is never changed.
- **SSH:** git runs with your account, your configuration and your SSH keys. If your key needs a passphrase that no agent provides, the push fails at once instead of waiting; you can then set an **SSH key** without a passphrase in the tab.

Details: [windows-installer.md](doc/installation/windows-installer.md#commit--push-of-the-saves-git) and [business-rules.md](doc/functional/business-rules.md).

### Scans

The **Scans** tab sets the interval (0 to 1,440 minutes, 0 = off) and continuous scanning while playing (0 to 3,600 seconds). It also shows the scan history, and each row expands to the characters and stashes added, modified or unreadable. The ⟳ button rereads the saves on demand.

## Settings and data

Settings made in the interface are saved in `settings.json` and take precedence over environment variables and `--name=value` arguments, which only provide the default values.

The data folder is `%USERPROFILE%\.d2r-save-manager\` (the folder of `settings.json`):

| File | Content |
|---|---|
| `settings.json` | the settings |
| `history/scans.json`, `history/backups.json` | scan history and backup history |
| `logs/d2r-save-manager.log` | log, rolled by size (10 MiB, 5 files kept) |
| `d2r-save-manager.lock` | lock of the running instance |
| `known_hosts` | fingerprints of the git servers, with an SSH key |
| `move-buffer.json` | the move buffer (references to the items, never their content) |

There is no database: each of these files can be deleted with no risk to the saves (without a history file, that history starts again from scratch). The saves already read are kept in memory only, and read again at each start (a fraction of a second).

The saves folder is chosen in this order:
1. `D2R_SAVES_DIR`;
2. the setting in ⚙ Settings;
3. automatic detection.

| Variable | Role | Default |
|---|---|---|
| `D2R_SAVES_DIR` | saves folder | detected |
| `D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` | interface / item language (`en` or `fr`) | `fr` / `en` |
| `D2R_SCAN_INTERVAL` | scan interval, in minutes (`0` = off) | `10` |
| `D2R_LIVE_SCAN_SECONDS` | continuous scanning while playing, in seconds (`0` = off) | `2` |
| `D2R_MULE_REGEX` | mule pattern (case-insensitive; empty = no mules) | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED`, `D2R_BACKUP_DIR` | automatic backup, backup folder | `false`, empty |
| `D2R_BACKUP_ON_STARTUP` | backup at startup | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | backup while playing, every N minutes (`0` = none) | `30` |
| `D2R_BACKUP_DAILY_TIME` | time of the daily backup (`HH:mm`, empty = none) | `22:00` |
| `D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`, `D2R_GIT` | commit / push after the backup, message template, git executable | `false`, see [configuration.md](doc/technical/configuration.md), `git` |
| `D2R_SETTINGS_FILE` | settings file, whose folder is the data folder | `%USERPROFILE%\.d2r-save-manager\settings.json` |
| `D2R_LOG_MAX_SIZE_MB` | size of the log file before it rolls | `10` |
| `D2R_TRAY` | notification-area icon | `true` |
| `D2R_PORT` / `D2R_ADDRESS` | port and listening address | `8080` / `127.0.0.1` |
| `D2R_WEB_DIR` | folder of the compiled front end served by the backend | none (API only) |

Full list and details: [configuration.md](doc/technical/configuration.md). Storage: [storage.md](doc/technical/storage.md).

## Known limitations

- `.d2s` saves of versions 97 to 105 (from D2R 1.0 to Reign of the Warlock) and `.d2i` shared stashes.
- The bonuses of socketed gems and runes are not added to the parent item's properties. Socketed items are listed separately, and runewords do show their own properties.
- The statistics of a character and of its mercenary leave out passive skills and auras.
- Windows only. The application runs while your session is open; when the session closes, Windows stops it without notice, and a backup in progress may stay partial (each file stays whole).
- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.

## Development

| Part | Technologies |
|---|---|
| Backend | Rust (Cargo workspace `backend/`, hexagonal architecture), axum, tokio: binary reading of saves, item description, in-memory index, archiving, backups and git, REST API, notification-area icon |
| Front end | Vue 3.5, TypeScript, Vite 8: interface, drag and drop, en / fr i18n |
| Game data | D2R `.txt` tables and `.json` strings (items, stats, affixes, uniques, sets, runewords, en / fr texts), embedded in the executable |
| Windows installer | Inno Setup 6, MinGit (in progress) |

The Java backend (then in `backend/`): removed on 2026-12-10, after the exhaustive comparison gave identical answers; still available on the `legacy` branch.

```bash
cd backend && cargo test --workspace        # Rust tests
cd backend && cargo xtask verify            # format, lints, tests, coverage, mutations, licences: the gates
cd frontend && npm install && npm run dev  # front end only, on :5173, /api forwarded to the backend
cd frontend && npm run test:coverage     # Vitest tests, coverage and gate
```

The project is developed with **strict TDD**. The gates have no thresholds; they compare against versioned ledgers, empty today:
- 100% of lines and branches covered (`cargo llvm-cov`, Vitest);
- no surviving mutant (`cargo-mutants`);
- only permissive licences for the dependencies (`cargo deny`).

GitHub CI runs them on every push. Details: [development.md](doc/development/development.md) and [testing.md](doc/development/testing.md).

Never run the development application on your real saves: use a copy of them (see [development.md](doc/development/development.md)).

## Migration to Rust

The backend has been rewritten in **Rust** (merged into `main` on 2026-12-10). The Vue front end is kept; the API kept its contract during the rewrite and only changes, since step 9, by decisions listed below. Main points:
- **a native binary**, without a runtime, Windows only;
- **hexagonal architecture**: `d2r-save` (save reading) and `d2r-core` (item description, search) hold the domain, `d2r-app` the use cases and their ports, `d2r-infra` and `d2r-http` the adapters, `d2r-server` the assembly;
- **proved equivalent**: on the reference saves, the reading, the item descriptions and every API response match the reference outputs (golden files, `backend/testdata/golden/`) character for character, in English and French; on copies of the real saves, the responses of the former and the new backend were compared route by route;
- **no more database**: the application works on an in-memory snapshot; only the scan and backup histories are kept, in `history/scans.json` and `history/backups.json`;
- **faster and lighter**: start-up in about 0.2 s, scans about 3 times faster, about 30 MiB of memory.

**Status:** done with version 1.0, the first release of the Rust backend. Steps: reference frozen, gates, reading, description, search, writes, HTTP API, parallel running; then the switch-over and Windows delivery: logs in a file rolled by size, single instance, clean stop, notification-area icon and two executables delivered (`d2r-server.exe` in a console, `d2r-save-manager.exe` without a console for the launch at logon); Windows installer of the Rust binary, published from version 1.0. Step 9 (refactoring, giving the Rust code its own shape) is done; what it changes for you: every message of the backend in the interface language (the save reading errors were always in French), invalid search parameters refused with a clear message instead of being guessed, no-break spaces trimmed from what you type, a default commit message in each language, every API error in one format `{ code, message, timestamp }` with a translated message (see [api.md](doc/technical/api.md)), and the launch properties renamed `d2r.port`, `d2r.address` and `d2r.web-dir` (variables `D2R_PORT`, `D2R_ADDRESS`, `D2R_WEB_DIR`; the former `server.port`, `PORT`… are no longer read). A Tauri desktop client is a long-term idea of the [roadmap](doc/functional/roadmap.md#long-term-not-decided).

## Documentation

The index of the technical documentation is [llm.md](llm.md). The main documents:
- **Functional:**
  - [functional specification](doc/functional/functional-specification.md);
  - [business rules](doc/functional/business-rules.md);
  - [roadmap](doc/functional/roadmap.md).
- **Technical:**
  - [overview](doc/technical/overview.md);
  - [architecture](doc/technical/architecture.md);
  - [REST API](doc/technical/api.md) and its [OpenAPI contract](doc/technical/openapi.yaml);
  - [data model](doc/technical/data-model.md);
  - [front end](doc/technical/frontend.md);
  - [storage](doc/technical/storage.md);
  - [configuration](doc/technical/configuration.md).
- **Development:**
  - [development](doc/development/development.md);
  - [testing strategy](doc/development/testing.md).
- **Installation:** [Windows delivery](doc/installation/windows-installer.md).
- **Versions:** [full version history](doc/versions/version-history.md).

## Version history

The last three versions. The full history is in [version-history.md](doc/versions/version-history.md).

### 1.1

- **Inventory export.** In the Items tab, **Full export** downloads the whole inventory, whatever the search and the filters, as CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`) ([EF-EXP-01](doc/functional/functional-specification.md#413-inventory-export)):
  - the items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials;
  - each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item, socketed gems and jewels included;
  - potions, scrolls, tomes, arrows, bolts, the Horadric Cube and the Key are left out;
  - the headers and the sheet names follow the interface language, the items their own language.
- **API**: new route `GET /api/items/export?format=csv|json|xlsx` (see [api.md](doc/technical/api.md)).
- **Refactoring of the Rust backend** (backlog, batches A, B, D to I; no visible change): inbound ports and an application facade in `d2r-app`, scans and backups recorded in their history by a use case instead of a channel, raw item model typed (`Quality`, `QualityData`, `Mode`, `ItemFlags`, `TabKind`, optional fields instead of `-1`), `OwnerKind` and `Location` typed in the DTOs, one tree of item types, errors as standard errors (`thiserror`) and logged with the chain of their sources, `tempfile` in the tests, lints `unreachable_pub` and `clippy::cast_possible_truncation` on the whole workspace. See [refactoring-backlog.md](doc/technical/refactoring-backlog.md).
- **Release**: the note of the GitHub release is now a file written per version (`doc/versions/release-notes/<tag>.md`); `release.yml` refuses a tag without it.
- **Working rules**: one branch per feature, merged into `main` when finished; one working file per feature in progress in `doc/functional/roadmap/`, archived once delivered; the CI is no longer awaited after a push.
- **Tests**: backend 1,390 Rust tests, front end 543 tests.

### 1.0.1

- **Fix: blank page after an update.** A browser that had kept the page of the previous version asked for its scripts, which no longer exist, and showed a blank page until a forced refresh (Ctrl+F5). The front end is now served with `Cache-Control`:
  - `index.html` and the files without a hash in their name are revalidated at each opening (`no-cache`);
  - the files of `/assets/`, named after their content, are kept for a year (`immutable`);
  - the API answers and the missing files get no cache rule.
- **Documentation**: release procedure ([release.md](doc/development/release.md)).
- **Tests**: backend 1,266 Rust tests (four new tests of the front-end server), front end 534 tests.

### 1.0

First release of the **Rust backend**, which replaces the Java / Spring Boot backend (164 commits since 0.17). The Vue interface is the same.

- **New backend in Rust.**
  - A single native Windows executable without a runtime.
  - Hexagonal architecture: `d2r-save`, `d2r-core`, `d2r-app`, `d2r-infra`, `d2r-http` and `d2r-server`.
  - Proved equivalent to the Java before the switch:
    - reference outputs (golden files) identical character for character, in English and French;
    - 4,528 identical requests on a copy of the real saves.
  - Faster and lighter: start-up in about 0.2 s, scans about 3 times faster, about 30 MiB of memory.
- **No more database.** The application works on an in-memory snapshot. Only the scan and backup histories are kept, in `history/scans.json` and `history/backups.json` of the data folder.
- **Windows delivery.**
  - Two executables:
    - `d2r-server.exe` in a console;
    - `d2r-save-manager.exe` without a console, launched at logon instead of the former Windows service.
  - Notification-area icon: open, back up now, rescan, quit.
  - Single instance per data folder, and a clean stop through `--quit`. `--open` opens the interface at launch.
  - Logs in a file rolled by size.
  - New setup of the Rust binary, with the project icon embedded in the executables. It bundles portable git.
  - The Linux delivery is removed.
- **Visible changes.**
  - Every backend message is in the interface language, the save reading errors included.
  - Invalid search parameters are refused with a clear message instead of being guessed.
  - No-break spaces are trimmed from what you type.
  - The default commit message is given in each language. The field follows it until you edit it.
  - Character badges are translated, and the search example is now *harlequin*.
  - New application icon (chest, gem and flames).
- **API.**
  - Every error now has one format, `{ code, message, timestamp }`, with a translated message. This covers the unknown route, the method not allowed, an unreadable body, an unsupported content type, a missing parameter and a body over 2 MB.
  - Dates are in RFC 3339 UTC with milliseconds.
  - `defaultGitMessage` is added to the backup view.
- **Configuration.** The launch properties are renamed, with no compatibility kept for the former names:

  | Before | Now | Variable |
  |---|---|---|
  | `server.port` | `d2r.port` | `D2R_PORT` |
  | `server.address` | `d2r.address` | `D2R_ADDRESS` |
  | `spring.web.resources.static-locations` | `d2r.web-dir` | `D2R_WEB_DIR` |

  `PORT`, `SERVER_PORT`… are no longer read. Reinstalling with the new setup rewrites the launch at logon and the shortcuts.
- **Fixes**:
  - the monster name of "Reanimate as";
  - interface texts that described the former backend;
  - temporary folders no longer left behind by the tests.
- **Licence**: Apache-2.0. The notices of the shipped crates are generated by `cargo about`.
- **CI**:
  - runs only on `main`, and a release is always made from `main`;
  - Rust gates on Windows (`cargo xtask verify --without-mutants`);
  - the full mutation run is disabled for releases for now.
- **Tests**:
  - backend: 1,262 Rust tests, 100% of lines and branches, and the mutations of each increment;
  - front end: 534 tests, 100% of lines and branches.

## Sources and licences

D2R Save Manager is distributed under the [Apache-2.0](LICENSE) licence (full text in `LICENSE`, at the root and in the installation folder). Third-party components keep their own licence, listed below.

The game tables (`backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`) come from:

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): Excel tables and RotW strings;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older versions;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference for the D2R Excel tables;
- `hireling.txt` (the mercenaries) and `automagic.txt` (the automagic affixes, for the required level), in `backend/crates/d2r-core/donnees/excel/`: extracted whole from the game's own archives (D2R 3.4.95032) with [CascLib](https://github.com/ladislav-zezula/CascLib) (MIT).
- `gems.txt` (the bonuses of runes and gems in sockets) and `properties.txt` (property codes → stats), in `backend/crates/d2r-core/donnees/excel/`: converted from [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, "Diablo 2 Resurrected JSON Data"), `json/gems.json` and `json/properties.json` at commit `85b25c06` (2026-11-14), only the columns the application reads (`LICENSE-d2data.txt`).

Rune icons come from [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converted to PNG with a transparent background), gem and material icons from [diablo2.io](https://diablo2.io/misc/) (see `frontend/src/assets/items/README.md`). Images of weapons, armour and misc items come from [diablo2.io](https://diablo2.io/base/) (see `frontend/src/assets/bases/README.md`), as do those of charms, rings, amulets and jewels and the own images of uniques and set items (see `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` and `frontend/src/assets/uniques/README.md`). The class portraits are the game's own, taken from [Maxroll](https://maxroll.gg/d2) (`frontend/src/assets/classes/`).

The Windows installer bundles [MinGit](https://github.com/git-for-windows/git) (portable Git for Windows, GPLv2; licence and sources: `{app}\git\LICENSE.txt` and the git-for-windows repository), for committing / pushing the saves.

Licences are included with the game tables (`LICENSE-*.txt` in each `donnees/` folder). The licences of the Rust crates embedded in the executable are all permissive (MIT, Apache-2.0, Unicode-3.0, Zlib, BSD-3-Clause, checked by `cargo deny`); the installer ships their notice, generated by `cargo about`. Diablo II: Resurrected is a trademark of Blizzard Entertainment. This project is not affiliated with it.
