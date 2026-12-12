# Functional specification

[← Index](../../llm.md)

> What D2R Save Manager does, as the user sees it, established from the code and the documentation of version 0.17 (2026-12-08) and updated for the Rust backend (2026-12-10). The how (crates, binary formats, tests) is in the other documents of [doc/](../../llm.md). Each requirement has an identifier (`EF-…` functional, `RG-…` business rule, `ENF-…` non-functional) so that it can be referred to; identifiers are never renumbered, a requirement that no longer applies stays, marked removed.

## 1. Purpose and scope

D2R Save Manager is a **local** manager for the saves of *Diablo II: Resurrected* (D2R). It lets you:
- browse characters and shared stashes, with their items described as in the game;
- put characters away in archive folders, invisible to the game, and put them back in play;
- search for an item across all saves;
- find a mule that still has room;
- regularly copy the saves into dated folders, with an optional git commit and push.

Out of scope (version 0.17): modifying the content of a save (items, statistics, gold), playing or communicating with the game, sharing data online. Copying items between characters is a [roadmap](roadmap.md) idea, not a delivered feature.

## 2. Actors and context

| Actor | Role |
|---|---|
| Player | sole user: browses, organises, searches and configures the application from their browser |
| D2R game | writes the `.d2s` (characters) and `.d2i` (shared stashes); its presence (`D2R.exe`) conditions archiving and triggers scans and copies |
| Internal schedulers | trigger the automatic scan, the live scan and the copies |
| Git (optional) | versions and pushes the saves folder after a copy |

Delivery: a native Windows executable launched at session logon, installed by a Windows installer (delivered, first release after the merge into `main`, see [windows-installer.md](../installation/windows-installer.md)), or built from the sources. Windows only: the Linux delivery was removed on 2026-12-08. The interface is a web application, served on the user's machine by the backend, with a notification-area icon.

## 3. Glossary

| Term | Definition |
|---|---|
| Saves folder | folder where D2R reads and writes its saves (`Saved Games/Diablo II Resurrected` by default) |
| Active character | character whose files are at the root of the saves folder: the game sees it |
| Archive folder | direct, non-hidden subfolder of the saves folder: the game does not see the characters it contains |
| Mule | character whose name matches the mule pattern; used for storage |
| Shared stash | `.d2i` file, common to the characters of a mode (softcore / hardcore), in tabs |
| Materials tab | tab of the modern stash (*Reign of the Warlock*) made of stacks: runes, gems, materials |
| Scan | reading the saves, describing the items, updating the index and the scan history |
| Copy (backup) | duplication of the saves folder into `<copies folder>/AAAAMMJJ` |
| Copies (of an item) | several items of the same unique, the same set piece or the same runeword |

## 4. Functional requirements

### 4.1 Reading the saves (scan)

- **EF-SCAN-01** The system reads all the `.d2s` and `.d2i` at the root of the saves folder and in its direct, non-hidden subfolders.
- **EF-SCAN-02** Supported formats: `.d2s` of versions 97 to 105 (D2R 1.0 to *Reign of the Warlock*), `.d2i` with normal tabs and the modern materials tab.
- **EF-SCAN-03** An unreadable save does not interrupt the scan: it is reported (error per file) and the others are read.
- **EF-SCAN-04** A scan takes place at startup, then every N minutes (`scanIntervalMinutes`, 0 to 1,440, 10 by default, 0 = disabled), and on demand (⟳ button or "Scan now").
- **EF-SCAN-05** Live scan: as long as `D2R.exe` is running, the system checks every `liveScanSeconds` seconds (0 to 3,600, 2 by default, 0 = disabled) the date and size of the saves, and only rereads those that changed. A save written by the game appears in the interface within a few seconds.
- **EF-SCAN-06** An unchanged save (date, size) is not reread: it is taken from an in-memory cache. The cache does not survive a restart: every save is read again at start-up (about 40 ms for 91 files).
- **EF-SCAN-07** When a scan detects a change, the interface reloads by itself (revision number).
- **EF-SCAN-08** Each scan is recorded in the history: trigger, content read (characters, stashes, items), files new, modified or rewritten and files removed since the previous scan, errors, duration, and the detail per file (added, modified, rewritten, removed, unreadable).

