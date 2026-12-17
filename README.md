# D2R Save Manager — v1.4

Local save manager for **Diablo II: Resurrected**, on Windows.

It reads your characters and your shared stashes, and lets you:
- find any item in a few keystrokes, described as in the game, with its real image;
- see each character's sheet: its layout as in the game, its statistics and those of its mercenary, its skill trees and its quests;
- move items between your characters and shared stashes, and keep your favourite items in named lists;
- put away the characters you no longer play, with no risk to your saves;
- back up your saves automatically, with an optional push to a git repository;
- restore a character from a dated backup, the current one being set aside, never deleted;
- export your whole inventory as CSV, JSON or Excel.

The application runs entirely on your machine, in your browser, and only listens on `127.0.0.1`. **It never modifies the content of a save**, with one exception you trigger yourself, the **item move**: it only changes where an item lies, after a safety copy, never while the game is running.

The full user guide (features, getting started, usage, settings, limitations) is in [doc/functional/user-guide.md](doc/functional/user-guide.md).

## Screenshots

Screenshots of the [user guide](doc/functional/user-guide.md), taken on the reference saves; click one to see it full size.

<table>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/characters.png"><img src="doc/functional/images/user-guide/characters.png" alt="The Characters tab"></a><br><sub>The Characters tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/character-sheet.png"><img src="doc/functional/images/user-guide/character-sheet.png" alt="The sheet of a character"></a><br><sub>The sheet of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/stat-sources.png"><img src="doc/functional/images/user-guide/stat-sources.png" alt="The detail of a statistic"></a><br><sub>The detail of a statistic</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/character-layout.png"><img src="doc/functional/images/user-guide/character-layout.png" alt="The layout of a character"></a><br><sub>The layout of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/skills-summary.png"><img src="doc/functional/images/user-guide/skills-summary.png" alt="The skills of a character"></a><br><sub>The skills of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/skills.png"><img src="doc/functional/images/user-guide/skills.png" alt="The detail of a skill"></a><br><sub>The detail of a skill</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/quests.png"><img src="doc/functional/images/user-guide/quests.png" alt="The quests of a character"></a><br><sub>The quests of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/mule-space.png"><img src="doc/functional/images/user-guide/mule-space.png" alt="The sheet of a mule"></a><br><sub>The sheet of a mule</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/stash-sheet.png"><img src="doc/functional/images/user-guide/stash-sheet.png" alt="The sheet of a shared stash"></a><br><sub>The sheet of a shared stash</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/items.png"><img src="doc/functional/images/user-guide/items.png" alt="The Items tab"></a><br><sub>The Items tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/item-search.png"><img src="doc/functional/images/user-guide/item-search.png" alt="A search"></a><br><sub>A search</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/export.png"><img src="doc/functional/images/user-guide/export.png" alt="The Full export menu"></a><br><sub>The Full export menu</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/move-to.png"><img src="doc/functional/images/user-guide/move-to.png" alt="The Move to window"></a><br><sub>The Move to window</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/transfer.png"><img src="doc/functional/images/user-guide/transfer.png" alt="The Transfer tab"></a><br><sub>The Transfer tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/favourites.png"><img src="doc/functional/images/user-guide/favourites.png" alt="The favourite lists"></a><br><sub>The favourite lists</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/archive.png"><img src="doc/functional/images/user-guide/archive.png" alt="An archive folder"></a><br><sub>An archive folder</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/backups.png"><img src="doc/functional/images/user-guide/backups.png" alt="The Backups tab"></a><br><sub>The Backups tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/scans.png"><img src="doc/functional/images/user-guide/scans.png" alt="The Scans tab"></a><br><sub>The Scans tab</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/settings.png"><img src="doc/functional/images/user-guide/settings.png" alt="The Settings window"></a><br><sub>The Settings window</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/restore-backup.png"><img src="doc/functional/images/user-guide/restore-backup.png" alt="The characters of a backup"></a><br><sub>The characters of a backup</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/restore-character.png"><img src="doc/functional/images/user-guide/restore-character.png" alt="A character restored from a backup"></a><br><sub>A character restored from a backup</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/new-version.png"><img src="doc/functional/images/user-guide/new-version.png" alt="The new version banner"></a><br><sub>The new version banner</sub></td>
  </tr>
</table>

## Installation

