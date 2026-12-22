# User guide

[← Index](../../llm.md)

What D2R Save Manager does, how to install it, get started and use it, its settings and its limits, for a user of the application. The [README](../../README.md) gives a summary of it.

The screenshots show the application in English, on the reference saves of the project (`backend/testdata/saves/`).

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
  - the six tabs: **Characters**, **Items**, **Collection**, **Transfer**, **Backups** and **Scans**; the Collection tab carries a badge when it has new finds;
  - on the right, the game mode shown (see [Game modes](#game-modes)), its two selectors and the **Switch** button, then the counters (active characters, archived characters, items), a **Game running** badge while Diablo II: Resurrected runs, the ⟳ button, which rereads the saves at once, **?**, which downloads this guide as a PDF, ⚙, the settings, and ⓘ, the About window (version, licence, links to the repository);
  - under it, a banner when needed: red when the application cannot be reached, yellow when the saves folder is missing, turquoise when a new version is published.
- **Characters tab:**
  - on the left, the locations: active characters (played characters, mules, shared stashes) and the archive folders;
  - in the middle, the cards, with the filters and the sorting;
  - on the right, the sheet of the character or of the stash you click.
- **Items tab:** the search, its facets on the left, the results in the middle, the card of the selected item on the right.
- **Collection tab:** what you have found among the uniques, set items, runes and runewords of the game: the collection shown (global, dated or a trophy), its statistics, then the wall of every entry, found or missing (see [Collection](#collection)).
- **Transfer tab:** two sub-tabs, **Move** (the move buffer, the favourite lists, and two owners side by side, to drag items from one to the other) and **Favourites** (your favourite lists of items).
- **Backups tab:** two sub-tabs, **Settings** (the backup settings and history) and **Restore** (browse a dated backup, restore a character from it, open its folder or delete it).
- **Scans tab:** its settings and its history.

### New version

When a newer version of the application is published on GitHub, a turquoise banner under the header says so when the page opens: **Download** opens its release page, where the installer is. ✕ ignores that version: the banner no longer shows for it, and comes back for the next one. The check needs internet access; without it, nothing is shown. A development (beta) version never checks.

![The new version banner](images/user-guide/new-version.png)

*The turquoise banner of a new version, under the header.*

## What the application does

The full, numbered list of requirements is in the [functional specification](functional-specification.md); the rules behind them are in [business-rules.md](business-rules.md).

**Characters**
- **Cards:** class portrait and colour, level, Mule, the red banner of a hardcore character (and **Dead** when it died), Ladder, Reign of the Warlock, number of items, date last played. The sheet adds the gold carried and the gold in the personal stash. A character whose name is also in another folder carries an orange **⧉ 2 copies** badge, on its card and its sheet; hover it to see the other folders.
- **Filters and sorting:** filter by class and by name, sort by name, level or date.
- **Character sheet in tabs:** **Overview** (the equipment dolls of the character and of its mercenary, the inventory, the cube and the personal stash, every item at once; the sheet opens on it), **Character** (its equipment and statistics), **Mercenary** (its card, equipment and statistics; no tab without a mercenary), **Skills** (see below; not for mules), **Quests and Waypoints** (see below; not for mules) and **Items** (the "Archive to…" bar, the filter and the items grouped by location: equipment, mercenary, inventory, belt, cube, stash, corpse, golem). The item card stays on the right in the other tabs; the **Skills** and **Quests and Waypoints** tabs show their own summary there.
- **Equipment and statistics, by wearer:** the **Character** tab shows its equipment doll with both weapon sets, then its statistics; the **Mercenary** tab, laid out the same way, its identity card, its equipment and its statistics, its resistances and others, then the auras its items give (Infinity's Conviction, Insight's Meditation…), each with its level and the items that give it: a click on an item shows its card, a click on the icon of an aura shows its detail (type, level and its composition) on the right; the levels of a same aura from several items add up.
- **Mercenary card:** its name, its kind, act and the difficulty it was hired in (Desert Mercenary · Act 2 · Hell), the icon of its variant skill (hover it for its name: Holy Freeze, Prayer…) with the level of that skill counting its equipment (blue when its items raise it, + all skills notably; hover it to see the calculation), a **Dead** badge when it must be resurrected, its level and an experience bar towards the next level.
- **In-game layout:** 10 × 4 inventory with the Horadric Cube right below it (when the character owns one and is not a mule), and 10 × 10 personal stash. Each item is shown at its real size and position. As in the game, an item its wearer cannot use (level, class, strength or dexterity too low) is drawn on a red background and gives nothing to the statistics; removing an item that gave strength can make another one turn red.
- **Item card:** clicking an item shows its card in a column on the right of the sheet, which stays in view while the sheet scrolls. In a narrow window, this column is under the tab instead: scroll down the sheet to see the card. The details that the Mercenary, Skills and Quests tabs show on the right are then under the tab too.
- **Statistics:** the character's attributes, life, mana and stamina, unused points, resistances for Normal, Nightmare and Hell, and speeds, magic and gold find and damage reductions, each **base** and **with its items** (the weapon set displayed, set bonuses, runewords and socketed items included); the same for its mercenary, with also its **defense** and its **damage** (the total of every type, in the colour of its largest elemental part, as in the game). Hovering a value shows where it comes from, item by item (an item's own set bonus in green and the bonus of a whole set in the game's gold, charms in dark blue, the Hellfire Torch in orange, Annihilus in yellow, here and in the Skills tab); for the damage, each type in the game's colour (fire red, cold blue, lightning yellow, poison green with its duration, magic orange) with its minimum and maximum, and where the physical damage comes from.
- **Skills:** the **Skills** tab (not shown for mules) draws the three skill trees of the class as in the game, each skill at its place with arrows from its prerequisites (grey when the skill they lead to has no point invested). Under each icon, its level: normal when it is the points invested, **blue** when items raise it (+ all skills, + class skills, + a tree, + a skill), with the weapon set I / II displayed, even on a skill without points, whose level is then in a dashed square and its icon half-dimmed; a skill without any level is dimmed. Hovering a level shows how it is made up: the points invested, then each item. On the right, a summary gives the points invested per tree and the skill bonuses of the items, each with its item; clicking a skill shows its detail there (its type (element), required level, prerequisites, level with each weapon set and its composition), **Close** goes back to the summary. In the summary and the detail, clicking an item name opens it in the **Items** tab. Skills that items give outside the class (Teleport of Enigma…) are shown in a frame below the trees, each with its icon, level and name, only when it has a level with the weapon set displayed; an aura given by an item (Fanaticism of a weapon…) is shown there too, at its level, marked **Aura** under its name. The texts that come from the game (skill, tree and item names, element, bonuses) follow the item language; the labels of the summary and of the detail follow the interface language.
- **Quests and waypoints:** the **Quests and Waypoints** tab (not shown for mules) lists the quests of each act with their icon, and the waypoints, in three columns, Normal, Nightmare and Hell: ✔ completed (waypoint: activated), ◐ started, an empty cell not started (○ in the summary), ★ a reward still to collect (Charsi's imbue, Larzuk's socket, Anya's personalization, the scroll of resistance). On the right, a summary lists the rewards to collect and the unfinished quests of each difficulty; clicking a quest shows its detail there, with the legend of the marks below. The state is read from the save: confirm a reward in the game before relying on it.
- **Mules:** a character whose name matches a configurable pattern (`^(Mule|Toto)` by default) is a mule. It is listed separately, and its sheet shows its free space: the free cells, and how many items of each size (1×1 to 2×4) still fit. The **Room for** filter finds the mules where an item of a given size still fits.


![The sheet of a character](images/user-guide/character-sheet.png)

*The **Character** tab of a sheet: under the header (class, level, gold) and the tabs, the level and experience of the character, its equipment doll, then its statistics, base and with its items, for the three difficulties; on the right, the card of the selected item.*

![The detail of a statistic](images/user-guide/stat-sources.png)

*In the **Character** tab, hovering a value with items shows where it comes from: the base, then each item.*

![The layout of a character](images/user-guide/character-layout.png)

*The **Overview** tab: the equipment of the character and of its mercenary, then the layout as in the game: inventory, Horadric Cube and personal stash. Clicking an item shows its card on the right: a requirement the character does not meet is red. Here the staff and the boots, whose dexterity and strength Eikar lacks, are on a red background: they give nothing, as in the game. The helm and the belt, in favourite lists, carry a small gold ★ in their bottom right corner.*

![The skills of a character](images/user-guide/skills-summary.png)

*The **Skills** tab: the three trees of a sorceress, the level of each skill under its icon, blue when items raise it; on the right, the points invested per tree and the skill bonuses of her items, each with its item (a link to it).*

![The detail of a skill](images/user-guide/skills.png)

*Clicking **Nova** shows its detail on the right: 16 points invested, raised to 21 with weapon set I by Tal Rasha's Adjudication, the bonus of the Tal Rasha set and Spirit.*

![The quests of a character](images/user-guide/quests.png)

*The **Quests and Waypoints** tab: the quests by act for the three difficulties (the waypoints follow below). Charsi's imbue is still to collect in Normal and Nightmare (★); clicking **Tools of the Trade** shows its detail on the right, above the legend.*

![The sheet of a mule](images/user-guide/mule-space.png)

*The sheet of a mule: its free cells, and how many items of each size still fit.*

**Shared stashes**
- **Cards:** every `.d2i` of the saves folder that belongs to the game mode shown, with the number of runes, gems, materials, uniques, set items and runewords, and the gold.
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
- **Full-text search** with facets (quality, type, location, ethereal, in the move buffer, sockets, owner), sorting and pagination. Copies of the same unique or set item are grouped on one row, and so are the copies of a runeword made in the same kind of base (weapon, body armour, helm or shield).
- **Full export of the inventory** from the Items tab, as CSV files (in a zip), JSON or an Excel workbook: every item of every character and stash, archived ones included, sorted into sheets by type.
- **Status icons in the lists:** ethereal, sockets, resistances, damage, speeds, life, mana, gold and magic find… They let you compare charms and jewellery without opening their card.
- **Sets, uniques and runewords:** under a set item's card, every item of the set and who owns it. Under a unique, all its copies and where they are. Under a runeword, all its copies made in the same kind of base: a Phoenix made in a shield lists the other Phoenix shields, not a Phoenix made in a weapon.
- **Navigation:** a character or stash name is clickable everywhere and opens its sheet on the item concerned. Selection also works with the keyboard (↑ ↓).


![The Items tab](images/user-guide/items.png)

*The Items tab: every item of every save, the facets on the left and the status icons in the rows. At the end of each row, the buffer button, ★ (gold: Aldur's Advance is in a favourite list, also marked by the small ★ after its name; the group of Andariel's Visage shows ★×2, both copies being in a list) and **+**, whose menu ticks the lists that hold the item.*

**Moving items**
- **Between characters and shared stashes**, or inside one save (inventory, personal stash, cube, equipment, mercenary, normal stash tabs): the item leaves its place and appears at its destination, unchanged; it is never copied.
- **Three ways:** pick items with their checkbox and use **Move to…**, which previews where they will land; drag and drop in the **Transfer** tab, two owners side by side; or the **move buffer**, which keeps items aside to drop them later.
- **Runes, gems and other compact items stay in their save:** runes, gems and skulls, drinkable potions, elixirs, scrolls of town portal and identify, most quest items of the acts (Horadric Scroll, Khalim's organs…) and ears, which the game saves without an identifier, move only inside their own character (inventory, personal stash, cube, equipment) or between the tabs of their shared stash, and never go into the buffer. A rune or a gem in a socket moves with its item.
- **Duplicated items:** every other item keeps the identifier the game gave it, wherever it moves. When several items share one identifier (a duplicated item), each carries an orange **⧉** mark, on its row, its tile, its buffer tile and the banner of its group of copies; it still moves like any item.
- **Safeguards:** refused while the game is running (cannot be forced); a safety copy (`.bak`) of each rewritten save, all or nothing; warnings (class, level, strength, dexterity) and the game's rules (free room, equipment slots, one Annihilus / Torch / Gheed's per inventory…) checked before anything is written.

**Favourite lists**
- **Named lists of items:** keep the items you care about in lists of your own ("Magic find", "For Ilda"…), to find them again or to gather them in the move buffer in one click.
- **A list follows its items:** an entry is a precise item, found again wherever it is moved, and each scan updates where it is; an item no longer in the saves stays in its list, greyed **Not found**, with the last place it was seen in.
- **Everywhere an item is listed:** a small gold ★ on its image in the layouts and after its name in the rows, ★ and **+** at the end of each item row, **Add to a list…** in the selection bar, the lists named in a box under the item card (after its size), and the Favourites panel of the Transfer tab.

**Collection**
- **Everything there is to find:** the **Collection** tab follows what you have found among every unique, set item, rune and runeword of the game (the "Holy Grail"), one global collection per game mode.
- **Started by itself:** the global collection of a game mode starts at the first scan that finds saves of that mode. It takes over what the game's Chronicle and your saves already hold.
- **Kept up to date by the scans:** an item seen for the first time is recorded with its date; an item found stays found, even once sold or lost. The tab carries a badge with the number of new finds.
- **Dated collections:** a dated collection counts only what you find after its start. When it is complete at 100 %, it becomes a trophy. A new one can then start.
- **A wall and statistics:** every entry by its picture, found in colour and missing greyed, sorted by category, type and tier; the percentage found, the last finds and the progress over time. A click on a found entry says where its copies are.

**Archiving**
- **Archive folders:** these are the subfolders of the saves folder. The game does not see the characters they contain.
- **Moving:** by drag and drop or through the "Move to…" menu. All the files of a character move together.
- **Safeguards:**
  - refused while the game is running, with an option to force;
  - no file is ever overwritten;
  - every check is made before the first move;
  - rollback to the initial state on error.

**Backups and scans**
- **Dated backups, one folder per game mode (`YYYYMMDD-ROTW`, `YYYYMMDD-EXPANSION`, with `-HC` for hardcore):** at startup, while playing, daily at a fixed time or on demand. Only new or modified files are copied. A character keeps a single copy in the backup of the day, the most recent one: when you archive it or give it back to the game, its older copy in the other folder is removed from the backup of the day. Each game mode keeps its 10 most recent dated backups (the number can be changed, 0 keeps them all): the older ones are deleted. After the backup, a commit and push of the saves folder are possible if it is a git repository.
- **Scans:** at startup, every 10 minutes (configurable) and continuously while the game is running. A saved game shows up within 2 to 4 seconds, and the interface reloads by itself.
- **Restore from a backup:** browse a dated backup, open the sheet of one of its characters, read-only, and restore it. The current character of that name is not deleted but set aside in the data folder of the application.
- **Backup folders at hand:** open the backup folder, or the folder of one dated backup, in the Windows Explorer; delete a dated backup you no longer need, which goes to the Windows Recycle Bin.
- **History:** backups and scans each have their own history, viewable in the interface.
- **Collections kept with the backups:** each backup also copies the collection of each game mode, its dated collection and its trophies. The backup of a collection can be put back from the Collection tab.
- **Export and import of the data:** the settings, the collections, the dated collections, the trophies, the favourite lists and the histories go into one zip file, from ⚙ Settings. The file can be imported on this computer or on another one.

**Languages**
- **Two independent settings, in French or English:** the interface language and the item language, both English by default. Item texts come from the game's language files.

## Installation

### Windows: the installer

The installer of the Rust backend (`D2RSaveManager-setup-<version>.exe`) installs the application for the current user, without administrator rights, starts it at session logon with a notification-area icon. You choose the installation folder (by default `%LOCALAPPDATA%\Programs\D2R Save Manager`, or the folder of the installed version); when a version is already installed, the installer tells you which one and where before doing anything: **OK** uninstalls it, then installs the new version (if you picked another folder, the old folder is deleted too); **Cancel** stops the installation without touching anything. Your data and preferences (settings, histories, logs) are kept, in the [data folder](#data-folder-of-the-installation) you choose. At the first installation, a **Game mode** page asks which [game mode](#game-modes) the application shows at its first start (Reign of the Warlock or Expansion, softcore or hardcore); an update never asks again nor changes the mode you use. Git is not included: to commit / push the saves after a backup, install [Git for Windows](https://git-scm.com/download/win) (`git` on the `PATH`); everything else works without it. The Start menu shortcut opens the interface; installing an update or [uninstalling](#uninstalling) stops the running application first. It is published with each release on [GitHub](https://github.com/Eikoo33/D2RSaveManager/releases) since 1.0 (the releases up to 0.17 install the former Java backend, as a Windows service). To build it yourself: `installer/windows/build.sh`. Details: [windows-installer.md](../installation/windows-installer.md).

#### Data folder of the installation

The installer asks, on its **Data folder** page, where the application keeps its data: settings, histories, logs, favourite lists and the characters set aside by a restore (see [Settings and data](#settings-and-data)). The page is shown at each installation, updates included.

- **Folder proposed:** the data folder already in use, or `%USERPROFILE%\.d2r-save-manager` at the first installation. Keep it unless you want your data elsewhere, on another drive for example.
- **Folders the installer refuses**, with a message that tells why:
  - a path without its drive letter;
  - the root of a drive (`D:\`) or of a network share: choose a sub-folder;
  - the game saves folder, or a folder inside it;
  - the installation folder, or a folder inside it;
  - a folder that cannot be written to;
  - a folder that already holds files but is not a data folder of the application: choose an empty folder, a new folder or an existing data folder.

**Changing the data folder.** Run the installer again and choose another folder on the **Data folder** page. If the folder in use holds data, the installer asks whether to move them:

| Answer | What happens |
|---|---|
| **Yes** | your data are moved to the new folder, then the old folder is deleted |
| **No** | the old folder is left as it is, and the application starts in the new folder |
| **Cancel** | you are back on the **Data folder** page |

- **The new folder already holds data.** The settings of the two folders are merged: those of the old folder win, and the settings only the new folder has are kept. For the other files of the same name (a history, a favourite list, a log…), the installer lists them and asks once for all: **Yes** replaces them with those of the old folder, **No** keeps those of the new folder.
- **Nothing is lost if the move fails.** Each file is copied and checked before the old folder is deleted. If a file cannot be moved, a message names it, the old folder stays as it was and the application keeps using it.
- **The old folder could not be deleted entirely.** A message says so: your data are in the new folder, and what is left of the old one can be deleted by hand.

#### Uninstalling

Uninstall D2R Save Manager from the Windows settings. The uninstaller stops the application, then asks whether to also delete the application data, naming their folder:

| Answer | What happens |
|---|---|
| **No** (default) | the data folder is kept; a later installation proposes it again and finds your settings, histories and favourite lists |
| **Yes** | the data folder is deleted, with the characters set aside by a restore |

The uninstaller only removes the application and, on **Yes**, the data folder: your saves stay where they are.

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

*The ⚙ Settings window, Settings tab: saves folder, interface and item languages, mule pattern, miscellaneous items, lock of the game mode, dated collections, log level. The Log tab shows the [log](#logs). The Data tab [exports and imports the data](#exporting-and-importing-the-data).*

## Usage

### Game modes

The game keeps its characters apart, by kind of game (Expansion, Reign of the Warlock) and by softcore or hardcore: four game modes, which never meet. The application does the same and shows one mode at a time.

Each character is described with the rules of its kind of game, so the same item can show a different required level in the Expansion and in Reign of the Warlock.

Classic, the game without its expansions, is not supported: the application exists to pass items between characters, and the game gives Classic no way to do it (no shared stash). Classic characters are ignored.

1. Read the mode shown in the header, written in full: for example **Reign of the Warlock · Softcore**.
2. To see another mode, choose the kind of game and **Softcore** or **Hardcore** in the two selectors under it.
3. Press **Switch**. Every tab now shows that mode: characters, shared stash, items, search, transfer, buffer, favourite lists.

| What | Rule |
|---|---|
| at the first start | the application shows the mode chosen in the installer, Reign of the Warlock softcore when none was chosen |
| a mode without saves | it can be chosen and stays shown, with empty tabs, until you switch |
| characters and shared stash | only those of the mode shown are listed, searched and counted |
| moving items | never between two modes: such a move is refused, and the reason names both modes |
| dead hardcore character | no item leaves it nor enters it |
| buffer and favourite lists | each mode has its own; switching loses nothing |
| backups | each mode has its own dated folder, `YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION` or `YYYYMMDD-EXPANSION-HC`; every backup fills them all |
| restores | only the backups of the mode shown are offered |
| archiving | it covers every mode |
| archive folder | its count is that of the mode shown; a folder that only holds saves of other modes cannot be deleted |

- **Locking the mode:** if you only play one mode, tick **Lock the game mode** in ⚙ Settings. The selectors and **Switch** leave the header; the mode shown stays written. Untick it to switch again.
- **Hardcore characters** carry a small red banner with a skull in the corner of their card and of their sheet, as in the game.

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

*A search for "harlequin": the four copies of the unique are grouped on one row; under the card of the selected copy, its owner, location and inventory size, then a box naming the favourite lists that hold it (Magic find and Trade), and the list of where each copy is.*

### Exporting the inventory

In the Items tab, **Full export** downloads the whole inventory, whatever the search and the filters: choose CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`). The items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials. Each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item. The miscellaneous items hidden from the lists (see ⚙ Settings) are left out; once listed, they are exported with the materials, except the potions and the throwing potions, which are never exported.

![The Full export menu](images/user-guide/export.png)

***Full export** offers the three formats.*

### Moving items

- **Move to…**: tick the items in the list of a character sheet (its **Items** tab) or of a shared stash sheet (the box of a row appears when you hover it; **Ctrl+click** a row to tick it), then **Move to…** in the selection bar. Choose the owner and the place (inventory, personal stash, cube, equipment, mercenary or a stash tab): the window draws the destination with the arriving items outlined in cyan. Drag an arriving item to another cell or slot, or an item already there to make room; click a tile to leave an item out. **Move** moves every item that has no warning; the others stay in place, with their reason.
- **Transfer tab** (its **Move** sub-tab): choose an owner in each of the two panels, then drag an item onto a cell or a slot. While dragging, the cells it would take are outlined in white, in red when it does not fit. Hover an item to see its card in the right-hand column.
- **Buffer**: the buffer button at the end of an item's row (sheets and Items tab) puts it in the buffer, or takes it out; in the Transfer tab, an item can also be dropped on the buffer panel. The item stays in its save until you drag it from the buffer onto a grid. Runes, gems, potions and the other compact items have no buffer button: they only move inside their own save. **In the buffer only**, in the options of the Items tab, lists what it holds.
- **Game modes**: an item only moves between saves of the same game mode (see [Game modes](#game-modes)).
- **Warnings**: a move refused by the game's rules or with a warning (class, level, strength, dexterity) is not made, and the reason is shown. Quit the game before moving items.

![The Move to window](images/user-guide/move-to.png)

***Move to…** with two items of Eikar toward the personal stash of Ilda: the arriving items are outlined in cyan, and can still be dragged to another cell.*

![The Transfer tab](images/user-guide/transfer.png)

*The **Move** sub-tab of the Transfer tab: Magefist picked (the selection bar above the buffer), three items in the buffer, the Favourites panel opened on the list "For Ilda" (under each item, where it is), Eikar on the left, the mule MuleItemV on the right, each side with its two lists of characters and the button of the shared stash of the game mode shown, and the card of the hovered favourite with the box of its lists under it; the items in a favourite list carry a small gold ★ on their image.*

### Favourite lists

A favourite list is a named list of items: the items you are collecting for a character, those you keep for trading… Each entry is a precise item, found again wherever you move it, so a list is a way to find items and to gather them for a move.

- **Favourites sub-tab** (Transfer tab): the lists on the left, with their number of items. **New list** creates one from the name typed above it; ✎ renames a list (Enter to confirm, Escape to cancel) and 🗑 deletes it, after a confirmation (its items stay in their saves). In the middle, the items of the chosen list, in the order they were added, each with where its copies are (owner, then place: "Ilda · Personal stash", "Eikar · Equipment — Head"; an archived owner is followed by its folder); ✕ removes an item from the list. Hover an item to see its card on the right.
- **Adding items:**
  - from any item row (character and stash sheets, Items tab): **+**, at the end of the row, opens a menu with one box per list, ticked when the item is in it; tick or untick a list, or **New list…** to create one with the item in it;
  - from the selection bar (sheets and Transfer tab): **Add to a list…** adds every picked item to the list chosen, or to a new one; a message says what was added and what was skipped;
  - from the Favourites sub-tab: type in **Add items** (same search syntax as the Items tab), then click a result: it is added straight away to the list shown. A result already in that list is marked **✓ Already in the list** and a click on it does nothing (an item can be in as many lists as you like, so choose another list on the left to add it there too); only compact items (runes, gems…) are greyed. Hover a result to see its card on the right.
- **★ at the end of a row:** gold when the item is in at least one list (hover it to see which), hollow otherwise. A click opens the Favourites sub-tab showing only the lists of that item, its entries outlined; ✕ next to "Lists of this item" shows every list again. A box **★ Favourite lists** names all the lists of an item, one per line: after the "Inventory size" line under its card (Items tab, character and stash sheets), right under its card in the Transfer tab.
- **Gold ★ on an item:** an item in at least one list also carries a small gold ★ in the bottom right corner of its image, in the layouts of the sheets and of the Transfer tab, and after its name (after the buffer mark) in the rows; the row of a group of copies shows **★×N**, the number of copies in a list. Hover it to see the lists.
- **Put in the buffer:** in the Favourites sub-tab, or in the **Favourites** panel of the Move sub-tab (under the buffer, collapsed by default: ▸ opens it; each item shows under its name where its first copy is), puts every item of the list that is found into the move buffer, after what it already holds; a message names the items put in, those already there, and those not found. Then drag them from the buffer onto a grid as usual. The list itself does not change, and nothing is written to the saves, so it works while the game is running.
- **Always up to date:** after each scan (at start-up, at the scan interval, continuously while the game runs, or ⟳), the lists take again the name, quality and image of their items, and where each one is, so a list always knows where its items are, even when you move them in the game.
- **Not found:** an item no longer in the saves (traded, destroyed, or a miscellaneous item hidden by the settings) stays in its list, greyed, with its name, its image and the last place a scan saw it in: **Not found — last seen: Eikar · Inventory** (just **Not found** if no scan ever found it); only ✕ removes it. An item moved outside the application is found again at the next scan.
- **Duplicated items:** when several items share one game identifier, the entry shows all of them (`×2`) and the buffer takes the first one.
- **Not in a list:** runes, gems, potions and the other compact items (their ★ and + are greyed), and the miscellaneous items while they are hidden from the lists.
- **List names:** each list is a file of the data folder, so its name follows the rules of a Windows file name: up to 80 characters, none of `< > : " / \ | ? *`, no dot at the start or the end, not a name Windows keeps (`CON`, `NUL`, `COM1`…); two lists cannot have the same name, case ignored.

![The Favourites sub-tab](images/user-guide/favourites.png)

*The **Favourites** sub-tab: three lists, the list "Magic find" chosen, with Goblin Toe found twice (a duplicated item) and The Meat Scraper no longer in the saves, last seen in the inventory of MuleItemVI; under it, a search for "harlequin" to add items: a click on a result adds it to Magic find, and Eikar's Harlequin Crest, already in it, is marked "✓ Already in the list"; on the right, the card of the hovered Harlequin Crest of shared stash tab 1, with the box naming its list, Trade.*

### Collection

The **Collection** tab follows what you have found among everything the game can drop or make: its uniques, set items, runes and runewords. Each game mode has its own global collection. The tab shows the one of the game mode shown (see [Game modes](#game-modes)). Each game mode can also have a [dated collection](#dated-collections), which counts only what you find after its start.

| Game mode | Uniques | Set items | Runes | Runewords |
|---|---|---|---|---|
| Reign of the Warlock | 409 | 135 | 33 | 99 |
| Expansion | 385 | 127 | 33 | 94 |

The uniques that are quest items (the Horadric Staff, Khalim's Will…) are left out.

Each game mode only counts what exists in it:

- the uniques, set items and runewords added with Reign of the Warlock are not in the collections of the Expansion;
- the six original sunder charms (Cold Rupture, Flame Rift…) count in the Expansion only, and their latent and renewed versions in Reign of the Warlock only.

#### The global collection

You never start the global collection. It starts by itself at the first scan that finds saves of the game mode. That scan takes over what exists:

1. In Reign of the Warlock, it reads the game's Chronicle. Each find of the Chronicle keeps its date and what dropped it.
2. It then reads everything your characters, their mercenaries, your archives and your shared stash hold. What only they hold is marked **found before** and dated the day of the start.

- **Before any save of the mode is found,** the tab says how much there is to find, and that the collection will start by itself.
- **The global collection is never reset.** It keeps its finds and their dates.
- **Nothing of the start is new:** the finds of the start never count in the badge of new finds.

#### What counts as a find

- **After each scan** (at start-up, at the scan interval, continuously while the game runs, or ⟳), every item of the catalogue seen for the first time is recorded, with the date of the scan. Items worn by a mercenary, kept by a mule or an archived character, and items set in sockets count too.
- **In Reign of the Warlock,** the game's Chronicle is read at each scan: a find it holds takes its date and what dropped it (a monster, a chest…).
- **A find is never removed:** an item you sold, lost or destroyed stays found.
- **A rune must be picked up:** a rune made in the Horadric Cube from lower runes is not a find. The application compares the runes of two scans: a rune that appears while the runes just below it are gone, in the number the cube needs (3 El for an Eld, 2 Ist for a Gul), was made in the cube. It stays missing on the wall until you pick one up. The runes your saves hold when the global collection starts all count.
- **While a save cannot be read,** no rune is recorded: the next scan that reads every save decides.
- **Every game mode is followed:** each scan records the finds of every game mode whose collection is started, whichever mode is shown. A find made in another mode is dated the scan that saw it, and shows as new when you switch to that mode.
- **No save is written:** the collection only reads your saves.

#### The wall

Under the statistics, the wall shows every entry by its picture, with its name: found entries in colour, missing ones greyed. A runeword is shown by its runes, side by side in the order they go into the item.

- **Sorted as in the game:**
  - four categories: **Uniques**, **Set items**, **Runes** and **Runewords**;
  - the uniques in three families, **Weapons**, **Armor**, and **Jewelry and charms**, then by type (axes, wands… helms, body armor… and the class items apart: Amazon, Sorceress, Barbarian, Necromancer…), then by tier: Normal, Exceptional, Elite;
  - the set items by set.
- **Counts:** each heading gives its entries found, its number of entries and the percentage: **Wands 7 / 10 (70%)**.
- **Folding:** a click on a heading folds or unfolds its group; the two double chevrons next to the filter unfold or fold everything at once. The application remembers what is folded.
- **Filter:** **All**, **Missing**, **Found** or **No longer owned**. The counts of the headings follow it: with **Missing**, a heading counts its missing entries.
- **No longer owned:** an entry found of which no copy is left in your saves keeps its colour, with a dashed outline and a small ⊘ mark.
- **New finds:** the Collection tab of the header carries a badge with the number of finds recorded since you last opened it. These finds are marked on the wall. Opening the tab clears the badge.
- **The badge and the dated collection:** while a dated collection is in progress, the badge counts its new finds. Opening the tab clears the new finds of both collections, whichever one is shown.

![The Collection tab](images/user-guide/collection.png)

*The Collection tab of a game mode without a dated collection. **New dated collection** is under the title. Then come the percentage found and its detail by category, the last finds with their origin, and the progress over time. The wall follows, here the unique axes and wands by tier. The dashed tiles with ⊘ are found but no longer owned. The greyed ones are missing.*

#### Statistics

- **Found:** the number and the percentage of entries found, for the whole collection and for each category.
- **Last finds:** the 20 most recent, with their date, their origin (**Chronicle** or **Scan**) and, for a find of the Chronicle, what dropped it. The entries found before the start are not listed there; they count everywhere else.
- **Progress:** the number of entries found over time, against the number of entries to find.

#### Where a found item is

Click a found entry: its detail opens next to the wall.

- **Its find:** the date, the origin (the game's Chronicle, a scan, or found before the global collection started) and what dropped it when the Chronicle says so.
- **Its copies:** each copy in your saves, with its owner and where it lies; a copy set in a socket names the item that holds it. A click on a line opens the sheet of its owner on the item.
- **No longer owned:** the detail says that no copy is left in the saves.

Escape or ✕ closes the detail. A missing entry has no detail.

![The detail of a found entry](images/user-guide/collection-entry.png)

*Harlequin Crest clicked on the wall: found on the date the Chronicle gives, dropped by a casket, and its four copies in the saves, each line opening the sheet of its owner.*

#### Dated collections

A dated collection counts only what you find after its start. The global collection goes on beside it, unchanged.

| | Global collection | Dated collection |
|---|---|---|
| What it counts | everything your saves and the Chronicle ever held | only what you find after its start |
| Start | by itself, at the first scan that finds saves of the mode | when you click **New dated collection** |
| How many | one per game mode | one in progress per game mode |
| End | never | it becomes a [trophy](#trophies) when complete at 100 %, or you delete it |

**To start a dated collection:**

1. Open the **Collection** tab of the game mode.
2. Click **New dated collection**, under the title of the tab. The button is there while the mode has no dated collection.
3. A window says what a dated collection is. Click **Start**.

The tab then shows the new dated collection.

The start is refused in the cases below. The tab shows why.

| Case | What to do |
|---|---|
| a save of the mode cannot be read | wait until every save can be read. The message names the save |
| no save of the mode is found | the start needs at least one save of the mode |
| a dated collection is in progress | complete it or delete it first |
| a dated collection is complete, but not a trophy yet | wait for the next scan: it makes it a trophy |
| a backup, a deletion of a backup, a restore of the collection or an import of the data runs | wait for its end. The message names what runs |

A save that cannot be read blocks the start because its items would count later as new finds.

**What counts in a dated collection.** After each scan, the dated collection of each game mode records what is new since its start, whether the mode is shown or not.

| Case | Counts |
|---|---|
| an item found after the start | yes |
| an item your saves held at the start, even moved to another character or to the shared stash | no |
| a runeword made after the start in a new base | yes |
| a runeword made after the start in a base you held at the start | no, unless the Chronicle dates its first find after the start |
| a rune picked up after the start | yes |
| a rune made in the Horadric Cube | no |
| a rune you held at the start | no |
| a find the Chronicle dates after the start, even if the item is gone since | yes |
| a find the Chronicle dates before the start | no |

- A dated collection takes nothing over: none of its finds is **found before**.
- A find stays found, as in the global collection.

![A dated collection](images/user-guide/collection-dated.png)

*A dated collection chosen in the list **Collection shown**, with the **Found** filter. Valhara came back into the saves after its start. So her items count as new finds, dated by the scan that saw them. **Delete the dated collection** is next to the list.*

#### Trophies

A dated collection complete at 100 % becomes a trophy. This happens at the scan that finds its last entry.

- A trophy keeps its start date, its end date and its finds.
- A trophy is read-only. It is never deleted.
- Once the trophy is kept, a new dated collection can start.
- The list **Collection shown** gives each trophy with its start, its end and its duration in days and hours.

![A trophy](images/user-guide/collection-trophy.png)

*A trophy chosen in the list **Collection shown**. It started on September 1 and was complete on November 28, after 88 days and 4 hours. This trophy was made for the picture, because the reference saves cannot complete a collection.*

#### Deleting a dated collection

1. Choose the dated collection in the list **Collection shown**.
2. Click **Delete the dated collection**, next to the list.
3. A confirmation names the game mode. It says that the finds and their dates will be lost. It also says that the global collection and the trophies do not change.
4. Click **Delete**.

- **Which collection it deletes:** the button shows only while the list shows the dated collection. It deletes that collection. It never deletes a trophy.
- **After the deletion,** the tab says how many finds were lost and where the file was set aside. This message stays until you close it. The tab shows the global collection again.
- **The file is kept:** it goes to the `set-aside` folder of the data folder. The application never reads it back.
- **A dated collection that cannot be read** is not in the list. It can only be deleted. In that case, the button shows whatever the list shows. Its confirmation says so.
- **A new dated collection** can then start.
- **Refused while a backup, a deletion of a backup, a restore of the collection or an import of the data runs:** wait for its end, then delete again.

![The deletion of a dated collection](images/user-guide/collection-delete.png)

*The confirmation of the deletion of a dated collection.*

#### Choosing the collection shown

The list **Collection shown**, at the top of the tab, switches between the collections of the game mode. The wall, the statistics and the detail work the same for each of them. The tab shows **Global collection** by default.

| In the list | The tab shows |
|---|---|
| **Global collection** | its wall, and **Restore a backup…** |
| **Dated collection, since** its start date | its wall |
| the same, marked **(paused)** | its wall, and a line about the pause |
| the same, marked **(complete)** | its wall, and a line: it becomes a trophy at the next scan |
| **Trophy:** its start, its end and its duration | its wall, read-only |

- **The line about the pause:** it says that the dated collection resumes at the next scan that reads every save. It also says that what was found during the pause does not count.
- **No list:** while the mode has only its global collection, the list is not shown.
- **A dated collection that cannot be read** is not listed. The tab says so, and that it can only be deleted.
- **Trophies that cannot be read:** the tab says so.
- **Back to the global collection:** the tab shows it again when you switch the game mode. It also does when the collection shown is gone: deleted, made a trophy, or turned off.

#### Turning the dated collections off

The setting **Dated collections**, in ⚙ Settings, is ticked by default. To turn the dated collections off:

1. Untick **Dated collections**, then click **Save**.
2. A warning says what you lose. Click **Turn off** to confirm, or **Cancel** to keep the setting.

While the setting is off:

- the Collection tab shows nothing about the dated collections, only the global collection;
- the dated collection in progress and the trophies are kept as they are;
- the dated collection is paused: nothing is recorded in it;
- the badge counts the new finds of the global collection.

Tick the setting again to resume. The dated collection resumes at the first scan that reads every save of the mode. While a save cannot be read, it stays paused.

What you find during the pause never counts in the dated collection, even after you turn the setting on again:

| Found during the pause | Counts in the dated collection |
|---|---|
| an item still in your saves when it resumes | never |
| an item sold or dropped during the pause | never |
| a rune picked up during the pause | never |
| a find the Chronicle dates in the pause | never, even later |

#### Restoring a backup of the collection

Each [backup of the saves](#backing-up-the-saves-with-git) also keeps the collection of each game mode, its dated collection and its trophies. If a collection is lost or damaged, you can restore it from a backup.

1. Open the **Collection** tab of the game mode.
2. When the list **Collection shown** is there, choose **Global collection**.
3. Click **Restore a backup…** at the top right of the tab. The button is there whether the global collection is started, not started or unreadable.
4. The window lists the backups that hold this collection, newest first. Each line gives the day of the backup, when its collection was started, and how many entries it has found. A second line gives when its dated collection was started, and its number of trophies.
5. Click a backup. A confirmation compares the backup with the current collection. It warns you when the backup has fewer finds.
6. Click **Restore**.
7. When the backup holds another dated collection than the one in progress, the window asks which one you keep. Pick an answer, then click **Restore**. The button stays disabled until you pick one.

The restore brings back the whole game mode:

| The backup holds | What the restore does |
|---|---|
| the global collection | it replaces the current one |
| trophies | each one is added, unless the mode has a trophy with the same start date |
| a trophy with the start date of the dated collection in progress | the dated collection in progress is set aside, then ended, without a question |
| a dated collection, and none is in progress | it is put back |
| a dated collection with the same start date as the one in progress | it replaces the one in progress, without a question |
| a dated collection, and another one is in progress | you choose: keep the one in progress, or take the one of the backup |
| a dated collection with the same start date as a trophy | it is not put back: it is already complete |
| a dated collection that cannot be read | it is not put back, but the rest is restored |

- **No trophy is lost.**
- **A dated collection already won:** a trophy of the backup can have the start date of the dated collection in progress. That dated collection was then already won. The line of the backup says so.

The message of the result gives:

- the day of the backup and the finds restored;
- what became of the dated collections;
- where each replaced file was set aside;
- how many trophies were added.

It stays on screen until you close it with ✕.

- **Nothing is lost:** the collection replaced is set aside in the `set-aside` folder of the data folder. So is a dated collection in progress that the restore replaces or ends. The message gives their paths.
- **An unreadable backup of the collection** is listed as such and cannot be chosen.
- **No backup listed:** no backup has been made since the collection was started, or no backup folder is set. Run a backup first.
- **Refused while a backup, a deletion of a backup, an import of the data or another restore is running:** wait for its end, then restore again.
- **The setting Dated collections off:** the window and the message say nothing of the dated collections. The restore still brings them back. It still asks which one you keep when needed.
- **After the restore:** the next scan adds what your saves hold and the backup did not have. A dated collection put back can be chosen in the list at once.

![The backups of a collection](images/user-guide/collection-restore.png)

*The window of the backups of a collection: one line per backup that holds it, with the start of its dated collection and its number of trophies.*

![The choice between two dated collections](images/user-guide/collection-restore-choice.png)

*The backup holds another dated collection than the one in progress: the window asks which one you keep.*

### Archiving a character

Drag one or more cards (tick them: the box of a card appears when you hover it, **Ctrl+click** ticks a card, Shift+click a range) onto a folder, or use "Move to…". To put a character back into the game, drop it on "Active characters", or open its sheet and press the button on the right of its header, whatever the tab of the sheet: **Back to active characters**, or **Back to active mules** for a mule. Folders are created, renamed and deleted from the left bar; only an empty folder can be deleted. A character exists in one folder only: a move to a folder that already holds a character of that name (case ignored) is refused, and the message names that folder.

![An archive folder](images/user-guide/archive.png)

*An archive folder: the characters it holds are hidden from the game.*

A character `Name` is made of the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… These are the files that move. Loot filters (`.fltr`), shared by all characters, stay in place.

### Backing up the saves, with git

Each backup goes to one folder per game mode, `<backup folder>/YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION` and `YYYYMMDD-EXPANSION-HC` (see [Game modes](#game-modes)): the files of a character go to the folder of its mode, with its shared stash. Backups made on the same day update the same folders, and each file is written entirely or not at all. Hidden folders (`.git`) are ignored, and so are the `.bak` and `.tmp` files (safety copies of the item move): they are neither copied nor committed.

Each backup also copies the collections of each game mode into the dated folder of that mode:

| File of the backup | What it holds |
|---|---|
| `collection.json` | the global collection, once it is started |
| `collection-dated.json` | the dated collection, when the mode has one |
| `collection-trophies.json` | the trophies, when the mode has at least one |

- **One backup of the collections per day:** when a collection has changed, a later backup of the same day replaces its file.
- **A mode without a character:** when a mode has a collection but no save, its dated folder is still created. It then holds only the collection files, and the Restore sub-tab lists it with no character.
- **An unreadable file is not copied:** the last readable copy of that day is kept, and the log says so.
- **To restore a backup of the collection:** see [Restoring a backup of the collection](#restoring-a-backup-of-the-collection).

![The Backups tab](images/user-guide/backups.png)

*The Settings sub-tab of the Backups tab: automatic backup, backup folder, when to back up, and the git options.*

#### How many backups are kept

The setting **Dated backups kept per game mode** of the Settings sub-tab limits the number of dated backups (10 by default). Click **Save** after changing it.

- **Counted per game mode:** each game mode keeps its own most recent dated backups, up to this number. With 10, you can have 10 backups of Reign of the Warlock, 10 of Reign of the Warlock hardcore, 10 of Expansion and 10 of Expansion hardcore.
- **When:** after each backup that ends without error, automatic or started with **Back up now**, the older dated backups of each game mode are deleted.
- **Deleted for good:** these older backups do not go to the Windows Recycle Bin. Before lowering the number, copy elsewhere the backups you want to keep.
- **0 keeps everything:** with 0, or the field left empty, no backup is ever deleted this way.
- **Never the backup just made:** the backup that was just written is always kept.
- **Backups made before the game modes** (folders `YYYYMMDD` without a mode in their name) are counted together, as one more group: the most recent ones are kept, up to the same number.
- **Nothing else is touched:** any other folder or file you put in the backup folder is left alone.
- **A backup that cannot be deleted** is noted in the log, and the backup of the saves still succeeds.

#### Commit and push with git

The saves folder can be a git repository. This needs [Git for Windows](https://git-scm.com/download/win) installed (`git` on the `PATH`, or the executable named by `D2R_GIT`): the installer does not include it, and the tab says so when git is missing. With the git option, which needs automatic backups enabled, its changes are then committed after each backup (**Back up now** included), and pushed if the branch tracks a remote branch.
- **Commit message:** it can be edited. `{date}`, `{time}` and `{trigger}` are replaced in it. The default message follows the interface language (`D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French); a message you wrote yourself is never changed.
- **SSH:** git runs with your account, your configuration and your SSH keys. If your key needs a passphrase that no agent provides, the push fails at once instead of waiting; you can then set an **SSH key** without a passphrase in the tab.

Details: [windows-installer.md](../installation/windows-installer.md#commit--push-of-the-saves-git) and [business-rules.md](business-rules.md).

### Restoring a character from a backup

The **Restore** sub-tab of the **Backups** tab lists the dated backups of the backup folder, newest first, with their number of characters. Click a backup to see its characters, grouped by folder (active characters, then the archive folders).

Above the list and on the row of each backup, three buttons act on the folders of the backups:

| Button | Where | What it does |
|---|---|---|
| **Open the backup folder** | above the list | opens the backup folder in the Windows Explorer |
| 📂 | on the row of a backup | opens the folder of that backup in the Windows Explorer |
| 🗑 | on the row of a backup | deletes that backup, after a confirmation |

- **Open the backup folder is greyed out** when no backup folder is set, or when the folder does not exist on the disk yet (before the first backup, for instance). Hover the button to read why.
- **Deleting a backup:** the confirmation names the day of the backup. Once you click **Delete**, the whole folder of that backup goes to the Windows Recycle Bin, from where you can put it back by hand; its characters can no longer be restored from the list.
- **Refused while a backup is running:** wait for its end, then delete again.
- **Only the backups of the list:** the application opens and deletes only these folders, those of the game mode shown.

![The dated backups of the Restore sub-tab](images/user-guide/restore-copies.png)

*The dated backups of the Restore sub-tab, with the buttons that open and delete them.*

![The characters of a backup](images/user-guide/restore-backup.png)

*The characters of a backup, in the Restore sub-tab.*

Click a character to open its sheet as it was in that backup: every tab and every item can be looked at, but nothing can be moved. **Restore** asks for a confirmation, then puts the character back where the character of that name is now (active, or in its archive folder), or, when there is none, in the folder it had in the backup.

![A character restored from a backup](images/user-guide/restore-character.png)

*A character restored: the message says where it went, and where the character it replaced was set aside.*

- **Nothing is lost:** the current character of that name is not deleted. Its files are moved out of the saves, into `set-aside\YYYYMMDD\<Name>-HHMMSS` in the [data folder](#settings-and-data) of the application (the day and time of the restore); the message gives the full path. The application never empties this folder: to go back, quit the game and move the files back into the saves by hand; once you no longer need them, delete them.
- **Refused:** while the game is running (quit it first, there is no option to force); when several characters have that name (for example one active and one archived).
- **All or nothing:** if a file cannot be written, everything is put back as it was. If even that fails, the message says where the replaced version is kept.

### Scans

The **Scans** tab sets the interval (0 to 1,440 minutes, 0 = off) and continuous scanning while playing (0 to 3,600 seconds). It also shows the scan history, and each row expands to the characters and stashes added, modified, rewritten, removed or unreadable. The ⟳ button rereads the saves on demand.

![The Scans tab](images/user-guide/scans.png)

*The Scans tab: the scan settings and the scan history.*

## Settings and data

The interface reads the settings once, when the page loads, then follows their changes by itself: a setting changed in another browser tab shows a few seconds later. Settings made in the interface are saved in `settings.json` and take precedence over environment variables and `--name=value` arguments, which only provide the default values.

The data folder is the folder of `settings.json`: the one chosen during the [installation](#data-folder-of-the-installation), `%USERPROFILE%\.d2r-save-manager\` by default. To find it, choose the logs folder in the menu of the notification-area icon: it is its `logs` sub-folder. It holds:

| File | Content |
|---|---|
| `settings.json` | the settings |
| `history/scans.json`, `history/backups.json` | scan history and backup history |
| `logs/d2r-save-manager.log` | log, rolled by size (10 MiB, 5 older files kept), see [Logs](#logs) |
| `d2r-save-manager.lock` | lock of the running instance |
| `known_hosts` | fingerprints of the git servers, with an SSH key |
| `move-buffer-<mode>.json` | the move buffer of a game mode (references to the items, never their content), one file per mode |
| `collection/<mode>.json` | the global collection of a game mode: when it was started and each entry found, with its date and origin; one file per mode, none while the collection of the mode is not started |
| `collection/<mode>-dated.json` | the dated collection of a game mode: its start, its finds, and what the saves held at its start; none when the mode has no dated collection |
| `collection/<mode>-trophies.json` | the trophies of a game mode; none before the first trophy |
| `favourites/<mode>/<list name>.json` | one file per favourite list (the game identifier of each item and how to show it, never its content), in one sub-folder per game mode: `rotw`, `rotw-hardcore`, `expansion`, `expansion-hardcore`. A list found directly in `favourites/`, where earlier versions wrote those of Reign of the Warlock softcore, is moved to `rotw` the next time these lists are used; when its name is already taken there, it becomes "<name> (2)" |
| `set-aside/YYYYMMDD/<Name>-HHMMSS/` | the files of each character replaced by a restore from a backup |
| `set-aside/YYYYMMDD/collection-<MODE>-HHMMSS.json` | each collection replaced by a restore from a backup. A second one in the same second ends with `-2`, then `-3` |
| `set-aside/YYYYMMDD/dated-collection-<MODE>-HHMMSS.json` | each dated collection you deleted, or that a restore or an import replaced or ended. A second one in the same second ends with `-2`, then `-3` |

There is no database. Each of these files can be deleted with no risk to the saves. Without a history file, that history starts again from scratch. Deleting `set-aside/` loses the replaced versions of your characters and of your collections. The saves already read are kept in memory only, and read again at each start (a fraction of a second).

The saves folder is chosen in this order:
1. `D2R_SAVES_DIR`;
2. the setting in ⚙ Settings;
3. automatic detection.

| Variable | Role | Default |
|---|---|---|
| `D2R_SAVES_DIR` | saves folder | detected |
| `D2R_LANGUAGE` / `D2R_ITEM_LANGUAGE` | interface / item language (`en` or `fr`) | `en` / `en` |
| `D2R_SCAN_INTERVAL` | scan interval, in minutes (`0` = off) | `10` |
| `D2R_LIVE_SCAN_SECONDS` | continuous scanning while playing, in seconds (`0` = off) | `2` |
| `D2R_MULE_REGEX` | mule pattern (case-insensitive; empty = no mules) | `^(Mule\|Toto)` |
| `D2R_BACKUP_ENABLED`, `D2R_BACKUP_DIR` | automatic backup, backup folder | `false`, empty |
| `D2R_BACKUP_ON_STARTUP` | backup at startup | `true` |
| `D2R_BACKUP_GAME_INTERVAL` | backup while playing, every N minutes (`0` = none) | `30` |
| `D2R_BACKUP_DAILY_TIME` | time of the daily backup (`HH:mm`, empty = none) | `22:00` |
| `D2R_BACKUP_GIT`, `D2R_BACKUP_GIT_MESSAGE`, `D2R_GIT` | commit / push after the backup, message template, git executable | `false`, see [configuration.md](../technical/configuration.md), `git` |
| `D2R_SETTINGS_FILE` | settings file, whose folder is the data folder; the installer sets it, for your Windows account, to the data folder chosen | `%USERPROFILE%\.d2r-save-manager\settings.json` |
| `D2R_LOG_MAX_SIZE_MB` | size of the log file before it rolls, in MiB | `10` |
| `D2R_LOG_MAX_FILES` | number of older log files kept | `5` |
| `D2R_TRAY` | notification-area icon | `true` |
| `D2R_PORT` / `D2R_ADDRESS` | port and listening address | `8080` / `127.0.0.1` |
| `D2R_WEB_DIR` | folder of the compiled front end served by the backend | none (API only) |

Full list and details: [configuration.md](../technical/configuration.md). Storage: [storage.md](../technical/storage.md).

### Exporting and importing the data

The **Data** tab of the ⚙ Settings window saves your data in one zip file, and reads such a file back. Use it to keep an archive, or to move to another computer.

| In the zip | Not in the zip |
|---|---|
| the settings | the move buffer |
| the collection, the dated collection and the trophies of each game mode | the versions set aside by the restores and the deletions |
| the favourite lists | the logs |
| the scan history and the backup history | your saves: they are covered by the backups |

**To export:** click **Export the data…**. The browser downloads `d2r-save-manager-data-<date>-<time>.zip`.

**To import:**

1. Click **Import data…** and choose a zip made by the export.
2. A window lists what the file holds and what it replaces: the settings, each collection, each dated collection, each favourite list and each history. It opens at its top. When the list is long, it scrolls, and the buttons stay at the bottom.
   - For a collection, it gives the finds of the file and those of the current collection. It warns you when the file has fewer.
   - For a dated collection, it gives its start and what will become of it.
   - For the trophies of each game mode, it gives how many the file holds and how many are new. A trophy is new when you have none with the same start date.
3. When a dated collection of the file is in conflict with the one in progress, the window asks which ones you keep: those in progress, or those of the file. One answer covers the whole file. **Import** stays disabled until you pick one.
4. Click **Import**. Nothing is written before this click.

The dated collections and the trophies of the file follow the rules of a [restore](#restoring-a-backup-of-the-collection), for each game mode:

- the trophies of the file are added to yours: none is lost;
- a trophy of the file with the start date of the dated collection in progress ends it, even when the file holds no dated collection of that mode;
- a dated collection of the file with the same start date as the one in progress replaces it, without a question.

The message of the result gives what was written. For each game mode, it then gives what became of its dated collections and how many trophies were added. It stays on screen until you close it with ✕.

- **No copy of what is replaced:** the files of the zip replace yours for good. Export your current data first if you may want them back. One exception: a dated collection in progress that the import replaces or ends is set aside in the `set-aside` folder of the data folder.
- **What the zip does not hold is kept:** a list or a collection that is not in the file stays as it is.
- **The setting Dated collections off:** the window and the message say nothing of the dated collections, nor of the trophies. The window still asks which ones you keep when needed.
- **No restart:** the application reads the imported data at once, then scans the saves.
- **Settings of another computer:** its folders are imported as they are. Check the saves folder and the backup folder after the import.
- **A file that is not such an export, or a damaged one, is refused whole.** Nothing is written.
- **Refused while a backup is running:** wait for its end, then import again.

![The Data tab of the Settings window](images/user-guide/data-tab.png)

*The Data tab of the ⚙ Settings window: what the export holds, and the two buttons.*

![The window of an import](images/user-guide/data-import.png)

*The window of an import: what the file holds and what it replaces, before anything is written. The file holds another dated collection than the one in progress, so the window asks which ones you keep. It also says how many trophies of the file are new.*

### Logs

The application writes what it does to a log file: the scans, the backups, each git command and its result, each item moved or refused, and its own errors. It helps to understand what happened after a problem.

![The Log tab of the Settings window](images/user-guide/log.png)

*The Log tab of the Settings window: the last events, filtered by level and by category.*

- **Reading it.** Open ⚙ Settings, then the **Log** tab. It shows the last 200 events, the most recent on top: time, level, category (scan, backup, git, move…) and message. Errors are red and warnings yellow. "Details" unfolds the rest of a long message, such as the error text of git.
- **Filtering.** Choose a minimum level or a category above the table; "Refresh" reads the log again. The level filter shows the level chosen and the more serious ones, in the order Error > Warning > Information > Debug: "Warning and more serious" shows the warnings and the errors.
- **Level written.** Under the filters, "Level written at present" recalls the log level of the Settings tab. A filter entry marked "(not written at present)" is below it: nothing new is written at that level, so it only shows older lines, if any.
- **Opening the files.** "Open the logs folder" opens the folder in the Explorer. The same entry is in the menu of the notification-area icon.
- **Choosing what is written.** "Log level" in the **Settings** tab: Error, Warning, Information (the default) or Debug. Debug also writes each request of the interface: keep it for a diagnosis. The change applies as soon as you save.
- **Privacy.** The log stays on your machine. Your Windows user folder is written `%USERPROFILE%`, and the user name, password or token of a git address is never written. The names of your characters are written: check a log before sharing it.

## Troubleshooting

- **A move or an archiving is refused: "the game is running".** Quit Diablo II: Resurrected first. The game keeps the saves open and would overwrite a change. Archiving can be forced; an item move cannot.
- **"The item cannot be moved out of its character."** Runes, gems, potions, scrolls, quest items and ears move only inside their own save (its grids, or the tabs of its shared stash). To give one to another character, do it in the game, through its shared stash.
- **A character or a shared stash is missing.** It belongs to another game mode: choose its kind of game and Softcore or Hardcore in the header, then **Switch** (see [Game modes](#game-modes)). A shared stash file lying in an archive folder is never shown: the game only keeps its shared stashes in the saves folder.
- **"The settings were changed elsewhere since this page read them…"** The settings were changed in another browser tab, or by another program, after this page read them. The page has read them again and filled the form with them: check the values, then save again. Nothing was lost on the other side.
- **"The two saves are of different game modes."** Items never move between game modes, as in the game.
- **"… is a dead hardcore character."** No item leaves nor enters the save of a hardcore character that died.
- **An old backup has disappeared.** Each game mode keeps only its most recent dated backups, 10 by default: the older ones are deleted for good after each backup. Raise **Dated backups kept per game mode** in the **Backups** tab, or set it to 0 to keep them all (see [How many backups are kept](#how-many-backups-are-kept)). A backup you deleted yourself with 🗑 is in the Windows Recycle Bin.
- **"A backup is running: wait for its end before deleting a backup."** A backup cannot be deleted while the saves are being backed up: try again a few seconds later.
- **"A backup deletion is running: wait for its end before deleting a backup."** Only one backup is deleted at a time. Try again once the first deletion is done.
- **A character carries an orange "⧉ 2 copies" badge.** A character of the same name is in another folder (the tooltip names it): it was copied outside the application, and its items are probably duplicated. Keep one copy: move the other out of the saves folder by hand, or delete it once you are sure it is not needed.
- **An item carries an orange ⧉.** Another item has the same game identifier: one of them is a duplicate (an item copied outside the game, or a save copied twice). Both stay usable and movable.
- **A character is listed as a mule, or a mule is not.** Change the mule pattern in ⚙ Settings: it is a regular expression matched against the name, case ignored (`^(Mule|Toto)` by default); an empty pattern turns the separation off.
- **★ and + are greyed on a row.** Runes, gems, potions and the other compact items have no identifier of their own in the game, so they cannot be favourites.
- **A favourite is greyed "Not found".** The item is no longer in the saves: traded, destroyed, or a miscellaneous item hidden by ⚙ Settings. "Last seen" tells where it was at the last scan that found it. If it was moved outside the application, ⟳ rereads the saves and finds it again. Otherwise ✕ removes it from the list.
- **A list does not show.** Its file in the folder of its game mode, `favourites/<mode>/` (data folder), could not be read: it is left as it is and noted in the log, and its name stays taken. Fix or remove the file by hand. A file left directly in `favourites/` could not be read or moved to `rotw`: it is noted in the log once per start of the application, and moved as soon as it can be.
- **A search finds nothing.** The search is made in the item language (⚙ Settings): search `"all resistances"` in English, `"toutes les résistances"` in French. **Reset filters** clears the facets left on.
- **A save just written by the game does not show up.** While the game runs, the continuous scan picks it up within seconds; otherwise, ⟳ rereads the saves at once (see the **Scans** tab).
- **A card says "⚠ partial read".** The save could not be read entirely: an item that cannot be read hides the rest of its list (for a character, also the lists after it: corpse, mercenary, golem; for a shared stash, only that tab). The items read are still shown, and the error is on the sheet and in the scan history.
- **Windows warns at the first launch.** The executables and the installer are not signed: Windows SmartScreen shows a warning, "More info" then "Run anyway" goes on.
- **A second launch opens a browser tab.** Only one instance runs per data folder: a second launch opens the interface of the running one.
- **"The dated collection cannot be read. It can only be deleted."** The file `collection/<mode>-dated.json` of the data folder is damaged. The application never overwrites it. It records nothing in it. Delete the dated collection from the Collection tab: its file is set aside first. Then start a new one.
- **"The trophies cannot be read."** The file `collection/<mode>-trophies.json` of the data folder is damaged. No trophy is added to it. A dated collection complete meanwhile stays as it is. Nothing is lost: it becomes a trophy at the first scan after the file can be read again.
- **A dated collection cannot start.** The tab gives the reason. The most common ones: a save of the mode cannot be read (the message names it), no save of the mode is found, or a dated collection is already in progress. The table of [Dated collections](#dated-collections) lists every case.
- **The dated collections have disappeared from the Collection tab.** The setting **Dated collections** is off in ⚙ Settings. Your dated collection and your trophies are kept. Tick the setting again to see them.
- **Another problem, or a question.** ⓘ in the header, then **Report a problem or ask a question**: it opens the issues of the GitHub repository, where you can describe it.

## Known limitations

- `.d2s` saves of versions 97 to 105 (from D2R 1.0 to Reign of the Warlock) and `.d2i` shared stashes.
- Classic characters (the game without its expansions) are not supported, by choice: the game gives them no shared stash, so no way to pass items between characters, which is what the application is for. Their saves are ignored: never listed, never backed up by the application.
- A save that cannot be read and a shared stash file lying in an archive folder are not backed up either.
- Backups made before the game modes (folders `YYYYMMDD` without a mode in their name) are no longer offered for a restore. Only the most recent ones are kept, like the other backups (see [How many backups are kept](#how-many-backups-are-kept)).
- The statistics of a character and of its mercenary leave out passive skills and auras.
- A rune made in the Horadric Cube is told from a rune picked up by comparing two scans: in case of doubt, a rune is found late rather than wrongly.
- A dated collection knows an item by its game identifier. So a runeword made in a base you held at its start does not count, unless the Chronicle dates its first find after the start.
- A trophy cannot be deleted.
- Windows only. The application runs while your session is open; when the session closes, Windows stops it without notice, and a backup in progress may stay partial (each file stays whole).
- The executables and the installer are not signed: Windows SmartScreen shows a warning at the first launch.
