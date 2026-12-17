# Business rules and invariants

[← Index](../../llm.md)

Rules the code must always respect: lossless archiving, hidden miscellaneous items, restore from a backup, mules, languages, settings priority, item move, favourite lists; then the rules about items taken from the game (its tables, the save format, outside sources), each with its source. They detail the `RG-…` business rules of the [functional specification](functional-specification.md).

## Archiving

| Rule | Requirement |
| --- | --- |
| A character `Name` is the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… They are moved together. | `RG-ARC-01` |
| The `.fltr` files stay in place. | `RG-ARC-01` |
| No overwriting: a name conflict blocks the whole operation. | `RG-ARC-02` |
| All checks take place before the first move, with rollback on error. | `RG-ARC-03` |
| The move is refused if D2R.exe is running (`GameProcess`: the Windows process list, through `sysinfo`), unless `force` is used. | `RG-ARC-04` |

## Archive folders

(`EF-ARC-01`, `RG-ARC-05`)

- They are the direct subfolders of the saves folder, with Windows-compatible names.
- Only an empty folder can be deleted.
- No other name is reserved: `backup`, kept for the versions set aside by the restores on 2026-12-16, is an ordinary name again (user decision, 2026-12-17).

## Miscellaneous items

(`RG-OBJ-01`, user decisions, 2026-12-14)

### Which items are miscellaneous

An item is a miscellaneous item in two cases (`d2r-core` `codec_tables` `ItemBase.misc_item`, from `MISC_ITEM_TYPES` and `REAL_QUEST_ITEMS`):

- its base type is, or derives from (`itemtypes.txt` `Equiv1` / `Equiv2`, any depth), `poti`, `book`, `scro`, `key`, `bowq`, `xboq`, `tpot` or `play`;
- or its base code is one of the 14 real quest items: `bks`, `bkd`, `xyz`, `j34`, `g34`, `bbb`, `tr1`, `mss`, `ass`, `qey`, `qhr`, `qbr`, `ice`, `tr2`.

The other items of type `ques` are not miscellaneous items: cube, keys of Pandemonium, organs, essences, token, standard, shards, materials of the Ancients.

A magic quiver keeps the base code `aqv` / `cqv`.

### While the setting `showMiscItems` is off

(`d2r-app` `scan::MiscItems::Hidden`)

The scan hides them (`scan::is_hidden`): they are out of `items`, of the search index, of the counts and of the export.

Their cells in the grids are exposed in `hiddenCells`, so that the free-space calculation stays correct (`RG-MULE-01`).

What is served, as full records for the layouts only (`d2r-app` `scan::character_scan`: only the grids and the equipment of the character):

| Hidden items | Served |
| --- | --- |
| of the grids and of the equipment of a character | yes: `CharacterDetail.hiddenItems` |
| of the normal tabs of a shared stash | yes: `StashDetail.hiddenItems` / `hiddenCells` |
| of the belt, of the cursor, stored elsewhere, of a corpse, of the materials tab | no |

### With the setting on

(`MiscItems::Listed`)

Nothing is hidden.

The setting is an input of the scan, like the languages: it enters the fingerprint, so a change scans again.

## Inventory export

(`d2r-app` `export`)

- **What is exported** (`RG-EXP-01`): every indexed item, archived owners included, whatever the search.
- **Hidden items**: the export reads the items of the snapshot, so the hidden items (`RG-OBJ-01`) are left out while the setting `showMiscItems` hides them.
- **Sheet of an item**: `Sheet::of` gives it, or none for the items that are never exported, whatever the setting (user decision, 2026-12-15):
  - the potions (category `Potion`);
  - the throwing potions (`ItemBase.throwing_potion`, a type descending from `tpot`).
- **Other miscellaneous items**:
  - the Horadric Cube included, they fall into "Runes, gems and materials" by their category;
  - a magic or rare quiver goes into the sheet of its quality;
  - the quest potions (`xyz`, `ice`, type `ques`) and the Elixir (`elx`) are not potions for the game: they are exported as materials.
- **Order of recognition** (`RG-EXP-02`): a runeword is recognised first, then a charm (category), then the quality.
- **Rows** (`RG-EXP-03`, `RG-EXP-04`): 14 columns, in the interface language for the labels and in the item language for the item texts.
- **Format**: an unknown format is refused before any scan.

## Item move

Delivered on 2026-12-13, Backlog task TASK-8.

- **Code**: `d2r-app` `item_move` (`move_service`, `buffer`, `save_rewrite`), `d2r-core` `placement`, `move_buffer`, `d2r-save` `item_position`, `graft`, `stash_graft`.
- **User-visible rules**: `EF-DEP-01` to `EF-DEP-06`, `RG-DEP-01` to `RG-DEP-19`.

The whole path of a move, each step detailed in the sections below:

```mermaid
flowchart TD
    A[Move or preview asked] --> B{"Checks, in order<br/>(Check order)"}
    B -- one fails --> R[Refusal with its API code<br/>nothing written]
    B -- all pass --> C{Preview or execution?}
    C -- preview --> P[Destination and warnings returned<br/>nothing written]
    C -- execution --> D{Same fingerprint<br/>as shown?}
    D -- no --> R2[ITEM_CHANGED<br/>nothing written]
    D -- yes --> E[Graft of the bytes, in memory]
    E --> F{Read-back: every list holds<br/>exactly the expected bytes?}
    F -- no --> R3[MOVE_FAILED<br/>nothing written]
    F -- yes --> G[Each save copied to .bak<br/>and written to .tmp]
    G --> H{Every .tmp renamed?}
    H -- yes --> OK[Item moved<br/>library invalidated]
    H -- no --> R4[IO_ERROR: saves put back<br/>from their .bak, library invalidated]
```

### Item id

(Backlog task TASK-49, user decisions 2026-12-16)

An item is named by the identifier the game gives a complete item when it creates it (the 32 bits read by `d2r-save` `Item::identifier`, never changed), written in 8 hexadecimal digits, so that its id does not change when it moves.

| Case | Id |
| --- | --- |
| several items of the saves of the scan hold the same identifier (a duplicated item) | each copy is `<folder>/<name>#<identifier>` |
| its own save holds it twice | `<folder>/<name>#<n>` (its order number) |
| a compact item, which has no identifier | it keeps `<folder>/<name>#<n>` |

Code: `d2r-app` `item_move::item_key::ItemKey`, `scan::item_keys::ItemKeys`, resolved by the facade through the snapshot.

### Compact items

(user decision 2026-12-16, `RG-DEP-19`)

Deduced from the game: the bases with `compactsave` = 1 of `misc.txt`, 109 in version 105, saved with the compact flag, without identifier:

- the 33 runes;
- the 35 gems and skulls;
- the healing, mana, stamina, antidote, thawing and rejuvenation potions, the elixir;
- the scrolls of town portal and identify;
- the 12 quest items of `misc.txt`: scroll of Inifuss, key to the Cairn stones, jade figurine, golden bird, Lam Esen's tome, Horadric scroll, Mephisto's soulstone, book of skill, Khalim's eye, heart and brain, scroll of resistance;
- gold, the torch and the ear.

Two rules:

- they move only inside their own save (`COMPACT_ITEM_STAYS_IN_FILE`, `move_service::check_compact`);
- they never go into the buffer (`COMPACT_ITEM_NOT_BUFFERABLE`).

### A move, never a copy

(`EF-DEP-01`, `RG-DEP-13`)

The item leaves its source and appears at its destination, in one write; it never exists twice nor disappears.

### Graft of bytes

Not a full writer (user decision, 2026-12-11).

- The bytes of the item (its socketed items included) are cut out of the source list and inserted as they are at the end of the destination list, or, inside one list, left in place.
- Only bits 35 to 52 of the item change: mode, body slot, column, row, page.
- Then these are corrected:
  - the item counts of the lists;
  - the size and the checksum of a `.d2s`;
  - the 16-bit size of a tab of a `.d2i`.
- Nothing re-encodes an item: its unique identifier, its properties and its sockets stay as they are (`RG-DEP-14`).
- An item on the ground (longer position) is refused by the graft.

### Check order

(`MoveService::plan`)

1. game running;
2. source save read;
3. item found;
4. source allowed;
5. destination save read;
6. Horadric Cube rules;
7. compact item rule;
8. hidden item rule;
9. version;
10. then the place: no cube, one unique per `carry1` group, size, cell or first free cell, or the equipment rules and their warnings.

The execution then compares the fingerprint (`ITEM_CHANGED`) and only then grafts. A preview writes nothing.

### Game running

(`RG-DEP-10`)

- Every preview, series preview and move is refused (`GAME_RUNNING`, 409), never forced.
- The buffer routes are allowed: they write no save.

### Refusals and their API codes

