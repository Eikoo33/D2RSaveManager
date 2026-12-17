# User guide

[← Index](../../llm.md)

What D2R Save Manager does, how to install it, get started and use it, its settings and its limits, for a user of the application. The [README](../../README.md) gives a summary of it.

The screenshots show the application in English, on the reference saves of the project (`backend/testdata/saves/`), version 1.4.

## Contents

- [The interface at a glance](#the-interface-at-a-glance)
- [What the application does](#what-the-application-does)
- [Installation](#installation)
- [Getting started](#getting-started)
- [Usage](#usage)
- [Settings and data](#settings-and-data)
- [Troubleshooting](#troubleshooting)
- [Known limitations](#known-limitations)

## The interface at a glance

The application opens in your browser, at http://127.0.0.1:8080/.

![The Characters tab](images/user-guide/characters.png)

*The Characters tab: the locations on the left, the cards of the active characters, played characters first, then the mules.*

- **Header:**
  - the five tabs: **Characters**, **Items**, **Transfer**, **Backups** and **Scans**;
  - on the right, the counters (active characters, archived characters, items), the ⟳ button, which rereads the saves at once, and ⚙, the settings;
  - under it, a banner when needed: red when the application cannot be reached, yellow when the saves folder is missing, turquoise when a new version is published.
- **Characters tab:**
  - on the left, the locations: active characters (played characters, mules, shared stashes) and the archive folders;
  - in the middle, the cards, with the filters and the sorting;
  - on the right, the sheet of the character or of the stash you click.
- **Items tab:** the search, its facets on the left, the results in the middle, the card of the selected item on the right.
- **Transfer tab:** the move buffer, and two owners side by side, to drag items from one to the other.
- **Backups tab:** two sub-tabs, **Settings** (the backup settings and history) and **Restore** (browse a dated backup and restore a character from it).
- **Scans tab:** its settings and its history.

### New version

When a newer version of the application is published on GitHub, a turquoise banner under the header says so when the page opens: **Download** opens its release page, where the installer is. ✕ ignores that version: the banner no longer shows for it, and comes back for the next one. The check needs internet access; without it, nothing is shown. A development (beta) version never checks.

![The new version banner](images/user-guide/new-version.png)

*The turquoise banner of a new version, under the header.*

## What the application does

The full, numbered list of requirements is in the [functional specification](functional-specification.md); the rules behind them are in [business-rules.md](business-rules.md).

**Characters**
- **Cards:** class portrait and colour, level, Hardcore (and dead), Ladder, Reign of the Warlock, number of items, date last played, gold carried and gold in the personal stash. A character whose name is also in another folder carries an orange **⧉ 2 copies** badge, on its card and its sheet; hover it to see the other folders.
- **Filters and sorting:** filter by class and by name, sort by name, level or date.
- **Character sheet in tabs:** **Overview** (the equipment dolls of the character and of its mercenary, the inventory, the cube and the personal stash, every item at once; the sheet opens on it), **Character** (its equipment and statistics), **Mercenary** (its card, equipment and statistics; no tab without a mercenary), **Skills** (see below; not for mules), **Quests and Waypoints** (see below; not for mules) and **Items** (the "Archive to…" bar, the filter and the items grouped by location: equipment, mercenary, inventory, belt, cube, stash, corpse, golem). The item card stays on the right in the other tabs; the **Skills** and **Quests and Waypoints** tabs show their own summary there.
- **Equipment and statistics, by wearer:** the **Character** tab shows its equipment doll with both weapon sets, then its statistics; the **Mercenary** tab, laid out the same way, its identity card, its equipment and its statistics, its resistances and others, then the auras its items give (Infinity's Conviction, Insight's Meditation…), each with its level and the items that give it: a click on an item shows its card, a click on the icon of an aura shows its detail (type, level and its composition) on the right; the levels of a same aura from several items add up.
- **Mercenary card:** its name, its kind, act and the difficulty it was hired in (Desert Mercenary · Act 2 · Hell), the icon of its variant skill (hover it for its name: Holy Freeze, Prayer…) with the level of that skill counting its equipment (blue when its items raise it, + all skills notably; hover it to see the calculation), a **Dead** badge when it must be resurrected, its level and an experience bar towards the next level.
- **In-game layout:** 10 × 4 inventory with the Horadric Cube right below it (when the character owns one), and 10 × 10 personal stash. Each item is shown at its real size and position. As in the game, an item its wearer cannot use (level, class, strength or dexterity too low) is drawn on a red background and gives nothing to the statistics; removing an item that gave strength can make another one turn red.
- **Item card:** clicking an item shows its card in a column on the right of the sheet, which stays in view while the sheet scrolls.
- **Statistics:** the character's attributes, life, mana and stamina, unused points, resistances for Normal, Nightmare and Hell, and speeds, magic and gold find and damage reductions, each **base** and **with its items** (the weapon set displayed, set bonuses, runewords and socketed items included); the same for its mercenary, with also its **defense** and its **damage** (the total of every type, in the colour of its largest elemental part, as in the game). Hovering a value shows where it comes from, item by item (an item's own set bonus in green and the bonus of a whole set in the game's gold, charms in dark blue, the Hellfire Torch in orange, Annihilus in yellow, here and in the Skills tab); for the damage, each type in the game's colour (fire red, cold blue, lightning yellow, poison green with its duration, magic orange) with its minimum and maximum, and where the physical damage comes from.
- **Skills:** the **Skills** tab (not shown for mules) draws the three skill trees of the class as in the game, each skill at its place with arrows from its prerequisites (grey when the skill they lead to has no point invested). Under each icon, its level: normal when it is the points invested, **blue** when items raise it (+ all skills, + class skills, + a tree, + a skill), with the weapon set I / II displayed, even on a skill without points, whose level is then in a dashed square and its icon half-dimmed; a skill without any level is dimmed. Hovering a level shows how it is made up: the points invested, then each item. On the right, a summary gives the points invested per tree and the skill bonuses of the items, each with its item; clicking a skill shows its detail there (its type (element), required level, prerequisites, level with each weapon set and its composition), **Close** goes back to the summary. In the summary and the detail, clicking an item name opens it in the **Items** tab. Skills that items give outside the class (Teleport of Enigma…) are shown in a frame below the trees, each with its icon, level and name, only when it has a level with the weapon set displayed; an aura given by an item (Fanaticism of a weapon…) is shown there too, at its level, marked **Aura** under its name. The texts that come from the game (skill, tree and item names, element, bonuses) follow the item language; the labels of the summary and of the detail follow the interface language.
- **Quests and waypoints:** the **Quests and Waypoints** tab (not shown for mules) lists the quests of each act with their icon, and the waypoints, in three columns, Normal, Nightmare and Hell: ✓ completed (waypoint: activated), ◐ started, ○ not started, ★ a reward still to collect (Charsi's imbue, Larzuk's socket, Anya's personalization, the scroll of resistance). On the right, a summary lists the rewards to collect and the unfinished quests of each difficulty; clicking a quest shows its detail there, with the legend of the marks below. The state is read from the save: confirm a reward in the game before relying on it.
- **Mules:** a character whose name matches a configurable pattern (`^(Mule|Toto)` by default) is a mule. It is listed separately, and its sheet shows its free space: the free cells, and how many items of each size (1×1 to 2×4) still fit. The **Room for** filter finds the mules where an item of a given size still fits.


![The sheet of a character](images/user-guide/character-sheet.png)

*The **Character** tab of a sheet: under the header (class, level, gold) and the tabs, the level and experience of the character, its equipment doll, then its statistics, base and with its items, for the three difficulties; on the right, the card of the selected item.*

![The detail of a statistic](images/user-guide/stat-sources.png)

*In the **Character** tab, hovering a value with items shows where it comes from: the base, then each item.*

![The layout of a character](images/user-guide/character-layout.png)

*The **Overview** tab: the equipment of the character and of its mercenary, then the layout as in the game: inventory, Horadric Cube and personal stash. Clicking an item shows its card on the right: a requirement the character does not meet is red. Here the staff and the boots, whose dexterity and strength Eikar lacks, are on a red background: they give nothing, as in the game.*

![The skills of a character](images/user-guide/skills-summary.png)

*The **Skills** tab: the three trees of a sorceress, the level of each skill under its icon, blue when items raise it; on the right, the points invested per tree and the skill bonuses of her items, each with its item (a link to it).*

![The detail of a skill](images/user-guide/skills.png)

*Clicking **Nova** shows its detail on the right: 16 points invested, raised to 21 with weapon set I by Tal Rasha's Adjudication, the bonus of the Tal Rasha set and Spirit.*

![The quests of a character](images/user-guide/quests.png)

*The **Quests and Waypoints** tab: the quests by act for the three difficulties (the waypoints follow below). Charsi's imbue is still to collect in Normal and Nightmare (★); clicking **Tools of the Trade** shows its detail on the right, above the legend.*

![The sheet of a mule](images/user-guide/mule-space.png)

*The sheet of a mule: its free cells, and how many items of each size still fit.*

**Shared stashes**
- **Cards:** every `.d2i`, including those in archive folders, with the number of runes, gems, materials, uniques, set items and runewords, and the gold.
- **Content:** tabs numbered as in the game, with their grid. The Reign of the Warlock materials tab is shown as three tabs, **Runes** (El to Zod), **Gems** and **Materials**, with the quantity of each stack.


![The sheet of a shared stash](images/user-guide/stash-sheet.png)

*A shared stash: its tabs as in the game, and the Runes, Gems and Materials tabs of Reign of the Warlock with the quantity of each stack.*

**Items**
- **Index:** every item of every save, active and archived characters, mercenaries and shared stashes included. By default, the miscellaneous items (potions, tomes, scrolls, keys, arrows and bolts, throwing potions, ears and quest items) are neither listed, searched nor counted; the Horadric Cube, the keys of Terror, Hate and Destruction, the organs, essences and the other uber materials stay listed. The layouts still draw them with their image (in the grids, on the doll for a quiver, in the shared stash tabs): select one to see its card, and move it like any item, but not to a shared stash nor into the buffer while they are hidden. The setting "Show miscellaneous items in the item lists" of ⚙ Settings lists them like any item; then they also go to a shared stash and into the buffer. The items of the belt stay hatched cells.
- **Description as in the game:**
  - name, base type and tier;
  - defence, durability, quantity, and the requirements as the game computes them: class, dexterity, strength and level (on a character's sheet, in red when the character or its mercenary does not meet them);
  - properties, with the bonuses of the gems, runes and jewels in its sockets added as in the game (a Harlequin Crest at 50 % magic find with a Perfect Topaz shows 74 %), and set bonuses;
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


![The Items tab](images/user-guide/items.png)

*The Items tab: every item of every save, the facets on the left and the status icons in the rows.*

**Moving items**
- **Between characters and shared stashes**, or inside one save (inventory, personal stash, cube, equipment, mercenary, normal stash tabs): the item leaves its place and appears at its destination, unchanged; it is never copied.
- **Three ways:** pick items with their checkbox and use **Move to…**, which previews where they will land; drag and drop in the **Transfer** tab, two owners side by side; or the **move buffer**, which keeps items aside to drop them later.
- **Runes, gems and other compact items stay in their save:** runes, gems and skulls, potions, elixirs, scrolls, quest items and ears, which the game saves without an identifier, move only inside their own character (inventory, personal stash, cube, equipment) or between the tabs of their shared stash, and never go into the buffer. A rune or a gem in a socket moves with its item.
- **Duplicated items:** every other item keeps the identifier the game gave it, wherever it moves. When several items share one identifier (a duplicated item), each carries an orange **⧉** mark, on its row, its tile, its buffer tile and the banner of its group of copies; it still moves like any item.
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
- **Restore from a backup:** browse a dated backup, open the sheet of one of its characters, read-only, and restore it. The current character of that name is not deleted but set aside in a `backup` folder of the saves folder.
- **History:** backups and scans each have their own history, viewable in the interface.

**Languages**
- **Two independent settings, in French or English:** the interface language (French by default) and the item language (English by default, as in the game). Item texts come from the game's language files.

## Installation

### Windows: the installer

The installer of the Rust backend (`D2RSaveManager-setup-<version>.exe`) installs the application for the current user, without administrator rights, starts it at session logon with a notification-area icon. You choose the installation folder (by default `%LOCALAPPDATA%\Programs\D2R Save Manager`, or the folder of the installed version); when a version is already installed, the installer tells you which one and where before doing anything: **OK** uninstalls it, then installs the new version (if you picked another folder, the old folder is deleted too); **Cancel** stops the installation without touching anything. Your data and preferences (settings, histories, logs) are kept. Git is not included: to commit / push the saves after a backup, install [Git for Windows](https://git-scm.com/download/win) (`git` on the `PATH`); everything else works without it. The Start menu shortcut opens the interface; installing an update or uninstalling stops the running application first. It is published with each release on [GitHub](https://github.com/Eikoo33/D2RSaveManager/releases) since 1.0 (the releases up to 0.17 install the former Java backend, as a Windows service). To build it yourself: `installer/windows/build.sh`. Details: [windows-installer.md](../installation/windows-installer.md).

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
4. **Miscellaneous items.** Potions, tomes, scrolls, keys, arrows, bolts, throwing potions, ears and quest items are hidden from the item lists and the search, and only drawn in the layouts. To list them, tick "Show miscellaneous items in the item lists" in ⚙ Settings.
5. **Backups.** In the **Backups** tab, enable backups and choose a backup folder **outside** the saves folder.

![The Settings window](images/user-guide/settings.png)

*The ⚙ Settings window: saves folder, interface and item languages, mule pattern, miscellaneous items.*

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

![A search](images/user-guide/item-search.png)

*A search for "harlequin": the three copies of the unique are grouped on one row; the card of the selected copy lists where each copy is.*

### Exporting the inventory

In the Items tab, **Full export** downloads the whole inventory, whatever the search and the filters: choose CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`). The items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials. Each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item. The miscellaneous items hidden from the lists (see ⚙ Settings) are left out; once listed, they are exported with the materials, except the potions and the throwing potions, which are never exported.

![The Full export menu](images/user-guide/export.png)

***Full export** offers the three formats.*

### Moving items

- **Move to…**: tick the items in the list of a character sheet (its **Items** tab) or of a shared stash sheet (the box of a row appears when you hover it; **Ctrl+click** a row to tick it), then **Move to…** in the selection bar. Choose the owner and the place (inventory, personal stash, cube, equipment, mercenary or a stash tab): the window draws the destination with the arriving items outlined in cyan. Drag an arriving item to another cell or slot, or an item already there to make room; click a tile to leave an item out. **Move** moves every item that has no warning; the others stay in place, with their reason.
- **Transfer tab**: choose an owner in each of the two panels, then drag an item onto a cell or a slot. While dragging, the cells it would take are outlined in white, in red when it does not fit. Hover an item to see its card in the right-hand column.
- **Buffer**: the buffer button at the end of an item's row (sheets and Items tab) puts it in the buffer, or takes it out; in the Transfer tab, an item can also be dropped on the buffer panel. The item stays in its save until you drag it from the buffer onto a grid. Runes, gems, potions and the other compact items have no buffer button: they only move inside their own save. **In the buffer only**, in the options of the Items tab, lists what it holds.
- **Warnings**: a move refused by the game's rules or with a warning (class, level, strength, dexterity) is not made, and the reason is shown. Quit the game before moving items.

![The Move to window](images/user-guide/move-to.png)

***Move to…** with two items of Eikar toward the personal stash of Ilda: the arriving items are outlined in cyan, and can still be dragged to another cell.*

![The Transfer tab](images/user-guide/transfer.png)

*The Transfer tab: three items in the buffer, Eikar on the left, the mule MuleItemV on the right, and the card of the hovered item.*

### Archiving a character

Drag one or more cards (tick them: the box of a card appears when you hover it, **Ctrl+click** ticks a card, Shift+click a range) onto a folder, or use "Move to…". To put a character back into the game, drop it on "Active characters". Folders are created, renamed and deleted from the left bar; only an empty folder can be deleted. A character exists in one folder only: a move to a folder that already holds a character of that name (case ignored) is refused, and the message names that folder.

![An archive folder](images/user-guide/archive.png)

*An archive folder: the characters it holds are hidden from the game.*

A character `Name` is made of the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… These are the files that move. Loot filters (`.fltr`), shared by all characters, stay in place.

### Backing up the saves, with git

Each backup goes to `<backup folder>/YYYYMMDD`. Backups made on the same day update the same folder, and each file is written entirely or not at all. Hidden folders (`.git`) are ignored, and so are the `.bak` and `.tmp` files (safety copies of the item move): they are neither copied nor committed.

![The Backups tab](images/user-guide/backups.png)

*The Settings sub-tab of the Backups tab: automatic backup, backup folder, when to back up, and the git options.*

The saves folder can be a git repository. This needs [Git for Windows](https://git-scm.com/download/win) installed (`git` on the `PATH`, or the executable named by `D2R_GIT`): the installer does not include it, and the tab says so when git is missing. With the git option, its changes are then committed after each automatic backup, and pushed if the branch tracks a remote branch.
- **Commit message:** it can be edited. `{date}`, `{time}` and `{trigger}` are replaced in it. The default message follows the interface language (`D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French); a message you wrote yourself is never changed.
- **SSH:** git runs with your account, your configuration and your SSH keys. If your key needs a passphrase that no agent provides, the push fails at once instead of waiting; you can then set an **SSH key** without a passphrase in the tab.

Details: [windows-installer.md](../installation/windows-installer.md#commit--push-of-the-saves-git) and [business-rules.md](business-rules.md).

### Restoring a character from a backup

The **Restore** sub-tab of the **Backups** tab lists the dated backups of the backup folder, newest first, with their number of characters. Click a backup to see its characters, grouped by folder (active characters, then the archive folders).

![The characters of a backup](images/user-guide/restore-backup.png)

*The characters of a backup, in the Restore sub-tab.*

Click a character to open its sheet as it was in that backup: every tab and every item can be looked at, but nothing can be moved. **Restore** asks for a confirmation, then puts the character back in the folder where it was in the backup.

![A character restored from a backup](images/user-guide/restore-character.png)

*A character restored: the message says where it went, and where the character it replaced was set aside.*

- **Nothing is lost:** the current character of that name is not deleted. Its files are moved into `backup/YYYYMMDD/<Name>-HHMMSS` in the saves folder (the day and time of the restore). This folder is hidden from the application, and from the backups and the git commits; to go back, move its files back by hand.
- **Refused:** while the game is running (quit it first, there is no option to force); when several characters have that name (for example one active and one archived); when one of your archive folders is named `backup`, a name the application keeps for itself.
- **All or nothing:** if a file cannot be written, everything is put back as it was.

### Scans

The **Scans** tab sets the interval (0 to 1,440 minutes, 0 = off) and continuous scanning while playing (0 to 3,600 seconds). It also shows the scan history, and each row expands to the characters and stashes added, modified or unreadable. The ⟳ button rereads the saves on demand.

![The Scans tab](images/user-guide/scans.png)

*The Scans tab: the scan settings and the scan history.*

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
| `D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`, `D2R_GIT` | commit / push after the backup, message template, git executable | `false`, see [configuration.md](../technical/configuration.md), `git` |
| `D2R_SETTINGS_FILE` | settings file, whose folder is the data folder | `%USERPROFILE%\.d2r-save-manager\settings.json` |
| `D2R_LOG_MAX_SIZE_MB` | size of the log file before it rolls | `10` |
| `D2R_TRAY` | notification-area icon | `true` |
| `D2R_PORT` / `D2R_ADDRESS` | port and listening address | `8080` / `127.0.0.1` |
| `D2R_WEB_DIR` | folder of the compiled front end served by the backend | none (API only) |

Full list and details: [configuration.md](../technical/configuration.md). Storage: [storage.md](../technical/storage.md).

## Troubleshooting

- **A move or an archiving is refused: "the game is running".** Quit Diablo II: Resurrected first. The game keeps the saves open and would overwrite a change. Archiving can be forced; an item move cannot.
- **"The item cannot be moved out of its character."** Runes, gems, potions, scrolls, quest items and ears move only inside their own save (its grids, or the tabs of its shared stash). To give one to another character, do it in the game, through its shared stash.
- **A character carries an orange "⧉ 2 copies" badge.** A character of the same name is in another folder (the tooltip names it): it was copied outside the application, and its items are probably duplicated. Keep one copy: move the other out of the saves folder by hand, or delete it once you are sure it is not needed.
- **An item carries an orange ⧉.** Another item has the same game identifier: one of them is a duplicate (an item copied outside the game, or a save copied twice). Both stay usable and movable.
- **A character is listed as a mule, or a mule is not.** Change the mule pattern in ⚙ Settings: it is a regular expression matched against the name, case ignored (`^(Mule|Toto)` by default); an empty pattern turns the separation off.
- **A search finds nothing.** The search is made in the item language (⚙ Settings): search `"all resistances"` in English, `"toutes les résistances"` in French. **Reset filters** clears the facets left on.
- **A save just written by the game does not show up.** While the game runs, the continuous scan picks it up within seconds; otherwise, ⟳ rereads the saves at once (see the **Scans** tab).
- **A card says "partial".** The save could not be read entirely; the items read are still shown. The detail is in the scan history.
- **Windows warns at the first launch.** The executables and the installer are not signed: Windows SmartScreen shows a warning, "More info" then "Run anyway" goes on.
- **A second launch opens a browser tab.** Only one instance runs per data folder: a second launch opens the interface of the running one.
- **Another problem, or a question.** ⓘ in the header, then **Report a problem or ask a question**: it opens the issues of the GitHub repository, where you can describe it.

## Known limitations

- `.d2s` saves of versions 97 to 105 (from D2R 1.0 to Reign of the Warlock) and `.d2i` shared stashes.
- The statistics of a character and of its mercenary leave out passive skills and auras.
- Windows only. The application runs while your session is open; when the session closes, Windows stops it without notice, and a backup in progress may stay partial (each file stays whole).
- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.
