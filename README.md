# D2R Save Manager — v1.2

Local save manager for **Diablo II: Resurrected**, on Windows.

It reads your characters and your shared stashes, and lets you:
- find any item in a few keystrokes, described as in the game, with its real image;
- see each character's sheet: its layout as in the game, its statistics and those of its mercenary;
- move items between your characters and shared stashes;
- put away the characters you no longer play, with no risk to your saves;
- back up your saves automatically, with an optional push to a git repository;
- export your whole inventory as CSV, JSON or Excel.

The application runs entirely on your machine, in your browser, and only listens on `127.0.0.1`. **It never modifies the content of a save**, with one exception you trigger yourself, the **item move**: it only changes where an item lies, after a safety copy, never while the game is running.

The full user guide (features, getting started, usage, settings, limitations) is in [doc/functional/user-guide.md](doc/functional/user-guide.md).

## Installation

Download `D2RSaveManager-setup-<version>.exe` from the [GitHub releases](https://github.com/Eikoo33/D2RSaveManager/releases) and run it: it installs the application for the current user, without administrator rights, starts it at logon with a notification-area icon; you choose its folder. The git backup of the saves needs [Git for Windows](https://git-scm.com/download/win), not included. Then open http://127.0.0.1:8080/ (or the Start menu shortcut).

From source: `start.cmd` (or `./start.sh` from WSL) builds and starts the server; see the [user guide](doc/functional/user-guide.md#from-source). Details of the delivery: [windows-installer.md](doc/installation/windows-installer.md).

## Getting started

The saves folder is found automatically; the languages (interface and items), the mule pattern and the backups are set in ⚙ Settings and in the **Backups** tab. See [Getting started](doc/functional/user-guide.md#getting-started) and [Settings and data](doc/functional/user-guide.md#settings-and-data).

## Known limitations

Windows only; `.d2s` saves of versions 97 to 105 and `.d2i` shared stashes; the bonuses of socketed gems and runes are not added to the parent item; the statistics leave out passive skills and auras. Full list: [user guide](doc/functional/user-guide.md#known-limitations).

## Development

A Rust backend (Cargo workspace `backend/`, hexagonal architecture, axum) and a Vue 3 / TypeScript front end (`frontend/`), developed with strict TDD: 100% of lines and branches, no surviving mutant, permissive licences only. The Rust backend replaced the Java one with version 1.0 (still on the `legacy` branch).

Start with [llm.md](llm.md), the index of the documentation: [overview](doc/technical/overview.md), [architecture](doc/technical/architecture.md), [REST API](doc/technical/api.md), [development](doc/development/development.md), [testing](doc/development/testing.md). Never run the development application on your real saves: use a copy of them.

## Version history

The last three versions. The full history is in [version-history.md](doc/versions/version-history.md).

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

### 1.1

**New features**

- **Inventory export.** In the Items tab, the new **Full export** button downloads your whole inventory, whatever the search and the filters, as CSV (a zip with one file per sheet), JSON or Excel (`.xlsx`).
  - The items are sorted into sheets: uniques, sets, runewords, rares, tempered, crafted, magic, normal, charms, then runes, gems and materials.
  - Each row gives the name, quality, base type, category, owner, folder, location, levels, defense, sockets and properties of an item, with its socketed gems and jewels.
  - Potions, scrolls, tomes, arrows, bolts, the Horadric Cube and the Key are left out.

### 1.0.1

**Bug fixes**

- **Blank page after an update.** A browser that had kept the page of the previous version showed a blank page until a forced refresh (Ctrl+F5). The page is now checked at each opening, so the new version shows up at once.

## Sources and licences

D2R Save Manager is distributed under the [Apache-2.0](LICENSE) licence (full text in `LICENSE`, at the root and in the installation folder). Third-party components keep their own licence, listed below.

The game tables (`backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`) come from:

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT): Excel tables and RotW strings (mercenary names included);
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older versions;
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference for the D2R Excel tables;
- `hireling.txt` (the mercenaries) and `automagic.txt` (the automagic affixes, for the required level), in `backend/crates/d2r-core/donnees/excel/`: extracted whole from the game's own archives (D2R 3.4.95032) with [CascLib](https://github.com/ladislav-zezula/CascLib) (MIT).
- `gems.txt` (the bonuses of runes and gems in sockets) and `properties.txt` (property codes → stats), in `backend/crates/d2r-core/donnees/excel/`: converted from [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, "Diablo 2 Resurrected JSON Data"), `json/gems.json` and `json/properties.json` at commit `85b25c06` (2026-11-14), only the columns the application reads (`LICENSE-d2data.txt`);
- `experience.txt` (the experience of each level of a character), in `backend/crates/d2r-core/donnees/excel/`: converted from the same project and commit, `json/experience.json`, every column kept (`LICENSE-d2data.txt`).

Rune icons come from [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/) (converted to PNG with a transparent background), gem and material icons from [diablo2.io](https://diablo2.io/misc/) (see `frontend/src/assets/items/README.md`). Images of weapons, armour and misc items come from [diablo2.io](https://diablo2.io/base/) (see `frontend/src/assets/bases/README.md`), as do those of charms, rings, amulets and jewels and the own images of uniques and set items (see `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` and `frontend/src/assets/uniques/README.md`). The class portraits are the game's own, taken from [Maxroll](https://maxroll.gg/d2) (`frontend/src/assets/classes/`). The skill icons (variant of a mercenary) are the game's own, taken from [diablo2.io](https://diablo2.io/skills/) (`frontend/src/assets/skills/`).

Licences are included with the game tables (`LICENSE-*.txt` in each `donnees/` folder). The licences of the Rust crates embedded in the executable are all permissive (MIT, Apache-2.0, Unicode-3.0, Zlib, BSD-3-Clause, checked by `cargo deny`); the installer ships their notice, generated by `cargo about`. Diablo II: Resurrected is a trademark of Blizzard Entertainment. This project is not affiliated with it.
