# D2R Save Manager — v0.17

Local save manager for **Diablo II: Resurrected**, on Windows.

It reads your characters and your shared stashes, and lets you:
- find any item in a few keystrokes;
- put away the characters you no longer play, with no risk to your saves;
- back up your saves automatically, with an optional push to a git repository.

The application runs entirely on your machine, in your browser, and only listens on `127.0.0.1`. **It never modifies the content of a save**: it reads, moves and copies them, nothing more.

## Contents

- [What the application does](#what-the-application-does)
- [Installation](#installation)
- [Getting started](#getting-started)
- [Usage](#usage)
- [Settings and data](#settings-and-data)
- [Known limitations](#known-limitations)
- [Development](#development)
- [Migration to Rust (in progress)](#migration-to-rust-in-progress)
- [Documentation](#documentation)
- [Version history](#version-history)
- [Sources and licences](#sources-and-licences)

## What the application does

The full, numbered list of requirements is in the [functional specification](doc/functional/functional-specification.md).

**Characters**
- **Cards:** class portrait and colour, level, Hardcore (and dead), Ladder, Reign of the Warlock, number of items, date last played, gold carried and gold in the personal stash.
- **Filters and sorting:** filter by class and by name, sort by name, level or date.
- **Character sheet:** items grouped by location (equipment, mercenary, inventory, belt, cube, stash, corpse, golem).
- **In-game layout:** equipment doll with both weapon sets, mercenary, 10 × 4 inventory and 10 × 10 personal stash. Each item is shown at its real size and position.
- **Mules:** a character whose name matches a configurable pattern (`^(Mule|Toto)` by default) is a mule. It is listed separately, and its sheet shows its free space: the free cells, and how many items of each size (1×1 to 2×4) still fit. The **Room for** filter finds the mules where an item of a given size still fits.

**Shared stashes**
- **Cards:** every `.d2i`, including those in archive folders, with the number of runes, gems, materials, uniques, set items and runewords, and the gold.
- **Content:** tabs numbered as in the game, with their grid. The Reign of the Warlock materials tab is shown as three tabs, **Runes** (El to Zod), **Gems** and **Materials**, with the quantity of each stack.

**Items**
- **Index:** every item of every save, active and archived characters, mercenaries and shared stashes included. Potions are never listed or counted, but their cells stay occupied in the layouts.
- **Description as in the game:**
  - name, base type and tier;
  - defence, durability, quantity and required level;
  - properties and set bonuses;
  - socketed items, ethereal, sockets;
  - runes of a runeword;
  - inventory size.
- **Real images:**
  - runes, gems, materials, weapons, armour, charms, rings, amulets and jewels, in the variant the game gave each copy;
  - own image of the uniques and set items that have one;
  - otherwise, a pictogram tinted by quality.
- **Full-text search** with facets (quality, type, base type, location, ethereal, sockets, owner), sorting and pagination. Copies of the same unique, set item or runeword are grouped on one row.
- **Status icons in the lists:** ethereal, sockets, resistances, damage, speeds, life, mana, gold and magic find… They let you compare charms and jewellery without opening their card.
- **Sets and uniques:** under a set item's card, every item of the set and who owns it. Under a unique, all its copies and where they are.
- **Navigation:** a character or stash name is clickable everywhere and opens its sheet on the item concerned. Selection also works with the keyboard (↑ ↓).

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

### Windows: the setup (recommended)

Download `D2RSaveManager-setup-<version>.exe` from the [GitHub releases](https://github.com/Eikoo33/D2RSaveManager/releases) and run it.

There is nothing else to install: Java and git are bundled. The application is installed as a **Windows service**: it starts with the machine and restarts by itself after a crash. The setup asks for:
- the installation folder;
- the saves folder and the port, 8080 by default;
- the interface language and the item language;
- the scan interval, continuous scanning while playing and the mule pattern;
- the database: embedded H2 by default, or PostgreSQL, MySQL / MariaDB or SQL Server.

Then open http://127.0.0.1:8080/, also available through a Start menu shortcut.
- **Reinstalling:** it keeps the previous values, except the database password.
- **Uninstalling:** it is started from the Start menu, and asks whether to keep your data.

Silent installation, service details and building the setup: [windows-service.md](doc/installation/windows-service.md).

### From source

Requirements: **Java 27** and **Node.js 20+**. Maven is not needed, thanks to the `backend/mvnw` wrapper.

```bash
./start.sh            # Linux / WSL
start.cmd             # Windows (untested)
```

Then open http://localhost:5173. The first run builds the backend and installs the front-end dependencies. Later runs only rebuild if the code has changed. Ctrl+C stops everything.

## Getting started

1. **Saves folder.** It is found automatically (`%USERPROFILE%\Saved Games\Diablo II Resurrected`, or its equivalent under WSL). Otherwise, choose it in ⚙ Settings.
2. **Languages.** Also in ⚙ Settings: interface language and item language. Search uses the item language: search for `"all resistances"` in English, `"toutes les résistances"` in French.
3. **Mules.** If your mules are named neither "Mule…" nor "Toto…", adjust the mule pattern in ⚙ Settings. An empty pattern turns the separation off.
4. **Backups.** In the **Backups** tab, enable backups and choose a backup folder **outside** the saves folder.

## Usage

### Searching for an item

| Example | Meaning |
|---|---|
| `shako` | items with a word starting with "shako" (accents and case ignored) |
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

### Archiving a character

Drag one or more cards (Shift+click for a range) onto a folder, or use "Move to…". To put a character back into the game, drop it on "Active characters". Folders are created, renamed and deleted from the left bar; only an empty folder can be deleted.

A character `Name` is made of the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… These are the files that move. Loot filters (`.fltr`), shared by all characters, stay in place.

### Backing up the saves, with git

Each backup goes to `<backup folder>/YYYYMMDD`. Backups made on the same day update the same folder, and each file is written entirely or not at all. Hidden folders (`.git`) are ignored.

The saves folder can be a git repository. With the git option, its changes are then committed after each automatic backup, and pushed if the branch tracks a remote branch.
- **Commit message:** it can be edited. `{date}`, `{time}` and `{trigger}` are replaced in it.
- **Windows service:** it runs under the system account, which does not have your keys. In that case, set an **SSH key** without a passphrase in the tab.

Details: [windows-service.md](doc/installation/windows-service.md#commit--push-of-the-saves-git).

### Scans

The **Scans** tab sets the interval (0 to 1,440 minutes, 0 = off) and continuous scanning while playing (0 to 3,600 seconds). It also shows the scan history, and each row expands to the characters and stashes added, modified or unreadable. The ⟳ button rereads the saves on demand.

## Settings and data

Settings made in the interface are saved in `settings.json` and take precedence over environment variables, which only provide the default values.

| Location | Content |
|---|---|
| `~/.d2r-save-manager/` | run from source: `settings.json`, cache of parsed saves (`parse-cache.bin`), H2 database (`db/`) |
| `C:\ProgramData\D2RSaveManager\` | Windows service: same files, plus the logs |

Each of these files can be deleted with no risk to the saves:
- without the cache, everything is reread at the next start;
- without the database, the histories start again from scratch.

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
| `D2R_DB_URL`, `D2R_DB_USER`, `D2R_DB_PASSWORD` | database (JDBC URL, credentials) | H2 in `~/.d2r-save-manager/db/d2r` |
| `D2R_H2_CONSOLE` | H2 web console | `false` |
| `PORT` / `FRONT_PORT` | backend / front-end ports (`start.sh`) | `8080` / `5173` |

Full list and details: [configuration.md](doc/technical/configuration.md). Database tables: [database.md](doc/technical/database.md).

## Known limitations

- `.d2s` saves of versions 97 to 105 (from D2R 1.0 to Reign of the Warlock) and `.d2i` shared stashes.
- The bonuses of socketed gems and runes are not added to the parent item's properties. Socketed items are listed separately, and runewords do show their own properties.
- The required level takes the base, uniques and sets into account, not magic or rare affixes.
- `start.cmd` (native Windows, from source) has not been tested. The Windows setup has.

## Development

| Part | Technologies |
|---|---|
| Backend | Java 27, Spring Boot 4.1 (Jackson 3, JPA), H2, Maven (wrapper): binary reading of saves, item description, in-memory index, archiving, backups, REST API |
| Front end | Vue 3.5, TypeScript, Vite 8: interface, drag and drop, en / fr i18n |
| Game data | D2R `.txt` tables and `.json` strings (items, stats, affixes, uniques, sets, runewords, en / fr texts) |
| Windows setup | Inno Setup 6, WinSW, Java trimmed by jlink, MinGit |

```bash
cd backend && ./mvnw spring-boot:run      # API only, on http://127.0.0.1:8080/api
cd frontend && npm install && npm run dev  # front end only, on :5173, /api forwarded to the backend
cd backend && ./mvnw verify               # tests, coverage, mutations and gates
cd frontend && npm run test:coverage      # Vitest tests, coverage and gate
```

The project is developed with **strict TDD**. The gates have no thresholds; they compare against versioned ledgers, empty today:
- 100% of lines and branches covered (JaCoCo, Vitest);
- no surviving mutant (PIT).

GitHub CI runs them on every push. Pushing a version tag builds the setup and publishes the release. Details: [development.md](doc/development/development.md) and [testing.md](doc/development/testing.md).

Never run the development application on your real saves: use a copy of them (see [development.md](doc/development/development.md)).

## Migration to Rust (in progress)

The backend is being rewritten in **Rust**, on the `migration-langage` branch. The Vue front end is kept and the API does not change. Goals:
- a native binary, without Java;
- eventually, a Tauri desktop client with a notification-area icon.

Decisions already made:
- **Hexagonal architecture:**
  - the `d2r-save` (save reading) and `d2r-core` (item description, search) crates hold the domain;
  - `d2r-app` holds the use cases and the ports;
  - `d2r-infra` and `d2r-http` are the adapters.
- **Faithful to the Java:** the Rust output is compared character for character with the frozen Java outputs (`golden/`).
- **Same gates:** `cargo xtask verify` combines formatting, lints, tests, line and branch coverage, mutations (`cargo-mutants`) and licences (`cargo deny`).
- **No more database:** the application works on an in-memory snapshot. Only the scan and backup histories are kept, in `history/scans.json` and `history/backups.json`.
- **In-memory cache only:** a full scan of 91 files takes 40 ms.

**Status:**
- steps 0 to 5 done: golden files, skeleton and gates, save reading, item description, scan, cache, search and read queries (the responses of the read routes match the Java ones character for character), then settings, writes and system (archiving, backups, git, schedulers, histories);
- step 6 done (HTTP API): the OpenAPI contract is checked against the golden files, the errors are translated like the Java, all the routes are served by an axum router, and the `d2r-server` executable runs the API, the timers and the compiled front end; replayed on the assembled application, every golden exchange (en and fr) gets the Java's response;
- step 7 done (parallel running): on copies of the real saves, `cargo xtask compare` finds the same responses for the Java and the Rust, reads and writes, apart from the environment (next scan time, backup folder) and one I/O error text already accepted; `cargo xtask measure`: the Rust backend starts in about 0.2 s instead of 4 to 5 s, scans 3 times faster and uses about 30 MiB of memory instead of 600 to 850 MiB.
- step 8 started: the Rust backend writes its logs to the console and to a file of the data folder that rolls by size (`logs/d2r-save-manager.log`); only one instance runs per data folder, a second launch opens the interface of the running one in the browser; closing the console stops it cleanly (Windows leaves it about 5 s); an icon in the notification area opens the interface, backs up, rescans, shows the status and quits; two executables: `d2r-server.exe` in a console, `d2r-save-manager.exe` without a console for the launch at logon.

Details, steps and decisions: [migration plan](doc/migration/migration-plan.md).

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
  - [database](doc/technical/database.md);
  - [configuration](doc/technical/configuration.md).
- **Development:**
  - [development](doc/development/development.md);
  - [testing strategy](doc/development/testing.md).
- **Installation:** [Windows setup and service](doc/installation/windows-service.md).
- **Migration:**
  - [migration plan](doc/migration/migration-plan.md);
  - [requirements → tests mapping](doc/migration/requirements-tests-mapping.md).
- **Versions:** [full version history](doc/versions/version-history.md).

## Version history

The last three versions. The full history is in [version-history.md](doc/versions/version-history.md).

### 0.17

- **Gold.**
  - Character sheet: two explicit badges, "Gold on character" and "Gold in personal stash", on a separate row below the status badges (Mule, Archived…).
  - Shared stash: "Gold in stash" badge (sum of the gold of the `.d2i` tabs).
- **Shared stash cards**: Runes, Gems, Materials (stacks counted by quantity), Uniques, Sets, Runewords and Gold badges, hidden at 0.
- **Character sheet**: keyboard navigation (↑ / ↓) in the item list, as in the Items tab, with scrolling to keep the item visible.
- **Tests.** Backend: 234 tests (`GitSync` checked whatever the machine, shared stash counters on a reference save). Front end: 323 tests.

### 0.16

- **Git built into the Windows setup.** The setup bundles MinGit (portable Git for Windows) in `{app}\git`; the service uses it (`D2R_GIT`), with no git to install. The application passes `safe.directory` (saves folder owned by the user, not the system account) and `core.autocrlf=false` (files never transformed), and signs the commit "D2R Save Manager" if the repository has no identity.
- **SSH key for pushing**: new "SSH key (push)" field in the Backups tab (path to a private key without a passphrase, `gitSshKey`), needed by the Windows service, which does not have the user's keys.
- **Interface.**
  - Character list: framed **Select all** / **Unselect all** buttons, with an icon, grouped on their own row when a sheet is open.
  - Every text button is framed ("Default message", "Cancel", "Reset filters", search examples); the discreet style is reserved for icon buttons.
  - Items tab: with ↑ / ↓, the list scrolls to keep the selected item visible.
- **CI**: artifact actions on Node 24 (`upload-artifact@v7`, `download-artifact@v8`).
- **Tests.** Backend: 222 tests; `GitSync` 100% covered and all its mutants killed, `ApiController` tested for `/api/backup`. Front end: 307 tests.

### 0.15.1

- **GitHub release.** The git repository uses SHA-256, which `actions/checkout` cannot read: each job fetches the code itself. `installer/windows/build.sh` under Git Bash: `MSYS_NO_PATHCONV` now only applies to the Inno Setup call (exported for the whole script, it prevented Maven from starting). 0.15 had no GitHub release; 0.15.1 is the first one published by the workflow.

## Sources and licences

D2R Save Manager is distributed under the [Apache-2.0](LICENSE) licence (full text in `LICENSE`, at the root and in the installation folder). Third-party components keep their own licence, listed below.

The game tables (`backend/src/main/resources/gamedata`) come from:

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): Excel tables and RotW strings;
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older versions;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference for the D2R Excel tables.

Rune icons come from [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converted to PNG with a transparent background), gem and material icons from [diablo2.io](https://diablo2.io/misc/) (see `frontend/src/assets/items/README.md`). Images of weapons, armour and misc items come from [diablo2.io](https://diablo2.io/base/) (see `frontend/src/assets/bases/README.md`), as do those of charms, rings, amulets and jewels and the own images of uniques and set items (see `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` and `frontend/src/assets/uniques/README.md`). The class portraits are the game's own, taken from [Maxroll](https://maxroll.gg/d2) (`frontend/src/assets/classes/`).

The Windows setup bundles [MinGit](https://github.com/git-for-windows/git) (portable Git for Windows, GPLv2; licence and sources: `{app}\git\LICENSE.txt` and the git-for-windows repository), for committing / pushing the saves.

Licences are included in `gamedata/`. Diablo II: Resurrected is a trademark of Blizzard Entertainment. This project is not affiliated with it.