Download `D2RSaveManager-setup-<version>.exe` from the [GitHub releases](https://github.com/Eikoo33/D2RSaveManager/releases) and run it: it installs the application for the current user, without administrator rights, starts it at logon with a notification-area icon; you choose its folder. The git backup of the saves needs [Git for Windows](https://git-scm.com/download/win), not included. Then open http://127.0.0.1:8080/ (or the Start menu shortcut).

From source: `start.cmd` (or `./start.sh` from WSL) builds and starts the server; see the [user guide](doc/functional/user-guide.md#from-source). Details of the delivery: [windows-installer.md](doc/installation/windows-installer.md).

## Getting started

The saves folder is found automatically; the languages (interface and items), the mule pattern and the backups are set in ⚙ Settings and in the **Backups** tab. See [Getting started](doc/functional/user-guide.md#getting-started) and [Settings and data](doc/functional/user-guide.md#settings-and-data).

## Known limitations

Windows only; `.d2s` saves of versions 97 to 105 and `.d2i` shared stashes; the statistics leave out passive skills and auras. Full list: [user guide](doc/functional/user-guide.md#known-limitations).

## Development

A Rust backend (Cargo workspace `backend/`, hexagonal architecture, axum) and a Vue 3 / TypeScript front end (`frontend/`), developed with strict TDD: 100% of lines and branches, no surviving mutant, permissive licences only. The Rust backend replaced the Java one with version 1.0 (still on the `legacy` branch).

Start with [llm.md](llm.md), the index of the documentation: [overview](doc/technical/overview.md), [architecture](doc/technical/architecture.md), [REST API](doc/technical/api.md), [development](doc/development/development.md), [testing](doc/development/testing.md). Never run the development application on your real saves: use a copy of them.

## Version history

The last three versions. The full history is in [version-history.md](doc/versions/version-history.md).

### 1.4

**New features**

- **Skills tab on the character sheet.** The three skill trees of the class, as in the game, with the arrows of the prerequisites and the level of each skill for the weapon set shown.
  - A level raised by items is blue; hover it, or click the skill, to see where each point comes from: points invested, +all skills, +class skills, +skill tab, +fire / cold / lightning… skills, the skill named on an item, set bonuses by the number of pieces worn.
  - A skill without points gets a level only when an item names it; its level is then drawn in a dotted square, and the arrows towards it stay grey.
  - Skills from outside the class (Teleport on Enigma…) and the **auras** your items give when equipped (Fanaticism on Mania…) are listed in a frame below the trees.
  - The detail of a skill shows its damage type (fire, cold, lightning, poison, magic), its required level, its prerequisites and its level on each weapon set.
  - A summary on the right lists every skill bonus of your items. Charms are in dark blue, the Hellfire Torch in orange, Annihilus in yellow and the whole set bonuses in the gold of the game.
- **Quests and Waypoints tab** on the sheet of a character (not of a mule): the state of every quest in Normal, Nightmare and Hell, the rewards you have not collected yet (Charsi's imbue, Larzuk's socket, Anya's personalisation, the resistance scroll), and the waypoints of each act.
- **Potions, tomes, scrolls, keys, arrows, ears and quest items are hidden from the item lists**, the search and the counters by default; they are still drawn in the layouts and can be moved there. A setting shows them again. Potions are never exported.
- **New version banner.** When a newer version is published on GitHub, a turquoise banner under the header says so, with a link to download it; ✕ ignores that version.

**Bug fixes**

- An equipped item whose requirements the character does not meet (level, strength, dexterity, class) no longer counts in its statistics, as in the game, and is drawn on a red background.

### 1.3

**New features**

- **Mercenary on the character sheet.** Its card shows its name, kind, act and hire difficulty, the icon and level of its skill (hover it to see how its items raise it), a **Dead** badge when it must be resurrected, and its level with an experience bar. Its equipment and its statistics follow, with its **defense** and its **damage**: the total in the colour of its strongest element, and on hover each damage type with its minimum and maximum, and where its physical damage comes from.
- **Character sheet in tabs.**
  - **Overview** (the sheet opens on it): every item at once. The equipment of the character and of its mercenary, the inventory, the cube and the personal stash.
  - **Character**: its level and experience, its equipment and its statistics.
  - **Mercenary**: its card, equipment and statistics. The tab is hidden when the character has no mercenary.
  - **Items**: the item list, with the "Archive to…" bar and the filter.
  - The card of the selected item stays on the right whatever the tab.
- **Socketed gems, runes and jewels count in the item's properties**, as in the game: a Harlequin Crest at 50 % magic find with a Perfect Topaz now shows 74 %, and a runeword shows the bonuses of its runes. The search and the export see them too.
- **Checkboxes only when you need them.** The checkboxes of the character cards and of the item lists appear when you hover a card or a row, and all stay visible once something is ticked. **Ctrl+click** ticks a card or an item without opening it; Shift+click on a card ticks a range.
- **Folder icon** before the name of the archive folder in the badges, to see at a glance that a character is archived.
- **User guide.** The "?" button of the header downloads the user guide as a PDF, with screenshots of every screen.
- **About window.** The ⓘ button of the header shows the version of the application, its licence, and links to the GitHub repository, to the releases, and to **report a problem or ask a question**.
- **Installer.**
  - The installer lets you choose the installation folder, updates included.
  - When a version is already installed, it tells you which one and where before doing anything: **OK** uninstalls it, then installs the new version (the old folder is deleted if you chose another one), **Cancel** stops the installation. Your data and preferences are kept.
  - Git is no longer included: to commit and push your saves after a backup, install Git for Windows.

**Bug fixes**

- The layout grids of a sheet wrap onto another line instead of shrinking their cells in a narrow window.

### 1.2

**New features**

- **Move items between your characters and shared stashes.** An item is moved, never copied, and the game files are written safely: all or nothing, after a safety copy, and never while Diablo II: Resurrected is running.
  - **"Move to…"**: select items, choose a place (equipment, inventory, personal stash, cube or a tab of a shared stash of any character, mule or stash), see the destination with your items in place, drag them to another cell or rearrange what is already there, then move.
  - **Transfer tab**: two characters or stashes side by side; drag and drop items from one layout to the other.
  - **Move buffer**: put items aside from several places, then move them together; a "buffered" filter finds them in the search.
  - The game's rules are checked: equipment slot, type and hands (mercenary included), one Annihilus, torch or other unique charm per inventory, the cube only for a character who has one. A warning tells you when the level, strength or dexterity of the wearer is too low.
- **Character statistics.** The sheet of a character and of its mercenary shows their statistics, without and with their items: attributes, life, mana, stamina, resistances in Normal, Nightmare and Hell (Anya's scrolls counted), speeds, magic find and more. Hover a value to see where it comes from: each item, set bonuses, quests.
- **Item requirements.** The card of an item shows its required strength, dexterity and class, and its required level now counts magic and rare affixes. An unmet requirement is shown in red on the character sheet.
- **Horadric Cube** shown in the layout of a character who owns it.
- **Potions in the layouts.** The potions of the inventory, personal stash and cube are drawn with their image; select one to see its card, and move it like any item (not to a shared stash nor into the buffer). They stay out of the lists and counts.

**Bug fixes**

- Every screen can now be scrolled in a small window, and the item list of a sheet no longer shrinks to nothing.
- The shared stash sheet is laid out like the character sheet.
- The interface holds on a narrow window.

## Sources and licences

D2R Save Manager is distributed under the [Apache-2.0](LICENSE) licence (full text in `LICENSE`, at the root and in the installation folder). Third-party components keep their own licence, listed below.

The game tables (`backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`) come from:

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): Excel tables, copied whole except `lowqualityitems.txt` (its `Name` column only), and RotW strings (mercenary names, quest titles and area names included; each string keeps only its `id`, `Key`, `enUS` and `frFR`);
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older versions;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference for the D2R Excel tables;
- `hireling.txt` (the mercenaries) and `automagic.txt` (the automagic affixes, for the required level), in `backend/crates/d2r-core/donnees/excel/`: extracted whole from the game's own archives (D2R 3.4.95032) with [CascLib](https://github.com/ladislav-zezula/CascLib) (MIT).
- `gems.txt` (the bonuses of runes and gems in sockets) and `properties.txt` (property codes → stats), in `backend/crates/d2r-core/donnees/excel/`: converted from [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, "Diablo 2 Resurrected JSON Data"), `json/gems.json` and `json/properties.json` at commit `85b25c06` (2026-11-14), keeping a subset of the columns (`name`, `code` and the 36 mod columns for `gems.txt`, 29 columns for `properties.txt`; `LICENSE-d2data.txt`);
- `experience.txt` (the experience of each level of a character), in `backend/crates/d2r-core/donnees/excel/`: converted from the same project and commit, `json/experience.json`, every column kept (`LICENSE-d2data.txt`).

Rune icons come from [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converted to PNG with a transparent background), gem and material icons from [diablo2.io](https://diablo2.io/misc/) (see `frontend/src/assets/items/README.md`). Images of weapons, armour and misc items come from [diablo2.io](https://diablo2.io/base/) (see `frontend/src/assets/bases/README.md`), as do those of charms, rings, amulets and jewels and the own images of uniques and set items (see `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` and `frontend/src/assets/uniques/README.md`). The class portraits are the game's own, taken from [Maxroll](https://maxroll.gg/d2) (`frontend/src/assets/classes/`). The skill icons (variant of a mercenary) are the game's own, taken from [diablo2.io](https://diablo2.io/skills/) (`frontend/src/assets/skills/`).

Licences are included with the game tables (`LICENSE-*.txt` in each `donnees/` folder). The licences of the Rust crates embedded in the executable are all permissive (MIT, Apache-2.0, Unicode-3.0, Zlib, BSD-3-Clause, checked by `cargo deny`); the installer ships their notice, generated by `cargo about`. Diablo II: Resurrected is a trademark of Blizzard Entertainment. This project is not affiliated with it.
