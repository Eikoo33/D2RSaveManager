# Functional specification

[← Index](../../llm.md)

> What D2R Save Manager does, as the user sees it, established from the code and the documentation of version 0.17 (2026-12-08) and updated for the Rust backend (2026-12-10). The how (crates, binary formats, tests) is in the other documents of [doc/](../../llm.md). Each requirement has an identifier (`EF-…` functional, `RG-…` business rule, `ENF-…` non-functional) so that it can be referred to; identifiers are never renumbered, a requirement that no longer applies stays, marked removed.

## 1. Purpose and scope

D2R Save Manager is a **local** manager for the saves of *Diablo II: Resurrected* (D2R). It lets you:
- browse characters and shared stashes, with their items described as in the game;
- put characters away in archive folders, invisible to the game, and put them back in play;
- search for an item across all saves;
- find a mule that still has room;
- regularly copy the saves into dated folders, with an optional git commit and push;
- move items between characters and shared stashes, or inside a save (section 4.14);
- see the statistics of a character and of its mercenary, base and with their items, and the requirements of an item (sections 4.2 and 4.5).

Out of scope: modifying the content of a save (items, statistics, gold), playing or communicating with the game, sharing data online. Only exception (since 2026-12-13): **moving** items between saves and inside a save (section 4.14), which changes only where an item lies; copying (duplicating) or editing an item stays out of scope.

## 2. Actors and context

| Actor | Role |
|---|---|
| Player | sole user: browses, organises, searches and configures the application from their browser |
| D2R game | writes the `.d2s` (characters) and `.d2i` (shared stashes); its presence (`D2R.exe`) conditions archiving and triggers scans and copies |
| Internal schedulers | trigger the automatic scan, the live scan and the copies |
| Git (optional) | versions and pushes the saves folder after a copy; Git for Windows installed by the user, not included in the installer |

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
  - a collapsible "Layout" block that reproduces the game layout: equipment doll with a toggle for weapon sets I / II, mercenary doll (if the character has one), 10 × 4 inventory with the 3 × 4 Horadric Cube right below it (only if the character owns a cube, in its inventory or its personal stash, and never for a mule), 10 × 10 personal stash, each item at its real size and position, potions drawn with their image (pictogram for the Elixir), selectable with their card and movable, never counted (RG-DEP-18, RG-OBJ-01);
  - the list of items by location (equipment, mercenary, inventory, belt, cube, stash, corpse, golem), in collapsible groups that are remembered (belt collapsed by default, and equipment for a mule), with a local filter;
  - the preview of the selected item (§ 4.5);
  - the files associated with the character.
- **EF-PERS-06** Keyboard navigation in the sheet: ↑ / ↓ move through the items of the expanded groups; the list scrolls, the preview and the layout follow.
- **EF-PERS-07** An open sheet reduces the list of cards to a single column; closing it restores the grid.
- **EF-PERS-08** Statistics of the character (user decisions 2026-12-12): the sheet shows the statistics of the character in two columns, **base** (the values of the save, without items) and **with its items** (the items counted by `RG-PERS-01`):
  - attributes: strength, dexterity, vitality, energy, unused stat points and unused skill points;
  - maximum life, mana and stamina (`RG-PERS-04`);
  - fire, cold, lightning and poison resistances, for the three difficulties side by side (one column each for Normal, Nightmare and Hell, each value "with its items (base)"), with the maximum resistance by each label (`RG-PERS-02`);
  - speeds and find: increased attack speed, faster cast rate, faster hit recovery, faster run/walk, faster block rate, magic find, gold find, damage reduced, damage reduced %, magic damage reduced. Their base is always 0: in the "Others" sub-column of the character, they show only the "with its items" column (user decision 2026-12-13); the mercenary's keep both columns (`EF-PERS-09`).

  The "with its items" column follows the weapon set displayed (toggle I / II of the equipment doll, `EF-PERS-05`): switching the set switches the values. Hovering a value of this column shows its detail by source (`RG-PERS-05`).

  Placement (user decision 2026-12-13): a single collapsible "Statistics" block at the top of the body of the sheet, above the layout, across the whole width, split into four sub-columns side by side: statistics (attributes, life, mana, stamina), resistances, others (speeds, find, reductions) and the mercenary (`EF-PERS-09`, absent without a mercenary). It is folded by default for a mule, unfolded otherwise; its state is remembered with the other groups.