The messages are in the interface language and give the reason only: the interface names the item (`RG-DEP-17`). Details of the contract: [api.md](../technical/api.md#item-move).

| Code | Status | Cause | Requirement |
| --- | --- | --- | --- |
| `SOURCE_NOT_ALLOWED` | 409 | belt, cursor, ground, stored elsewhere, corpse, iron golem, stack of the materials tab | `RG-DEP-03` |
| `CUBE_LEAVES_CHARACTER`, `CUBE_INTO_ITSELF` | 409 | | `RG-DEP-01` |
| `HIDDEN_ITEM_TO_SHARED_STASH` and, for the buffer, `HIDDEN_ITEM_NOT_BUFFERABLE` | 409 | | `RG-DEP-18` |
| `COMPACT_ITEM_STAYS_IN_FILE` and, for the buffer, `COMPACT_ITEM_NOT_BUFFERABLE` | 409 | | `RG-DEP-19` |
| `VERSION_MISMATCH` | 409 | | `RG-DEP-09` |
| `NO_CUBE` | 409 | | `RG-DEP-04` |
| `UNIQUE_CHARM_ALREADY_IN_INVENTORY` | 409 | | `RG-DEP-02` |
| `UNKNOWN_SIZE`, `NO_ROOM`, `CELL_REFUSED` | 409 | | `RG-DEP-05` |
| `EQUIP_REFUSED` | 409 | | `RG-DEP-06`, `RG-DEP-07` |
| `ITEM_CHANGED` | 409 | | `RG-DEP-11` |
| `SAVE_UNREADABLE` | 409 | | `RG-DEP-16` |
| `NOT_FOUND` | 404 | owner, item, stash tab, archive folder | |
| `BAD_REQUEST` | 400 | a place the save does not have, a slot for a grid, a cell for a slot, an empty series, a malformed identifier | |
| `MOVE_FAILED` | 500 | graft impossible or read-back check failed, nothing written | `RG-DEP-13` |
| `IO_ERROR` | 500 | the rewrite failed; the saves are put back | `RG-DEP-13` |

The codes from `SOURCE_NOT_ALLOWED` to `SAVE_UNREADABLE` are all 409.

Warnings (class, level, strength, dexterity) never refuse a move in the API; the interface does not move an item that has some (`RG-DEP-08`).

### All or nothing and read-back

(`RG-DEP-13`)

1. Each rewritten save is read again in memory before anything is written. It must hold, list by list (every tab of a `.d2i`, materials and chronicle included), exactly the expected bytes, otherwise `MOVE_FAILED`.
2. Then `rewrite_saves` copies each save to `<file name>.bak` (overwriting the previous one) and writes `<file name>.tmp`.
3. It renames the temporary files only once every copy and temporary file is written.
4. A failed rename puts the saves already rewritten back from their `.bak`.

Also:

- a read-only save is refused;
- the library is invalidated as soon as the rewrite was attempted, even if it failed.

### One write at a time

(`RG-DEP-13`, `RG-COP-05`)

`SavesWriteLock` is taken by:

- the move;
- the archiving;
- the backup copy (around the copy of the files);
- the git commit (from `add` to `rev-parse`).

A backup never sees an item twice or not at all between the two renames of a move; a second write waits.

### Series

(`RG-DEP-11`, `RG-DEP-12`)

- `POST /api/items/move/preview-series` places each accepted item on a simulated destination for the next ones, in the order received.
- A refused item takes no room.
- The interface then moves the movable items one by one in that same order, finding each again by its `contentHash` after the previous move.

### Packing of a series

(user decisions, 2026-12-13; increments 9am / 9an)

A choice of the application, not a rule of the game.

**Placing order.** The interface sends the series in its placing order (`ItemMoveDialog` `inPlacingOrder`, choice of the application):

1. the rearrangements of the destination first: items already there dragged elsewhere in the preview, in the order of the drops (increment 9ap);
2. then the items with a chosen cell or slot, in the order of the series;
3. then the others by height descending, then area descending, then the order of the series;
4. an item without a size (width or height 0 or unknown) last.

**Bounded search.** When an item still gets `NO_ROOM` in a grid, the server runs a bounded search (`d2r-core` `placement::packing::pack`):

- how: depth first over the free cells in the game's order, then "not placed"; deterministic; at most 10 000 placements tried, a few milliseconds;
- on what: the items of that grid without a chosen cell that come from **another save** than the destination;
- what keeps its place: the items moved inside the destination save, the chosen cells and the equipment;
- cells left by an item of the destination save: they count as free to the search when the item comes before every item the search moves (the rearrangements of the destination, sent first by the interface: increment 9ao), otherwise as taken, so that the moves stay valid in the order received, which is the order of execution;
- result: the search keeps a placement only if it fits strictly more of these items (ties: the first free cells); it is checked again by the sequential rules (cube, `carry1`…) in the order received.

**Known limit.** A `carry1` charm left out by the search can let a later charm of its group be accepted, on the first free cell, valid only in the order received (very unlikely).

### Horadric Cube

(`RG-DEP-01`)

The Horadric Cube (`box`) stays with its character.

| Move of the cube | Result |
| --- | --- |
| between the inventory and the personal stash of its character, or within one of them | allowed: it moves only there |
| to another character, archived or not, or to a shared stash | refused (`CUBE_LEAVES_CHARACTER`) |
| into the cube | refused (`CUBE_INTO_ITSELF`) |
| to the equipment or the mercenary | already refused: the cube is not worn (`EQUIP_REFUSED`) |
| into the move buffer | allowed: the cube may still be put there, and a move out of the buffer is checked as any move |

These refusals come before the checks of the version and of the place, in every path of the move (preview, execution, preview of a series, hence drag and drop and "Move to…").

### One unique per `carry1` group per inventory

(`RG-DEP-02`)

The inventory of a character holds at most one unique per non-empty `carry1` group of the game's `uniqueitems.txt` (groups listed in [Game rules about items](#game-rules-about-items-from-the-game-data)).

- **Refusal**: a move of a limited unique to an inventory that already holds one of its group is refused (`UNIQUE_CHARM_ALREADY_IN_INVENTORY`, the message naming the charm already held), before the cells.
- **Inside the same inventory**: allowed (the item leaves its own place first).
- **Not limited**: the personal stash, the cube and the shared stashes.
- **In a series**: a charm placed in the inventory by an earlier item counts, and one moved out of it by an earlier item no longer does.

An inventory that already holds several uniques of one group (a state the application does not produce: left by the game or an older tool) is reported, not corrected:

- `GET /api/character` gives `inventoryCarryConflicts`: one entry per group held more than once, with the `ItemRecord.id` of its items in their order in the save, empty when there is none (`d2r-core` `placement::limited_charms::inventory_conflicts`);
- only the character's own inventory counts, not its stash, its cube or its mercenary;
- the character sheet and the Transfer tab show a warning from it.

### Buffer

(`RG-DEP-15`)

The buffer holds references only (`d2r_core::move_buffer::ItemReference`: file, list, byte range, 32-bit identifier, fingerprint, name), kept in `move-buffer.json` of the data folder ([storage.md](../technical/storage.md#move-buffer)).

**Adding an item.**

- It reads the file again at the number the last scan gave the item.
- Before any other check of the item, it refuses one that does not have the game identifier that scan saw (`ITEM_CHANGED`): the save changed since the scan. The item is not looked for elsewhere in the file. From a favourite list, it is reported as not found and the others are added.
- It refuses the sources the move refuses (`SOURCE_NOT_ALLOWED`).
- It refuses a duplicate (`ALREADY_IN_BUFFER`, 409): the same identifier in a file of the same name, or without identifier the same place of the same file.

**Reading the buffer.** At each read a reference is resolved in its file, then in the file of the same name of the other folders (root, then archive folders by name):

```mermaid
flowchart TD
    A[Reference of the buffer] --> B{Does it have<br/>a game identifier?}
    B -- yes --> C[Look in every list of its file,<br/>then of the file of the same name<br/>in the other folders]
    C --> D{A candidate file<br/>holds the identifier?}
    D -- "yes: the first one decides" --> E{Same fingerprint?}
    E -- yes --> F[Found]
    E -- no --> G[Modified: removed with a message]
    D -- no --> H[Missing: removed with a message]
    B -- no --> I[Look for the same fingerprint in the same list,<br/>its recorded place first]
    I -- found --> F
    I -- not found --> H
    C -. candidate file unreadable .-> U[Reference kept, unverified]
```

| Reference | How it is looked for |
| --- | --- |
| with an identifier | in every list of the file; the first candidate file that holds it decides: found if same fingerprint, modified otherwise |
| without identifier | the same fingerprint in the same list, its recorded place first |

- Missing or modified references are removed with a message.
- An unreadable candidate file keeps the reference unverified.
- Socketed items are never looked for alone.

### Fingerprint

(`contentHash`, `d2r_core::move_buffer::content_hash`; `RG-DEP-11`, `RG-DEP-15`)

FNV-1a 64-bit of the bytes of the item without its position bits (35 to 52), so an item only moved in the game is not seen as modified.

## Other rules

- **Favourite lists** (Backlog task TASK-26, user decisions 2026-12-16 and 2026-12-17; `d2r-app` `favourites` (`favourites_service`, `favourite_items`), `d2r-infra` `json_favourites_store`; user-visible rules: `EF-FAV-01` to `EF-FAV-06`, `RG-FAV-01` to `RG-FAV-07`):
  - **an entry is a game identifier** (user decision, 2026-12-16): a list holds precise items, each entry keyed by the 32-bit identifier the game gives a complete item when it creates it (TASK-49, see "item id" above), in 8 lower-case hexadecimal digits; never by a place, a file or a description to match. An item moved, in the game or by the application, stays the same entry; an item traded away or destroyed is not found any more but stays in its list (`RG-FAV-03`). An entry is only a reference: the same identifier may be in any number of lists (user decision, 2026-12-17), each list seeing the same copies and refreshed alike, and removing it from one list leaves it in the others. Source: deduced from the game (the identifier never changes while the item lives);
  - **compact items cannot be favourites** (`COMPACT_ITEM_NOT_FAVOURITE`, user decision 2026-12-16): without a game identifier (the `compactsave` bases of `misc.txt`, see "compact items" above), a list could not find the item again. Source: deduced from the game;
  - **hidden items cannot be favourites** (`HIDDEN_ITEM_NOT_FAVOURITE`, user decision 2026-12-17, like the buffer): a miscellaneous item (`RG-OBJ-01`) while `showMiscItems` is false is refused; the list is looked for first (an unknown list is not found whatever the item), then the item is checked in the order: known in the last scan (among the listed and the hidden items served to the layouts), compact, hidden. An entry added while the setting was true stays in its list; while the setting hides it, it has no copy (the copies are the **listed** items only) and is shown as not found;
  - **the entry keeps a snapshot** (user decision, 2026-12-17): name, base name, quality, base code, category, image variant, unique and set item ids and inventory size of the item, as the scan described it, so that an entry without copy is still shown by its name and its image. Adding an identifier already in the list changes nothing;
  - **snapshot and last location refreshed after each scan** (user decisions, 2026-12-17: "update the favourite, we must always know where the item is", then "update the favourites after each scan"): each scan of the saves (start, timer, game running, manual, after an archiving, a move or a change of settings; `RecordedScans::after_each_scan`, after the scan is recorded in the history) takes again, for every entry that has a copy, its snapshot from its **first copy** in scan order, in the item language of the scan, and its **last known location** (`lastSeen`: owner kind, identifier and name, archive folder, location key, cell or slot) from where that copy lies; an entry without copy keeps both as they are (`lastSeen` absent until a scan finds it). Only a list whose entries changed is written; a failed write is logged and does not fail the scan, the next scan trying again. The answered lists show the same refresh, computed on the snapshot of the request;
  - **copies through the last scan**: the copies of an entry are the listed items of the snapshot of the last scan that hold its identifier, in the order of the scan (the order of the indexed items of the snapshot: the active saves before those of the archive folders); none = not found, several = a duplicated identifier (`ItemRecord.duplicateId`), each copy shown. Nothing is resolved from the saves at the request: an item moved since the last scan is found again once the saves are scanned;
  - **put in the buffer** (user decisions, 2026-12-16): the first copy of each entry, in the order of the list, is added to the current buffer in one write, after what it holds (`BufferService::add_items`); a copy already in the buffer is skipped (`alreadyInBuffer`); a copy that the buffer refuses (a source the move does not take, `RG-DEP-03`; a save that cannot be read…) is reported with the entries without copy (`notFound`), the reason not detailed; an entry with several copies takes the first one in scan order and is reported (`firstCopyOnly`); the list itself is never changed; allowed while D2R runs (no save is written). Only a failure to write the buffer fails the whole action, and then nothing is added;
  - **list names** (user decisions, 2026-12-17): the Windows rules of a single-level file name (`d2r_core::save_files::validate_windows_name`: trimmed of its Unicode whitespace, 1 to 80 UTF-16 units, no character Windows forbids (`<>:"/\|?*` and the control characters), no leading or trailing dot, not a device name `CON`, `PRN`, `AUX`, `NUL`, `COM0`–`COM9`, `LPT0`–`LPT9`), since each list is the file `<name>.json`; unlike an archive folder, `backup` is accepted (it reserves nothing here). Names are unique **regardless of case** (Unicode lower case), the names of the list files that cannot be read included (such a file is never overwritten); a rename may change the case only. Lists are sorted by name regardless of case;
  - **a list is found regardless of case** by every action (`Runes`, `runes`); a deleted list deletes its file only, never an item of the saves; an entry is removed by its identifier, compared regardless of ASCII case (`F4A3BC82` removes `f4a3bc82`).
- **Mules**: a character whose name matches `muleRegex` (case-insensitive, `^(Mule|Toto)` by default; empty = no mules) (`EF-MULE-01`).
- **Saves backup** (`d2r-app` `backup`):
  - the whole saves folder, archive subfolders included, is copied to `<backup folder>/YYYYMMDD` (today's local date); hidden folders (`.git`…) are ignored (`EF-COP-01`) ;
  - a file is copied only if it is missing from the backup, or if its size or date differs (one-second tolerance); the original date is kept (`RG-COP-01`) ;
  - nothing is ever deleted: a file that has disappeared from the saves stays in the day's backup (`RG-COP-02`) ;
  - the safety copies (`*.bak`) and the temporary files (`*.tmp`) of the item move are left out, whatever the case of their extension (`d2r-app` `backup::is_left_out`, applied by `FsBackupTarget`): neither copied nor committed (`RG-COP-05`) ;
  - the versions set aside by a restore are in the data folder, outside the saves: neither copied nor committed (`RG-COP-06`, `RG-RST-04`) ;
  - copy to `<file>.d2rtmp` then rename: no truncated file; if the copy or the rename fails, the `.d2rtmp` is deleted, and if it cannot be, the failure reason says so, in the interface language ("<file>: <reason>; temporary file not deleted: <file>.d2rtmp (<reason>)", in French "<fichier> : <raison> ; fichier temporaire non supprimé : <fichier>.d2rtmp (<raison>)") (`RG-COP-03`) ;
  - an entered path (saves folder, backup folder, SSH key) is used as typed, trimmed of the Unicode whitespace (no-break spaces included; control characters are kept), and the setting keeps the text as entered (`RG-REG-02`) ;
  - the backup folder is absolute and never inside the saves folder (the scan would see archive folders there): refused when saving, and checked again at every backup (`RG-COP-04`) ;
  - backups do not overlap (`BackupService` holds a lock during a backup) (`RG-COP-04`) ;
  - triggers: startup (`backupOnStartup`), game (`GAME_START` at launch, `GAME` every N minutes, `GAME_STOP` at close; checked every 15 s, only if N > 0), daily (`DAILY`, at `backupDailyTime`, local time, always kept as `HH:mm`: a time typed `7:05`, in the interface, in `settings.json` or in the configuration, becomes `07:05`), `MANUAL` (button, even with backups disabled). Nothing automatic while `backupEnabled` is false or the folder is empty (`EF-COP-02`).
  - git (`backupGit`, `d2r-app` `git_sync`): only if automatic backup is enabled (`Backup::git_active` = `backupEnabled && backupGit`, `MANUAL` included); after each backup, even if it failed, if the saves folder is in a git repository (`git rev-parse --show-toplevel`, the folder may be a subfolder of the repository): `git add --all -- . ":(exclude,icase)*.bak" ":(exclude,icase)*.tmp"` then, if there are staged changes in that folder (`git diff --cached --quiet` with the same paths), `git commit -m <message> -m "D2R Save Manager (<trigger>)" -- . ":(exclude,icase)*.bak" ":(exclude,icase)*.tmp"` (only that folder is committed, without the safety copies and temporary files of the item move, `RG-COP-05`; the `.gitignore` and the configuration of the repository are never touched, and a `.bak` already tracked keeps its last committed version); then `git push` if the branch tracks a remote branch and has commits ahead (`@{u}..HEAD`), which retries a push that failed. The machine's `git` command, or the one of `D2R_GIT` (Git for Windows, installed by the user: the Windows installer does not include it since 2026-12-13), with its configuration and credentials, without a terminal (`GIT_TERMINAL_PROMPT=0`, closed input, `LC_ALL=C`), detached from the console, stopped with its child processes after 60 s (push: 180 s). Every call receives `-c safe.directory=*` (the saves folder may belong to another account: otherwise "dubious ownership") and `-c core.autocrlf=false` (Git for Windows enables `autocrlf` by default in its system configuration; the save files are never transformed). Fallback identity: if `git config user.email` returns nothing in the repository, the commit is made with `-c user.name=D2R Save Manager -c user.email=d2r-save-manager@localhost`; otherwise the configured identity is kept. SSH key (`backupGitSshKey`, path used as typed): empty = the machine's ssh, and the push then runs with `GIT_SSH_COMMAND=ssh -o BatchMode=yes`, so that a passphrase or an unknown host key makes it fail at once instead of waiting for the time limit, unless the user chose their own ssh (`GIT_SSH_COMMAND` in the backend's environment, or `core.sshCommand` of the repository, asked just before the push; user decision 2026-12-10); when set, every git process receives `GIT_SSH_COMMAND=ssh -i '<key>' -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='<data folder>/known_hosts'` (paths with `/`, between apostrophes, inner apostrophe written `'\''`); if the key file does not exist, the result is `ERROR` "SSH key not found: <path>" ("clé SSH introuvable : <chemin>" in French) without launching git. Message: template `backupGitMessage` (`{date}` dd/MM/yyyy, `{time}` HH:mm:ss, local time, `{trigger}` label of the trigger in the interface language), by default the message of the interface language (`D2R backup of {date} at {time} ({trigger})` in English, `Sauvegarde D2R du {date} à {time} ({trigger})` in French, `git.defaultMessage` of the translation files); empty = default; when the interface language changes, a message still equal to the default of the former language becomes the default of the new one, and on loading the settings a message equal to the default of another language becomes the default of the current one (in memory: `settings.json` follows at its next write); a custom message is never touched; `GET /api/backup` serves the default of the interface language as `defaultGitMessage`; a single line of at most 200 characters, otherwise refused. Result in the backup record: `NOTHING`, `COMMITTED` (no remote branch), `PUSHED`, `ERROR` (with the commit if it was created); a failed commit or push does not mark the backup itself as failed, it is logged (WARN `Git (<trigger>): <message>`) (`EF-GIT-01`, `EF-GIT-03`, `RG-GIT-01`).
- **Restore from a backup** (user decisions, 2026-12-16; Backlog task TASK-14; `d2r-app` `backup::restore` (`RestoreService`), errors `backup::restore_error::RestoreError`; `EF-RST-01`, `RG-RST-01` to `RG-RST-07`, `RG-RST-05` withdrawn):
  - one character of a dated backup (`<copies folder>/AAAAMMJJ`), all its files (`RG-ARC-01`: the regular files of its name with a character extension, `.d2s` among them), at the top of the backup or in one of its archive folders; the shared stash is not restored (`EF-RST-01`);
  - **check order**, nothing written before every check passed: `D2R.exe` running (`GAME_RUNNING`, never forced, `RG-RST-01`); the day (`BackupNotFound`, `NOT_FOUND`: eight ASCII digits forming a valid date, and its folder exists), the folder name (`BAD_REQUEST`, the rules of `RG-ARC-05`), the character at that place of the backup (a `.d2s` of its name, case ignored; `NOT_FOUND`); the saves folder (`NOT_FOUND`); the characters of that name in the saves; the set-aside folder; the stray files (user decision, 2026-12-16);
  - **characters of that name** in the saves: a `.d2s` regular file whose base name equals the name regardless of case (the comparison of the archiving), at the top of the saves and in each archive folder (`is_archive_folder`). More than one: refused, the message naming their folders, the active characters first, then the archive folders by name (`FILE_EXISTS`, the code of a name conflict, like an active homonym of the archiving; `RG-RST-03`). Exactly one: the target folder is where it is. None: the folder the character had in the backup, created if missing (choice of the orchestrator, 2026-12-16, to confirm by use; `RG-RST-02`);
  - **the current character set aside**: all its files go into `<data folder>\set-aside\YYYYMMDD\<Name>-HHMMSS\` (user decision, 2026-12-17), at the local date and time of the restore (the clock of the machine), the folders created if missing; `<Name>` is the name asked. They are copied, then each copy is read again and compared with its original (`SetAsideCopyDiffers`, `IO_ERROR`, nothing changed), and only then are the originals deleted: never a rename, since the data folder and the saves may be on different drives. That folder already there refuses the restore (`FILE_EXISTS`). The result gives its full path (`setAside`: `C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012`). Nothing deletes these versions, except the user (or the uninstaller, when the user accepts the deletion of the data) (`RG-RST-04`);
  - **no overwriting**: a file of the target folder named like a file of the backup and not one of the current character's (a key file left without its save, a folder of that name) refuses the restore before any write (`FILE_EXISTS`); the copy itself never overwrites (`SaveWriter::copy_new_file`: `<to>.tmp` then a rename, the original date kept). The backup is only read (`RG-RST-06`, `RG-COP-02`);
  - **writes**, in this order: the target folder (if missing), the set-aside folders (if missing), the copies of the current files into them, their check, the deletion of the originals, then the copies of the files of the backup; **all or nothing**: if a write fails, every write done is undone, the last first (restored files deleted, originals put back, set-aside copies and folders created deleted); what cannot be undone is logged as an error and the rest is still undone; the error is then `IO_ERROR` ("Restore interrupted ({reason}), files put back"). A set-aside copy is deleted by the undo only if its original is back with the same content; otherwise it is kept and the error says where (`InterruptedSetAsideKept`, `IO_ERROR`) (`RG-RST-07`);
  - one write of the saves at a time: the restore holds the `SavesWriteLock` from its first check to its last write; the library of the saves is invalidated once a write was attempted (success or failure), never after a refusal; one info log line per restore (`<Name> restored from the backup <day> into <folder or (active)>[, the current one set aside in <path>]`).
- **Settings priority order**: `settings.json` wins over environment variables, which win over defaults. For the saves folder only, `D2R_SAVES_DIR` wins over `settings.json`, which wins over the automatic detection of `Saved Games/Diablo II Resurrected` (`RG-REG-01`).
- **Monster names** (description functions 22 and 23, stat 155 "Reanimate as"): `monstats.txt` is not bundled; the description (`d2r-core` `describe::stat`) only knows the monsters that game items carry (index 1: "Returned" / "Ranimé", read from the game on 2026-12-08). An unknown index is displayed as `#<index>`. The texts stay those of the game's language files ("Reanimate as", lower case), even if a website displays something else (`EF-OBJ-01`).
- **Properties of an item with its socketed items** (`EF-OBJ-01`; `d2r-core` `describe::described_item`, D2R behaviour; user decision, 2026-12-14): the properties of an item are those of the item, of its runeword, of the complete items in its sockets (jewels: their saved stats) and of the runes and gems in its sockets (`gems.txt`, by the kind of the item: weapon, shield, other; the same rule as the statistics, see "Active items" below), merged into one list, identical stats summed (a Harlequin Crest at 50 % magic find with a Perfect Topaz shows 74 %; a runeword shows the bonuses of its runes). Each socketed item is still described on its own (a jewel keeps its own properties). The search and the export use these properties.
- **Status icons of the statistics** (`EF-OBJ-04`; `d2r-core` `describe::badges`, field `DescribedItem.badges`; deduced from the game texts by the front end until 2026-12-17, from the statistics of `itemstatcost.txt` since):
  - only on charms (`cm1`, `cm2`, `cm3`), jewels (`jew`, `cjw`), rings (`rin`) and amulets (`amu`); the skill tab (stat 188) only on a grand charm (`cm3`);
  - one icon per statistic, the first line of each; a line with a negative number shows none, nor does a statistic per level;
  - the value is the one of the property line, so it counts the socketed items like the line; resistances that the game groups into one line ("All Resistances") give one icon, as do equal minimum and maximum enhanced damage (different ones give none); minimum and maximum damage described in one line ("Adds 1-2 damage") give none; poison damage gives the total over its duration, or a range;
  - order: skill tab, then the statistics in the order of `BadgeStat`, then the resistances in the order of the properties.
- **Required level** (`d2r-core` `describe::required_level`, rule of `ITEMS_GetRequiredLevel` as reconstructed by D2MOO; tables `magicprefix.txt`, `magicsuffix.txt`, `automagic.txt` (row = saved number − 1), `skills.txt` `reqlevel`): the required level is the game's own: magic, the highest of its prefix, suffix and automagic affix; rare, of its affixes and its automagic affix; crafted, its highest affix + 10 + 3 per affix, at most 98; unique and set, the level of their row; then the highest with the base, each socketed item (same rule) and each skill carried (its level; +6 for a skill of any class; **known limit**: the game adds these 6 levels only when the skill is not of the wearer's class, so an item of the wearer's own class can be counted as unusable by up to 6 levels too many in the statistics, see "Active items"), plus the stat "required level +x", at least 0. An affix counts its general level, never the lower level of its own class (`RG-OBJ-02`).
- **Required strength and dexterity** (`d2r-core` `describe::required_attributes`, `DescribedItem.strengthReq` / `dexterityReq`; `weapons.txt` / `armor.txt` / `misc.txt` `reqstr`, `reqdex`; `itemstatcost.txt` stat 91 `item_req_percent`; choice of the orchestrator, 2026-12-12, following the game): the requirement of the base, plus `requirement × percent / 100` truncated toward 0 (the C integer division of the game: the Reaper's Toll, a Thresher of 152 / 118 at −25 %, requires 114 strength and 89 dexterity, as the game shows), the percent being the sum of the stat 91 of the item, of its runeword and of the items in its sockets (a socketed jewel "Requirements -15%" lowers its holder: its stats join those of its holder, D2R behaviour); then 10 less for an ethereal item, **after** the percent (deduced from the game: an ethereal Reaper's Toll requires 104 / 79, not 107 / 81; not checked in D2MOO); at least 0; then the highest with the requirements of its socketed items (same rule; no socketable item of the game has one). 0 is shown as no requirement (`RG-OBJ-03`). The strength and dexterity warnings of the move use the same values (`RG-DEP-08`, see "Requirements" below).
- **Required class** (`itemtypes.txt` `Class` of the type of the base, through `CLASS_CODES`; `d2r-core` `placement::equipment::required_class_id`, `DescribedItem.requiredClass`): the class identifier (as `CharacterInfo.classId`) and its name in the item language, from the strings of the game (`Amazon` … `Warlock` of `ui.json`, `skills_and_classes::class_name`); none for a type without a class (`RG-OBJ-03`).

## Game rules about items (from the game data)

Rules about items that the application takes from the game: from its data tables (embedded in the binary, `backend/crates/d2r-save/donnees/` and `backend/crates/d2r-core/donnees/`; `hireling.txt` and `automagic.txt` extracted from a copy of the archives of D2R 3.4.95032; `gems.txt`, `properties.txt` and `experience.txt` converted from blizzhackers/d2data, MIT, commit `85b25c06`, see "Active items" and "Experience of a character"), from the save format (established on the reference saves of `backend/testdata/saves/`), or from outside sources when the data hold no rule. Each rule gives its source: a table and its columns, "save format", "D2R behaviour" (what the game does, not written in a table) or "outside sources". A rule that is a decision of the application, not of the game, says so.

- **Item bases** (`weapons.txt`, `armor.txt`, `misc.txt`, read in this order, the first row of a code wins; `d2r-core` `codec_tables`, `d2r-save` `codec_tables`): the type of an item (`type`), its name (`namestr`), its tier (`normcode` / `ubercode` / `ultracode`: normal, exceptional, elite), its required level (`levelreq`), strength and dexterity (`reqstr`, `reqdex`; empty, negative or invalid = 0), two-handed (`2handed`) and held in one hand by a barbarian (`1or2handed`), its size in a grid (`invwidth` × `invheight`, `DescribedItem.invWidth` / `invHeight`), whether a quantity is saved (`stackable`), quest items (`quest`, `questdiffcheck`).
- **Item types** (`itemtypes.txt`, tree by `Equiv1` / `Equiv2`): the category of an item is the first of `rune`, `gem`, `jewl`, `char`, `ring`, `amul`, `helm`, `tors`, `shld`, `glov`, `boot`, `belt`, `weap`, `poti`, `misc` its type descends from (`misc` otherwise); the families used by the rules below are the descendants of a type (`weap` weapons, `h2h` claws, `bow`, `xbow`, `bowq` arrows, `xboq` bolts, `misl` arrows and bolts, `char` charms, `scro` / `book` scrolls and tomes, and the mercenary families `helm`, `tors`, `bow`, `spea`, `pole`, `swor`, `shld`); `Class` restricts a type to a class (a code of `CLASS_CODES`, the order of the class identifiers of the saves: `ama`, `sor`, `nec`, `pal`, `bar`, `dru`, `ass`, `war`; Amazon bows, spears and javelins, voodoo heads, auric shields, primal helms, pelts, claws…).
- **Grids** (D2R behaviour; `d2r-core` `placement::Grid`): inventory 10 × 4, personal stash 10 × 10, Horadric Cube 3 × 4, normal tab of a shared stash 10 × 10. An item covers `invwidth` × `invheight` cells from its top left cell (column, row from 0); the first free cell is searched column by column from the left, top to bottom in each column (`RG-DEP-05`; given in the code as the game's order, not checked in the game). Hidden items, never listed, still take their cells (`RG-OBJ-01`, `RG-MULE-01`); an item whose base is unknown or of size 0 takes one cell where it lies, and cannot be moved (`UNKNOWN_SIZE`; a choice of the application). The free room of mules packs each size from the top left corner (`RG-MULE-01`).
- **Where an item lies** (save format; `d2r-save` `item`, `d2r-core` `scan_labels::character_location`): mode on 3 bits (0 stored, 1 equipped, 2 belt, 3 ground, 4 cursor, 5 to 7 other); a stored item is placed by its page (0 inventory, 3 cube, 4 personal stash, anything else "other") and its column and row; an equipped item by its body slot (1 to 12), the game writing its column equal to its slot, row 0 and no page, and a stored item with body slot 0; the position is bits 35 to 52 of every item in every version 97 to 105 and every format (complete, compact, ear), except on the ground (16-bit coordinates). The lists of a `.d2s` (each after `JM` and a 16-bit count of its top-level items): the character, its corpses, its mercenary (only for an expansion character that has one) and its iron golem; the items of a list are contiguous and each one starts and ends on a byte boundary, its socketed items following it. Size of a `.d2s`: `u32` at offset 8; checksum: `u32` at offset 12, over the whole file with its own four bytes counted as zero, rotating the sum one bit to the left then adding each byte. The values of `location` and the slot numbers: [data-model.md](../technical/data-model.md#itemrecord).
- **Equipment slots** (`itemtypes.txt` `BodyLoc1`, `BodyLoc2`; `d2r-core` `placement::equipment`): the slots that take a type are those whose code is in `BodyLoc1` or `BodyLoc2`: `head` 1, `neck` 2, `tors` 3, `rarm` 4 and 11, `larm` 5 and 12, `rrin` 6, `lrin` 7, `belt` 8, `feet` 9, `glov` 10 (`DescribedItem.equipSlots`); so a shield goes in either hand, a ring on either ring slot. Slots 11 and 12 are the hands of the second weapon set, which only an expansion (Lord of Destruction) character has (D2R behaviour) (`RG-DEP-06`).
- **Hands** (D2R behaviour, with the columns above; `check_hands`): a two-handed weapon (`2handed`) needs the other hand of its weapon set free, except for its quiver, but a barbarian holds a `1or2handed` sword in one hand; two weapons (both `weap`) only for a barbarian, two claws (both `h2h`) only for an assassin, a claw and another weapon never; arrows (`bowq`) only with a bow (`bow`), bolts (`xboq`) only with a crossbow (`xbow`): these two pairs are written in the code (`placement::equipment` `EquipmentTypes.quivers`, the descendants of each type in `itemtypes.txt`), the same pairs as the `Shoots` / `Quiver` columns of `itemtypes.txt`, which are not read. An item of the other hand whose base is unknown does not block (a choice of the application) (`RG-DEP-06`).
- **Class items** (`itemtypes.txt` `Class`, compared through `CLASS_CODES`, the class codes in the order of the class identifiers of the saves): an item of a class type equipped on another class is a warning for a character, a refusal for a mercenary unless it is its equivalent class (`RG-DEP-07`, `RG-DEP-08`).
- **Requirements** (`RG-DEP-08`): the required level is the game's complete rule (`RG-OBJ-02`, see "Required level" above); the strength and dexterity requirements of the warnings are the complete requirements of the item, the values of its description (`DescribedItem.strengthReq` / `dexterityReq`: requirement percent, then 10 less when ethereal, the highest with its socketed items; see "Required strength and dexterity" above; user decision, 2026-12-12; `check_equip` computes them from the item by `describe::required_attributes`, the single place of the rule), and the `required` field of the warnings carries that value. They are compared, as the game does (D2R behaviour), with the **effective** strength and dexterity of the wearer (user requests, 2026-12-12; `d2r-core` `placement::attributes`, read by `check_equip`; `EquipWarning::Strength` / `Dexterity` and `MoveWarning` give `actual`, the effective value, and `base`): its base values (character: stats 0 and 2 of the `.d2s`, the points given; mercenary: see "Mercenaries" below) plus the stats of its active items that it can use (see "Active items" below: an item whose requirements it does not meet, its own included, does not count), never below 0. The moved item is out of the save checked (it left its place, or comes from another file), so it never counts for itself; in a series each item is checked on the save left by the previous ones. The class, level, strength and dexterity do not refuse a move in the API, they are warnings (user decision, 2026-12-11); the interface does not move an item with warnings.

### Active items

The active items are the items whose stats a wearer receives.

Sources: save format and `itemstatcost.txt`; D2R behaviour. Code: `d2r-core` `placement::attributes`.

```mermaid
flowchart TD
    A[Items of the wearer] --> B[Active items:<br/>worn items, and inventory charms for a character]
    B --> C{Can the wearer use it?<br/>level, class, strength, dexterity}
    C -- no --> D[Dropped: gives nothing]
    C -- yes --> E[Counted item]
    E --> F[Its own stats, its runeword,<br/>the jewels, runes and gems in its sockets]
    E --> G[Its own set bonuses,<br/>by the pieces counted]
    E --> H[Bonuses of the whole set,<br/>by the pieces counted]
    F --> T[Totals of the wearer]
    G --> T
    H --> T
```

#### Which items are active

| Wearer | Active | Not active |
| --- | --- | --- |
| Character | the items worn on slots 1 to 10, and the charms (category `char`) stored in its inventory (page 0) | the other weapon set (slots 11 and 12), the charms of its personal stash or its cube, the items of its mercenary |
| Mercenary | the items it wears | |

These are choices of the orchestrator, 2026-12-12, following the game.

**Hypothesis** (not checked in the game): the save keeps the weapons in use on slots 4 and 5, the game exchanging the two sets when they are switched. The active-set field of the `.d2s` header (offset 16) is not read, as it would only tell which tab, I or II, is shown.

#### The stats counted on an active item

- its own (`stats`), its runeword's (`runeword_stats`) and those of the complete items in its sockets (jewels);
- strength (stat 0) and dexterity (2), "+all attributes" being saved as these stats;
- `item_strength_perlevel` / `item_dexterity_perlevel` (220, 221, `op param` 3): the values of the active items added, × the level of the wearer / 8, rounded down.

#### Own set bonuses of a set item

Source: `setitems.txt` `aprop1a` to `aprop5b`, saved with the item as one list per bit of a 5-bit mask, `Item.set_bonus_mask` / `set_bonus_stats` (save format).

They count when the active pieces unlock them, by `setitems.txt` `add func` (D2R behaviour, as the game data guide describes the column):

| `add func` | The list `n` counts | Rows |
| --- | --- | --- |
| 2 | with `n + 1` pieces of its set worn | 95 |
| 1 | with the `n`-th other piece of its set worn, in the order of their `*ID` | Civerb's Ward only: the Icon, then the Cudgel |
| 0 or empty | never | 45 |

For `add func` 1, this mapping of a list to a piece is a **hypothesis**, consistent with the item's description in the game.

The pieces worn are the set items (`*ID` of `setitems.txt`, set by `set`) among the active items, each piece once: a piece in the other weapon set, in a grid or worn twice counts once or not at all.

#### Runes and gems in sockets

The runes and gems in sockets (compact items without stats) give the properties of their row of `gems.txt` (`code`), in the columns of the kind of the item whose socket they fill (D2R behaviour):

| Item whose socket they fill | Columns of `gems.txt` |
| --- | --- |
| a weapon (category `weap`) | `weaponMod1Code` to `weaponMod3Code` |
| a shield (`shld`) | `shieldMod1Code` to `shieldMod3Code` |
| otherwise (helms and body armours) | `helmMod1Code` to `helmMod3Code` |

Each comes with its `…Param`, `…Min` and `…Max`.

Examples: Fal `r19` +10 strength, Ko `r18` +10 dexterity in every kind; no gem gives strength or dexterity.

#### Bonuses of the whole set

Source: `sets.txt`, row `index` = `set` of the pieces.

They come with the number of distinct pieces of that set among the active items:

| Pieces | Columns of `sets.txt` |
| --- | --- |
| 2 to 5 pieces | `PCode2a` to `PCode5b` (with `PParam…`, `PMin…`, `PMax…`) |
| every piece of the set (`setitems.txt` rows of the same `set`) is worn | `FCode1` to `FCode8` (`FParam…`, `FMin…`, `FMax…`) |

The mercenary counts only its own pieces.

#### From a property code to stats

A property code becomes stats through `properties.txt` (`code`; `func1` to `func7`, `stat1` to `stat7`, the stat found by its name, `Stat` of `itemstatcost.txt`).

**Value of each stat.**

| Function | The stat takes | Example |
| --- | --- | --- |
| in general | the value of the property (its minimum: the tables read give a fixed value, but for a range of damage) | |
| 16 | its maximum (a maximum damage) | `dmg-fire` of Ral, 5 to 30, gives `firemindam` 5 and `firemaxdam` 30 |
| 17 | its parameter (a value per character level) | `str/lvl`, `dex/lvl`; the length of `dmg-pois`, `dmg-cold` |

**Parameter of each stat** (the layer of the stat).

| Function | Parameter | Example |
| --- | --- | --- |
| 21 | the `val1` to `val7` of the row | `item_addclassskills` of `ama` 0 … `sor` 1 … `war` 7, `item_elemskill` of `fireskill` 1 |
| 10 | the parameter of the property | `skilltab`, `item_addskill_tab` |
| 22 | the parameter of the property | `oskill` `item_nonclassskill`, `aura` |
| otherwise | 0 | |

- Bug fixed on 2026-12-15: every stat had the parameter 0, so the full set bonus "+3 to Sorceress Skill Levels" of Tal Rasha's Wrappings, `FCode2` `sor`, counted as Amazon skills, and the `oskill` of Trang-Oul's Avatar as skill 0.
- A parameter of `sets.txt` that is not a number names a skill by its `skill` in `skills.txt` (`PParam2b` `Fire Ball` of Trang-Oul's Avatar: 47), otherwise it is 0 (`state` `fullsetgeneric`).

**Functions whose rows name no stat.** The functions 5, 6 and 7 give the stats the game saves for them in an item (D2R behaviour, as the saved items show them):

| Function | Property, rune | Stats |
| --- | --- | --- |
| 5 | `dmg-min`, Sol | `mindamage`, `secondary_mindamage` and `item_throw_mindamage` |
| 6 | `dmg-max`, Ith | the three maximum damages |
| 7 | `dmg%`, Ohm | `item_maxdamage_percent` and `item_mindamage_percent` |

**Attribute properties.** `str` gives strength, `dex` dexterity, `all-stats` strength, energy, dexterity and vitality.

#### Source of `gems.txt` and `properties.txt`

User decision, 2026-12-12: the tables taken from the internet; the source chosen by the orchestrator.

- **Where they come from**: converted from [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, `LICENSE-d2data.txt`), `json/gems.json` and `json/properties.json` at commit `85b25c06` (2026-11-14, "Updated for new patch"), keeping only the columns read, not from the game archives of 3.4.95032 like the other tables.
- **Compared with our tables extracted from the game**:
  - `hireling`: identical;
  - `uniqueitems`, `setitems` and `sets`: identical on the identifiers, codes, `carry1`, `add func` and `set`, and different only on the rows that d2data marks for the ladder seasons 15 and 16 (27 uniques, 8 set items, 2 sets: other properties or values, none of strength or dexterity);
  - so d2data holds a later state or the ladder variant.
- **Known limit**: `gems.txt` and `properties.txt` could not be compared with the game version 3.4.95032 (no copy extracted from it).

#### An item counts only if its wearer can use it

D2R behaviour, user decision of 2026-12-14, checked in the game on Eikar: his Ondal's Wisdom and Sandstorm Trek, beyond him, give nothing, and his statistics with weapon set I then match the game's exactly.

`d2r-core` `placement::attributes` is the single place that decides the items counted, so every statistic, the detail by source, the defense, damage and skill level of the mercenary and the effective strength and dexterity of the move warnings follow it.

**The three conditions.**

| Requirement of the item | Condition | Source |
| --- | --- | --- |
| its **complete required level** | at most the level of the wearer | `RG-OBJ-02`, `DescribedItem.level_req`, `describe` `item_required_level` |
| its **class** | that of the character, and for a mercenary its equivalent class | `itemtypes.txt` `Class`; `hireling.txt`: the rogue the amazon, the barbarian the barbarian, none for the others |
| its **complete required strength and dexterity** | at most the base strength and dexterity of the wearer raised by the stats of the **other** items counted, never by the item's own bonus | `describe::required_attributes`, the values of its card |

The class condition is the class rule of the move, which refuses a mercenary any other class item (a decision of the application: the game does not let a mercenary wear such an item, so one found on it does not count).

**How the items are dropped.**

1. Every active item counts at first.
2. The items whose level or class is not met are dropped.
3. Then, in rounds, every item whose strength or dexterity is not met with the other items still counted is dropped together with the others of the round.
4. The remaining items are checked again, until a round drops none.

This is a fixed point, deterministic. Dropping an item can make another one drop: an item whose strength came from a dropped one.

**A dropped item gives nothing.**

- neither its stats, its runeword, its sockets, its own set bonuses;
- nor is it a worn piece of its set (the set bonuses count the pieces counted only);
- a mercenary's dropped weapon gives no base damage.

**Other cases.**

- The charms follow the same rule (a grand charm above the level of the character does not count).
- An item of an unknown base (which the reading refuses) never counts.

### Statistics of a wearer

Character statistics, delivered on 2026-12-13, Backlog task TASK-4. Code: `d2r-core` `placement::attributes`, `character_totals` / `mercenary_totals`.

The same active items give the totals of **every** stat (`StatTotals`, stat identifier → sum of the active items).

#### Weapon sets

For the statistics, the character has two **weapon sets** (user decision, 2026-12-12: the set displayed is the active one).

| Weapon set | Slots counted |
| --- | --- |
| I | slots 1 to 10 (hands 4 and 5) |
| II | the same slots with the hands of slots 11 and 12 instead of 4 and 5 |

- The charms of the inventory count in both.
- The set pieces are counted on the active items of the set chosen (a set weapon of the other set is no piece, for the own and the whole-set bonuses).
- The equipment warnings keep set I.
- The mercenary has no second set.

#### Per character level stats

The per character level stats (`itemstatcost.txt` `op` 2, read in the codec tables) are resolved into the stat named by `op stat1`: the values of the active items added, × the level of the wearer / 2^`op param`, rounded down, each per level stat on its own. The per level stat itself then gives 0.

| `op param` | Unit | Stats |
| --- | --- | --- |
| 3 | eighths | life 216, mana 217, strength 220, dexterity 221, energy 222, vitality 223, resistances 230 to 233, gold find 239, magic find 240 |
| 1 | halves | attack rating 224, 225, 245, 246 |

**Exception: `item_stamina_perlevel` (242)**, `op` 2 towards `maxstamina` in `itemstatcost.txt`, is **not resolved**: it does not raise the maximum stamina, so it gives no part to its detail either.

- Deduced from the game, Ilda's Sandstorm Trek: its card shows "+91 Maximum Stamina (Based on Character Level)" at level 91, and the game shows a maximum stamina of 515, the 483 of the save + 32 for the 32 points of vitality of her items, not 606.
- One observation, to confirm with another item; seen again in the game on 2026-12-14, still 515.

**Not resolved in the totals.**

| `op` | Stats | Why |
| --- | --- | --- |
| 4 and 5 | defence and damage per level, 214, 215, 218, 219 | the defense and the damage of the mercenary resolve 214 and 218 themselves, see "Defense of the mercenary" and "damage of the mercenary" below |
| 6, 7 | the stats by time | |
| 8, 9 | vitality and energy turned into life, mana and stamina by class | done by the statistics themselves |

Values are the item values as saved (life +X, not the ×256 of the character's `maxhp`).

#### The statistics themselves

Code: `d2r-core` `statistics`, `character_statistics` / `mercenary_statistics`; served as `CharacterDetail.stats` / `mercenaryStats` (`EF-PERS-08`, `EF-PERS-09`).

They are computed from the base values and these totals.

#### Attributes

Strength, dexterity, vitality and energy are the base values (the save for the character, see "Mercenaries" below for its mercenary) plus the stats 0, 2, 3 and 1 of the active items.

#### Life, mana and stamina

(`RG-PERS-04`)

The maximum is the sum of four parts, summed with their fractions, then rounded down once:

| Part | Source |
| --- | --- |
| the base value | the save: `max_life`, `max_mana`, `max_stamina`; the mercenary: see "Mercenaries" |
| + the flat bonus of the items | `maxhp`, `maxmana`, `maxstamina`; the stamina per level `item_stamina_perlevel` not counted, see above |
| + the vitality (life, stamina) or energy (mana) of the items × the rate of the class in quarters | `charstats.txt` `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic` |
| + the percent of the items, of the **base value only** | `item_maxhp_percent`, `item_maxmana_percent`; none for the stamina |

- The percent on the base value only comes from `itemstatcost.txt` `op` 11 (a percentage of the base stat of the wearer), checked in the game on 2026-12-14 (Eikar's Arachnid Mesh, 5 %: mana 325, as the game shows).
- The vitality and the energy of its items give the mercenary no life nor mana (choice of the orchestrator, 2026-12-12; its mana, stamina, vitality and energy are not shown).

#### Resistances

(`RG-PERS-02`)

A resistance is computed in this order:

1. the base: 0 for the character, the values of its type for the mercenary;
2. + **Anya's scrolls** (character only, see below);
3. + the resistances of the items (`fireresist`, `coldresist`, `lightresist`, `poisonresist`);
4. minus the penalty of the difficulty: 0 in Normal, 40 in Nightmare, 100 in Hell; also for the mercenary;
5. capped at the maximum resistance min(75 + the maximum resistance of the items (`maxfireresist`…), 95);
6. and never below −100.

**Anya's scrolls.** Character only: +10 to fire, cold, lightning and poison per scroll of resistance of the quest "Prison of Ice" (act 5) read, counted **by difficulty**. The column of a difficulty counts the scrolls read in that difficulty and in the ones before it, so up to +10 / +20 / +30:

| Column | Scrolls counted |
| --- | --- |
| Normal | Normal's scroll |
| Nightmare | Normal's and Nightmare's |
| Hell | all three |

They are counted in the base values, not in the maximum resistances; never for the mercenary.

**Where the scrolls are read.** Source: the quest flags of the save, `Character.anya_scrolls` (save format, `d2r-save` `read_quests`):

- after the `Woo!` marker of the `.d2s`, a version (4 bytes) and a size (2 bytes), then 96 bytes of quest data per difficulty;
- the 16-bit word of "Prison of Ice" (act 5, quest 3) is at offset 74 of each (`Character.quests[difficulty][23]`);
- the scroll read is its bit 7 (`0x0080`, a flag of this quest, not bit 0 "completed");
- same layout in versions 97 to 105.

**How it was checked.**

- Established on Ilda, whose game shows the three scrolls.
- On Eikar, whose bits 7 to 10 are all set, confirmed in the game on 2026-12-14 (his Hell resistances match).
- Lydia's, set the same way, not checked.
- The game's rule, user decisions of 2026-12-13 ("Anya's scrolls", then "Anya's scrolls by difficulty"), checked on Ilda: three scrolls: base Normal 10, Nightmare −20, Hell −70; with weapon set I, Hell fire 64, cold, lightning and poison 75, as the game shows.

#### Speeds, find and reductions

The totals of the items as they are:

- `item_fasterattackrate`, `item_fastercastrate`, `item_fastergethitrate`, `item_fastermovevelocity`, `item_fasterblockrate`;
- `item_magicbonus`, `item_goldbonus`;
- `normal_damage_reduction`, `damageresist` (percent), `magic_damage_reduction`.

#### Detail by source

(`RG-PERS-05`; `d2r-core` `statistics::character_breakdown` / `mercenary_breakdown`, `Breakdown`; decisions of 2026-12-13 "Detail by source" and "Detail of a derived value" of Backlog task TASK-4)

Each statistic with items (each weapon set of the character, and the mercenary) is split into parts (`Contribution { source, value }`) that add up exactly to its value.

**Order of the parts.**

1. the base value (`Base`);
2. each active item (`Item`, by its index in `Character.items` or `merc_items`: its own stats, those of its runeword and of the items in its sockets, the properties of the runes and gems there):
   - the worn items by their slot;
   - then the charms of the inventory in the order of the save;
   - a set item that has active own set bonuses is followed by them (`OwnSetBonus`, a part of their own);
3. then each whole set, by its first active piece (`SetBonus`: its key in `sets.txt` and its number of active pieces, the partial and full bonuses together).

The per level stats are resolved on the values of each source alone (rounded down).

**Parts by kind of statistic.**

| Statistic | Parts |
| --- | --- |
| Life, mana and stamina | each source gives its flat bonus plus its vitality (life, stamina) or energy (mana) × the rate of the class in quarters, rounded down; then `Percent`: the percent of the items summed × the base value / 100, rounded down |
| Resistances, for each difficulty | the base value, Anya's scrolls (`Quest`, +10 per scroll read in that difficulty or a previous one, right after the base, left out at 0; character only) and the sources, then `Penalty` (0, −40, −100), then `Cap` (down to the maximum resistance, or up to −100) |
| Maximum resistances | the base 75 and the sources, then `Cap` (down to 95) |

**Rounding and empty parts.**

- A `Rounding` part closes the sources (before the penalty of a resistance): the difference between the value and the sum of the parts, when the parts rounded down on their own do not add up to it (per level stats, quarters, percent).
- A part of 0 is left out (a base of 0 too).
- A statistic that is `None` (vitality, energy, mana and stamina of the mercenary) has no detail.

**The totals and the values themselves are unchanged**: the raw stats of every source are summed, then the per level stats resolved once.

Choices of the S8 developer and of the orchestrator:

- the order of the parts as above, the own set bonuses of an item right after it;
- the whole sets in the order of their first piece;
- the maximum resistances detailed too.

**Served as** `equippedSources` of `CharacterStats` / `MercenaryStats`: one line per part, the item named as the describer names it and the set by its name, in the item language; the maximum resistances not served.

#### Other statistics

- **damage of the mercenary** (defense and damage of the mercenary, M15, 2026-12-14; `d2r-core` `statistics::damage::mercenary_damage`; served as `MercenaryStats.damage`): its damages with the items it wears, one per kind that is not 0, in the order physical, fire, cold, lightning, poison, magic, each with its parts (`DamagePart { source, min, max }`, adding up to its minimum and to its maximum, a part at 0 on both left out); the auras and the skills are not counted (`RG-PERS-03`). Every rule below is **deduced from the game** (D2 mechanics as the community documents them: Arreat Summit, Amazon Basin) unless a table is named, and is to be checked against the mercenary panel of the game:
  - **physical**: the sum of the damage of its type (`Base`: `hireling.txt` `Dmg-Min`, `Dmg-Max` raised by `Dmg/Lvl` eighths per level, see "Mercenaries"; **hypothesis**: it is added to the weapon's, as the game keeps it in the mercenary's own `mindamage` / `maxdamage`), then of each source (the order of the detail by source): its `mindamage` and `maxdamage`, plus `item_maxdamage_perlevel` (218, `op` 4) × the level of the mercenary / 2^`op param` (8), rounded down; the weapon adds to its line its base damage raised by its own enhanced damage (`item_mindamage_percent` on the minimum, `item_maxdamage_percent` on the maximum, those of its source: its stats, its runeword, its socketed items and runes), rounded down. The base damage of the weapon: `weapons.txt` `2handmindam` / `2handmaxdam` for a weapon of both hands (`2handed`), `mindam` / `maxdam` otherwise and for a sword a barbarian holds in one hand (`1or2handed`: the mercenary of act 5 holds a two-handed sword in one hand); half more for an ethereal weapon, rounded down, before its enhanced damage. The weapon is the weapon (category `weap`) the mercenary wears on a hand (slot 4 or 5), if it can use it (see "Active items"; otherwise no weapon); none, no attribute bonus. Then the sum is raised by a percent: the strength bonus (`Strength`: `weapons.txt` `StrBonus` × the strength of the mercenary with its items / 100, rounded down; 100 for the polearms and spears, 1 % per point), the dexterity bonus (`Dexterity`: `DexBonus` × the dexterity / 100; 75 for the daggers and javelins, 100 for the bows) and the enhanced damage of the sources other than the weapon (`Percent`: their `item_mindamage_percent` on the minimum, `item_maxdamage_percent` on the maximum, as the runeword Fortitude in an armour); each of these lines is its percent of the sum, rounded down; the damage is the sum × (100 + the three percents) / 100, rounded down once, a `Rounding` line closing the difference. Not counted: `item_maxdamage_percent_perlevel` (219), the damage by time, the minimum raised to the maximum + 1 when it exceeds it, the `secondary_*` damages (the same values as the primary ones in the saved items);
  - **fire, cold, lightning and magic**: the sum of `firemindam` / `firemaxdam`, `coldmindam` / `coldmaxdam`, `lightmindam` / `lightmaxdam`, `magicmindam` / `magicmaxdam` of the sources (their per level maximums, `op` 2, resolved as for the other stats), one line per source; no percent;
  - **poison**: per source, its damage per frame in 256ths (`poisonmindam`, `poisonmaxdam`) over its length (`poisonlength`, in frames), as its item card shows it: `value × length / 256`, rounded half up (Tal in a weapon: 75 over 5 seconds); the damage is the sum of the sources, and its length (`seconds`) the average of the lengths of the sources that have one, in seconds of 25 frames, rounded down (**hypothesis**: "the damages add up, the lengths are averaged");
  - reference values (to check in the game): Ilda's mercenary (desert mercenary of act 2 in Hell, level 90, ethereal Insight Colossus Voulge): physical 511–2943 (base 63–70, Insight 92–822, strength +356–2051; without the damage of its type, 303–2712), fire 5–30, poison 75 over 5 seconds; Eikar's (level 94, no item): 67–74;
- **not done** (limits of the application): no floor at 0 for the attributes, life, mana and stamina; the damage reduced in percent is not capped at 50; the skills and auras are not counted (`RG-PERS-03`).

### Other game rules

- **Experience of a character** (`experience.txt`, `d2r-core` `experience`; character sheet in tabs, 2026-12-14): the row `Level` N of the table gives the experience that reaches level N + 1, so the experience that reaches level L is the value of the row L − 1 (0 for level 1, 500 for level 2, 3,520,485,254 for level 99), and the row `MaxLvl` gives the highest level, 99, which has no next level. Every class has the same values (checked by a test on the embedded table): the `Amazon` column is read. The level is the one saved in the `.d2s` (`CharacterInfo.level`), not recomputed from the experience; a level outside 1 to 99, which the game does not write, gives no experience bounds (`CharacterDetail.experience` null). Source: [blizzhackers/d2data](https://github.com/blizzhackers/d2data) `json/experience.json`, commit `85b25c06`, converted with every column (`LICENSE-d2data.txt`).
- **Mercenaries** (`hireling.txt`, `d2r-core` `mercenaries`): the type of the mercenary saved in the `.d2s` is the `Id` column; only the rows of `Version` 100 (expansion) count; `Class` gives its kind (271 Rogue, Act 1; 338 Desert mercenary, Act 2; 359 Iron Wolf, Act 3; 560 and 561 Barbarian, Act 5) and `equivalentcharclass` the class whose items it may use (`ama` for the Rogue, `bar` for the Barbarian). Its level comes from its experience: the experience needed for level L is `Exp/Lvl × L² × (L + 1)`, with the `Exp/Lvl` of the last row of its type whose `Level` is at most its current level (the first row otherwise), going up one level at a time from level 1, at most 98 (rule of the game as reconstructed by D2MOO, checked in the game on two mercenaries of level 94). What each kind wears is not in the game data: **outside sources** (Maxroll, Amazon Basin, DiabloBytes; validated by the user on 2026-12-11): any helm and body armour; Rogue: a bow in the right hand; Desert mercenary: a spear, polearm or javelin; Iron Wolf: a one-handed sword and a shield; Barbarian: a sword (one- or two-handed), or two one-handed swords; no neck, rings, belt, boots, gloves nor second weapon set; the left hand only for the Iron Wolf (shield) and the Barbarian (sword) (`RG-DEP-07`). Its base strength and dexterity (`RG-DEP-08`): `Str` + `Str/Lvl` × (L − `Level`) / 8 and `Dex` + `Dex/Lvl` × (L − `Level`) / 8, from the row of its level L chosen as for the experience (below its first row, the values of that row); `Str/Lvl` and `Dex/Lvl` counted in eighths and the result **rounded down: a hypothesis of the application**, not checked in the game nor in D2MOO (the table rows are consistent with it for the dexterity, one point above for the strength of some rows: the Rogue gives 76 at level 36 by the formula, 77 in its row); the mercenaries of Eikar and Lydia (types 34 and 11, level 94) have 206 strength and 167 dexterity. Its strength and dexterity are not read in the save; without a known experience, no strength nor dexterity warning. Its base life (statistics, `EF-PERS-09`): `HP` + `HP/Lvl` × (L − `Level`), whole points; its base damage (`MercenaryAttributes.damage`, `Base` line of its physical damage, see "Damage of the mercenary" above): `Dmg-Min` and `Dmg-Max`, each + `Dmg/Lvl` × (L − `Level`) / 8, `Dmg/Lvl` counted in eighths and the result rounded down (the rows of the table follow from each other so: the desert mercenary has 24–31 at level 43, 7–14 + 4 × 34 / 8; 67–74 at level 94 in Hell); its base resistances: `ResistFire` + `ResistFire/Lvl` × (L − `Level`) / 4 (the same for `ResistCold`, `ResistLightning`, `ResistPoison`), `…/Lvl` counted in quarters and the result rounded down (the rounding is a **hypothesis**; the rows of the table follow from each other so: the desert mercenary has 86 at level 43, 18 + 8 × 34 / 4); `d2r-core` `Mercenaries::attributes`. Its level is served with its statistics (`MercenaryStats.level`), for the requirements of its items.
- **Mercenary identity** (mercenary information, 2026-12-13; `d2r-save` `character`, `d2r-core` `mercenaries`; `EF-PERS-10`):
  - **dead**: bit 16 of the 32-bit flags of the mercenary in the `.d2s` (`0x0001_0000`, as read by d2s-rs);
  - **name**: the save holds a name number relative to the mercenary's row of `hireling.txt`: the string key is `NameFirst` raised by that number, counted from 0, same prefix and digit width (`merca201` + 1 → `merca202`), bounded by `NameLast`; the text comes from the game's `mercenaries.json` (D2ItemToolkit) in the interface language; `?` outside the list. Counting from 0 follows d2s-rs (number 0 valid) and is the only reading that reaches the last name of a list; the reference saves (act 2, numbers 1, 9, 18) cannot tell it apart from counting from 1, and the user confirmed it in the game on 2026-12-14 (Ilda's mercenary, shown as Zanarhi, has that name in the game);
  - **kind**: column `Hireling` of the row, in the interface language: the game string `DesertMerc` and `Barbarian` of `ui.json` for the Desert Mercenary and the Barbarian; the strings of the Rogue Scout and the Iron Wolf exist only in the game's `monsters.json`, not embedded: backend texts `mercenary.kind.rogueScout` ("Rogue Scout" / "Éclaireuse rogue", the French game's text) and `mercenary.kind.ironWolf` ("Iron Wolf" / "Loup de fer");
  - **act** and **difficulty**: columns `Act` and `Difficulty` of the row (the difficulty in which it was hired);
  - **variant**: the skill of column `Skill2` (Fire Arrow / Cold Arrow, Prayer / Holy Freeze / Might…, Fire Ball / Glaciation / Lightning…, Stun / Iron Skin for the Barbarian), name from `skills.json` in the interface language; `Skill1` is the same for every variant of an act (Inner Sight, Jab, Fire Bolt…), so it does not tell them apart (developer's finding, 2026-12-13);
  - **experience of a level**: `Exp/Lvl` × L² × (L + 1), `Exp/Lvl` read on the row of level L − 1 (the rule of the level), 0 up to level 1, none above 98.
  - **level of the variant skill** (mercenary information, 2026-12-14; `d2r-core` `mercenaries::attributes`, `statistics::mercenary_variant_skill_level`, `placement::attributes::mercenary_skill_bonuses`): 0 without a `Skill2` skill known to `skills.txt`, otherwise:
    - **base**: `Level2 + floor((L − Level) × LvlPerLvl2 / 32)` on the row of its type (`Id`) whose level step holds its level L (the last row whose `Level` is at most L, otherwise the first: the same row as its experience and attributes), the difference never below 0 (columns `Level2`, `LvlPerLvl2`, `Level` of `hireling.txt`; deduced from the game, orchestrator choice); e.g. Holy Freeze in Hell (type 34) 16 at every level from 75 (`LvlPerLvl2` 0), Might in Nightmare (type 11) 15 + floor(19 × 8 / 32) = 19 at level 94;
    - **with its items**: the base plus, over the items it wears (their own stats, runeword and socketed items, the runes and gems in their sockets) and the set bonuses they make active (own and whole set, as for its statistics, `EF-PERS-09`), `item_allskills` (+N to all skills) and `item_nonclassskill` whose parameter is the identifier (`*Id` of `skills.txt`) of that skill ("+N to <skill>"); the bonuses of a class (`item_addclassskills`), of a skill tree (`item_addskill_tab`) and of a single class skill (`item_singleskill`) do not count: a mercenary has no class (deduced from the game, orchestrator choice); the items of the character never count;
    - **detail**: the base line, then one line per item, own set bonus or whole set that adds levels, in the order of the statistics (worn items by slot, each followed by its own set bonuses, then the whole sets), a line at 0 left out, adding up to the level with its items (the `SourceLine`s of the statistics).
- **Defense of the mercenary** (mercenary information, 2026-12-14, decision "Defense and damage of the mercenary" of Backlog task TASK-10; `d2r-core` `mercenaries::attributes`, `statistics::defense::mercenary_defense`, `placement::attributes::mercenary_source_stats`; `MercenaryStats.defense`): as the mercenary panel of the game shows it, to be checked against it:
  - **base**: `Defense + (L − Level) × Def/Lvl` on the row of its type (`Id`) whose level step holds its level L (the same row as its attributes; columns `Defense`, `Def/Lvl`, `Level` of `hireling.txt`; the rows follow from each other so: the desert mercenary has 45 at level 9 + 11 per level, 419 at level 43), plus `floor(dexterity / 4)` of its dexterity without items (its base dexterity); e.g. type 12 (act 2, Hell) at level 90: 1027 + 15 × 28 = 1447, + 40 for its dexterity: 1487;
  - **with its items**: the type defense plus, for each source of its items as for its statistics (each item worn with its runeword, its socketed items and the runes and gems in its sockets; its own set bonuses; each whole set):
    - an **armour** (an item with a defense of its own, saved in the item; the ethereal bonus already in it: Ilda's mercenary's ethereal Loricated Mail has 721, above the 496 of the base) gives its defense raised by its enhanced defense, `floor(defense × (100 + item_armor_percent) / 100)`, as its card in the game shows it (`itemstatcost.txt` `item_armor_percent`, `op` 13: a percent of the defense of the item itself); its own set bonuses give what their enhanced defense adds to it (`floor` with all of them, minus the item's value without them);
    - every source adds its defense (`armorclass`) and its defense per level (`item_armor_perlevel`, `op` 4, `op param` 3: `floor(value × L / 8)`, L the level of the mercenary);
    - the enhanced defense of an item without a defense of its own (a weapon, a ring, an amulet) gives nothing: `op` 13 enhances the item that carries it, not the wearer (`itemstatcost.txt`; the whole sets of `sets.txt` give no enhanced defense); `item_armorpercent_perlevel` (`op` 5) is only on a non-spawnable prefix (`magicprefix.txt` "Paradox"), not counted;
    - `floor(dexterity / 4)` of its dexterity with its items (the dexterity of its statistics with items, item and per-level dexterity included), as for a character: checked in the game (2026-12-14), Ilda's mercenary Zanarhi (level 90, dexterity 166 with its items) shows 2,568 = 2,527 + floor(166 / 4);
  - **not counted**: the defense against melee or missiles (`armorclass_vs_hth`, `armorclass_vs_missile`), the auras (Defiance…) and the skills (`RG-PERS-03`);
  - **detail**: the base line (equal to the base, its base dexterity included), then one line per item, own set bonus or whole set that adds defense, in the order of the statistics, a line at 0 left out, then a `dexterity` line, what the dexterity of its items adds, `floor(dexterity with items / 4) − floor(base dexterity / 4)`, left out when 0, adding up to the defense with its items (the `SourceLine`s of the statistics). E.g. Ilda's mercenary (level 90): 1487, + 359 for Andariel's Visage (Demonhead of 155, + 132 %), + 721 for the Loricated Mail of Treachery, + 1 for the dexterity (41 − 40): 2568, as in the game.
- **Horadric Cube** (code `box`; D2R behaviour): the game opens a cube only from the inventory or the personal stash, so a character has a cube grid only when a `box` lies there (`hasCube`, `NO_CUBE`, `RG-DEP-04`). That the cube stays with its character is a decision of the user, not a rule of the game (`RG-DEP-01`). The cube is not a miscellaneous item (`RG-OBJ-01`): the full export includes it, in "Runes, gems and materials" (`RG-EXP-01`).
- **One unique per inventory** (`uniqueitems.txt` `carry1`, read as a group number by the unique row `*ID` of the item, never by its name; `d2r-core` `placement::limited_charms`; user decision, 2026-12-12: the column is a group, not a flag): the inventory holds at most one unique of each non-empty group: Gheed's Fortune (`*ID` 359, group 1001), Annihilus (381, group 1002), Hellfire Torch (400, group 1003) and the six renewed sunder charms (`Crafted …` rows: Renewed Cold Rupture 427, Renewed Flame Rift 433, Renewed Crack of the Heavens 434, Renewed Rotting Fissure 435, Renewed Bone Break 436, Renewed Black Cleft 437, all in group 1004); the latent sunder charms (`PreCrafted …`, 426, 428 to 432) and the original ones (401 to 406) have no group. The personal stash, the cube and the shared stashes are not limited (`RG-DEP-02`).
- **Shared stashes** (save format; `d2r-save` `stash`): a `.d2i` is a sequence of tabs, each with a 64-byte header (its 16-bit size, header included, at offset 16 (`TAB_SIZE_OFFSET`); its type at offset 20: normal, materials of *Reign of the Warlock*, chronicle) and its own version; normal tabs are numbered from 1 among themselves, as in the game; a chronicle tab has no item list. The materials tab holds stacks (a quantity per item: runes, gems, other materials), shown as three tabs by category, empty stacks ignored (`EF-COF-03`); its stacks cannot be moved (`RG-DEP-03`). In versions 100 and 101, a stack size is saved for a fixed list of codes (`d2r-save` `item::STACKABLE_V100`: rejuvenation potions, gems, skulls, runes, the three keys, the organs, the token and the essences); never up to version 99, and from version 102 when a bit of the item announces it (the advanced stack size of the materials tab, `Item.stack_size`).
- **Hidden items** (see "Miscellaneous items" above, `RG-OBJ-01`): no pick checkbox nor buffer button (`RG-DEP-03`); those of the grids and the equipment of a character and of the normal tabs of a shared stash are moved from the layouts (user decisions, 2026-12-13 and 2026-12-14, `RG-DEP-18`):
  - **identifier**: the same scheme as every item (see "item id" above): a compact one is `<folder>/<name>#<n>`, `n` its order number in the file, hidden items counted;
  - **destinations**, while the setting `showMiscItems` hides them: the inventory, the personal stash, the cube or the equipment of a character, its own or another; a shared stash is refused, its own included (`HIDDEN_ITEM_TO_SHARED_STASH`, 409, `d2r-app` `move_service::check_hidden`, after the Horadric Cube rules and before the version and the place, in the preview, the execution and each item of a series; user decision, 2026-12-14); a potion is never worn (no body location, `EQUIP_REFUSED`); the belt is never a destination;
  - **buffer**, while the setting hides them: refused (`HIDDEN_ITEM_NOT_BUFFERABLE`, 409, `BufferService::add_item`, after the check of the source: an item of the belt stays `SOURCE_NOT_ALLOWED`); a reference added while they were listed stays in the buffer (`BufferService::list` reads the saves again, not the snapshot);
  - the setting is read by the facade and passed to the move and the buffer (`MiscItems::of`); an item is recognised by `MiscItems::hides`, the rule of the scan; with the setting on, nothing is refused for being a miscellaneous item.
- **Socketed items** (save format): they follow their parent in the list and belong to its bytes; they are described with it (`EF-OBJ-01`), their bonuses added to its properties (see "Properties of an item with its socketed items" above), move with it and are never named nor looked for alone (`RG-DEP-03`, `RG-DEP-15`). The number of sockets is stat 194 (`itemstatcost.txt`).
- **Identifier and ethereal** (save format): a complete item carries a 32-bit unique identifier (after its number of socketed items), a compact item and an item bought from the player have none; the buffer uses it to find an item again (`RG-DEP-15`). The ethereal flag does not change the required level (`RG-OBJ-02`); it lowers the required strength and dexterity by 10, in the description (`RG-OBJ-03`) as in the move warnings, which use the same values (`RG-DEP-08`).
- **Read error in an item list** (save format; `d2r-save` `item::read_item_list`, `character::read_items`, `stash::read_d2i`): an item that cannot be read (unknown base or stat, end of the file…) makes its whole list unreadable, the items of that list read before it included, since the next item cannot be found without it. In a `.d2s`, the lists are read in order (character, corpses, mercenary, iron golem): the lists before the error are kept, the failing one and those after it are lost, and the error is kept with the save (`Character.item_error`, a partial read, `EF-SCAN-03`). In a `.d2i`, each tab is read on its own: a tab whose list fails has no items and keeps its error, the other tabs are read. An unknown quality is not an error by itself (`Quality::Unknown`, no data specific to the quality).
- **Versions** (save format): `.d2s` of versions 97 to 105, `.d2i` tabs with their own version; an item moves only between saves (or tabs) of the same version (`EF-SCAN-02`, `RG-DEP-09`; a choice of the application, user decision 2026-12-11).

## Quests and waypoints

Rules of the quests of a character, taken from the save format (feature "Quests and waypoints", Backlog task TASK-13). Source of the bits: the d2s library ([dschu012/d2s](https://github.com/dschu012/d2s), `src/d2/types.ts` and `src/d2/versions/default_header.ts`, `_readQuest`).

- **Quest word** (save format; `d2r-core` `quest_status`): each quest of each difficulty is a little-endian 16-bit word of the quests section; the 27 quests are numbered 0 to 26 in save order (act I 0 to 5, act II 6 to 11, act III 12 to 17, act IV 18 to 20: The Fallen Angel, Terror's End, Hell's Forge; act V 21 to 26: Siege on Harrogath, Rescue on Mount Arreat, Prison of Ice, Betrayal of Harrogath, Rite of Passage, Eve of Destruction). Bits used: 0 completed (reward received, `COMPLETED`), 1 requirements met (reward not collected yet, `REQUIREMENTS_MET`), 2 quest received (`RECEIVED`), 12 closed (`CLOSED`), 13 done in the current game (`DONE_IN_CURRENT_GAME`); for Prison of Ice, bit 7: Anya's scroll of resistance read (`SCROLL_READ`). The other bits are not interpreted.
- **Quest state** (`RG-QUE-01`; orchestrator choice, 2026-12-15, to be confirmed in the game; `quest_status::quest_status`, `QuestState`): `done` if bit 0 or bit 1 is set; otherwise `started` if the word is not 0; `notStarted` if the word is 0.
- **Reward not collected yet** (`RG-QUE-01`; orchestrator choice, 2026-12-15, to be confirmed in the game; `QuestReward`): a quest whose bit 1 is set and bit 0 clear has a reward to collect: `imbue` for Tools of the Trade (quest 2, Charsi's imbue), `socket` for Siege on Harrogath (quest 21, Larzuk's socket), `personalize` for Betrayal of Harrogath (quest 24, Anya personalizes an item; user decision, 2026-12-15, after Eikar's word `0x801E` in Nightmare and Hell; to be confirmed in the game), `pending` for any other quest; Prison of Ice (quest 23) completed (bit 0) with bit 7 clear: `scroll` (Anya's scroll of resistance not read); no reward otherwise. Akara's respecialisation is not shown (no source).
- **What each quest gives** (`RG-QUE-02`; orchestrator choice, 2026-12-15, **deduced from the game, to be checked by the user**; front end texts `quests.rewardOf.<id>`, shown in the detail of a chosen quest): act I: Den of Evil, Akara: one skill point; Sisters' Burial Grounds, Kashya: a free Rogue mercenary; Tools of the Trade, Charsi imbues an item; The Search for Cain, Cain identifies items for free; The Forgotten Tower, the Countess's treasure (runes); Sisters to the Slaughter, access to Act II. Act II: Radament's Lair, a Book of Skill: one skill point; The Horadric Staff, opens Tal Rasha's Tomb; Tainted Sun, Arcane Sanctuary, The Summoner: no reward (story); The Seven Tombs, access to Act III. Act III: Lam Esen's Tome (Alkor): five stat points; Khalim's Will, opens the Durance of Hate; Blade of the Old Religion: Ormus, a magic ring, and Asheara, a free Iron Wolf mercenary; The Golden Bird, the Potion of Life (Alkor): +20 life; The Blackened Temple, no reward (story); The Guardian, access to Act IV. Act IV: The Fallen Angel, Tyrael: two skill points; Terror's End, access to Act V; Hell's Forge, gems and runes from the Hellforge. Act V: Siege on Harrogath, Larzuk adds sockets to an item; Rescue on Mount Arreat, Qual-Kehk: runes and free Barbarian mercenaries; Prison of Ice, Anya's scroll of resistance: +10 to all resistances; Betrayal of Harrogath, Anya personalizes an item; Rite of Passage, experience; Eve of Destruction, completes the difficulty.
- **Waypoints** (save format; `d2r-core` `quest_names`, `d2r-app` `QuestAct::all`): 39 bits per difficulty, from bit 0 (Rogue Encampment) to bit 38 (Worldstone Keep Level 2), a set bit being an active waypoint; nine per act, three in act IV (`waypoint_act`). The API serves them grouped by act with the quests of the act (`CharacterDetail.quests`), in bit order.

## Skills

Rules of the skills of a character, taken from the game data (feature "Skill trees", Backlog task TASK-15).

- **Layout of the skill trees** (`skilldesc.txt` `SkillPage`, `SkillRow`, `SkillColumn`, through the `skilldesc` column of `skills.txt`; `skills.txt` `reqskill1` to `reqskill3` and `reqlevel`; `d2r-core` `skills_and_classes::class_skill_tree`, `SkillTreeCell`): each class (`charclass` of `skills.txt`, the 8 classes of `CLASS_CODES`, Warlock included) has 30 skills, each in one of its 3 trees (`SkillPage` 1 to 3), on a grid of 6 rows (`SkillRow`) × 3 columns (`SkillColumn`), one skill per cell; its prerequisites are the skills named (`skill` column) in `reqskill1` to `reqskill3`, in that order, always in the same tree, on a row above or on the same row (Skeleton Mastery after Raise Skeleton, Demonic Mastery after Summon Goatman); a name the table does not know is left out; the level required to learn it is `reqlevel`.
- **Order of the skills in a save** (save format, `d2r-core` `skills_and_classes::class_skill_ids`): the 30 skills of a class sorted by identifier (`*Id` of `skills.txt`), the order of the 30 bytes of the skills section of a `.d2s`; the identifiers of each class are consecutive (Amazon 6 to 35, Sorceress 36 to 65, Necromancer 66 to 95, Paladin 96 to 125, Barbarian 126 to 155, Druid 221 to 250, Assassin 251 to 280, Warlock 373 to 402).
- **Names** (`skills_and_classes::skill_name`, `tree_name`): a skill is named by the `str name` of its `skilldesc.txt` row in the strings of the game; the trees of a class by the keys `SkillCategory<Cl><n>` of `skills.json` (the titles of the skill tree tabs), in the item language, like an item card (user decision, 2026-12-15: the game texts of the Skills tab follow the item language; the titles and labels of its summary and of its skill detail follow the interface language, user requests 2026-12-15), mapped to the pages by their skills (deduced from the game): page `p` is `SkillCategory<Cl>(4 − p)` for the seven classes of D2 (Amazon page 1 `SkillCategoryAm3`, Bow and Crossbow) and `SkillCategoryWa<p>` for the Warlock (page 1 Demon); the same order as the `StrSkillTab1` to `StrSkillTab3` modifiers of `charstats.txt`. An unknown skill, class or page is named `?`.
- **Icon of a skill** (`SkillTreeCell.icon`, files of `frontend/src/assets/skills/`): its `skill` name in lower case, without what is not an ASCII letter or digit (`Holy Freeze` → `holyfreeze`).
- **Damage element of a skill** (`skills.txt` `EType`; `d2r-core` `skills_and_classes::SkillElement`, `skill_element`; `SkillCell.element`, `ItemSkillLine.element`; user decision, 2026-12-15): for every skill, of the 8 classes (Warlock included) and outside them, the code `fire` is fire, `cold` cold, `ltng` lightning, `pois` poison and `mag` magic (Fire Bolt fire, Frost Nova and Holy Freeze cold, Nova lightning, Poison Javelin poison, Blessed Hammer and Bone Spear magic); an empty `EType` (Teleport, Bash) or a code that is no damage element gives none: the only other code of the table is `stun` (Stun, Mind Blast, Goatman Stun). An unknown skill has none.
- **Level of a skill of the class** (`d2r-core` `statistics::skills::character_skills`, `CharacterSkills.class`, one `CharacterSkill { skill_id, level: SkillLevel }` per skill in the order of the save; user decisions of 2026-12-15, see the working file): for a weapon set I or II, the **points invested** (`Character.skills`, the `base` of `SkillLevel`) plus the skill bonuses of the **active items the character can use**, the same items and set bonuses as its statistics (see "Active items": worn on slots 1 to 10 with the hands of the weapon set, charms of the inventory, an item it cannot use giving nothing; own set bonuses and whole sets included; `placement::attributes::character_source_stats`, the raw stats of each source). The bonuses (`itemstatcost.txt`):
  - `item_allskills` (stat 127): every skill;
  - `item_addclassskills` (83) whose parameter is the class of the character (`charclass` order of `CLASS_CODES`);
  - `item_addskill_tab` (188) whose parameter is the class × 8 + the tab, the tab 0 to 2 being the tree 1 to 3 (`SkillPage` of `skilldesc.txt`, the order of `StrSkillTab1` to `StrSkillTab3` of `charstats.txt`; checked on the reference saves: Lydia's "+1 to Bow and Crossbow Skills" grand charms, tab 0, raise her tree 1, Fire Arrow 20 → 25 with her +1 amulet; and for every class and tab by a test: the text the game gives the stat, through `StrSkillTab<tab + 1>`, names the tree that `tree_name` gives page tab + 1, and the first skill of that tree in the game is raised, e.g. Sorceress tab 0 "+1 to Fire Skills" the Fire Spells tree with Fire Bolt, Necromancer tab 0 "+1 to Curses" with Amplify Damage, Warlock tab 0 "+1 to Demon Skills" with Summon Goatman);
  - `item_elemskill` (126, "+N to Fire Skills", Magefist; `fireskill` of `properties.txt`, `val1` 1) whose parameter is an element (its row in `elemtypes.txt`: 1 fire, 2 lightning, 3 magic, 4 cold, 5 poison…): every skill whose `EType` (`skills.txt`) is that element, of any class (Warmth and Fire Mastery are fire skills, Lightning Mastery and Cold Mastery have no element; deduced from the game, 2026-12-15: Ilda's Magefist raises her Warmth to 10 and her Fire Mastery to 11 as the game shows them, and Eikar's his Ring of Fire); the game words this stat "to Fire Skills" whatever its element (`descstrpos` `ModStr3i`); bug fixed on 2026-12-15: this stat was not counted (cannot be checked in the game for cold and lightning: no item of the game gives "+N to Cold Skills" or "+N to Lightning Skills", user, 2026-12-15);
  - `item_singleskill` (107, "+N to <skill> (<class> Only)") and `item_nonclassskill` (97, "+N to <skill>") whose parameter is the identifier of the skill;
  - **skill without points** (user decision, 2026-12-15, replacing the earlier rule that every bonus applied to every skill of the class whatever its points): a skill of the class without points invested (`base` 0) is only raised when at least one active bonus **names** it, an `item_singleskill` or `item_nonclassskill` whose parameter is that skill; its level is then the sum of every bonus that applies to it, the named ones plus `item_allskills`, `item_addclassskills`, `item_addskill_tab` of its tree and `item_elemskill` of its element, each source listed in its detail (Ilda's Tal Rasha's Lidless Eye, +2 to Fire Mastery and Cold Mastery, raises them although she has no point there, with weapon set I: Fire Mastery 0 → 11 with her +2 Sorceress skills amulet, the +1 Sorceress skills set bonus of the Lidless Eye, Spirit's +2 to all skills, Magefist's +1 to Fire Skills and the +3 to Sorceress skills of the full Tal Rasha's Wrappings; Cold Mastery, of no element, 0 → 10, as the game shows them). With no bonus naming it, it stays at level 0 without sources, whatever the other bonuses (Lydia's Guided Arrow, without points, stays at 0 despite her +1 all skills amulet and four +1 Bow and Crossbow grand charms; Eikar's Abyss stays at 0). A skill with points invested gets every bonus that applies to it
  - **detail** (`SkillLevel.detail`): a `Base` line when points are invested (none for a skill without points), then one line per source that adds levels, its bonuses summed, in the order of the statistics (worn items by slot, each followed by its own set bonuses, then the charms, then the whole sets), a line at 0 left out, adding up to the level with the items (`with_items`).
- **Skills from items outside the class** (`CharacterSkills.items`; user decision, 2026-12-15): every skill an `item_nonclassskill` of the active items names that is not a skill of the class of the character (Teleport of Enigma on a Barbarian), with no points (`base` 0), named by these bonuses (see "skill without points"), its level the sum of these bonuses, of the `item_allskills` (user decision, 2026-12-15) and of the `item_elemskill` of its element (a Fire Ball of Trang-Oul's Avatar with Magefist), its detail one line per source as above; only those whose level is above 0, sorted by identifier.
- **Item auras** (`item_aura`, stat 151 of `itemstatcost.txt`, "Level N <aura> Aura When Equipped", its parameter the skill, its value the level; `CharacterSkills.auras`, `ItemSkillLine.aura`; orchestrator decisions, 2026-12-15, deduced from the game): the auras the active items of the character give when equipped (Fanaticism on a weapon, the auras of runewords such as Insight's Meditation, Infinity's Conviction, Dragon's Holy Fire, Doom's Holy Freeze, Beast's Fanaticism), for a weapon set I or II, with the same active items as the levels (an item it cannot use gives none; the items of the mercenary are the mercenary's, never the character's: the Concentration of Valhara's mercenary's Pride is not hers):
  - **level**: the value of the stat alone; the `item_allskills`, `item_addclassskills`, `item_addskill_tab`, `item_elemskill` and the skill bonuses do not raise an item aura (cannot be checked in the game yet: no item of the game gives both, user, 2026-12-15);
  - **same aura from several items: the levels add up** (user decision, 2026-12-16, replacing "only the highest is kept" of 2026-12-15): the level of the aura is the sum of the levels of every active item that gives it, its detail one line per item, in the order of the statistics; a level at 0 is left out;
  - **listed apart**: an item aura is a line of its own among the skills from items (`aura` true), even when the skill is a skill of the class (a Paladin with an Insight: his Meditation and the aura of the item are two things) or is also given as a skill by an `item_nonclassskill` (the skill line first, then the aura line); sorted by identifier. Reference save: Valhara's Mania, in the hand of weapon set II, Level 1 Fanaticism Aura When Equipped: Fanaticism at level 1 with set II only.
- **Item auras of the mercenary** (`d2r_core::statistics::skills::mercenary_item_auras`, `MercenaryInfo.auras`; user decisions, 2026-12-16): the auras the items the mercenary wears give when equipped, by the same rules (level of the stat alone, levels of a same aura summed, one detail line per item), with the items that count for its statistics (an item whose requirements it does not meet gives none, `RG-PERS-01`); its own aura (the variant of an act 2 mercenary) is not one of them. Reference save: the Concentration 20 of Valhara's mercenary's Pride.
- **Skill bonuses of the items** (`CharacterSkills.bonuses`, `SkillTrees.bonuses`; the summary of the Skills tab while no skill is chosen, user decision, 2026-12-15): for a weapon set I or II, the skill bonuses of the same active items and set bonuses as the levels, one line per source (an item, the own set bonuses of a set item, a whole set with its active pieces, named as the lines of the detail), kind and target:
  - **kinds**, in this order: `allSkills` (`item_allskills`), `classSkills` (`item_addclassskills` whose parameter is the class of the character), `tree` (`item_addskill_tab` of the class of the character and of a tab 0 to 2, the target its tree), `elementSkills` (`item_elemskill`, listed when a skill of the class or a skill from items outside the class has that element, the target the text of the game without its value, "to Fire Skills" / « aux compétences de Feu »), `skill` (`item_singleskill` of a skill of the class, the target the skill), `otherSkill` (`item_nonclassskill`, any skill, of the class or not, the target the skill), `aura` (`item_aura`, the target the skill, the value the level of the aura; one line per item, even when another item gives the same aura with a higher level: the summary says what each item gives);
  - **not listed**: the bonuses that count for no skill of the character, whatever its points: class skills or a tab of another class, an element none of its skills has (Magefist on a Barbarian), `item_singleskill` of a skill of another class (orchestrator choice: the levels never count them); an item it cannot use gives none;
  - **listed without points** (developer choice, 2026-12-15): an `allSkills`, `classSkills`, `tree` or `skill` bonus is listed even when the skills of the character it targets have no point invested and no bonus naming them, so that it raises none of them (see "skill without points"): the summary says what the items give;
  - **sum**: the stats of a same source, kind and target are summed (an item giving the same bonus twice, a runeword and its runes); a line at 0 is left out; two copies of the same item are two lines;
  - **order**: by kind in the order above, then by value from the highest, then by the name of the source, then by the name of the target (names in the item language).