### 4.2 Characters

- **EF-PERS-01** List of characters as cards: class portrait, name in the class colour, level, Hardcore (and dead), Ladder, *Reign of the Warlock* and Mule badges, number of items.
- **EF-PERS-02** Filters by class and by name; sorting by name, level or date last played.
- **EF-PERS-03** Left menu: *Active characters* (with the *Played characters* and *Mules* views, and their counts), *Shared stash*, then each archive folder. The menu collapses, and its choices are remembered in the browser.
- **EF-PERS-04** Multiple selection (checkbox, Shift+click for a range, "Select all" on the displayed cards, "Unselect all").
- **EF-PERS-05** Character sheet: portrait, name, level, badges, gold carried and gold in the personal stash, then:
  - a collapsible "Layout" block that reproduces the game layout: equipment doll with a toggle for weapon sets I / II, mercenary doll (if the character has one), 10 × 4 inventory with the 3 × 4 Horadric Cube right below it (only if the character owns a cube, in its inventory or its personal stash, and never for a mule), 10 × 10 personal stash, each item at its real size and position, potions hatched;
  - the list of items by location (equipment, mercenary, inventory, belt, cube, stash, corpse, golem), in collapsible groups that are remembered (belt collapsed by default, and equipment for a mule), with a local filter;
  - the preview of the selected item (§ 4.5);
  - the files associated with the character.
- **EF-PERS-06** Keyboard navigation in the sheet: ↑ / ↓ move through the items of the expanded groups; the list scrolls, the preview and the layout follow.
- **EF-PERS-07** An open sheet reduces the list of cards to a single column; closing it restores the grid.

### 4.3 Mules and free room

- **EF-MULE-01** A character is a mule if its name matches the `muleRegex` pattern (case-insensitive regular expression, `^(Mule|Toto)` by default). An empty pattern means there are no mules.
- **EF-MULE-02** A mule's sheet hides the equipment and the mercenary, and shows a free-room banner:
  - the number of free cells out of 140 (inventory out of 40, personal stash out of 100);
  - the number of items of each common size (1×1, 1×2, 1×3, 2×1, 2×2, 2×3, 2×4) that can still be stored.
- **EF-MULE-03** When hovering over a size, the counted spots are drawn in the layout (dark green, dotted).
- **EF-MULE-04** Room search: the "Room for" selector keeps only the mules of the current folder where the chosen size still fits, from the most free to the least free, with an "N free spots" badge.
- **RG-MULE-01** The computation takes into account the real size and position of each item. Potions, never listed, still occupy their cells. Each size is counted on its own, by packing from the top-left corner.

### 4.4 Shared stashes

- **EF-COF-01** The *Shared stash* view lists all the `.d2i`, including those in archive folders (flagged by a badge). Each card gives, as pills hidden when zero: runes, gems, materials (a stack counts for its quantity), uniques, sets, runewords and gold.
- **EF-COF-02** The content of a stash is displayed:
  - by tab, numbered as in the game, empty ones included, with a filter per tab and a search;
  - with a collapsible "Layout" block: 10 × 10 grids of the normal tabs, all side by side or the chosen tab larger;
  - with, in the header, the stash's total gold (sum of the tabs).
- **EF-COF-03** The materials tab is presented as three tabs:
  - **Runes**, from El to Zod;
  - **Gems**, by stone then by quality;
  - **Materials**, by subcategory: keys, organs, essences and token, shards, statues.

  Each item type has its icon and its quantity, each subcategory and each tab has its total. Empty stacks are ignored.
- **EF-COF-04** Changing tab deselects the item.

### 4.5 Item description

- **EF-OBJ-01** Each item is described as in the game, in the item language:
  - name according to quality: inferior, normal, superior, magic, rare, set, unique, crafted, tempered (*Reign of the Warlock*), runeword;
  - base type and tier (normal, exceptional, elite);
  - defence, durability, quantity, required level (`RG-OBJ-02`);
  - properties, set bonuses;
  - socketed items (with the runes of a runeword in socket order), ethereal, number of sockets.