- **EF-PERS-09** Statistics of the mercenary (user decision 2026-12-12): when the character has a mercenary whose type and experience are known, the sheet also shows its statistics, base (the values of its type at its level, `hireling.txt`: life, strength, dexterity, resistances) and with the items it wears (no second weapon set); it has no vitality, energy, mana, stamina nor unused points. Its statistics, resistances and others are stacked in the fourth sub-column of the statistics block (`EF-PERS-08`), titled "Mercenary (level N)"; it has no collapse toggle of its own.
- **RG-PERS-01** Items counted in the statistics "with its items" (user decisions 2026-12-12): the active items of `RG-DEP-08`, as in the game: for the character, the items it wears and the charms of its inventory, with the weapon set displayed (set I: the hands of slots 4 and 5; set II: those of slots 11 and 12), the own set bonuses and those of the whole set by the pieces active in that set, the runeword bonuses, the runes, gems and jewels in sockets, and the "per character level" bonuses resolved at its level; for the mercenary, the items it wears only. The detail is in [business-rules.md](business-rules.md) ("Active items", "Statistics of a wearer", "Mercenaries").
- **RG-PERS-02** Resistances (user decision 2026-12-12): each resistance is shown for Normal, Nightmare and Hell, with the penalty of the difficulty (0, −40, −100) applied to the base value plus the items; the base value of the character counts Anya's scrolls (user decision 2026-12-13): each scroll of resistance of Anya's quest ("Prison of Ice", act 5) read gives +10 to every resistance in the difficulty it was read in and in the next ones (user decision 2026-12-13, "Anya's scrolls by difficulty"): Normal counts Normal's scroll, Nightmare Normal's and Nightmare's, Hell all three (the mercenary gets nothing from them); the result is capped at 75 % plus the maximum resistance given by the items for that element, never above 95 %, and never below −100 %.
- **RG-PERS-03** Skills and auras are not counted (user decision 2026-12-12; limit of the application, see § 7): passive skills (Barbarian's Natural Resistance, masteries…), auras (Paladin, act 2 mercenary) and their bonuses are left out of the statistics; an item of the [roadmap](roadmap.md) records them for later.
- **RG-PERS-04** Life, mana and stamina: the base maxima are those of the save; with the items, the life, mana and stamina bonuses of the items are added (not the stamina "based on character level", which the game does not add to the maximum stamina), and the vitality and energy given by the items are turned into life, mana and stamina by the rates of the class (`charstats.txt`), as the game does; for the mercenary, the base life is that of its type and level (`hireling.txt`). The exact formula is in [business-rules.md](business-rules.md) ("Statistics of a wearer").
- **RG-PERS-05** Detail by source (user decisions 2026-12-13: "détail par objet", "infobulle au survol"): hovering a value "with its items" of the statistics of the character (weapon set displayed) or of its mercenary, a resistance cell included, shows its detail, one line per source, the lines adding up to the value: the base value, for a resistance of the character the "Anya's quest" line (+10 per scroll read in that difficulty or a previous one, left out at 0), each active item by its name in the item language (its own stats, those of its runeword and of what is in its sockets), right after it its own set bonuses ("<item> (set bonus)", set green), then each whole set ("<set> (N pieces)", set green), then for life, mana and stamina the percent of the maximum and a rounding line, for a resistance the penalty of the difficulty and the cap; a line at 0 is left out, a "Total" line closes the detail; a value without any line shows none. The detail of the computation is in [business-rules.md](business-rules.md) ("Statistics of a wearer").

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
- **RG-OBJ-03** The required strength and dexterity are the game's: the requirement of the base, changed by the "Requirements ±x%" of the item, of its runeword and of the jewels in its sockets (truncated toward 0), then 10 less for an ethereal item, at least 0, then the highest with its socketed items; no requirement when 0. The required class is the class the type of the base is restricted to (Amazon bows, spears and javelins, sorceress orbs, necromancer heads, paladin shields, barbarian helms, druid pelts, assassin claws, warlock items…), named in the item language. The API describes them with each item (`DescribedItem.strengthReq`, `dexterityReq`, `requiredClass`); the card of the item shows them (`EF-OBJ-05`).
- **EF-OBJ-02** Below the sheet: the item's size in the inventory, and:
  - for a set piece, a box that lists all the pieces of the set, the number owned and, for each piece, its holders and location (archives included);
  - for a unique, a box that lists all its copies and their holders, the current copy highlighted.
- **EF-OBJ-03** Items have their game image when it exists:
  - for charms, rings, amulets and jewels, the image variant assigned by the game;
  - for uniques and set pieces that do not have the image of their base, their own image.

  Otherwise the item has a pictogram of its type, tinted according to quality.
- **EF-OBJ-04** Status icons in the lists: ethereal, sockets (hovering shows the number of filled sockets), skills of a grand charm, resistances, damage, speeds, life and mana leech, life, mana, gold found, magic find… for charms, jewels, rings and amulets.
- **RG-OBJ-01** Potions are never listed, searched, counted nor exported, anywhere: no row in the lists of a sheet nor in the Items tab, not in the item counts. Their cells remain occupied (EF-MULE). Those of the inventory, the personal stash and the cube of a character are served for its layout only, where they can be selected and moved (RG-DEP-18); those of the belt and of a shared stash are not served (user decisions, 2026-12-13).
- **EF-OBJ-05** Requirements on the item card (user decision 2026-12-12): the card of an item shows every requirement to equip it, in the game's order: the required class (for a class item), then the required dexterity, the required strength (`RG-OBJ-04`) and the required level (`RG-OBJ-02`); a requirement the item does not have is not shown.
- **RG-OBJ-05** Unmet requirements in red (identifier given on 2026-12-13: it was a second `RG-OBJ-03`) (user decision 2026-12-12): on a character's sheet only, a requirement that the wearer does not meet is shown in red, as in the game:
  - for the items of the character, the wearer is the character: its level, its class, and its strength and dexterity with its items for the weapon set displayed (`EF-PERS-08`, `RG-PERS-01`);
  - for the items of the mercenary, the wearer is the mercenary: its level and its strength and dexterity with its items (`EF-PERS-09`); the class is not checked.

  Elsewhere (search results, shared stashes, Transfer tab), no requirement is red.
- **RG-OBJ-04** Required strength and dexterity (the game's rule): those of the base (`reqstr`, `reqdex`), with the "requirements −x %" of the item, of its runeword and of the jewels in its sockets applied (truncated toward 0), then 10 less for an ethereal item (user decision 2026-12-12: this order is a hypothesis to check in the game, see the [roadmap](roadmap.md)), at least 0; the highest of this value and of the requirements of its socketed items. The detail is in [business-rules.md](business-rules.md) ("Requirements"). The strength and dexterity warnings of the move compare with these values (`RG-DEP-08`).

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
- **EF-ETAT-02** Header: a "?" button, next to ⚙, downloads the user guide as a PDF (`D2R-Save-Manager-user-guide.pdf`). The guide is in English only; the French tooltip says so ("Guide utilisateur (PDF, en anglais)").
- **EF-ETAT-03** About (user decision, 2026-12-13): the ⓘ button of the header, next to ⚙, opens an "About" window: the name of the application, its version (that of the status), its licence (Apache-2.0), links to the GitHub repository and to its releases (opened in a new tab), and a sentence saying that the third-party components and their licences are listed in the repository. It closes with its "Close" button, Escape or a click outside.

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

### 4.14 Item move

Moving items between saves, and inside one save: the invariants and the API codes are in [business-rules.md](business-rules.md) ("Item move"), the rules taken from the game in its section "Game rules about items"; the archived working file of the feature, with its decisions and increments, is [roadmap/archive/item-move.md](roadmap/archive/item-move.md) (delivered on 2026-12-13).

- **EF-DEP-01** One or more items are **moved** (never copied: the item leaves its source, it never exists twice, user decision 2026-12-11) from a character, active or archived (equipment, mercenary, inventory, personal stash, Horadric Cube), or from a normal tab of a shared stash, to one of these places of any character or shared stash, the same save included (between the inventory, the personal stash and the cube of a character, or between two tabs of a stash). Three ways: the "Move to…" window (EF-DEP-03), drag and drop in the Transfer tab (EF-DEP-04), and the move buffer, which keeps items aside to drop them later (EF-DEP-05). The moved item is never modified: only its place changes (RG-DEP-14).
- **EF-DEP-02** Picking the items to move: in the item lists of the character and stash sheets, each movable row (RG-DEP-03) starts with a checkbox ("Select for moving" / "Sélectionner pour le déplacement"); in the Transfer tab, a click on an item tile picks or unpicks it. A picked item is outlined in gold (row and tile). The picks are kept from one sheet to another, in the order they were made; when a sheet is read again and a picked item of that owner is no longer there, the whole selection is emptied (the identifiers of the items are order numbers in their file, which a write may change). While at least one item is picked, the pick bar shows the count ("N items selected" / "N objets sélectionnés"), "Unselect all" ("Tout décocher") and "Move to…" ("Déplacer vers…"): on the character sheet below the layout grids, on the stash sheet under its actions, in the Transfer tab above the buffer.
- **EF-DEP-03** "Move to…" window, for the picked items:
  - owner: a single list in three groups, active characters (not mules), mules, shared stashes, archived owners shown as "Bob (Mules)"; then the place, among those the owner has (RG-DEP-04); changing the owner empties the place;
  - the items of the series are always shown as tiles (image, name in its quality colour, owner and container), all **included** at opening; a click on a tile excludes it or includes it again. An excluded item is not moved and stays picked, and gives back to the others the cell or the slot it took;
  - as soon as a place is chosen, a **preview of the series** (RG-DEP-12) draws only that place (its grid, or the equipment doll of the character or of the mercenary, weapon set II when an arriving slot is 11 or 12) with the items already there and the arriving items at their cells or slots of arrival, outlined in cyan; an arriving item can be dragged to another cell or slot of the preview, the preview is then asked again with that choice and the next items are placed after it; the real moves use the cell or slot of each item's preview, so that each item lands where shown;
  - **rearranging the destination** (user decisions, 2026-12-13): an item already at the place can also be dragged to another cell or slot of the preview, to make room. It is not a tile of the series; it moves only when the series is moved with "Move", **before** the arriving items, in the order of the drops (an item dropped again goes last); dropped back on its own place, its rearrangement is cancelled. While a rearrangement exists, a muted note says "Rearranged: the items already there move only when you confirm with “Move”." / "Réorganisation : les objets déjà présents ne seront déplacés qu'en validant avec « Déplacer ».". A rearrangement that the server refuses or warns about is cancelled at once, with "{name}: {message}" in error text above the preview (warnings joined by ", "), cleared at the next drop. The application never moves an item already there by itself. The rearrangements are cleared when the place or the owner changes; including or excluding a tile keeps them; an excluded item of the series that is at the place can be rearranged, and including it again drops its rearrangement. The final toast counts only the arriving items;
  - a refused item, or one with warnings (RG-DEP-08), keeps its tile greyed with its reason under it (the server message; or one line per warning);
  - the "Move" button ("Déplacer") is available as soon as at least one included item is accepted without warning; only those items move. While some included items will not move, a warning (warm colour) says "To be moved ({n} of {total}): {names}" / "À déplacer ({n} sur {total}) : {names}" and "Not moved (left in place, still selected): the greyed tiles, reason underneath." / "Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous.";
  - the movable items are moved one by one in the order of the picks; a moved item leaves the selection; a refusal during the moves stops the series ("Move stopped. {refusal}" / "Déplacement arrêté. {refusal}", the refusal naming the item: "{name}: {message}"), the items moved before it stay moved; at the end, a toast ("{name} moved to {owner}" / "Objet déplacé vers {owner} : {name}", "{n} items moved to {owner}" / "{n} objets déplacés vers {owner}", or "{n} of {total} items moved to {owner}" / "Objets déplacés vers {owner} : {n} sur {total}") and the window closes;
  - every button of the window, of the pick bar and of the buffer panel has a tooltip saying what it does; that of "Move" says why it is unavailable.
- **EF-DEP-04** Transfer tab ("Transfer" / "Transfert", after Items): a help line ("Drag an item onto a cell or a slot to move it; click an item to pick it for “Move to…”." / "Glissez un objet sur une case ou un emplacement pour le déplacer ; cliquez sur un objet pour le choisir pour « Déplacer vers… ».") then the pick bar, the buffer panel and two owner panels side by side, separated by a vertical rule, each empty at opening. Each owner panel has three lists on one row (active characters, mules, shared stashes; an empty list is not shown) that choose its owner, then shows its layout: for a character, the equipment with the mercenary below it, the inventory with the cube below it, the personal stash (RG-DEP-04); for a shared stash, one 10 × 10 grid per normal tab, empty ones included. An item is dragged onto a cell (the hovered cell is its top left cell) or a slot of either panel, from a panel or from the buffer; while dragging, the cells it would take are outlined in white, in red when it would not fit (outside the grid, over another item or the cells of a potion; on a doll, a slot taken or a slot that does not take this kind of item); this is a local check only, the server decides at the drop. Each drop is previewed by the server: accepted without warning, the item moves ("{name} moved to {owner}"); with warnings it does not move and "{name} not moved:" / "Objet non déplacé : {name}" lists them; a refusal shows the server message naming the item. A drop exactly on the item's own place (same owner, place and cell, or slot of the same weapon set) does nothing. After a move, the panels are read again without emptying the grids first, and the item is not moved on screen before the answer (no optimistic move). A column on the right shows the card of the last hovered item (a tile of a layout or of the buffer), with "Hover an item to see its card" / "Survolez un objet pour voir sa fiche" until one is.
- **EF-DEP-05** Move buffer ("tampon" in French), to collect items from several saves and drop them later: an item is put in it with the buffer button at the end of its row (sheets and results of the Items tab; it toggles: on an item already in the buffer it takes it out) or by dropping it on the buffer panel of the Transfer tab; the item stays in its save until it is dropped (RG-DEP-15). An item in the buffer carries a cyan buffer mark on its image and after its name ("In the buffer" / "Dans le tampon"; `×N` on the banner of a group of copies). The buffer panel ("Buffer (N)" / "Tampon (N)") shows its entries as tiles (image, name, owner, container), three rows high, scrolling past that, the same size when empty ("Drag an item here to put it in the buffer." / "Glissez un objet ici pour le mettre dans le tampon."); its frame is outlined in white while an item of a layout is dragged over it. An entry dragged onto a cell or a slot is moved like any item, then leaves the buffer; ✕ takes an entry out; "Empty the buffer" ("Vider le tampon"), after a confirmation ("The items stay in their saves." / "Les objets restent dans leurs sauvegardes."), takes them all out. Putting an item in the buffer, or taking it out, never changes the picks. The buffer actions work while the game runs (RG-DEP-10).
- **EF-DEP-06** Search of the buffer: the option "In the buffer only" / "Dans le tampon uniquement" of the Items tab keeps only the items of the move buffer; it combines with the text and the other filters, the sort, the pages and the counts apply as usual, "Reset filters" clears it, and while it is on the results are read again when an item enters or leaves the buffer.
- **RG-DEP-01** The Horadric Cube stays with its character (user request, 2026-12-12): it moves only between the inventory and the personal stash of its character, or inside one of them. A move to another character (archived or not) or to a shared stash is refused with the message "The Horadric Cube cannot leave its character: only its inventory or its personal stash." ("Le Cube horadrique ne peut pas quitter son personnage : seulement son inventaire ou son coffre personnel."), a move into the cube with "The Horadric Cube cannot be put into itself." ("Le Cube horadrique ne peut pas être placé dans lui-même."); the cube is not worn, so the equipment and the mercenary refuse it too. These refusals apply to every way of moving (drag and drop, "Move to…", from the move buffer) and to each item of a series, whose other items still move.
- **RG-DEP-02** One per inventory (user request and decisions, 2026-12-12): as in the game, the inventory of a character holds at most one unique of each group of the `carry1` column of `uniqueitems.txt`: one Gheed's Fortune, one Annihilus, one Hellfire Torch, and one renewed sunder charm whatever its kind (Renewed Cold Rupture, Renewed Flame Rift, Renewed Crack of the Heavens, Renewed Rotting Fissure, Renewed Bone Break, Renewed Black Cleft share one group). The latent sunder charms and the original ones (without "Renewed") are not limited. Moving a limited charm to an inventory that already holds one of its group is refused with "Only one charm of this kind per inventory: this character already has “<charm>”." ("Un seul charme de ce type par inventaire : ce personnage a déjà « <charme> ».") naming the charm already in the inventory, in the interface language. Moving it inside its own inventory stays allowed; the personal stash, the cube and the shared stashes take any number. In a series, a charm put into the inventory by an earlier item counts, and one taken out of it by an earlier item no longer does. An inventory that already holds several uniques of one group (a state the application never produces, left by the game or an older tool; user decision, 2026-12-12) is reported with a warning on the character sheet and in the Transfer tab, naming the items concerned; nothing is changed in the save.
- **RG-DEP-03** Movable items (user decisions, 2026-12-11): an item moves only from the equipment, the inventory, the personal stash or the Horadric Cube of a character, from its mercenary, or from a normal tab of a shared stash; only these items have a pick checkbox and a buffer button. Refused (`SOURCE_NOT_ALLOWED`), with their message: an item of the belt, held by the cursor, on the ground or stored elsewhere ("An item moves only from the inventory, the personal stash, the cube, the equipment or a tab of a shared stash." / "Un objet ne se déplace que depuis l'inventaire, le coffre personnel, le cube, l'équipement ou un onglet d'un coffre partagé."), an item of a corpse ("An item of a corpse cannot be moved." / "Un objet d'un cadavre ne peut pas être déplacé."), the item of the iron golem ("The item of the iron golem cannot be moved." / "L'objet du golem de fer ne peut pas être déplacé."), a stack of the materials tab ("A stack of the materials tab cannot be moved." / "Une pile de l'onglet des matériaux ne peut pas être déplacée."). The chronicle tab holds no item. A socketed item moves only with the item it is socketed in. Potions are never listed (RG-OBJ-01): they have no pick checkbox nor buffer button; a potion of a grid of a character moves from the layout (RG-DEP-18).
- **RG-DEP-04** Destinations: the inventory, the personal stash, the cube, the equipment and the mercenary of a character, a normal tab of a shared stash; never the belt, the cursor, the ground, a corpse, the materials tab or the chronicle. Places offered by "Move to…": Inventory, Personal stash, Horadric Cube **only for a character that has a cube** in its inventory or its personal stash **and is not a mule** (user decision 2026-12-12, as in the Transfer tab; the server refuses the cube of a character without one: "The character has no Horadric Cube." / "Le personnage n'a pas de Cube horadrique.", `NO_CUBE`, user decision 2026-12-11: the item would be invisible in the game), Equipment **except for a mule**, Mercenary **only for a character that has a mercenary**; for a shared stash, its normal tabs ("Tab N"). In the Transfer tab, the places are the panels of the owner's layout: the equipment except for a mule (user decision 2026-12-12, as in "Move to…") and, when it has one, the mercenary (shown for a mule too), the inventory, the cube only when the character owns one and is not a mule, the personal stash; the normal tabs of a stash. A tab number the stash does not have is refused ("The shared stash has no tab {number}." / "Le coffre partagé n'a pas d'onglet {number}.").
- **RG-DEP-05** Place in a grid (inventory 10 × 4, personal stash 10 × 10, cube 3 × 4, shared stash tab 10 × 10): the cell chosen by dragging, which is the top left cell of the item, or else the **first free cell**, column by column from the left, top to bottom in each column (in a series, the items are packed: RG-DEP-12). The item takes the size of its base in the game tables; the cells of the potions count as taken; inside its own save, the moved item first leaves its own cells. Refusals: "From this cell, the item would go beyond the grid." / "Depuis cette case, l'objet dépasserait de la grille." and "The item would cover a taken cell." / "L'objet recouvrirait une case occupée." (`CELL_REFUSED`), "Not enough room for this item at this place." / "Pas assez de place pour cet objet à cet endroit." (`NO_ROOM`), an item whose size is unknown "The size of this item is unknown: it cannot be placed in a grid." / "La taille de cet objet est inconnue : il ne peut pas être placé dans une grille." (`UNKNOWN_SIZE`).
- **RG-DEP-06** Equipping the character (rules of the game, blocking, `EQUIP_REFUSED`): the slot must accept the type of the item ("This slot does not take this item, which goes on: {slots}." / "Cet emplacement n'accepte pas cet objet, qui va sur : {slots}."; an item that goes on no slot: "This item cannot be equipped." / "Cet objet ne peut pas être équipé.") and be free ("This slot already holds an item." / "Cet emplacement contient déjà un objet."); a two-handed weapon needs the other hand of its weapon set free, except for its quiver, and a barbarian holds a one-or-two-handed sword in one hand ("A two-handed weapon needs the other hand free." / "Une arme à deux mains demande l'autre main libre."); two weapons only for a barbarian, two claws only for an assassin ("Only a barbarian holds two weapons, and only an assassin two claws." / "Seul un barbare tient deux armes, et seule une assassine deux griffes."); arrows only with a bow, bolts only with a crossbow ("Arrows go with a bow, bolts with a crossbow." / "Les flèches vont avec un arc, les carreaux avec une arbalète."); the second weapon set (slots 11 and 12) only for an expansion character ("The second weapon set needs a Lord of Destruction character." / "Le second jeu d'armes demande un personnage de Lord of Destruction."). In "Move to…" the server chooses the slot: the first slot, in the order of the slot numbers (1 to 12), that takes the item by all these rules, the slots taken by the earlier items of the series counting as taken; when none does, the item is refused with the refusal of the first slot that takes its type. A slot chosen by dragging is checked as it is.
- **RG-DEP-07** Equipping the mercenary (user validation, 2026-12-11, from Maxroll, Amazon Basin and DiabloBytes; blocking, `EQUIP_REFUSED`): every mercenary takes any helm (circlets included) and any body armour; the Rogue (Act 1) a bow in its right hand, Amazon bows included, no crossbow nor quiver; the Desert mercenary (Act 2) a spear, polearm or javelin, no Amazon spear nor Amazon javelin; the Iron Wolf (Act 3) a one-handed sword and a shield, not a class shield (paladin, necromancer); the Barbarian (Act 5) a sword, one- or two-handed, in its right hand, or a one-handed sword in each hand, and the barbarian helms. Druid pelts and the items of another class than the mercenary's equivalent class are refused ("Reserved for the {class} class." / "Réservé à la classe {class}."); a mercenary has no neck, ring, belt, boots, gloves nor second weapon set ("The mercenary does not use this slot." / "Le mercenaire n'utilise pas cet emplacement."); an item type it takes nowhere: "The mercenary cannot use this item." / "Le mercenaire ne peut pas utiliser cet objet."; a two-handed weapon needs its other hand free; no mercenary: "The character has no mercenary." / "Le personnage n'a pas de mercenaire.".
- **RG-DEP-08** Warnings when equipping, in this order: the class ("Reserved for the {class} class." / "Réservé à la classe {class}."), the level ("Requires level {required}; the character is level {actual}." / "Demande le niveau {required} ; le personnage est au niveau {actual}.", against the complete required level of the item, `RG-OBJ-02`), the strength ("Requires {required} strength; the character has {actual} (base {base})." / "Demande {required} en force ; le personnage en a {actual} (base {base}).") and the dexterity ("Requires {required} dexterity; the character has {actual} (base {base})." / "Demande {required} en dextérité ; le personnage en a {actual} (base {base})."); none after a refusal. The strength and the dexterity required are the complete requirements of the item, those of its card (`RG-OBJ-04`: requirement percent, ethereal, socketed items; user decision, 2026-12-12). As in the game, they are compared with the **effective** strength and dexterity of the wearer (user requests, 2026-12-12), the warning giving the effective value and the base value: for the character, its points given plus the bonuses of its **active items**: the items it wears on slots 1 to 10 and the charms of its inventory; the other weapon set (slots 11 and 12), the charms of its personal stash or cube and the items of its mercenary do not count. The weapons in use are taken to be those of slots 4 and 5 (hypothesis: the game exchanges the two weapon sets in the save when they are switched, and the active-set field of the save only tells which tab, I or II, is shown; not checked in the game). For the mercenary, the level ("Requires level {required}; the mercenary is level {actual}." / "Demande le niveau {required} ; le mercenaire est au niveau {actual}.", against its level computed from its experience), then the strength and the dexterity ("Requires {required} strength; the mercenary has {actual} (base {base})." / "Demande {required} en force ; le mercenaire en a {actual} (base {base}).", and the same for the dexterity), against the values of its type and level plus the bonuses of the items it wears only (neither the charms nor the items of the character); none of these warnings when its experience is unknown. An active item gives its own strength and dexterity, "+all attributes", the bonuses per character level, those of its runeword, those of the jewels in its sockets, those of the runes and gems in its sockets (by the kind of item: weapon, shield, or helm and body armour; Fal +10 strength, Ko +10 dexterity) and, for a set item, its own set bonuses (shown in green on the item) that the active pieces of its set unlock: by their number (most sets) or, for Civerb's Ward, by the other pieces worn; the bonuses of the whole set come too, its partial bonuses by the number of pieces worn and its full set bonuses with every piece; only the active items count as pieces worn, each piece once, and the mercenary counts only its own pieces. The moved item never counts for its own requirement; an item that a move takes out of the active items (a charm leaving the inventory) no longer counts, and in a series each item is checked with the state left by the items before it. Not counted (limit of the application): whether an active item can be used itself. The server answers warnings without refusing the move; the interface does not move an item with warnings (user decision, 2026-12-11): its tile is greyed in "Move to…", a drop in the Transfer tab moves nothing.
- **RG-DEP-09** Versions: the source save and the destination save (for a shared stash, the destination tab) must be of the same version, otherwise the move is refused: "The two saves are of different versions ({source} and {destination}): the item cannot go from one to the other." / "Les deux sauvegardes sont de versions différentes ({source} et {destination}) : l'objet ne peut pas passer de l'une à l'autre." (`VERSION_MISMATCH`).
- **RG-DEP-10** Game running (user decision, 2026-12-11): while `D2R.exe` runs, every preview and every move is refused (`GAME_RUNNING`), with no way to force it, unlike archiving (RG-ARC-04): the interface opens an alert with a single button, "Diablo II: Resurrected is running" / "Diablo II: Resurrected est lancé", "Quit the game before moving items: the move cannot be forced while the game is running." / "Quittez le jeu avant de déplacer des objets : le déplacement ne peut pas être forcé pendant que le jeu tourne."; in "Move to…", "Move" can be pressed again once the game is closed. Putting an item in the buffer, taking it out and emptying the buffer are allowed (they write no save); dropping an item from the buffer is a move, so refused.
- **RG-DEP-11** Item changed since it was shown: the move carries the fingerprint of the item as it was last read (its bytes without its position); if the item no longer has it, the move is refused and nothing is written: "The item changed since it was shown: rescan the saves, then try again." / "L'objet a changé depuis son affichage : relancez un scan, puis réessayez." (`ITEM_CHANGED`). An item only moved in the game keeps its fingerprint. During a series, the identifiers are recomputed after each move: before each item after the first, the source is read again and the item is found by its fingerprint (identical items are interchangeable); an item no longer there stops the series ("the item is no longer in {owner}" / "l'objet n'est plus dans {owner}").
- **RG-DEP-12** Series: the items of "Move to…" are previewed in their order on a simulated destination, each **accepted** item (warnings included) taking its cells or its slot for the next ones, as the real moves will; a refused item takes no room and does not stop the others (partial move, user request 2026-12-12: the movable items move, the refused or warned ones stay in place and stay picked). The same rule counts the limited uniques of RG-DEP-02 placed or taken out by earlier items. **Packing** (user decisions, 2026-12-13): the items are placed in this order: those whose cell or slot was chosen by dragging first, then the largest first (height, then area, then the order of the picks); the order of the tiles in the window does not change, and the moves are made in the placing order. If an item still finds no room in a grid, the application looks for other cells for the items coming from another save until every item fits (or as many as possible); an item already placed by dragging never moves. Example: a 2 × 3 and a 2 × 4 picked in that order, with one 2 × 4 room and one 2 × 3 room left: both go in.
- **RG-DEP-13** Writing, all or nothing (user decisions, 2026-12-11): a move rewrites one save (inside one file) or two (source then destination); before a save is rewritten, it is copied next to itself as `<file name>.bak` (only the last copy is kept: each move overwrites it); the new content is written to `<file name>.tmp` then renamed over the save; each rewritten save is read back first and must hold exactly the expected items, otherwise nothing is written. A failure leaves the saves as they were: "The move failed; no save was changed." / "Le déplacement a échoué ; aucune sauvegarde n'a été modifiée." (`MOVE_FAILED`), "The saves could not be rewritten; no save was changed." / "Les sauvegardes n'ont pas pu être réécrites ; aucune sauvegarde n'a été modifiée." (`IO_ERROR`); if a rename fails and the saves already rewritten cannot be put back, the message names their safety copies: "The move was interrupted and some saves keep their new content; their original is in their safety copy: {files}" / "Le déplacement a été interrompu et des sauvegardes gardent leur nouveau contenu ; leur original est dans leur copie de sécurité : {files}". An item is never lost nor doubled. One write of the saves at a time (move, archiving, backup copy and git commit wait for each other). The `.bak` and `.tmp` files are neither backed up nor committed (RG-COP-05). After a move, the next scan sees the item at its new place.
- **RG-DEP-14** The moved item is never modified (user decision, 2026-12-11): its bytes are moved as they are, its socketed items and its unique identifier included; only its position changes (mode, page, column, row, body slot).
- **RG-DEP-15** Buffer (user decisions, 2026-12-11): the buffer holds **references**, not items: an item put in the buffer stays in its save until it is dropped, and nothing is lost if the buffer is. The buffer refuses what the move refuses as a source (RG-DEP-03, `SOURCE_NOT_ALLOWED`), a potion (RG-DEP-18, `POTION_NOT_BUFFERABLE`) and the same item twice ("The item is already in the buffer." / "L'objet est déjà dans le tampon.", `ALREADY_IN_BUFFER`). At each read, each reference is looked for in its save, then in the save of the same name of the other archive folders (the character may have been archived since): a reference whose item is no longer there is removed ("Removed from the buffer: {name}. The item is no longer in the saves." / "Retiré du tampon : {name}. L'objet n'est plus dans les sauvegardes."), so is one whose item was modified ("… The item was modified in its save." / "… L'objet a été modifié dans sa sauvegarde."); a reference whose save cannot be read (locked by the game, read error) is kept, unverified ("Not checked: {name} ({file} cannot be read), kept in the buffer." / "Non vérifié : {name} ({file} ne peut pas être lu), gardé dans le tampon.") and cannot be dragged, but can be removed. These messages stay until closed. A change of saves folder makes every reference missing. Identical items without identifier are interchangeable. After a successful drop, the reference leaves the buffer. The buffer is kept in the data folder (`move-buffer.json`).
- **RG-DEP-16** Unreadable saves: a source or destination save that cannot be read entirely is refused ("The save {file} cannot be read entirely: {reason}" / "La sauvegarde {file} ne peut pas être lue entièrement : {reason}", `SAVE_UNREADABLE`); a shared stash with a read error in any tab is refused whole. An owner, an item or an archive folder that does not exist is not found ("Item not found in the save." / "Objet introuvable dans la sauvegarde.", "Shared stash not found: {name}" / "Coffre partagé introuvable : {name}"; `NOT_FOUND`).
- **RG-DEP-18** Potions (user decisions, 2026-12-13, feature "potion images"): a potion of the inventory, the personal stash or the cube of a character is served for the layouts of the character (selectable, with its card: name and type), and moves like any item, by drag and drop or "Move to…", to the inventory, the personal stash or the cube of a character, its own or another (archived or not), with the usual checks (free cells, game running, item changed…). It never goes to a shared stash, where it would no longer be shown: "A potion cannot go to a shared stash: only to the inventory, the personal stash or the cube of a character." / "Une potion ne peut pas aller dans un coffre partagé : seulement dans l'inventaire, le coffre personnel ou le cube d'un personnage." (`POTION_TO_SHARED_STASH`, also for each potion of a series, whose other items still move); a potion is not worn (the equipment and the mercenary refuse it, RG-DEP-06); it does not go into the buffer: "A potion does not go into the buffer: move it from the layout of its character." / "Une potion ne va pas dans le tampon : déplacez-la depuis la disposition de son personnage." (`POTION_NOT_BUFFERABLE`). After the move, the next scan shows it at its new place, still not listed nor counted (RG-OBJ-01). The potions of the belt stay out of reach (RG-DEP-03). In the interface, a potion is drawn in the layouts with its image, has no row, no pick checkbox and no buffer button; it is picked for "Move to…" by a click on its tile in the Transfer tab; a refusal (shared stash, buffer, equipment) is shown like any refused move.
- **RG-DEP-17** Messages: the server gives the reason only; the interface names the item in front of it ("{name}: {message}" / "{name} : {message}", user decision 2026-12-11). Every message is in the interface language; the names of the items in the item language.

## 5. Interface: screens

| Tab / screen | Main content | Requirements |
|---|---|---|
| Characters | folder menu, cards, character or stash sheet | 4.2, 4.3, 4.4, 4.8 |
| Items | search, facets, grouped results, preview, full export | 4.5, 4.6, 4.13 |
| Transfer *(item move)* | two owner panels with their layouts, drag and drop, move buffer, pick bar and "Move to…", item card column | 4.14 |
| Backups | copy and git settings, copy history | 4.9 |
| Scans | scan settings, scan history | 4.1 |
| ⚙ Settings (dialogue) | folder, languages, mule pattern | 4.10, 4.11 |
| ⓘ About (dialogue) | name, version, licence, links to the repository and its releases | 4.10 |

The histories of the Backups and Scans tabs are paginated: 20, 50 or 100 per page, size remembered. They refresh every 5 s as long as the tab is displayed. API errors are rendered in the interface language.

## 6. Non-functional requirements

- **ENF-01 Integrity of the saves**: the application never modifies the content of a save; it reads, moves (archiving) and copies (backup). Only exception, the item move (section 4.14, user decision 2026-12-11): it rewrites only the item lists of the saves concerned (the bytes of the moved item are moved unchanged, only its position changes, and the counts, sizes and checksum that depend on them are corrected; RG-DEP-14), all or nothing, after a safety copy and a read-back check of the result (RG-DEP-13).
- **ENF-02 Security**: the server only listens on `127.0.0.1`. The application has no authentication and no remote access.
- **ENF-03 Responsiveness**: the interface reflects a save written by the game within 2 to 4 seconds during a game. A scan without changes rereads no save.
- **ENF-04 Robustness**: an unreadable save, or a failing copy or git, stops neither the application nor the processing of the other files; the error is recorded in the history.
- **ENF-05 Operation**:
  - the backend starts with the user's session and runs as a single instance per data folder; it stops cleanly on Quit, Ctrl+C or the console closing (until 2026-12-10: "the Windows service restarts after a crash", removed with the service);
  - a reinstallation keeps the settings made in the interface;
  - the uninstaller asks whether to keep the data.
  - the installer lets the user choose the installation folder, updates included; if it differs from the folder of the installed version, that version is uninstalled first, its data kept (2026-12-13);
  - the installer no longer includes git: an information page says that the commit / push of the saves needs Git for Windows installed (2026-12-13).
- **ENF-06 Accessibility**:
  - keyboard navigation in the lists;
  - dropdown lists operable with the keyboard;
  - error text contrast of at least 5.7:1.
- **ENF-07 Quality**: 100% line and branch coverage, mutation tests on the backend (parsers, code that writes to disk, domain and use cases; see [testing.md](../development/testing.md)).
- **ENF-08 Reference volume**: validated on 89 characters and 3,412 items, with no read error.

## 7. Known limitations

- The bonuses of socketed gems and runes are not added to the properties shown for the parent item (they do count in the strength and dexterity of the requirement warnings, `RG-DEP-08`).
- The statistics of a character and of its mercenary leave out passive skills and auras (`RG-PERS-03`).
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
| Item move | `POST /api/items/move/preview`, `POST /api/items/move/preview-series`, `POST /api/items/move`, `GET/POST/DELETE /api/buffer`, `POST /api/buffer/remove`; `GET /api/items?buffered=true` (search of the buffer) |
| Copies | `GET/PUT /api/backup`, `POST /api/backup/run`, `GET /api/backup/runs` |
