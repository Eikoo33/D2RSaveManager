# D2R Save Manager — v1.9

Local save manager for **Diablo II: Resurrected**, on Windows.

It reads your characters and your shared stashes, and lets you:
- find any item in a few keystrokes, described as in the game, with its real image;
- see each character's sheet: its layout as in the game, its statistics and those of its mercenary, its skill trees and its quests;
- see what the passive skills, the auras and the active skills you choose add to these statistics, with the defense, the attack rating and the damage;
- follow your collection of uniques, set items, runes and runewords (the "Holy Grail"): what is found, what is missing, and where each found item is;
- start a dated collection. It counts only what you find after its start. Once complete, it becomes a trophy;
- move items between your characters and shared stashes, and keep your favourite items in named lists;
- put away the characters you no longer play, with no risk to your saves;
- back up your saves automatically, keeping the most recent backups of each game mode, with an optional push to a git repository;
- restore a character from a dated backup, the current one being set aside, never deleted;
- export your whole inventory as CSV, JSON or Excel.

The application runs entirely on your machine, in your browser, and only listens on `127.0.0.1`.

**It never modifies the content of a save**, with one exception you trigger yourself, the **item move**:
- it only changes where an item lies;
- it makes a safety copy first;
- it never runs while the game is running.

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
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/skill-level-bubble.png"><img src="doc/functional/images/user-guide/skill-level-bubble.png" alt="The bubble of a skill level"></a><br><sub>The bubble of a skill level</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/skills.png"><img src="doc/functional/images/user-guide/skills.png" alt="The detail of a skill"></a><br><sub>The detail of a skill</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/quests.png"><img src="doc/functional/images/user-guide/quests.png" alt="The quests of a character"></a><br><sub>The quests of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/sheet-items.png"><img src="doc/functional/images/user-guide/sheet-items.png" alt="The Items tab of a character sheet"></a><br><sub>The Items tab of a character sheet</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/mule-space.png"><img src="doc/functional/images/user-guide/mule-space.png" alt="The sheet of a mule"></a><br><sub>The sheet of a mule</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/stash-sheet.png"><img src="doc/functional/images/user-guide/stash-sheet.png" alt="The sheet of a shared stash"></a><br><sub>The sheet of a shared stash</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/stash-runes.png"><img src="doc/functional/images/user-guide/stash-runes.png" alt="The Runes tab of a shared stash"></a><br><sub>The Runes tab of a shared stash</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/items.png"><img src="doc/functional/images/user-guide/items.png" alt="The Items tab"></a><br><sub>The Items tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/item-search.png"><img src="doc/functional/images/user-guide/item-search.png" alt="A search"></a><br><sub>A search</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/export.png"><img src="doc/functional/images/user-guide/export.png" alt="The Full export menu"></a><br><sub>The Full export menu</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/move-to.png"><img src="doc/functional/images/user-guide/move-to.png" alt="The Move to window"></a><br><sub>The Move to window</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/transfer.png"><img src="doc/functional/images/user-guide/transfer.png" alt="The Transfer tab"></a><br><sub>The Transfer tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/transfer-undo.png"><img src="doc/functional/images/user-guide/transfer-undo.png" alt="The Undo button after a move"></a><br><sub>The Undo button after a move</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/favourites.png"><img src="doc/functional/images/user-guide/favourites.png" alt="The Favourites sub-tab"></a><br><sub>The Favourites sub-tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/archive.png"><img src="doc/functional/images/user-guide/archive.png" alt="An archive folder"></a><br><sub>An archive folder</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/backups.png"><img src="doc/functional/images/user-guide/backups.png" alt="The Backups tab"></a><br><sub>The Backups tab</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/scans.png"><img src="doc/functional/images/user-guide/scans.png" alt="The Scans tab"></a><br><sub>The Scans tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/settings.png"><img src="doc/functional/images/user-guide/settings.png" alt="The Settings window"></a><br><sub>The Settings window</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/restore-backup.png"><img src="doc/functional/images/user-guide/restore-backup.png" alt="The characters of a backup"></a><br><sub>The characters of a backup</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/restore-character.png"><img src="doc/functional/images/user-guide/restore-character.png" alt="A character restored from a backup"></a><br><sub>A character restored from a backup</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/new-version.png"><img src="doc/functional/images/user-guide/new-version.png" alt="The new version banner"></a><br><sub>The new version banner</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/log.png"><img src="doc/functional/images/user-guide/log.png" alt="The Log tab of the Settings window"></a><br><sub>The Log tab of the Settings window</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/restore-copies.png"><img src="doc/functional/images/user-guide/restore-copies.png" alt="The dated backups of the Restore window"></a><br><sub>The dated backups of the Restore window</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection.png"><img src="doc/functional/images/user-guide/collection.png" alt="The Collection tab"></a><br><sub>The Collection tab</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-entry.png"><img src="doc/functional/images/user-guide/collection-entry.png" alt="The detail of a found entry"></a><br><sub>The detail of a found entry</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-dated.png"><img src="doc/functional/images/user-guide/collection-dated.png" alt="A dated collection"></a><br><sub>A dated collection</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-trophy.png"><img src="doc/functional/images/user-guide/collection-trophy.png" alt="A trophy"></a><br><sub>A trophy</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-delete.png"><img src="doc/functional/images/user-guide/collection-delete.png" alt="The deletion of a dated collection"></a><br><sub>The deletion of a dated collection</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-restore.png"><img src="doc/functional/images/user-guide/collection-restore.png" alt="The backups of a collection"></a><br><sub>The backups of a collection</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/collection-restore-choice.png"><img src="doc/functional/images/user-guide/collection-restore-choice.png" alt="The choice between two dated collections"></a><br><sub>The choice between two dated collections</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/data-tab.png"><img src="doc/functional/images/user-guide/data-tab.png" alt="The Data tab of the Settings window"></a><br><sub>The Data tab of the Settings window</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/data-import.png"><img src="doc/functional/images/user-guide/data-import.png" alt="The window of an import"></a><br><sub>The window of an import</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/aura-choice.png"><img src="doc/functional/images/user-guide/aura-choice.png" alt="The choice of the auras"></a><br><sub>The choice of the auras</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/selected-skills.png"><img src="doc/functional/images/user-guide/selected-skills.png" alt="The menu of the skills"></a><br><sub>The menu of the skills</sub></td>
  </tr>
  <tr>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/mercenary-sheet.png"><img src="doc/functional/images/user-guide/mercenary-sheet.png" alt="The mercenary of a character"></a><br><sub>The mercenary of a character</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/mercenary-skills.png"><img src="doc/functional/images/user-guide/mercenary-skills.png" alt="The active skills of a mercenary"></a><br><sub>The active skills of a mercenary</sub></td>
    <td align="center" width="33%"><a href="doc/functional/images/user-guide/weapon-exchange.png"><img src="doc/functional/images/user-guide/weapon-exchange.png" alt="The exchange of the two weapons"></a><br><sub>The exchange of the two weapons</sub></td>
  </tr>