- **RG-OBJ-02** The the required level is the game's own: magic, the highest of its prefix, suffix and automagic affix; rare, of its affixes and its automagic affix; crafted, its highest affix + 10 + 3 per affix, at most 98; unique and set, the level of their row; then the highest with the base, each socketed item (same rule) and each skill carried (its level; +6 for a skill of any class), plus the stat "required level +x", at least 0. An affix counts its general level, never the lower level of its own class. Identification and ethereal change nothing; an unknown affix is ignored.
- **EF-OBJ-02** Below the sheet: the item's size in the inventory, and:
  - for a set piece, a box that lists all the pieces of the set, the number owned and, for each piece, its holders and location (archives included);
  - for a unique, a box that lists all its copies and their holders, the current copy highlighted.
- **EF-OBJ-03** Items have their game image when it exists:
  - for charms, rings, amulets and jewels, the image variant assigned by the game;
  - for uniques and set pieces that do not have the image of their base, their own image.

  Otherwise the item has a pictogram of its type, tinted according to quality.
- **EF-OBJ-04** Status icons in the lists: ethereal, sockets (hovering shows the number of filled sockets), skills of a grand charm, resistances, damage, speeds, life and mana leech, life, mana, gold found, magic find… for charms, jewels, rings and amulets.
- **RG-OBJ-01** Potions are never listed, searched or counted, anywhere. Their cells remain occupied (EF-MULE).

### 4.6 Item search (Items tab)

- **EF-RECH-01** The search covers all the items of all saves: active and archived characters, mercenaries, shared stashes.
- **EF-RECH-02** Full-text search on the name, the base, the properties, the socketed items and the owner, in the item language. Accents and capitals are ignored, and a word finds the words that start with it. Syntax:

  | Example | Meaning |
  |---|---|
  | `fire resist` | both terms (AND) |
  | `ber\|jah` | one or the other (OR) |
  | `ring -magic` | excludes "magic" |
  | `"faster run/walk"` | exact phrase |
- **EF-RECH-03** Faceted filters, with the number of items for each value: quality, type (with the Small / Large / Grand Charm sub-filters), location (all, active, archived), ethereal, in the move buffer only, minimum number of sockets, owner. A button resets the filters, and search examples are offered.
- **EF-RECH-04** Sorting by name, quality, owner or required level; paginated results.
- **EF-RECH-05** The copies of the same unique, the same set piece or the same runeword form a banner ("×5 copies", first owners). The banner expands to each copy.
- **EF-RECH-06** Keyboard navigation (↑ / ↓) and preview of the selected item.

### 4.7 Navigation between views

- **EF-NAV-01** Every character or stash name is a link. It opens the Characters tab on the right folder, scrolls the card into view and opens the sheet.
- **EF-NAV-02** From an item (result, preview, set / unique box), the link also selects the item, expands its location or opens the stash tab.

### 4.8 Archiving characters

- **EF-ARC-01** Create, rename and delete archive folders from the interface. Deletion is only possible for an empty folder.
- **EF-ARC-02** Move one or more characters to an archive folder, by drag and drop or through the "Move to…" menu, optionally creating the target folder. Put them back in play the same way, to *Active characters*.
- **RG-ARC-01** A character `Name` is all its files: `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… They are moved together. The `.fltr` loot filters stay in place.
- **RG-ARC-02** No file is ever overwritten: a name conflict blocks the whole operation.
- **RG-ARC-03** All checks take place before the first move. If an error occurs during the move, the files already moved go back to their place.
- **RG-ARC-04** The move is refused if `D2R.exe` is running. The interface then offers to force it.
- **RG-ARC-05** Folder names are validated to stay compatible with Windows.

### 4.9 Copying the saves (Backups tab)

- **EF-COP-01** The system copies the whole saves folder, archives included and hidden folders excluded, into `<copies folder>/AAAAMMJJ` (local date of the day).
- **EF-COP-02** Triggers, only if automatic copy is enabled and a folder is chosen:
  - at application startup;
  - during play: when D2R starts, every N minutes (30 by default, 0 = none) and when it closes;
  - every day at a fixed time (22:00 by default, empty = none).

  The manual copy ("Back up now") works even when disabled.
- **EF-COP-03** The tab shows the next copy (during play, daily) or "disabled", and the paginated history of the copies: date, trigger, dated folder ("new folder"), files copied and size, up-to-date files, failures, duration, git result. A row expands to the list of files copied and the git message.
- **RG-COP-01** Only the files missing from the copy, or whose size or date differs (tolerance of one second), are copied. The original date is kept.
- **RG-COP-02** Nothing is ever deleted, neither in the saves nor in the copies.
- **RG-COP-03** Safe writing: copy to a temporary file then rename, and no truncated file. The failure of one file is noted without stopping the others.
- **RG-COP-04** The copies folder is absolute and never inside the saves folder. This is refused at save time, then checked at each copy. Two copies never overlap.
- **RG-COP-05** The safety copies (`*.bak`) and the temporary files (`*.tmp`) that the item move leaves in the saves folder are neither copied nor committed to git, whatever the case of their extension. The `.gitignore` of the saves repository is not touched.
- **EF-GIT-01** Git option, active only with automatic copy: after each copy, even a failed one, if the saves folder is in a git repository, its changes (and only its own) are committed. They are then pushed if the branch tracks a remote branch. A failed push is retried at the next copy.
- **EF-GIT-02** The tab shows the detected repository (root, branch, remote branch or "commit only"), "not in a git repository" or "git not found". The git checkbox can only be ticked if a repository is found.
- **EF-GIT-03** Configurable commit message (`{date}`, `{time}`, `{trigger}`, a line of at most 200 characters, live preview, "Default message" button). The default message is in the interface language (served by the backend as `defaultGitMessage`); changing the language, or loading settings saved with the default of another language, replaces it with the default of the current language, a custom message is kept. The Backups tab shows the stored message as it changes (periodic refresh, return to the tab, after a backup) as long as the user has not modified the field; a message being typed is never overwritten. A private SSH key can be given for the push.
- **RG-GIT-01** Result of a git copy: nothing to commit, commit, pushed, push failed, or error (a missing SSH key is one). An error after "Back up now" is also shown as a notification.

### 4.10 Settings and status

- **EF-REG-01** ⚙ Settings: saves folder, interface language, item language, mule pattern (refused if invalid). The Scans tab holds the scan interval and the live scan; the Backups tab holds the copy settings.
- **EF-REG-02** Settings apply without a restart and are saved in `settings.json`.
- **RG-REG-01** Priority: `settings.json` > environment variables > defaults. For the saves folder: `D2R_SAVES_DIR` > `settings.json` > automatic detection.
- **RG-REG-02** A typed path (saves folder, backup folder, SSH key) is used as typed, trimmed of the Unicode whitespace (no-break spaces included, control characters kept); the setting keeps the text as typed. (Until 2026-12-10, a Windows path typed under WSL designated `/mnt/<drive>/…`; removed with the Windows-only backend.)
- **EF-ETAT-01** Header: "Game running" indicator, ⟳ button (date of the last and next scan on hover). A banner is shown if the backend is unreachable or the saves folder is not found.

### 4.11 Languages

- **EF-LANG-01** Two independent settings, English or French:
  - the **interface language** (French by default): texts, locations, tabs, classes, errors;
  - the **item language** (English by default, like the game): names, types, properties, set bonuses, labels of an item's sheet and searched text.
- **RG-LANG-01** Changing the saves folder or a language triggers a scan at the next access: the items are described again, and that scan counts every save as rewritten in the history (likewise after a new version of the application or without a history file).

### 4.12 History of the scans

- **EF-BD-01** *Removed* (user decision, 2026-12-09): each scan was copied into a database. The application no longer has a database: the content of the scans is kept nowhere, only their history (EF-SCAN-08).
- **RG-BD-01** *Removed* (user decision, 2026-12-09): rewriting of the changed files in the database. Only the detail of the history remains: new, modified, rewritten and removed saves (EF-SCAN-08, RG-LANG-01).
- **RG-BD-02** Every scan with changes is kept in the history; among the scans without changes, only those within the last 2,000 scans are kept (history file `history/scans.json`).
- **EF-BD-02** *Removed* (user decision, 2026-12-08): the database console that could be disabled. There is no database any more.

### 4.13 Inventory export

- **EF-EXP-01** The **Full export** button of the Items tab (`Export complet` in French) downloads the whole inventory in a chosen format: CSV (one file per sheet, in a zip), JSON or Excel (`.xlsx`). The file is built by the backend and named after the inventory in the interface language, with the local day of the export: `d2r-inventaire-2026-12-11.xlsx`, `d2r-inventory-2026-12-11.zip`.
- **RG-EXP-01** The export holds every indexed item, whatever the search and the filters shown in the Items tab, the items of the archived characters included. Are not exported: potions (RG-OBJ-01), scrolls, tomes, arrows, bolts, the Horadric Cube and the Key that opens the chests. The three keys of the Pandemonium are exported.
- **RG-EXP-02** The items are split into sheets, one tab of the workbook or one CSV file each, in this order; a sheet with no items is left out. The first rule that matches wins:

  | Sheet (en / fr) | Items |
  |---|---|
  | Uniques / Uniques | unique quality |
  | Sets / Sets | set quality |
  | Runewords / Mots runiques | runewords, whatever their quality |
  | Rares / Rares | rare quality |
  | Tempered / Trempés | tempered quality |
  | Crafted / Artisanaux | crafted quality |
  | Magic / Magiques | magic quality |
  | Normal / Normaux | superior, normal, inferior and unknown qualities |
  | Charms / Charmes | every charm, whatever its quality: a unique charm is here, not in Uniques |
  | Runes, gems and materials / Runes, gemmes et matériaux | runes, gems and the miscellaneous items without a real quality (keys of the Pandemonium, essences, tokens, organs…) |

  A runeword is recognised first, then a charm, then the quality.
- **RG-EXP-03** The CSV files and the workbook have the same 14 columns: name, quality, base type, category; owner, folder, archived, location; item level, required level, defense, sockets, ethereal; properties. A value the item does not have gives an empty cell (no required level, no defense, no socket); archived and ethereal read yes / no. The Properties cell joins with ` | ` the properties of the item (those of its runeword included), then its set bonuses, then its socketed gems and jewels (not the runes of a runeword): `<name>: <properties joined by ", ">`, or the name alone for a gem, which has no property line of its own.
- **RG-EXP-04** The names of the sheets, the column headers, the yes / no and the location are in the interface language; the texts of the items (name, base, quality, category, properties) are in the item language (RG-LANG-01).
- **EF-EXP-02** The CSV files follow RFC 4180 (separator `,`, `\r\n`), in UTF-8 with a BOM so that Excel reads the accents. In the workbook, the headers are in bold, a cell holding only digits is a number, and the creation date is the instant of the export.
- **EF-EXP-03** The JSON file is an array of sheets `{ sheet, label, items }`, holding the complete items as the search returns them.

### 4.14 Item move (in development on `feature/item-move`)

- **RG-DEP-01** The Horadric Cube stays with its character (user request, 2026-12-12): it moves only between the inventory and the personal stash of its character, or inside one of them. A move to another character (archived or not) or to a shared stash is refused with the message "The Horadric Cube cannot leave its character: only its inventory or its personal stash." ("Le Cube horadrique ne peut pas quitter son personnage : seulement son inventaire ou son coffre personnel."), a move into the cube with "The Horadric Cube cannot be put into itself." ("Le Cube horadrique ne peut pas être placé dans lui-même."); the cube is not worn, so the equipment and the mercenary refuse it too. These refusals apply to every way of moving (drag and drop, "Move to…", from the move buffer) and to each item of a series, whose other items still move.
- **RG-DEP-02** One per inventory (user request and decisions, 2026-12-12): as in the game, the inventory of a character holds at most one unique of each group of the `carry1` column of `uniqueitems.txt`: one Gheed's Fortune, one Annihilus, one Hellfire Torch, and one renewed sunder charm whatever its kind (Renewed Cold Rupture, Renewed Flame Rift, Renewed Crack of the Heavens, Renewed Rotting Fissure, Renewed Bone Break, Renewed Black Cleft share one group). The latent sunder charms and the original ones (without "Renewed") are not limited. Moving a limited charm to an inventory that already holds one of its group is refused with "Only one charm of this kind per inventory: this character already has “<charm>”." ("Un seul charme de ce type par inventaire : ce personnage a déjà « <charme> ».") naming the charm already in the inventory, in the interface language. Moving it inside its own inventory stays allowed; the personal stash, the cube and the shared stashes take any number. In a series, a charm put into the inventory by an earlier item counts, and one taken out of it by an earlier item no longer does. An inventory that already holds several uniques of one group (a state the application never produces, left by the game or an older tool; user decision, 2026-12-12) is reported with a warning on the character sheet and in the Transfer tab, naming the items concerned; nothing is changed in the save.

## 5. Interface: screens

| Tab / screen | Main content | Requirements |
|---|---|---|
| Characters | folder menu, cards, character or stash sheet | 4.2, 4.3, 4.4, 4.8 |
| Items | search, facets, grouped results, preview, full export | 4.5, 4.6, 4.13 |
| Backups | copy and git settings, copy history | 4.9 |
| Scans | scan settings, scan history | 4.1 |
| ⚙ Settings (dialogue) | folder, languages, mule pattern | 4.10, 4.11 |

The histories of the Backups and Scans tabs are paginated: 20, 50 or 100 per page, size remembered. They refresh every 5 s as long as the tab is displayed. API errors are rendered in the interface language.

## 6. Non-functional requirements

- **ENF-01 Integrity of the saves**: the application never modifies the content of a save; it reads, moves (archiving) and copies (backup).
- **ENF-02 Security**: the server only listens on `127.0.0.1`. The application has no authentication and no remote access.
- **ENF-03 Responsiveness**: the interface reflects a save written by the game within 2 to 4 seconds during a game. A scan without changes rereads no save.
- **ENF-04 Robustness**: an unreadable save, or a failing copy or git, stops neither the application nor the processing of the other files; the error is recorded in the history.
- **ENF-05 Operation**:
  - the backend starts with the user's session and runs as a single instance per data folder; it stops cleanly on Quit, Ctrl+C or the console closing (until 2026-12-10: "the Windows service restarts after a crash", removed with the service);
  - a reinstallation keeps the settings made in the interface;
  - the uninstaller asks whether to keep the data.
- **ENF-06 Accessibility**:
  - keyboard navigation in the lists;
  - dropdown lists operable with the keyboard;
  - error text contrast of at least 5.7:1.
- **ENF-07 Quality**: 100% line and branch coverage, mutation tests on the backend (parsers, code that writes to disk, domain and use cases; see [testing.md](../development/testing.md)).
- **ENF-08 Reference volume**: validated on 89 characters and 3,412 items, with no read error.

## 7. Known limitations

- The bonuses of socketed gems and runes are not added to the properties of the parent item.
- The monster names of properties ("Reanimate as: …") are only known for the monsters carried by game items; another one would display as `#<index>`.
- The backend runs while the user's session is open; when the session closes, Windows stops it without notice: a backup in progress may stay partial (each file stays whole).

## 8. API mapping

Each function of the interface goes through a REST route (details: [api.md](../technical/api.md), types: [data-model.md](../technical/data-model.md)):

| Function | Routes |
|---|---|
| Status, settings, scan | `GET /api/status`, `GET/PUT /api/settings`, `POST /api/rescan`, `GET /api/scans` |
| Characters, archiving | `GET /api/characters`, `GET /api/character`, `POST /api/characters/move`, `GET/POST /api/folders`, `PATCH/DELETE /api/folders/{name}` |
| Stashes | `GET /api/stashes`, `GET /api/stash` |
| Items | `GET /api/items`, `GET /api/set`, `GET /api/unique`, `GET /api/items/export` |
| Item move (in development on `feature/item-move`) | `POST /api/items/move/preview`, `POST /api/items/move`, `GET/POST/DELETE /api/buffer`, `POST /api/buffer/remove` |
| Copies | `GET/PUT /api/backup`, `POST /api/backup/run`, `GET /api/backup/runs` |