</table>

## Installation

1. Download `D2RSaveManager-setup-<version>.exe` from the [GitHub releases](https://github.com/Eikoo33/D2RSaveManager/releases) and run it.
   - It installs the application for the current user, without administrator rights, in the folder you choose.
   - It starts the application at logon, with a notification-area icon.
2. Open http://127.0.0.1:8080/ (or the Start menu shortcut).

The git backup of the saves needs [Git for Windows](https://git-scm.com/download/win), not included.

From source: `start.cmd` (or `./start.sh` from WSL) builds and starts the server; see the [user guide](doc/functional/user-guide.md#from-source). Details of the delivery: [windows-installer.md](doc/installation/windows-installer.md).

## Getting started

- The saves folder is found automatically.
- The languages (interface and items), the mule pattern and the backups are set in ⚙ Settings and in the **Backups** tab.

See [Getting started](doc/functional/user-guide.md#getting-started) and [Settings and data](doc/functional/user-guide.md#settings-and-data).

## Known limitations

- Windows only.
- Reads the `.d2s` saves of versions 97 to 105 and the `.d2i` shared stashes.
- Expansion and Reign of the Warlock characters only, softcore and hardcore kept apart. Classic characters are not supported, by choice: the game gives them no way to pass items between characters, which is what the application is for.
- The statistics count the passive skills and the chosen auras that change a value of the sheet. They count a skill that is cast, such as Battle Orders, only when you tick it as active.

Full list: [user guide](doc/functional/user-guide.md#known-limitations).

## Development

- **Backend**: Rust, Cargo workspace `backend/`, hexagonal architecture, axum (the HTTP server library).
- **Front end**: Vue 3 / TypeScript, in `frontend/`.
- **Strict TDD**: 100% of lines and branches, no surviving mutant, permissive licences only.
- The backend is in Rust from version 1.0. The Java backend of the earlier versions is on the `legacy` branch.

Start with the [index of the documentation](doc/index.md): [overview](doc/technical/overview.md), [architecture](doc/technical/architecture.md), [REST API](doc/technical/api.md), [development](doc/development/development.md), [testing](doc/development/testing.md).

Never run the development application on your real saves: use a copy of them.

## Version history

The last three versions. The full history is in [version-history.md](doc/versions/version-history.md).

### 1.9

**New features**

- **The statistics count the passive skills and the auras.** On the sheet of a character, the Character and Mercenary tabs give a value **With skills** beside the value with the items.
  - It counts the passive skills of the character, such as Natural Resistance, Iron Skin or the mastery of the weapon. It does not count the skills you cast.
  - It counts the auras you choose.
  - It shows only when a passive skill or an aura changes a value.
  - The detail of a value names each skill that counts, with its level. For an aura, it also tells where the aura comes from.
- **Choice of the auras.** Under the statistics, you choose the auras that count.
  - You choose the active aura of the character, or **None**.
  - You tick the auras of the items, of the mercenary and of the items of the mercenary. They are all ticked at the start.
  - Each line gives the level of the aura, where it comes from and who carries it.
  - Your browser remembers the choice for each character.
  - An aura is greyed when it comes from a weapon of the set that is not displayed.
- **Advanced statistics.** The block **Advanced statistics** replaces the block **Other**, for the character and for its mercenary.
  - It shows the lines of the Advanced Stats screen of the game. The words are those of the game.
  - Hover a line to see which items give it.
  - The application adds the auras, the chances to cast a spell and the "Reanimate as" lines of the items. The game does not list them on that screen.
- **Defense, attack rating and damage of a character.** They are at the end of the **Statistics** block. They follow the weapon set displayed. The mercenary gets its attack rating too.
  - With a weapon in each hand, each weapon has its own attack rating and its own damage. They stand under the name of the weapon. The same goes for a mercenary with two swords.
  - The damage has the same colour as in the game. Its detail gives each type of damage and where it comes from.
  - The elemental damage of a character counts the bonuses such as "+10% to Fire Skill Damage". It also counts the skills Fire Mastery and Lightning Mastery.
  - A two-handed sword held by a Barbarian takes its two-hand damage when his other hand is empty.
- **Weapon sets I and II.** The choice **I** / **II** is shown even when set **II** is empty. An empty set **II** gives the values of the character with bare hands. Each character opens on set **I**.
- **Search by number of sockets.** In the Items tab, `2 sockets` finds the items with exactly 2 sockets, filled or empty. The French words work too, such as `2 châsses`.
- **Easier typing in the searches.** `oeil` and `œil` find the same names. So do `ae` and `æ`. The apostrophe of your keyboard finds the curly apostrophe of the French names. This works in every search and filter. A name that starts with "Œ" is sorted among the names in "O".
- **Escape key.** Each press closes the next thing.
  - It first empties a search field that holds a text.
  - In a sheet, all the item cards close at once. The next press closes the sheet.
  - In the Items tab, Escape closes the card of the selected item.
  - In the Transfer and Collection tabs, it closes one card at a time.
- **Transfer tab: the item cards close by themselves.** A card closes 1 second after the mouse leaves its item and the card. A pinned card stays open.
- **Tabs loaded when you open them.** Each tab and the sheet of a character are loaded the first time you open them. If one cannot be loaded, a message says so. It has a button **Reload the page**.

**Bug fixes**

- **Requirements of an item with runes or gems.** A "Requirements -20%" given by a rune or a gem in the sockets now lowers the required strength and dexterity. This is the case of a runeword with a Hel rune. Such an item may become usable by its wearer.
- **Resistances in Normal and Nightmare.** Every Scroll of Resistance that the character has read now counts in every difficulty, as in the game. Before, the resistances could be too low in Normal and in Nightmare.
- **Life and mana with a percent bonus.** An "Increase Maximum Life" or "Increase Maximum Mana" percent now also raises the life or the mana that the items give directly. The values are those of the game. Before, the mana could also be 1 point lower than in the game.
- **Poison of an item with two sources of poison in its sockets.** The card of the item no longer adds the lengths of the poison. It takes their mean, as the game does. The damage of the wearer is corrected too.
- **Names of rare and magic items.** Some names showed a raw key of the game, such as "GhoulRI Eye". They now show the right word, in English and in French.
- **Language of the character sheet.** The names of the statistics and of the resistances follow the language of the items, not the language of the interface.
- **Damage of the mercenary.** The magic damage of the items is no longer counted. In the game, it only counts for a skill that deals magic damage.
- **Save that cannot be read.** The sheet of such a save no longer shows statistics. It still shows the message of the partial read.

### 1.8.1

**Bug fixes**

- **The tabs no longer blink while you play.** At each scan, what a tab shows stays on screen until the new data arrive.
  - This holds for the results of the Items tab, the sheet of a character, the copies of an item and the mules with room.
  - The scroll position, the open groups and the chosen item stay. The card of an item stays as long as the item is still shown.
- **A slow or failed reading no longer shows wrong data.**
  - The pieces of a set no longer stay under an item of another set.
  - The sheet of a character no longer shows the data of the character opened before it.
  - A search for room no longer says that no mule has room while it is still reading.
  - **Show more**, clicked just after you type, searches the new text.
- **Items tab: a new search that fails says so.** The former results disappear. An error message shows, with a **Retry** button. The owner you chose stays in its list.
- **Backups: no folder for an empty game mode.** A game mode with nothing to back up no longer gets a dated folder, even when it has an empty collection.
- **Backups: a damaged save is reported.** Before, the backup skipped in silence a character save it could not read. Now it ends with an error.
  - The history of the backups names each file and gives the reason. The result of the backup shows the first one.
  - The other characters are still copied.
  - A save in a format unknown to the application also gives this error. This can happen after a patch of the game. In that case, update the application.

### 1.8

**New features**

- **A new look, in the spirit of the game.** The whole interface is redrawn: dark stone, worn metal, gold frames and new fonts.
  - Each tab is made of windows side by side. They fill the height of the page. Each one scrolls alone.
  - On a large window, the whole interface is enlarged. Texts, pictures and grids keep their proportions.
  - Each of the four buttons of the header has a word under its sign.
  - A gold bar marks what is selected, such as a location or a favourite list.
- **Floating item cards.** The card of an item opens over the page, beside the item. This works on the sheet of a character, in the Transfer tab and in its Favourites sub-tab.
  - You move a card by its band. Its buttons fold it, pin it or close it.
  - A folded card keeps the picture, the name and the type of the item.
  - A pinned card stays open when you choose another item. Up to 10 cards stay open at once.
  - Escape closes the card you used last.
- **Characters tab.** The locations, the list and the sheet are three windows. Beside an open sheet, the list shows one line per character. The free space filter and the sort have a label. Escape closes the open sheet.
- **Character sheet.** Every tab of the sheet has a new layout and a help sentence.
  - The Quests and Waypoints tab shows one view at a time.
  - The auras of the mercenary are in a window at the side.
  - In the Items tab, lines separate the rows. A wide row writes the words of its status badges.
- **Shared stash sheet.** The sheet of a shared stash has tabs, like a character sheet: Overview and Items. A stash of Reign of the Warlock also has Runes, Gems and Materials.
  - The Overview shows the grids of its tabs together. Its filter dims the items that do not match.
  - A click on the shared stash in the locations opens its sheet at once.
- **Items tab.** The tab has two windows, Search and Items.
  - The active filters stand on a line above the results. A click removes one of them.
  - The count gives the items and the rows. **Show more** adds the next rows.
  - The star of a row opens the menu of the favourite lists.
  - An open group of copies shows the lines that differ between its copies.
  - The up and down arrows open a group of copies and go through its copies. They close a group they opened when they leave it.
  - The card of the chosen item is docked at the right of the rows.
- **Collection tab.** The tab has three windows: the collections, the wall and the statistics.
  - A search finds an entry of the wall by its name. A legend explains the looks of the pictures.
  - The card of an entry opens beside its tile.
  - A click on a last find or on a category of the summary leads to the wall.
  - The statistics count your finds over a period, from 7 days to the beginning of the collection.
- **Transfer tab.** The two owners and the buffer stand side by side, with the favourite lists under them.
  - The application remembers the two owners of each game mode.
  - A shared stash opens on an **Overview** that shows its grids together. You drop items on it as on a single grid.
  - The reason of a refused drop is written at the top of the owner that refused.
  - The tiles of the buffer and of the favourites are larger.
- **Undo of a move.** After a drop in the Transfer tab, the message has an **Undo** button for 10 seconds, or until another message comes. It puts the item back where it was. When that place is taken, the application refuses and says why.
- **Favourite lists.** The Favourites sub-tab has three windows: the lists, the open list and **Add items**.
  - Each row has its buffer button. The name of an owner opens its sheet.
  - The menu of a star has a button **Manage the lists**. It shows only the lists that hold the item.
  - **Undo** puts a removed item back at its position in the list.
  - After **Put in the buffer**, the button **Open Move** shows the Move sub-tab.
- **Backups tab.** The tab is one screen of four windows: the state with **Back up now**, Restore, History and Settings.
  - A dated backup lists its characters inside the Restore window. The read-only sheet of a character opens over the tab, with its **Restore** button.
  - The history writes every cause of a failed backup.
  - The application asks for a confirmation when you lower the number of backups kept.
- **Scans tab.** The tab has two windows: the scans and their settings.
  - A block gives the state of the scans, with **Scan now**.
  - The history is grouped by day. The detail of a scan links to the sheets of its characters and stashes.
  - **Hide the unchanged scans** keeps only the scans with a change. The browser remembers your choice.
- **Settings window.** The general settings are in titled groups, on two columns.
  - The bottom of the window names the settings changed and not saved. The window asks you before it drops them.
  - The Log tab groups the events by day and counts them. **Show more events** adds older ones.
  - The import window of the Data tab starts with its warning.
  - When the saves folder is given at the start of the application, its field is greyed and a hint says why.
- **About window and new version.** The About window tells whether your version is the latest one. The notice of a new version gives the version you have. A dot stays on the About button while a newer version exists.
- **Wording.** Every text with a count agrees with its number, in English and in French. No text writes its plural with "(s)" any more.

**Bug fixes**

- A Warlock can now hold a grimoire next to a two-handed weapon, as in the game. A bow or a crossbow is the exception. The application refuses anything else in that hand. Its message says so.
- The words of the status badges of an item follow the language of the items, not the language of the interface.
- The Scans and Backups tabs no longer go back to an older page or an older state when an answer of the application comes late.
- The hint under the git settings of the Backups tab now says that you install Git for Windows yourself.
- In the window that restores a backup of the collection, the keyboard now reaches a long list, even when the window is low.
- In the Items tab of a sheet, the arrows go on from the place whose title you clicked. They no longer start again at the top of the list.

## Sources and licences

D2R Save Manager is distributed under the [Apache-2.0](LICENSE) licence (full text in `LICENSE`, at the root and in the installation folder). Third-party components keep their own licence, listed below.

The game tables (`backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`) come from the sources below. The Expansion and Reign of the Warlock each have their own set (`excel/expansion/` and `excel/reign-of-the-warlock/`; detail in [game-data-update.md](doc/procedures/game-data-update.md#tables-of-each-kind-of-game)).

- [ResurrectedTrader/D2ItemToolkit](https://github.com/ResurrectedTrader/D2ItemToolkit) (MIT):
  - the Excel tables of Reign of the Warlock (`data/d2r/excel/`), copied whole except `lowqualityitems.txt` (its `Name` column only), then brought to patch 3.4 with d2data;
  - the Excel tables of the Expansion (`data/d2r/excel/base/`, commit `83a585e6`), copied whole;
  - the RotW strings, mercenary names, quest titles, area names and the names of monsters, characters and objects included. Each string keeps only its `id`, `Key`, `enUS` and `frFR`.
- [ResurrectedTrader/d2s-rs](https://github.com/ResurrectedTrader/d2s-rs) (MIT): decoding tables of older versions.
- [pinkufairy/D2R-Excel](https://github.com/pinkufairy/D2R-Excel): reference for the D2R Excel tables, used as a check only (it has no licence: nothing embedded comes from it).
- The game's own archives (D2R 3.4.95032), extracted whole with [CascLib](https://github.com/ladislav-zezula/CascLib) (MIT): `hireling.txt` (the mercenaries) and `automagic.txt` (the automagic affixes, for the required level), in `backend/crates/d2r-core/donnees/excel/reign-of-the-warlock/`; `missiles.txt` (the missiles of the skills) and `states.txt` (the states that the skills put on a character), in the folder of each kind of game.
- [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, "Diablo 2 Resurrected JSON Data"), at commit `85b25c06` (2026-11-14), licence `LICENSE-d2data.txt`:
  - its values (patch 3.4) applied on the tables of Reign of the Warlock, and its `base/` values on `charstats.txt` of the Expansion;
  - three tables converted into `backend/crates/d2r-core/donnees/excel/reign-of-the-warlock/`:

  | File | Content | Source | Columns kept |
  |---|---|---|---|
  | `gems.txt` | the bonuses of runes and gems in sockets | `json/gems.json` | `name`, `code` and the 36 mod columns |
  | `properties.txt` | property codes → stats | `json/properties.json` | 29 columns |
  | `experience.txt` | the experience of each level of a character | `json/experience.json` | every column |

The images of the interface:

| Images | Source | Details |
|---|---|---|
| rune icons | [JudgeHype](https://diablo2.judgehype.com/objets-magiques-runes1/), converted to PNG with a transparent background | `frontend/src/assets/items/README.md` |
| gem and material icons | [diablo2.io](https://diablo2.io/misc/) | `frontend/src/assets/items/README.md` |
| weapons, armour and misc items | [diablo2.io](https://diablo2.io/base/) | `frontend/src/assets/bases/README.md` |
| charms, rings, amulets and jewels | [diablo2.io](https://diablo2.io/base/) | `frontend/src/assets/charms/README.md`, `frontend/src/assets/jewelry/README.md` |
| own images of uniques and set items | [diablo2.io](https://diablo2.io/base/) | `frontend/src/assets/uniques/README.md` |
| class portraits | the game's own, taken from [Maxroll](https://maxroll.gg/d2) | `frontend/src/assets/classes/` |
| skill icons (variant of a mercenary) | the game's own, taken from [diablo2.io](https://diablo2.io/skills/) | `frontend/src/assets/skills/` |

The fonts of the interface ship with the application. No font is loaded from the network.

| Font | Use | Source | Licence |
|---|---|---|---|
| Cinzel | titles | [NDISCOVER/Cinzel](https://github.com/NDISCOVER/Cinzel) | SIL Open Font License 1.1, `frontend/src/assets/fonts/cinzel-OFL.txt` |
| Source Sans 3 | text and numbers | [adobe-fonts/source-sans](https://github.com/adobe-fonts/source-sans) | SIL Open Font License 1.1, `frontend/src/assets/fonts/sourcesans3-OFL.txt` |

The textures of the interface ship with the application too. They are seven tiles, in `frontend/src/assets/textures/`. The source, the author and the changes of each tile are in [ui-design.md](doc/technical/ui-design.md#textures).

| Textures | Source | Licence |
|---|---|---|
| stone, worn metal, gold strip (five tiles) | [ambientCG](https://ambientcg.com): Rock035, Rock030, Marble012, Metal013, Metal048C | CC0 1.0 |
| ornament band | [Floral Jacquard, Poly Haven](https://polyhaven.com/a/floral_jacquard) | CC0 1.0 |
| slot of a grid cell | [RPG Inventory, OpenGameArt](https://opengameart.org/content/rpg-inventory) | CC0 1.0 |

Licences:

- The licences are included with the game tables: `LICENSE-*.txt` in each `donnees/` folder.
- The licences of the two fonts are next to the font files. The installer ships them as `LICENSE-Cinzel.txt` and `LICENSE-SourceSans3.txt`.
- The textures ship without a licence file. CC0 1.0 requires no notice.
- The licences of the Rust crates embedded in the executable are all permissive (MIT, Apache-2.0, Unicode-3.0, Zlib, BSD-3-Clause), checked by `cargo deny`. The installer ships their notice, generated by `cargo about`.

Diablo II: Resurrected is a trademark of Blizzard Entertainment. This project is not affiliated with it.
