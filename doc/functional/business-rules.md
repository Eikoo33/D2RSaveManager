# Business rules and invariants

[← Index](../../llm.md)

Rules the code must always respect: lossless archiving, hidden miscellaneous items, restore from a backup, export and import of the data, mules, languages, settings priority, item move, favourite lists. Then come the rules about items taken from the game (its tables, the save format, outside sources), each with its source. The [collection](#collection) closes the document. They detail the `RG-…` business rules of the [functional specification](functional-specification.md).

## Archiving

| Rule | Requirement |
| --- | --- |
| A character `Name` is the files `Name.d2s`, `.key`, `.keyo`, `.ctl`, `.ctlo`, `.map`, `.ma0`, `.ma1`… They are moved together. | [`RG-ARC-01`](functional-specification.md#rg-arc-01) |
| The `.fltr` files stay in place. | [`RG-ARC-01`](functional-specification.md#rg-arc-01) |
| No overwriting: a name conflict blocks the whole operation. | [`RG-ARC-02`](functional-specification.md#rg-arc-02) |
| All checks take place before the first move, with rollback on error. | [`RG-ARC-03`](functional-specification.md#rg-arc-03) |
| The move is refused if D2R.exe is running, unless the user forces it. | [`RG-ARC-04`](functional-specification.md#rg-arc-04) |

## Archive folders

([`EF-ARC-01`](functional-specification.md#ef-arc-01), [`RG-ARC-05`](functional-specification.md#rg-arc-05))

- They are the direct subfolders of the saves folder, with Windows-compatible names.
- Only an empty folder can be deleted.
- No name is reserved: `backup` is an ordinary name.

## Miscellaneous items

([`RG-OBJ-01`](functional-specification.md#rg-obj-01))

### Which items are miscellaneous

An item is a miscellaneous item in two cases: by its type, or because it is one of the real quest items.

The codes below are those of the game tables:

- a **type code** is the `Code` column of `itemtypes.txt`: a family of items;
- a **base code** is the `code` column of `misc.txt` or `weapons.txt`: one item.

**Case 1: its type.** The type of the item is one of the eight types below, or derives from one of them. A type derives from another through the `Equiv1` / `Equiv2` columns of `itemtypes.txt`, at any depth. Example: a healing potion has the type `hpot`, and the `Equiv1` of `hpot` is `poti`.

| Type code | Name in `itemtypes.txt` | What it covers | Types that derive from it |
|---|---|---|---|
| `poti` | Potion | healing, mana, rejuvenation, stamina, antidote and thawing potions | `hpot`, `mpot`, `rpot`, `spot`, `apot`, `wpot` |
| `book` | Book | Tome of Town Portal, Tome of Identify | none |
| `scro` | Scroll | Scroll of Town Portal, Scroll of Identify, Scroll of Knowledge | none |
| `key` | Key | Key, The Black Tower Key | none |
| `bowq` | Bow Quiver | Arrows | `mboq` (magic quiver of arrows) |
| `xboq` | Crossbow Quiver | Bolts | `mxbq` (magic quiver of bolts) |
| `tpot` | Missile Potion | throwing potions: Rancid Gas, Choking Gas, Strangling Gas, Oil, Exploding and Fulminating Potions (`weapons.txt`) | none |
| `play` | Player Body Part | Ear of a player | none |

A magic quiver keeps the base code of the plain one: `aqv` (Arrows) or `cqv` (Bolts).

**Case 2: a real quest item.** Its base code is one of these 14:

| Base code | Item |
|---|---|
| `bks` | Scroll of Inifuss |
| `bkd` | Key to the Cairn Stones |
| `xyz` | Potion of Life |
| `j34` | A Jade Figurine |
| `g34` | The Golden Bird |
| `bbb` | Lam Esen's Tome |
| `tr1` | Horadric Scroll |
| `mss` | Mephisto's Soulstone |
| `ass` | Book of Skill |
| `qey` | Khalim's Eye |
| `qhr` | Khalim's Heart |
| `qbr` | Khalim's Brain |
| `ice` | Malah's Potion |
| `tr2` | Scroll of Resistance |

These 14 items have the type `ques` (Quest) in the game. The other items of type `ques` are **not** miscellaneous items:

| Items | Base codes |
|---|---|
| Horadric Cube | `box` |
| keys of Pandemonium (Terror, Hate, Destruction) | `pk1`, `pk2`, `pk3` |
| organs (Diablo's Horn, Baal's Eye, Mephisto's Brain) | `dhn`, `bey`, `mbr` |
| essences | `tes`, `ceh`, `bet`, `fed` |
| Token of Absolution | `toa` |
| Standard of Heroes | `std` |
| Worldstone Shards | `xa1` to `xa5` |
| materials of the Ancients | `ua1` to `ua5`, `um1` to `um6` |

What the application does with them: [`RG-OBJ-01`](functional-specification.md#rg-obj-01) of the [functional specification](functional-specification.md#45-item-description).

## Inventory export

### What is exported

([`RG-EXP-01`](functional-specification.md#rg-exp-01))

Every indexed item is exported, archived owners included, whatever the search.

### What is left out

| Items | Left out |
|---|---|
| the hidden items ([`RG-OBJ-01`](functional-specification.md#rg-obj-01)) | while the setting hides them |
| the potions | always, whatever the setting |
| the throwing potions: the items whose type is, or derives from, `tpot` (Missile Potion in `itemtypes.txt`) | always, whatever the setting |

### Where the other miscellaneous items go

| Item | Code | Sheet |
|---|---|---|
| the Horadric Cube | base code `box` | "Runes, gems and materials", by its category |
| the other miscellaneous items | | "Runes, gems and materials", by their category |
| a magic or rare quiver | base codes `aqv` (Arrows), `cqv` (Bolts) | the sheet of its quality |
| Potion of Life | base code `xyz`, type `ques` (Quest) | materials |
| Malah's Potion | base code `ice`, type `ques` (Quest) | materials |
| Elixir | base code `elx`, type `elix` (Elixir) | materials |

The last three are named potions, but they are not potions for the game: their type is not `poti` (Potion) nor one that derives from it.

### Order of recognition

([`RG-EXP-02`](functional-specification.md#rg-exp-02))

1. A runeword is recognised first.
2. Then a charm, by its category.
3. Then the quality.

### Rows and format

- **Rows** ([`RG-EXP-03`](functional-specification.md#rg-exp-03), [`RG-EXP-04`](functional-specification.md#rg-exp-04)): 14 columns, in the interface language for the labels and in the item language for the item texts.
- **Format**: an unknown format is refused before any scan.

## Item move

(Backlog task TASK-8)

- **User-visible rules**: [`EF-DEP-01`](functional-specification.md#ef-dep-01) to [`EF-DEP-07`](functional-specification.md#ef-dep-07), [`RG-DEP-01`](functional-specification.md#rg-dep-01) to [`RG-DEP-19`](functional-specification.md#rg-dep-19).
- **Where the code is**: [Implementation of the business rules](../technical/rules-implementation.md#item-move): one line per module with what it does, and the API code of each refusal.

The whole path of a move, each step detailed in the sections below:

```mermaid
flowchart TD
    A[Move or preview asked] --> B{"Checks, in order<br/>(Check order)"}
    B -- one fails --> R[Refused, with its reason<br/>nothing written]
    B -- all pass --> C{Preview or execution?}
    C -- preview --> P[Destination and warnings returned<br/>nothing written]
    C -- execution --> D{Same fingerprint<br/>as shown?}
    D -- no --> R2[Refused: the item changed<br/>since it was shown<br/>nothing written]
    D -- yes --> E[Graft of the bytes, in memory]
    E --> F{Read-back: every list holds<br/>exactly the expected bytes?}
    F -- no --> R3[The move failed<br/>nothing written]
    F -- yes --> G[Each save copied to .bak<br/>and written to .tmp]
    G --> H{Every .tmp renamed?}
    H -- yes --> OK[Item moved<br/>the saves scanned again]
    H -- no --> R4[Write error: saves put back<br/>from their .bak, the saves scanned again]
```

"The saves scanned again": the application drops what it knows of the saves, so the next read scans them again.

### Item id

The game gives each complete item an identifier when it creates it:

- 32 bits;
- never changed while the item lives.

The application names an item by this identifier, so the name of an item does not change when it moves. Three cases need more than the identifier:

| Case | The item is named by |
| --- | --- |
| several items of the scanned saves hold the same identifier (a duplicated item) | its save and its identifier, for each copy |
| its own save holds it twice | its save and its order number in the save |
| a compact item, which has no identifier | its save and its order number in the save |

How these names are written: [Implementation, Item id](../technical/rules-implementation.md#item-id).

### Compact items

([`RG-DEP-19`](functional-specification.md#rg-dep-19))

Deduced from the game. The bases whose column `compactsave` of `misc.txt` is 1 are saved in the short form of the game: with the compact flag, and without identifier. Version 105 has 109 of them:

- the 33 runes;
- the 35 gems and skulls;
- the healing, mana, stamina, antidote, thawing and rejuvenation potions, the elixir;
- the scrolls of town portal and identify;
- the 12 quest items of `misc.txt`: scroll of Inifuss, key to the Cairn stones, jade figurine, golden bird, Lam Esen's tome, Horadric scroll, Mephisto's soulstone, book of skill, Khalim's eye, heart and brain, scroll of resistance;
- gold, the torch and the ear.

Two rules:

- they move only inside their own save;
- they never go into the buffer.

### A move, never a copy

([`EF-DEP-01`](functional-specification.md#ef-dep-01), [`RG-DEP-13`](functional-specification.md#rg-dep-13))

- The item leaves its source and appears at its destination, in one write.
- It never exists twice.
- It never disappears.

### Graft of bytes

The move is not a full writer. It never encodes a save again from what it read. It moves the bytes of the item:

1. The move cuts the bytes of the item, its socketed items included, out of the source list.
2. It inserts them as they are at the end of the destination list. For a move inside one list, it leaves them in place.
3. Only bits 35 to 52 of the item change: mode, body slot, column, row, page (see [Where an item lies](#where-an-item-lies)).
4. Then these are corrected:
   - the item counts of the lists;
   - the size and the checksum of a `.d2s`;
   - the 16-bit size of a tab of a `.d2i`.

Two consequences:

- Nothing re-encodes an item: its unique identifier, its properties and its sockets stay as they are ([`RG-DEP-14`](functional-specification.md#rg-dep-14)).
- The graft refuses an item on the ground. Its position is longer: 16 bits per coordinate.

### Check order

A move and a preview check, in this order:

1. the game is not running ([`RG-DEP-10`](functional-specification.md#rg-dep-10));
2. the source save can be read ([`RG-DEP-16`](functional-specification.md#rg-dep-16));
3. the item is found in it;
4. the source is a place the move takes ([`RG-DEP-03`](functional-specification.md#rg-dep-03));
5. the destination save can be read ([`RG-DEP-16`](functional-specification.md#rg-dep-16));
6. the Horadric Cube rules ([`RG-DEP-01`](functional-specification.md#rg-dep-01));
7. the compact item rule ([`RG-DEP-19`](functional-specification.md#rg-dep-19));
8. the hidden item rule ([`RG-DEP-18`](functional-specification.md#rg-dep-18));
9. the two saves have the same version ([`RG-DEP-09`](functional-specification.md#rg-dep-09));
10. then the place:
    - the character has a cube, for a move into the cube ([`RG-DEP-04`](functional-specification.md#rg-dep-04));
    - one unique per `carry1` group in an inventory ([`RG-DEP-02`](functional-specification.md#rg-dep-02)). `carry1` is a column of `uniqueitems.txt`. It gives a group of uniques, and an inventory holds one unique of each group at most (see [One unique per inventory](#one-unique-per-inventory));
    - the size of the item is known ([`RG-DEP-05`](functional-specification.md#rg-dep-05));
    - the chosen cell, or else the first free cell ([`RG-DEP-05`](functional-specification.md#rg-dep-05));
    - or, for the equipment, the equipment rules and their warnings ([`RG-DEP-06`](functional-specification.md#rg-dep-06) to [`RG-DEP-08`](functional-specification.md#rg-dep-08)).

The execution then checks that the item has not changed since it was shown: it compares its [fingerprint](#fingerprint) ([`RG-DEP-11`](functional-specification.md#rg-dep-11)). Only then does it graft. A preview writes nothing.

### Game running

([`RG-DEP-10`](functional-specification.md#rg-dep-10))

- While the game runs, every preview, series preview and move is refused.
- This refusal can never be forced.
- The actions on the buffer stay allowed: they write no save.

### Refusals and their API codes

- A refusal gives its reason only, in the interface language. The interface names the item in front of it ([`RG-DEP-17`](functional-specification.md#rg-dep-17)).
- Warnings (class, level, strength, dexterity) never refuse a move by themselves. The interface does not move an item that has some ([`RG-DEP-08`](functional-specification.md#rg-dep-08)).
- A failed move writes nothing, or puts the saves back ([`RG-DEP-13`](functional-specification.md#rg-dep-13)).

The API code of each refusal: [Implementation of the business rules](../technical/rules-implementation.md#refusals-and-their-api-codes).

### All or nothing and read-back

([`RG-DEP-13`](functional-specification.md#rg-dep-13))

1. The move reads each rewritten save again in memory, before it writes anything. Each list must hold exactly the expected bytes. This covers every tab of a `.d2i`, the materials and chronicle tabs included. Otherwise the move fails, and nothing is written.
2. Each save is copied to `<file name>.bak`, overwriting the previous copy.
3. Its new content is written to `<file name>.tmp`.
4. Once every copy and every temporary file is written, the temporary files are renamed over the saves.
5. If a rename fails, the saves already rewritten are put back from their `.bak`.

Also:

- a read-only save is refused;
- as soon as the rewrite was attempted, even if it failed, the application drops what it knows of the saves. The next read scans them again.

### One write at a time

([`RG-DEP-13`](functional-specification.md#rg-dep-13), [`RG-COP-05`](functional-specification.md#rg-cop-05))

A single lock covers the writes of the saves. These take it:

- the move;
- the archiving;
- the backup, around the copy of the files;
- the git commit of the saves, from the staging of the files to the reading of the commit created.

So a backup never sees an item twice, or not at all, between the two renames of a move. A second write waits.

### Series

([`RG-DEP-11`](functional-specification.md#rg-dep-11), [`RG-DEP-12`](functional-specification.md#rg-dep-12))

- The preview of a series places the items in the order received. It places each accepted item on a simulated destination, which the next items see.
- A refused item takes no room.
- The interface then moves the movable items one by one, in that same order.
- After each move, it finds the next item again by its [fingerprint](#fingerprint).
- An item of the destination save first leaves its own cells.

**Limited uniques in a series** ([`RG-DEP-02`](functional-specification.md#rg-dep-02), see [One unique per inventory](#one-unique-per-inventory)):

- a limited unique placed in the inventory by an earlier item of the series counts for the next ones: a second Gheed's Fortune, or a second renewed sunder charm, is refused;
- one moved out of the inventory by an earlier item no longer counts.

### Undo of a drop

([`EF-DEP-07`](functional-specification.md#ef-dep-07))

The undo is a rule of the application. The game has no such action.

- The undo is a second move, in the other direction. It goes through the [checks](#check-order) of any move.
- The item goes back to its owner, its place and its cell of origin. In the equipment of a character or of its mercenary, it goes back to its slot of origin.
- The undo checks the [fingerprint](#fingerprint) of the item, as any move does.
- The warnings (class, level, strength, dexterity) do not stop the undo. The item was there before the drop.
- Only the last move can be undone.

The undo is not a roll-back of the file:

- each save has a single `.bak` copy ([All or nothing and read-back](#all-or-nothing-and-read-back)). The undo replaces the copy made before the drop;
- the item can change its rank in its list of origin ([Graft of bytes](#graft-of-bytes)):

| Drop | Rank of the item after the undo |
| --- | --- |
| inside one list: from the inventory to the personal stash of a character, or inside one tab of a shared stash | the same: the drop and the undo leave the item in place in its list |
| from one list to another: to another save, to another tab, or between a character and its mercenary | the last: the undo puts the item at the end of its list of origin |

The undo never uses this rank to find the item.

The name of an item can change with the drop ([Item id](#item-id)). So the undo finds the item first:

| Item | How the undo finds it |
| --- | --- |
| a complete item whose identifier is held once | by its identifier, which has not changed |
| a duplicated item | by its place and its fingerprint, read again in its save |
| a compact item | by its place and its fingerprint, read again in its save |

Cases without an undo:

| Case | Why |
| --- | --- |
| "Move to…" | it can move several items. The undo covers the drop of one item |
| a refused drop | nothing has moved |
| a hidden item taken out of a shared stash | a hidden item never goes to a shared stash ([`RG-DEP-18`](functional-specification.md#rg-dep-18)) |
| another drop or a "Move to…" since | only the last move can be undone |
| another message, or another game mode, since | the offer goes with its message |

Where the code is: [Implementation, Undo of a drop](../technical/rules-implementation.md#undo-of-a-drop).

### Packing of a series

(Backlog task TASK-8)

A choice of the application, not a rule of the game.

**Placing order.** The interface sends the series in its placing order:

1. the rearrangements of the destination first: items already there, dragged elsewhere in the preview, in the order of the drops;
2. then the items with a chosen cell or slot, in the order of the series;
3. then the others by height descending, then area descending, then the order of the series;
4. an item without a size (width or height 0 or unknown) last.

**Bounded search.** When an item still finds no room in a grid, the server runs a bounded search:

- **How**: depth first over the free cells, in the game's order. An item it cannot place is "not placed".
- **Cost**: deterministic, at most 10 000 placements tried, a few milliseconds.
- **On what**: the items of that grid without a chosen cell that come from **another save** than the destination.
- **What keeps its place**: the items moved inside the destination save, the chosen cells and the equipment.
- **Cells left by an item of the destination save**: they count as free to the search when the item comes before every item the search moves. These are the rearrangements of the destination, sent first by the interface. Otherwise they count as taken. So the moves stay valid in the order received, which is the order of execution.
- **Result**: the search keeps a placement only if it fits strictly more of these items. On a tie, the first free cells win.
- **Check again**: the placement found is checked again by the sequential rules (cube, one unique per `carry1` group…), in the order received.

**Known limit.** The search can leave out a charm of a `carry1` group. A later charm of the same group can then be accepted, on the first free cell. That place is valid only in the order received. This is very unlikely.

### Buffer

([`RG-DEP-15`](functional-specification.md#rg-dep-15))

The buffer holds references only, never the items. A reference records:

- the file;
- the list;
- the byte range of the item;
- its 32-bit identifier;
- its [fingerprint](#fingerprint);
- its name.

The references are kept in a file of the data folder ([storage.md](../technical/storage.md#move-buffer)).

**Adding an item.** The application reads the file again, at the number the last scan gave the item.

1. **Item changed.** This check comes before any other check of the item. The item must still have the game identifier the scan saw. Otherwise it is refused: the save changed since the scan. The item is not looked for elsewhere in the file. From a favourite list, it is reported as not found, and the others are added.
2. **Source.** The sources the move refuses are refused ([`RG-DEP-03`](functional-specification.md#rg-dep-03)).
3. **Duplicate.** An item already in the buffer is refused. For an item with an identifier, that is the same identifier in a file of the same name. For an item without identifier, it is the same place of the same file.

**Reading the buffer.** At each read, a reference is looked for in its file, then in the file of the same name of the other folders: the root, then the archive folders by name.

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

- **A reference with an identifier** is looked for in every list of the file. The first candidate file that holds it decides: found if the fingerprint is the same, modified otherwise.
- **A reference without identifier** is found by the same fingerprint in the same list, its recorded place first.
- Missing or modified references are removed with a message.
- An unreadable candidate file keeps the reference, unverified.
- Socketed items are never looked for alone.

### Fingerprint

([`RG-DEP-11`](functional-specification.md#rg-dep-11), [`RG-DEP-15`](functional-specification.md#rg-dep-15))

The fingerprint of an item is a 64-bit hash of its bytes, its socketed items included. The hash counts the position bits (35 to 52) as zeros. So an item only moved in the game is not seen as modified.

## Favourite lists

(Backlog task TASK-26)

A favourite list is a named list of precise items, kept by the application.

- **User-visible rules**: [`EF-FAV-01`](functional-specification.md#ef-fav-01) to [`EF-FAV-08`](functional-specification.md#ef-fav-08), [`RG-FAV-01`](functional-specification.md#rg-fav-01) to [`RG-FAV-07`](functional-specification.md#rg-fav-07).
- **Where the code is**: [Implementation of the business rules](../technical/rules-implementation.md#favourite-lists).

### An entry is a game identifier

Each entry of a list is keyed by a game identifier. The game gives this 32-bit identifier to a complete item when it creates it (TASK-49, see [Item id](#item-id)). The key is never a place, a file or a description to match. How the identifier is written: [Implementation, Favourite lists](../technical/rules-implementation.md#favourite-lists).

What follows from it:

- an item moved, in the game or by the application, stays the same entry;
- an item no longer in the saves stays in its list, but is not found any more ([`RG-FAV-03`](functional-specification.md#rg-fav-03)).

An entry is only a reference:

- the same identifier may be in any number of lists;
- each list sees the same copies and is refreshed alike;
- removing it from one list leaves it in the others.

Source: deduced from the game (the identifier never changes while the item lives).

### Items that cannot be favourites

| Item | Why |
|---|---|
| a compact item: a base whose column `compactsave` of `misc.txt` is 1 (see [Compact items](#compact-items)) | it has no game identifier, so a list could not find it again |
| a hidden item: a miscellaneous item ([`RG-OBJ-01`](functional-specification.md#rg-obj-01)) while the setting "Show miscellaneous items in the item lists" is off | like the buffer |

Source: deduced from the game.

The checks are made in this order:

1. the list is looked for (an unknown list is not found, whatever the item);
2. the item is known in the last scan, among the listed items and the hidden items served to the layouts;
3. the item is not compact;
4. the item is not hidden.

An entry added while the setting was on stays in its list. While the setting hides it, it has no copy, because the copies are the **listed** items only. It is then shown as not found.

### The entry keeps a snapshot

An entry keeps what the scan described of its item, so that an entry without copy is still shown by its name and its image:

- name and base name;
- quality;
- base code;
- category;
- image variant;
- unique and set item ids;
- inventory size.

Adding an identifier already in the list changes nothing.

### Order of a list

A list has an order of its own. No action sorts its entries.

| Action | Position of the entries |
|---|---|
| an item is added without a position | it goes to the end |
| an item is added at a position | it takes this position. The entries after it move down by one |
| an item is added at a position beyond the end | it goes to the end |
| an item already in the list is added again | it keeps its position, whatever the position asked for |
| an entry is removed | the entries after it move up by one |

So an item removed from a list can be added again at its former position. The last scan must still find it. It must not be one of the [items that cannot be favourites](#items-that-cannot-be-favourites).

This order is a choice of the application, not a rule of the game.

### Copies of an entry

The copies of an entry are the listed items of the last scan that hold its identifier.

| Copies found | Meaning |
|---|---|
| none | the entry is not found |
| one | the item |
| several | a duplicated identifier: each copy is shown |

The copies are in the order of the scan: the active saves before those of the archive folders.

A request does not read the saves to find the copies. An item moved since the last scan is found again once the saves are scanned.

### Refresh after each scan

**When.** After each scan of the saves, once the scan is recorded in the history. A scan runs:

- at start;
- on the timer;
- while the game runs;
- on a manual scan;
- after an archiving;
- after a move;
- after a change of settings.

**What.** For every entry that has a copy, the scan takes again from its **first copy** in scan order:

- its snapshot, in the item language of the scan;
- its **last known location**: owner kind, identifier and name, archive folder, location key, cell or slot.

An entry without copy keeps both as they are. Its last known location stays absent until a scan finds it.

**Writing.**

- Only a list whose entries changed is written.
- A failed write is logged and does not fail the scan: the next scan tries again.
- The lists answered to a request show the same refresh, computed on the snapshot of the request.

### A list put in the buffer

The application adds the first copy of each entry to the current buffer, in the order of the list. The copies go after what the buffer already holds, in one write.

| Case of an entry | What happens | Reported |
|---|---|---|
| its copy is already in the buffer | skipped | as already in the buffer |
| it has no copy | nothing is added | as not found |
| the buffer refuses its copy, for example a source the move does not take ([`RG-DEP-03`](functional-specification.md#rg-dep-03)) or a save that cannot be read | nothing is added | as not found, the reason not detailed |
| it has several copies | the first one in scan order is added | as first copy only |

Around the action:

- the list itself is never changed;
- it is allowed while D2R runs, because no save is written;
- only a failure to write the buffer fails the whole action, and then nothing is added.

### List names

Each list is kept as one file named after it ([storage.md](../technical/storage.md#favourite-lists)). So a list name follows the Windows rules of a single-level file name:

- trimmed of its Unicode whitespace;
- 1 to 80 UTF-16 units;
- no character Windows forbids: `<>:"/\|?*` and the control characters;
- no leading or trailing dot;
- not a device name: `CON`, `PRN`, `AUX`, `NUL`, `COM0`–`COM9`, `LPT0`–`LPT9`.

As for an archive folder, no name is reserved: `backup` is an ordinary name.

Names and case:

- names are unique **regardless of case** (Unicode lower case);
- the names of the list files that cannot be read count too: such a file is never overwritten;
- a rename may change the case only;
- lists are sorted by name regardless of case. The sort reads a [ligature](#ligatures-in-the-sorted-names) as its two letters;
- every action finds a list regardless of case (`Runes`, `runes`).

### Deleting a list, removing an entry

- A deleted list deletes its file only, never an item of the saves.
- An entry is removed by its identifier (how it is compared: [Implementation, Favourite lists](../technical/rules-implementation.md#favourite-lists)).

## Game modes

(Backlog task TASK-76)

- **User-visible rules**: [`EF-MOD-01`](functional-specification.md#ef-mod-01) to [`EF-MOD-04`](functional-specification.md#ef-mod-04), [`RG-MOD-01`](functional-specification.md#rg-mod-01) to [`RG-MOD-10`](functional-specification.md#rg-mod-10).
- **Where the code is**: [Implementation of the business rules](../technical/rules-implementation.md#game-modes).

The game keeps its characters in separate modes. A game mode is a kind of game, and softcore or hardcore. The application supports four modes:

| Kind of game | Softcore | Hardcore |
|---|---|---|
| Expansion (Lord of Destruction) | a mode | a mode |
| Reign of the Warlock | a mode | a mode |

### Classic is not supported

Classic is the game without its expansions. The application does not support it, by choice.

Reason: the application exists to pass items between characters, and the game gives Classic no way to do it. Classic has no shared stash, and its other rules differ too (four acts, a personal stash of 24 cells, other statistics).

Source: deduced from the game, which writes no shared stash file when a Classic character is created.

| What | Rule |
|---|---|
| a Classic character save (game version 1) | ignored wherever it lies: not listed, not searched, not counted, never the origin nor the destination of a move, never a character of the same name |
| the log | says so once per file, as a warning |
| the moves of files between folders | still treat the file as a file |
| the backup | does not copy it ([Backups per mode](#backups-per-mode)) |

### Mode of a save

| Save | Kind of game | Hardcore | Source |
|---|---|---|---|
| a character (`.d2s`) | its game version: 2 Expansion, 3 Reign of the Warlock | its hardcore flag (`0x04` of the character flags) | read in the save |
| a shared stash (`.d2i`) | Reign of the Warlock when the file name starts with `modern`, the Expansion otherwise | `hardcore` in the file name | deduced from the game: it writes `ModernSharedStash…V2.d2i` for Reign of the Warlock and `SharedStash…V2.d2i` for the Expansion |

- The case of the file name does not count.
- A character whose file cannot be read, or whose game version is not 1, 2 or 3, has no known mode.

### One mode at a time

The application shows the saves of one mode, the mode shown.

| Follows the mode shown | Covers every mode |
|---|---|
| the characters and the shared stashes listed | the backup of the saves, which fills one dated folder per mode |
| the items, their search and their counts of copies | the moves of files between folders |
| the count of characters of a folder | the warning of a character of the same name in another folder |
| the move buffer and the favourite lists | the detection of a change of the saves |
| the dated backups offered for a restore, and their characters | |

- A character without a known mode is listed in every mode, with its error.
- The move buffer and the favourite lists are kept per mode. Those that existed before the modes belong to Reign of the Warlock softcore.
- The favourite lists that existed before the modes are moved to the folder of the lists of Reign of the Warlock softcore at their first use. Each keeps its name, and its items in the same order.
- A list of that mode may already have the same name, regardless of case. Then the moved list is renamed `<name> (2)`, or the first free number after it, so that both are shown.
- A file that cannot be read or moved is left where it is. It is tried again at the next use.

Details: [storage.md](../technical/storage.md#lists-found-at-the-root).

### Which mode is shown

The mode shown is always the mode chosen.

| Case | Mode shown |
|---|---|
| no mode ever chosen (first start) | Reign of the Warlock softcore, the default mode |
| the mode chosen has saves | the mode chosen, with its saves |
| the mode chosen has no save (no character, no shared stash) | the mode chosen, empty: its lists, its move buffer, its favourite lists and its dated backups are those of that mode |

- The mode is never replaced by another one that has saves.
- The mode chosen is kept from one start to the next.
- The user can lock the mode shown in the settings. Only the user locks or unlocks it.
- While the mode is locked, no change of mode is accepted. The mode stays shown even when it has no save.

### No exchange between modes

Source: deduced from the game, which never lets two characters of different modes meet, and gives each mode its own shared stash.

| Move | Result |
|---|---|
| between two saves of the same mode | allowed, under the rules of the [item move](#item-move) |
| between two saves of different modes (two characters, a character and a shared stash, two shared stashes) | refused, in both directions |
| with a character without a known mode and a save of a known mode | refused |
| from or to a dead hardcore character, inside its own save included | refused |
| from or to a dead softcore character | allowed |

- The mode is checked as soon as both saves are read, before the other rules of the move.
- The same refusals apply to the preview, to a series and to an item dropped from the buffer.
- An item of a save of another mode than the one shown cannot be put into the buffer.

### Shared stash of an archive folder

Source: deduced from the game, which only keeps its shared stashes in the saves folder.

- A shared stash file lying in an archive folder is ignored: not listed, not searched, not counted, never the origin nor the destination of a move.
- The moves of files still treat it as a file. The backup does not copy it.
- The log says so once.

### Archive folders

- The count of characters of a folder counts the characters listed in the mode shown.
- A folder may list no character in the mode shown and still hold saves of other modes. Such a folder cannot be deleted, and the refusal says why.

### Backups per mode

A backup never mixes two modes: each mode has its own dated folder in the backup folder.

| Mode | Dated folder |
|---|---|
| Reign of the Warlock, softcore | `YYYYMMDD-ROTW` |
| Reign of the Warlock, hardcore | `YYYYMMDD-ROTW-HC` |
| Expansion, softcore | `YYYYMMDD-EXPANSION` |
| Expansion, hardcore | `YYYYMMDD-EXPANSION-HC` |

What a backup copies:

| File | Copied into |
|---|---|
| the files of a readable character, in the saves folder or in an archive folder | the folder of its mode, at the same place |
| a shared stash of the saves folder | the folder of its mode |
| the collection of a mode whose collection is started, taken from the data folder | the folder of its mode, as `collection.json` at its top ([Backups of a collection](#backups-of-a-collection)) |
| a character save (`.d2s`) that cannot be read, and the files of that character in the same folder | nowhere. The backup ends with an error |
| a Classic character, a character of an unknown game version, a shared stash of an archive folder, any other file | nowhere. This is not an error |

**A save that cannot be read.** There are three cases:

- its file cannot be opened;
- the date of its file cannot be read;
- its content cannot be read.

In each case:

- The backup ends with an error. The history of the backups names the file and gives the reason. It lists 50 causes at most.
- The result of the last backup and the log give the first cause only. The log adds the number of the other ones.
- The other files of the saves are copied. When another folder holds a readable character of the same name, that character is copied into the folder of its own mode, whatever this mode is.

What the backup still removes depends on the case:

| What failed in the backup | [Older copies of the day](#one-copy-of-a-character-per-backup-of-the-day) | [Oldest backups](#backups-kept) |
|---|---|---|
| only the content of one or more saves | removed, except those of a character of the same name as such a save | removed |
| a save that cannot be opened, or whose date cannot be read | none is removed | none is removed |
| a folder of the saves that cannot be listed | none is removed | none is removed |
| the copy of a file, a collection included | removed, except those of the character not copied | none is removed |
| the copy of a mode, stopped before its end: for example, its dated folder cannot be created | removed for the characters copied before the stop, and in the other modes | none is removed |
| the whole backup: the saves folder is missing, or the backup folder is inside it | none is removed | none is removed |

With several failures, a removal takes place only when each of them allows it.

To know the mode, the backup reads the part of the save before the items. The content cannot be read when this reading fails. Examples:

- the file is damaged or cut before its items;
- its save format is older than 97;
- a patch of the game changed what comes before the items, and the application does not know the new format yet.

When only the items cannot be read, the save still gives its mode. The backup copies it like any other save.

Source: a choice of the user. The file of a Classic character, or of a character of an unknown game version, is healthy. The application does not support its mode. The backup leaves it out without an error. This is a choice of the user too.

Other rules:

- An empty collection, dated or not, is not copied when its mode has no character.
- Every backup, whatever triggers it, fills the folder of each mode that has something to copy: files, a collection, a dated collection or trophies.
- A mode with nothing to copy gets no folder.
- A restore only offers the dated folders of the mode shown, and only restores a character of that mode.
- A dated folder without a mode in its name (`YYYYMMDD`, written before the modes) is neither listed, nor completed, nor renamed. Only the removal of the oldest backups can delete it ([Backups kept](#backups-kept), [`RG-COP-08`](functional-specification.md#rg-cop-08)).

### One copy of a character per backup of the day

In the dated folder of the day of a mode, a character has a single copy, the most recent one ([`RG-COP-07`](functional-specification.md#rg-cop-07)). A character is recognised by its name, whatever the case.

**Which character is copied.** When the saves hold the same name in several folders of one mode (the active characters and an archive folder):

| Case | Character copied |
|---|---|
| one save file (`.d2s`) is more recent than the others | that one |
| the same date | the active character, then the archive folders in the order of their names |

The files of the other characters of that name are not copied. The choice is made in each mode on its own: two characters of the same name in two modes go to two dated folders.

**What is removed.** After the copy of a mode, the backup looks at each character copied. Its files may also lie in another folder of the dated folder of the day. The backup removes them: the files of the character ([`RG-ARC-01`](functional-specification.md#rg-arc-01)), nothing else.

| Situation | Result |
|---|---|
| a character archived, given back to the game or moved to another archive folder since the last backup of the day | its older copy leaves the backup of the day |
| a character that is no longer in the saves of the mode | its copy stays in the backup |
| the copy of the character failed or was stopped | nothing of it is removed |
| during the backup, a save could not be opened, or its date could not be read | nothing is removed in that backup: that save may be the most recent one |
| during the backup, the content of a save could not be read: the characters of that name | their copies stay in every mode, because the mode of that save is unknown: one of them may be the last readable copy of that save |
| during the backup, the content of a save could not be read: the other characters | their older copies are removed |
| during the backup, a folder of the saves could not be listed | nothing is removed in that backup: a save of that folder may be the most recent one |
| a file that cannot be removed | it is logged, the other files are removed and the backup goes on |

- Only the dated folder of the day is cleaned this way. The backups of the other days are only deleted whole, by the removal of the oldest backups ([Backups kept](#backups-kept)).
- The shared stashes and the other files are not concerned.
- A folder of the backup emptied this way stays, empty. A backup only shows the folders that hold characters.

### Backups kept

After each backup that ends without error, only the most recent dated folders are kept ([`RG-COP-08`](functional-specification.md#rg-cop-08), [`EF-COP-04`](functional-specification.md#ef-cop-04)). The rule also applies when the only failures of the backup are saves whose content cannot be read. The number of backups kept is a setting, 10 by default:

| Group | Kept |
|---|---|
| each game mode (`YYYYMMDD-ROTW`, `YYYYMMDD-ROTW-HC`, `YYYYMMDD-EXPANSION`, `YYYYMMDD-EXPANSION-HC`) | its newest folders, by the date of their name |
| the folders without a mode (`YYYYMMDD`) | a group of their own, which keeps its newest folders too |

- The other folders are deleted for good, without going through the Recycle Bin.
- A setting of 0 keeps every backup.
- A folder the backup just wrote is never deleted.
- Only a folder whose name is exactly a valid date, with or without a known mode suffix, is counted and deleted. Any other folder or file of the backup folder is left alone.
- A backup with any other failure deletes nothing.
- A save whose content cannot be read does not protect the older backups. The last readable copy of its character is deleted with its dated folder, like any other.
- A folder that cannot be deleted is logged. The backup does not fail for it.

### Deleting a backup

The user can delete a dated backup of the mode shown, one at a time ([`EF-RST-04`](functional-specification.md#ef-rst-04), [`RG-RST-08`](functional-specification.md#rg-rst-08)):

- the folder goes to the Windows Recycle Bin, from where it can be put back;
- only a backup the restore lists can be deleted. A folder of another mode, a folder without a mode or a folder that is not a date is refused as unknown;
- if the Recycle Bin refuses the folder, the deletion fails and the folder stays.

**What runs at the same time.** A deletion never runs at the same time as a backup, another deletion, an import of the data or a restore of the collection. The action asked second is refused, and its message names what runs. One action is not refused: a backup asked during a deletion waits for the end of the deletion. The table gives each case:

| Running | Asked meanwhile | What happens |
|---|---|---|
| a backup of the saves | a deletion of a backup | refused: a backup is running |
| another deletion of a backup | a deletion of a backup | refused: a backup deletion is running |
| an import of the data, while it writes | a deletion of a backup | refused: an import is running |
| a restore of the collection | a deletion of a backup | refused: a restore of the collection is running |
| a deletion of a backup | a backup of the saves, manual or scheduled | not refused: the backup waits for the end of the deletion |
| a deletion of a backup | a restore of the collection | refused: a backup deletion is running |
| a deletion of a backup | an import of the data | refused: a backup deletion is running |
| a deletion of a backup | a restore of a character | not refused: the restore does not touch the backups |

## Mules

A mule is a character whose name matches the mule pattern, a regular expression set in the settings ([`EF-MULE-01`](functional-specification.md#ef-mule-01)):

- the comparison ignores the case;
- the default pattern is `^(Mule|Toto)`;
- an empty pattern means no mules.

## Saves backup

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#saves-backup).

### What is copied

- The backup copies the whole saves folder, archive subfolders included, to `<backup folder>/YYYYMMDD-<mode>`. `YYYYMMDD` is today's local date. There is one folder per game mode ([`EF-COP-01`](functional-specification.md#ef-cop-01), [Backups per mode](#backups-per-mode)).
- The collection of each mode whose collection is started is copied into the folder of its mode ([Backups of a collection](#backups-of-a-collection), [`EF-COL-10`](functional-specification.md#ef-col-10)). An empty collection is not copied when its mode has no character.
- A file is copied only if it is missing from the backup, or if its size or its date differs, with a tolerance of one second ([`RG-COP-01`](functional-specification.md#rg-cop-01)).
- The copy keeps the original date of the file ([`RG-COP-01`](functional-specification.md#rg-cop-01)).
- A file that has disappeared from the saves stays in the day's backup ([`RG-COP-02`](functional-specification.md#rg-cop-02)). A backup removes only:
  - the older copies of a character in the backup of the day ([One copy of a character per backup of the day](#one-copy-of-a-character-per-backup-of-the-day), [`RG-COP-07`](functional-specification.md#rg-cop-07));
  - the whole dated folders beyond the number of backups kept ([Backups kept](#backups-kept), [`RG-COP-08`](functional-specification.md#rg-cop-08)).

### What is left out

Neither copied by the backup nor committed by git:

| Left out | Requirement |
|---|---|
| hidden folders (`.git`…) | [`EF-COP-01`](functional-specification.md#ef-cop-01) |
| the safety copies (`*.bak`) and the temporary files (`*.tmp`) of the item move, whatever the case of their extension | [`RG-COP-05`](functional-specification.md#rg-cop-05) |
| the versions set aside by a restore: they are in the data folder, outside the saves | [`RG-COP-06`](functional-specification.md#rg-cop-06), [`RG-RST-04`](functional-specification.md#rg-rst-04) |

### No truncated file

([`RG-COP-03`](functional-specification.md#rg-cop-03))

1. The file is copied to `<file>.d2rtmp`.
2. The `.d2rtmp` is renamed to the file.

If the copy or the rename fails, the `.d2rtmp` is deleted. If it cannot be deleted, the failure reason of the file says so. It gives the name of the `.d2rtmp` and why it could not be deleted (message: [functional specification](functional-specification.md#49-backing-up-the-saves-backups-tab)).

### Folders and paths

- An entered path (saves folder, backup folder, SSH key) is used as typed, trimmed of the Unicode whitespace. The trim removes no-break spaces and keeps control characters. The setting keeps the text as entered ([`RG-REG-02`](functional-specification.md#rg-reg-02)).
- The backup folder is absolute. It is never inside the saves folder, because the scan would see archive folders there. A folder that breaks this rule is refused when the settings are saved, and the rule is checked again at every backup ([`RG-COP-04`](functional-specification.md#rg-cop-04)).
- Backups do not overlap ([`RG-COP-04`](functional-specification.md#rg-cop-04)).

### Triggers

([`EF-COP-02`](functional-specification.md#ef-cop-02))

| Trigger | When |
|---|---|
| startup | when the application starts, if the setting of the backup at startup is on |
| launch of the game | when the game is launched |
| during the game | every N minutes while the game runs, only if N > 0 |
| close of the game | when the game is closed |
| daily | every day at the time of the setting of the daily backup, local time |
| manual | the button of the interface, even with the backups disabled |

- Whether the game runs is checked every 15 seconds.
- The daily time is always kept as `HH:mm`. A time typed `7:05` becomes `07:05`, in the interface, in the settings file or in the configuration.
- Nothing automatic happens while the automatic backup is disabled or the backup folder is empty.

The codes of the triggers and the setting keys: [Implementation, Saves backup](../technical/rules-implementation.md#saves-backup).

## Git of the saves

([`EF-GIT-01`](functional-specification.md#ef-git-01), [`EF-GIT-03`](functional-specification.md#ef-git-03), [`RG-GIT-01`](functional-specification.md#rg-git-01))

After a backup, the application can commit the saves folder into the user's git repository and push it.

The commands, the options and the environment given to git: [Implementation of the business rules](../technical/rules-implementation.md#git-of-the-saves).

### When it runs

All of these must be true:

- the automatic backup is enabled and the git setting is on. This holds for a manual backup too;
- a backup has just ended, even if it failed;
- the saves folder is in a git repository. It may be a subfolder of the repository.

### What it does

```mermaid
flowchart TD
    A[Backup ended] --> B{Saves folder in<br/>a git repository?}
    B -- no --> N[Nothing]
    B -- yes --> C[Stage the saves folder<br/>without *.bak and *.tmp]
    C --> D{Staged changes<br/>in that folder?}
    D -- yes --> E[Commit that folder only]
    D -- no --> F
    E --> F{Branch tracks a remote branch<br/>and has commits ahead?}
    F -- yes --> G[Push]
    F -- no --> H[End]
```

- Only the saves folder is committed, without the safety copies and the temporary files of the item move ([`RG-COP-05`](functional-specification.md#rg-cop-05)).
- The `.gitignore` and the configuration of the repository are never touched.
- A `.bak` already tracked keeps its last committed version.
- Because the push looks at the commits ahead, a push that failed is tried again after the next backup.

### Which git

- The machine's `git` command, or the one named by an environment variable (its name: [Implementation, Git of the saves](../technical/rules-implementation.md#git-of-the-saves)).
- It is Git for Windows, installed by the user: the Windows installer does not include it.
- It runs with the user's configuration and credentials.
- It runs without a terminal and detached from the console, so it can never wait for an answer.
- It is stopped, with its child processes, after 60 seconds (180 seconds for a push).
- The save files are never transformed: no line-ending conversion.
- A saves folder that belongs to another Windows account is accepted.

### Author of the commit

| `git config user.email` in the repository | Author |
|---|---|
| returns a value | the configured identity |
| returns nothing | `D2R Save Manager`, `d2r-save-manager@localhost` |

### SSH key

The setting of the SSH key is a path, used as typed.

| Setting | SSH used | Effect |
|---|---|---|
| empty | the machine's ssh, in batch mode | a passphrase or an unknown host key makes the push fail at once, instead of waiting for the time limit |
| empty, and the user chose their own ssh command, in the environment of the application or in the configuration of the repository | the user's ssh, unchanged | the user's choice is checked just before the push |
| a key file | ssh with that key only, in batch mode. A new host is accepted and remembered in `<data folder>/known_hosts` | every git process uses it |
| a key file that does not exist | git is not launched | the result is an error that names the missing key |

The variable and the git setting of the user's own ssh command, and the command given to git: [Implementation, Git of the saves](../technical/rules-implementation.md#git-of-the-saves). The message of a missing key: [functional specification](functional-specification.md#49-backing-up-the-saves-backups-tab).

### Commit message

The message comes from the template of the setting of the commit message.

| Placeholder | Replaced by |
|---|---|
| `{date}` | the local date, dd/MM/yyyy |
| `{time}` | the local time, HH:mm:ss |
| `{trigger}` | the label of the trigger, in the interface language |

The default message is the one of the interface language:

| Language | Default |
|---|---|
| English | `D2R backup of {date} at {time} ({trigger})` |
| French | `Sauvegarde D2R du {date} à {time} ({trigger})` |

Rules of the template:

- an empty template means the default;
- it is a single line of at most 200 characters, otherwise it is refused;
- a custom message is never touched;
- when the interface language changes, a message still equal to the default of the former language becomes the default of the new one;
- when the settings are loaded, a message equal to the default of another language becomes the default of the current one. This is done in memory: the settings file follows at its next write.

The commit carries a second paragraph that names the application and the trigger (its exact text: [Implementation, Git of the saves](../technical/rules-implementation.md#git-of-the-saves)).

### Result

The result is written in the backup record:

| Result | Meaning |
|---|---|
| nothing | nothing was committed nor pushed |
| committed | committed, and the branch tracks no remote branch |
| pushed | pushed |
| error | a commit or a push failed. The commit is given if it was created |

A failed commit or push does not mark the backup itself as failed. It is logged as a warning.

The codes of the results and the line of the log: [Implementation, Git of the saves](../technical/rules-implementation.md#git-of-the-saves).

## Restore from a backup

(Backlog task TASK-14; [`EF-RST-01`](functional-specification.md#ef-rst-01), [`RG-RST-01`](functional-specification.md#rg-rst-01) to [`RG-RST-07`](functional-specification.md#rg-rst-07), [`RG-RST-05`](functional-specification.md#rg-rst-05) withdrawn)

Where the code is, and the API code of each refusal: [Implementation of the business rules](../technical/rules-implementation.md#restore-from-a-backup).

### What is restored

([`EF-RST-01`](functional-specification.md#ef-rst-01))

- One character of a dated backup of the mode shown (`<backup folder>/YYYYMMDD-<mode>`, see [Backups per mode](#backups-per-mode)), with all its files ([`RG-ARC-01`](functional-specification.md#rg-arc-01)). Its files are the regular files of its name with a character extension, `.d2s` among them.
- The character is taken at the top of the backup or in one of its archive folders.
- The shared stash is not restored.
- The backup is only read ([`RG-RST-06`](functional-specification.md#rg-rst-06), [`RG-COP-02`](functional-specification.md#rg-cop-02)).

### Check order

Nothing is written before every check has passed.

| # | Check | Refused when |
|---|---|---|
| 1 | the game | `D2R.exe` runs. Never forced ([`RG-RST-01`](functional-specification.md#rg-rst-01)) |
| 2 | the dated folder | its name is not a valid date written `YYYYMMDD` in ASCII digits, then `-` and the suffix of the mode shown. Or its folder does not exist. So a folder `YYYYMMDD` without a suffix, or of another mode, is refused |
| 3 | the folder name | it breaks the rules of an archive folder name ([`RG-ARC-05`](functional-specification.md#rg-arc-05)) |
| 4 | the character in the backup | no `.d2s` of its name, case ignored, at that place of the backup. Or that save cannot be read, or is not of the mode shown |
| 5 | the saves folder | it is not found |
| 6 | the characters of that name in the saves | there is more than one (see [Where the character is restored](#where-the-character-is-restored)) |
| 7 | the set-aside folder | it already exists (see [The current character is set aside](#the-current-character-is-set-aside)) |
| 8 | the stray files | a file would be overwritten (see [No overwriting](#no-overwriting)) |

### Where the character is restored

The application looks for the characters of that name at the top of the saves and in each archive folder. Such a character is a `.d2s` regular file whose base name equals the name, regardless of case. This is the comparison of the archiving.

| Found | What happens | Requirement |
|---|---|---|
| more than one | refused as a name conflict, like an active homonym of the archiving. The message names their folders: the active characters first, then the archive folders by name | [`RG-RST-03`](functional-specification.md#rg-rst-03) |
| exactly one | the target folder is the folder where it is | [`RG-RST-02`](functional-specification.md#rg-rst-02) |
| none | the target folder is the folder the character had in the backup, created if missing (to confirm by use) | [`RG-RST-02`](functional-specification.md#rg-rst-02) |

### The current character is set aside

([`RG-RST-04`](functional-specification.md#rg-rst-04))

All the files of the current character go into `<data folder>\set-aside\YYYYMMDD\<Name>-HHMMSS\`:

- the date and the time are the local ones of the restore (the clock of the machine);
- `<Name>` is the name asked;
- the folders are created if missing;
- if that folder is already there, the restore is refused.

The files are moved in three steps, never by a rename, since the data folder and the saves may be on different drives:

1. each file is copied;
2. each copy is read again and compared with its original. A difference stops the restore, nothing changed;
3. only then are the originals deleted.

The result gives the full path of the folder, for example `C:\Users\player\.d2r-save-manager\set-aside\20261216\Lydia-143012`.

Nothing deletes these versions, except the user, or the uninstaller when the user accepts the deletion of the data.

### No overwriting

([`RG-RST-06`](functional-specification.md#rg-rst-06))

- The restore is refused, before any write, when a file of the target folder is named like a file of the backup and is not one of the current character's. Examples: a key file left without its save, a folder of that name.
- The copy itself never overwrites: it writes `<to>.tmp`, then renames it, keeping the original date.

### Writes, all or nothing

([`RG-RST-07`](functional-specification.md#rg-rst-07))

The writes are made in this order:

1. the target folder, if missing;
2. the set-aside folders, if missing;
3. the copies of the current files into them;
4. the check of these copies;
5. the deletion of the originals;
6. the copies of the files of the backup.

If a write fails, every write already done is undone, the last first:

- the restored files are deleted;
- the originals are put back;
- the set-aside copies and the folders created are deleted.

What cannot be undone is logged as an error. The rest is still undone. The error then says that the restore was interrupted and the files put back (message: [functional specification](functional-specification.md#415-restore-from-a-backup)).

A set-aside copy is deleted by the undo only if its original is back with the same content. Otherwise it is kept, and the error says where.

### One write of the saves at a time

- The restore holds the lock of the writes of the saves from its first check to its last write.
- The library of the saves is invalidated once a write was attempted, success or failure. It is never invalidated after a refusal.
- One information line is logged per restore (its text: [Implementation, Restore from a backup](../technical/rules-implementation.md#restore-from-a-backup)).

## Export and import of the data

(Backlog task TASK-88; [`EF-DON-01`](functional-specification.md#ef-don-01), [`EF-DON-02`](functional-specification.md#ef-don-02))

Where the code is, and the API code of each refusal: [Implementation of the business rules](../technical/rules-implementation.md#export-and-import-of-the-data). Content of the zip and its manifest: [storage.md](../technical/storage.md#export-of-the-data). What an import writes: [storage.md](../technical/storage.md#import-of-the-data).

### What is exported

| Held by the zip | Left out |
|---|---|
| the settings | the move buffers: they only hold references to items of the saves |
| the collection, the dated collection and the trophies of each game mode | the versions of characters and of collections set aside |
| the favourite lists of each game mode | the logs |
| the history of the scans and the history of the backups | the lock of the running instance, the fingerprints of the git servers, the temporary files of the writes, the files of older versions |

- Each file is exported as it is on the disk, only when it exists.
- The export writes nothing, in the data folder nor in the saves.
- A file that cannot be read fails the whole export: no partial zip is sent.

### What is imported

The import reads a zip made by the export. It runs in two steps:

1. The inspection shows what the zip holds and what it would replace. It writes nothing.
2. The import, confirmed by the user, writes it.

**The count of the trophies**, for each game mode whose trophies the zip holds:

| Step | What it gives |
|---|---|
| the inspection | the number of trophies in the zip, and the number the import would add |
| the result of the import | the number added. It is 0 when no trophy was new |

- A trophy is added only when the mode has no trophy of the same start date. A restore follows the same rule.
- The trophies of the mode may be unreadable. The inspection then counts them as none, so every trophy of the zip counts as new. The import itself is refused.

**What is checked first**, the whole zip, before any file is written:

| Check | Refused when |
|---|---|
| the size | the zip holds more than 10,000 files, or more than 256 MiB once its files are inflated |
| the manifest | it is missing, not the first file of the zip, not the manifest of an export, or of another version than 1 |
| the paths | a file is not one of those an export holds (the settings, a collection, a dated collection, the trophies of a mode, a favourite list, a history), or is twice in the zip |
| each file | its reader of the application refuses it: a file that is not valid JSON, a missing field, a newer version of its format |

- The size is checked twice: first what the files declare, then what they really inflate to while they are read. A declared size may lie.
- A folder, an absolute path, `..` or `\` is never one of the files an export holds.
- A zip refused by these checks writes nothing.

**What the import writes:**

- each file of the zip replaces the file at the same path, as it is in the zip;
- the files replaced are not copied first;
- the files of the data folder that the zip does not hold are kept. Only one file can be deleted: the dated collection in progress, when a trophy of the zip already won it (below);
- the settings of the zip are taken as a whole, with one exception: the folder of the saves configured at the start of the application (command line or environment variable). When there is one, the configured folder stays;
- the trophies of the zip are added to those of the mode. The dated collections of the zip follow the rules of a restore (see [Dated collection and trophies of a backup](#dated-collection-and-trophies-of-a-backup));
- a trophy of the zip with the start date of the dated collection in progress ends that dated collection, like at a restore. This holds even when the zip holds no dated collection of that mode;
- a file that cannot be written stops the import. The files written before it stay written, and the message names them.

**What the application does afterwards**, at once, without a restart, even after a failed write:

- it reads the settings again: the scan, the live view, the daily backup and the level of the logs follow the new ones (see [configuration.md](../technical/configuration.md#settings-of-an-import));
- it reads the histories again, the collections of the modes the zip holds, and the dated collections it wrote or removed;
- it scans the saves, whatever the zip holds. The collections imported take at once what the saves hold. The import answers once the scan is over.

**When it is refused:**

| Situation | Refusal |
|---|---|
| a save backup is running | the import waits for no backup: it is refused |
| a backup is being deleted | refused |
| another import is running | refused |
| a backup of the collection is being restored | refused |
| the zip holds another dated collection than the one in progress, and the user made no choice | refused, nothing written |

Each refusal names what runs.

While an import writes, the scans, the changes of the settings, the backups and the writes of the favourite lists wait for its end.

```mermaid
flowchart TD
    Zip[zip of an export] --> Size{10,000 files and 256 MiB inflated at most?}
    Size -- no --> Refused
    Size -- yes --> Manifest{manifest of version 1, first?}
    Manifest -- no --> Refused[refused: not an export, nothing written]
    Manifest -- yes --> Paths{each path a file of an export, once?}
    Paths -- no --> Refused
    Paths -- yes --> Read{each file read by its reader?}
    Read -- no --> Unreadable[refused: the file cannot be read, nothing written]
    Read -- yes --> Inspect[inspection: what would be replaced]
    Inspect --> Confirm{confirmed by the user?}
    Confirm -- no --> Kept[nothing written]
    Confirm -- yes --> Busy{a backup, a deletion of a backup,<br/>another import or a restore<br/>of the collection running?}
    Busy -- yes --> BusyRefused[refused, naming what runs, nothing written]
    Busy -- no --> Dated{another dated collection in progress<br/>and no choice?}
    Dated -- yes --> DatedRefused[refused: the user must choose, nothing written]
    Dated -- no --> Write[each file written in the order of the zip]
    Write -- a file cannot be written --> Stopped[stopped: the files written before it named]
    Write -- all written --> Reload[settings, histories and collections read again]
    Stopped --> Reload
    Reload --> Scan[saves scanned]
```

## Settings priority order

([`RG-REG-01`](functional-specification.md#rg-reg-01))

| Setting | Priority, the first that has a value wins |
|---|---|
| every setting but the saves folder | 1. the settings file 2. the command line 3. environment variables 4. defaults |
| the saves folder | 1. the command line 2. its environment variable 3. the settings file 4. the automatic detection of `Saved Games/Diablo II Resurrected` |

The saves folder is given at the start when the command line or the environment variable gives it. Until the application stops:

- The saves folder cannot be changed. The other settings can.
- A save of the settings keeps the saves folder of the settings file.
- The settings file can give no saves folder, or be unreadable. A save then writes the folder given at the start in it.

The names of the settings file, of the argument and of the variable: [Implementation, Settings priority order](../technical/rules-implementation.md#settings-priority-order).

## Description of an item

Rules of what the application shows of an item: its properties, its icons and what it requires.

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#description-of-an-item).

### Monster names

([`EF-OBJ-01`](functional-specification.md#ef-obj-01))

Some properties name a monster. They are the statistics whose description function is 22 or 23. The description function is the column `descfunc` of `itemstatcost.txt`. Among these statistics is the statistic 155 "Reanimate as".

- The table of the monsters, `monstats.txt`, is not bundled with the application.
- The description only knows the monsters that game items carry: index 1, "Returned" ("Ranimé" in French), read from the game on 2026-12-08.
- An unknown index is displayed as `#<index>`.
- The texts stay those of the game's language files ("Reanimate as", lower case), even if a website displays something else.

### Name of a rare item

([`EF-OBJ-01`](functional-specification.md#ef-obj-01))

The name of a rare, crafted or tempered item is made of two words. The save gives the number of each word.

| Number of the word | Table | What its column `name` holds |
|---|---|---|
| 1 to 155 | `raresuffix.txt`, the rare suffixes, in the order of its rows | the key of the text, such as `scarab` |
| 156 to 201 | `rareprefix.txt`, the rare prefixes, in the order of its rows | the key of the text, such as `GhoulRI` |

The application never shows the key when the game has a text for it. It looks for the text in two groups of string files of the game, in this order. The first group that has the key wins:

1. the files of the items: `item-names.json`, `item-modifiers.json`, `item-nameaffixes.json`, `item-runes.json`, `skills.json`, `ui.json`, `mercenaries.json`;
2. the files of the names: `monsters.json` for the monsters, `npcs.json` for the characters, `objects.json` for the objects.

In each group, the application searches twice:

1. It looks for the exact key in all the files of the group.
2. If no file has the exact key, it looks for the key without regard to capitals, in all the files of the group.

In each search, the first file that has the key wins. Example: the key `barb` of `raresuffix.txt`. `item-names.json` comes first and has `Barb`. `item-nameaffixes.json` has the exact key `barb`, so its text wins.

This search is a choice of the application, not a rule of the game. The order of the two groups matters for one key only, `Corpse` of `rareprefix.txt`:

| File | Key | English | French |
|---|---|---|---|
| `item-nameaffixes.json`, the file used | `Corpse` | Corpse | cadavérique |
| `objects.json` | `corpse`, in lower case | Corpse | Cadavre |

The texts of five keys are only in `monsters.json`:

| Key | Table | English | French |
|---|---|---|---|
| `GhoulRI` | `rareprefix.txt` | Ghoul | Goule |
| `Wraithra` | `rareprefix.txt` | Wraith | Spectre |
| `Fiendra` | `rareprefix.txt` | Fiend | Fiel |
| `crusher` | `raresuffix.txt` | Crusher | Broyeur |
| `scarab` | `raresuffix.txt` | Scarab | Scarabée |

- Every key of the two tables has a text in English and in French.
- The texts keep the capitals of the game. Example: "Ghoul Eye" is "Œil Goule" in French.
- The game text `RareFormat` gives the order of the two words. English writes the first word, then the second. French writes the second word, then the first.
- The search finds the item by these texts.

### Name of a magic item

([`EF-OBJ-01`](functional-specification.md#ef-obj-01))

The name of a magic item holds the name of its base. It also holds a prefix, a suffix or both. A charm of normal quality is named in the same way, with its one affix. The save gives the number of each affix.

| Part of the name | Table | What its column `name` holds |
|---|---|---|
| prefix | `magicprefix.txt`, the row of that number | the key of the text, such as `Sturdy` |
| suffix | `magicsuffix.txt`, the row of that number | the key of the text, such as `of Health` |

- The number 0 is no affix. A row without `name` is no affix either.
- The application looks for the text of the key as it does for a [word of a rare name](#name-of-a-rare-item). It reads the files of the items first, then the files of the names.
- Every key of the two tables has a text in English and in French, in both kinds of game.

One key has its text in the files of the names only. It is the key of the prefix number 707 in the Expansion. This prefix has another key in Reign of the Warlock:

| Kind of game | Key | File | English | French |
|---|---|---|---|---|
| Expansion | `Tainted` | `monsters.json` | Tainted | Corrompu |
| Reign of the Warlock | `TaintedAffix` | `item-nameaffixes.json` | Tainted | corrompu, corrompue, corrompus, corrompues |

- The text of `monsters.json` is the name of a monster. It has one form only, so it does not agree with the base in French. The name is "Coiffe Corrompu" in the Expansion and "Coiffe corrompue" in Reign of the Warlock.
- The Expansion never makes an item with this prefix: the column `spawnable` of its row is 0.

### Properties of an item with its socketed items

([`EF-OBJ-01`](functional-specification.md#ef-obj-01); source: D2R behaviour)

The properties of an item are merged into one list, from four origins:

| Origin | What is taken |
|---|---|
| the item itself | its own properties |
| its runeword | the properties of the runeword |
| the complete items in its sockets (jewels) | their saved statistics |
| the runes and gems in its sockets | their bonuses in `gems.txt`, chosen by the kind of the item: weapon, shield or other. It is the same rule as the statistics (see [Active items](#active-items)) |

- Identical statistics are summed. Example: a Harlequin Crest at 50 % magic find with a Perfect Topaz shows 74 %.
- The length of the poison is the exception. The lengths of several poisons are averaged. See [Poison damage](#poison-damage).
- A runeword shows the bonuses of its runes.
- Each socketed item is still described on its own: a jewel keeps its own properties.
- The search and the export use these merged properties.

### Ligatures in the searched text

([`EF-RECH-02`](functional-specification.md#ef-rech-02), [`EF-FAV-02`](functional-specification.md#ef-fav-02), [`EF-PERS-02`](functional-specification.md#ef-pers-02), [`EF-PERS-05`](functional-specification.md#ef-pers-05), [`EF-COF-02`](functional-specification.md#ef-cof-02), [`EF-COL-05`](functional-specification.md#ef-col-05))

The French texts of the game write some names with the ligature `œ`, such as "Œil sans paupière de Tal Rasha". Most keyboards have no key for it. In the French names, the apostrophe is nearly always the curly one, `’`, as in "L’Œil d’Etlich". Most keyboards type `'`. The rule is a choice of the application.

- The search reads a ligature as its two letters: `œ` as `oe`, `æ` as `ae`.
- It reads the curly apostrophe `’` as the straight one `'`.
- It reads a no-break space as a space.
- Accents and capitals do not matter.
- The rule holds for the searched text and for the text typed.

The rule holds for every search. The searches differ in how they read the text typed:

| Search | Is the text typed cut into words? | Where a word or the text is found |
|---|---|---|
| the item search, in the Items tab and in "Add items" of the favourite lists | yes, but a text in quotes stays whole | at the start of a word |
| the filter of the sheet of a character or of the shared stash | yes. Every word must be found | anywhere in the name, the base or the properties |
| the filter of the characters | yes, as explained below. Every part must be found, in any order | anywhere in the name |
| "Find by name" of the collection wall | yes, as explained below. Every part must be found, in any order | anywhere in the name |

The filter of the characters and "Find by name" read the text in two steps:

1. The spaces cut the text into parts.
2. Every character that is neither a letter nor a digit cuts a part into words. An apostrophe is such a character.

The words of one part must follow each other in the name.

| Text typed | What the two filters do |
|---|---|
| `l'oeil` | finds "L’Œil d’Etlich": one part of two words |
| `l oeil` | finds it too: two parts |
| `etlich oeil` | finds it too: the order of the parts does not matter |
| `loeil` | does not find it: the name holds "l" and "oeil" as two words |

In the item search:

| Search | What it finds |
|---|---|
| `oeil`, `OEIL` or `œil` | the items with a word starting with "Œil" or "Oeil" |
| `l'oeil` or `l’œil` | the items with "L’Œil" in their texts, such as "L’Œil d’Etlich" |
| `eil` | not "Œil": a word is found by its start |

In the other searches, `eil` finds "Œil".

The sorted lists read the ligatures in the same way: see [Ligatures in the sorted names](#ligatures-in-the-sorted-names).

### Ligatures in the sorted names

([`EF-RECH-02`](functional-specification.md#ef-rech-02), [`EF-RECH-04`](functional-specification.md#ef-rech-04), [`EF-OBJ-06`](functional-specification.md#ef-obj-06), [`EF-FAV-02`](functional-specification.md#ef-fav-02))

A list sorted by name reads a ligature as its two letters: `œ` as `oe`, `æ` as `ae`. A French dictionary does the same. The capital ligatures follow the same rule. The rule is a choice of the application.

Example: "Maître de la bête", "Œil de l’aigle" and "Paix de la nature" are sorted in this order. "Œil" is among the names in "O", not after "Z".

A ligature inside a name follows the rule too: "Cœur de serval" comes before "Corbeau".

The rule holds for these lists:

| List | Names sorted |
|---|---|
| the results of the item search | the items, or their owners when the list is sorted by owner |
| the copies of a group, in the results of the item search | the owners |
| the copies of a unique, of a runeword, of a set item or of an entry of the collection | the owners |
| the favourite lists | the lists |
| the archive folders, and so the order of the scan | the folders |
| the folders of a character, in the message of a refused restore | the archive folders |
| the [skill bonuses](#skill-bonuses-of-the-items) of a character | the sources, then the targets |
| the list of the characters | the characters |

The German `ß` is not a ligature for this rule. Its reading depends on the place:

| Where | How `ß` is read |
|---|---|
| the searches and the filters | as `ß`. `ss` does not find it |
| the lists sorted by the server | as `ß`, after `z` |
| the list of the characters, sorted by the browser | as `ss` |

### Sockets in the searched text

([`EF-RECH-02`](functional-specification.md#ef-rech-02))

The number of sockets of an item is the statistic 194 of `itemstatcost.txt`. The words are a choice of the application.

The searched text of an item with sockets holds these words, whatever the item language:

| Language | Words |
|---|---|
| English | `socket`, `sockets`, `socketed` |
| French | `serti`, `châsse`, `châsses`, `emplacement`, `emplacements` |

- Each word finds every item with sockets, whatever their number. The singular also finds an item with several sockets. The plural also finds an item with one socket.
- A number just before one of these words is a number of sockets. `2 sockets` finds the items with exactly 2 sockets.
- The number is the total number of sockets. A filled socket counts like an empty one.
- An item without sockets holds none of these words.

**Another number of the item never counts as its sockets.** The number and the word are searched together, side by side. So `2 sockets` does not find an item with 4 sockets and "+2 to All Skills".

| Search | What it finds | Why |
|---|---|---|
| `sockets 2` | the items with sockets that also have a word starting with 2 | the number comes after the word, so it is not a number of sockets |
| `20% sockets` | the items with sockets that also have a word starting with 20 | a number with a sign is not a number of sockets |
| `25 sockets` | nothing | no item has 25 sockets |
| `0 sockets` | nothing | the items without sockets hold no word of the sockets |
| `tab 2 sockets` | the items with exactly 2 sockets that also have a word starting with "tab" | the number always goes with the word of the sockets that follows it |
| `sockets tab 2` | the items with sockets that also have a word starting with "tab" and a word starting with 2 | the number comes after the word, so it is not a number of sockets |
| `2 sock` | the items with a word starting with 2 and a word starting with "sock" | after a number, the word of the sockets must be typed in full |
| `2\|3 sockets` | the items with sockets that also have a word starting with 2 or 3 | the `\|` separates 2 and 3 only, so neither is a number of sockets |
| `"2 sockets\|3 sockets"` | the items with exactly 2 or exactly 3 sockets | the quotes keep each number with its word |

**Known limit.** A word finds the words that start with it. So `chasse` also finds the French names that hold "Chasseur", such as "Arc de chasseur".

### Status icons of the statistics

([`EF-OBJ-04`](functional-specification.md#ef-obj-04))

The icons come from the statistics of `itemstatcost.txt`.

**Which items.** Only these, named by their base code or type code:

| Items | Codes |
|---|---|
| charms: small, large, grand | `cm1`, `cm2`, `cm3` |
| jewels | `jew`, `cjw` |
| rings | `rin` |
| amulets | `amu` |

The icon of a skill tab (statistic 188) is shown only on a grand charm (`cm3`).

**Which statistics.**

- One icon per statistic: the first line of each.
- A line with a negative number shows no icon.
- A statistic per level shows no icon.

**Which value.** The value is the one of the property line, so it counts the socketed items like the line does.

| Case | Icon |
|---|---|
| resistances that the game groups into one line ("All Resistances") | one icon |
| minimum and maximum enhanced damage that are equal | one icon |
| minimum and maximum enhanced damage that differ | none |
| minimum and maximum damage described in one line ("Adds 1-2 damage") | none |
| poison damage | the total over its duration, or a range |

**Order.** The skill tab first, then the statistics in a fixed order, then the resistances in the order of the properties.

### Required level

([`RG-OBJ-02`](functional-specification.md#rg-obj-02))

The required level is the game's own. Source: the rule of the game function `ITEMS_GetRequiredLevel`, as reconstructed by the project D2MOO.

**Step 1: the level of the item, by its quality.**

| Quality | Level |
|---|---|
| magic | the highest of its prefix, its suffix and its automagic affix |
| rare | the highest of its affixes and its automagic affix |
| crafted | its highest affix + 10 + 3 per affix, at most 98 |
| unique, set | the level of its row in the table of the uniques or of the set items |

The affixes are read in `magicprefix.txt`, `magicsuffix.txt` and `automagic.txt` (the row is the saved number − 1). An affix counts its general level, never the lower level of its own class.

**Step 2: the highest of that level and of:**

- the level of the base;
- the required level of each socketed item, by the same rule;
- the level of each skill the item carries (`skills.txt`, column `reqlevel`), raised by 6 for a skill of any class.

**Step 3: the statistic "required level +x" is added.** The result is at least 0.

**Known limit.** The game adds the 6 levels of a skill only when the skill is not of the wearer's class. The application always adds them. So an item of the wearer's own class can be counted as unusable by up to 6 levels too many in the statistics (see [Active items](#active-items)).

### Required strength and dexterity

([`RG-OBJ-03`](functional-specification.md#rg-obj-03); source: following the game)

The same computation gives the required strength and the required dexterity.

| Step | Computation | Source |
|---|---|---|
| 1 | the requirement of the base | `weapons.txt` / `armor.txt` / `misc.txt`, columns `reqstr`, `reqdex` |
| 2 | plus `requirement × percent / 100`, truncated toward 0 (the C integer division of the game) | `itemstatcost.txt`, statistic 91 `item_req_percent` |
| 3 | 10 less for an ethereal item, **after** the percent | confirmed by the game, on the ethereal items below |
| 4 | at least 0 | |
| 5 | the highest with the requirements of its socketed items, by the same rule | no socketable item of the game has one |

The card of the item shows the percent of step 2 as "Requirements ±x%". This percent is the sum of the statistic 91 of every source below. The truncation comes after the sum.

| Where the percent comes from | Source |
|---|---|
| the item itself (a unique item, for example) | the statistics saved with the item |
| its runeword | the statistics of the runeword saved with the item |
| the jewels in its sockets | the statistics saved with each jewel |
| the runes and gems in its sockets, in a runeword or not | `gems.txt`, property `ease` |

- The statistics of a jewel join those of its holder (D2R behaviour).
- `properties.txt` links the property `ease` to the statistic 91.
- The columns of `gems.txt` depend on the kind of the holder (see [Runes and gems in sockets](#runes-and-gems-in-sockets)).
- No runeword of `runes.txt` has the property `ease` of its own.

Only the rune Hel (base code `r15`) has the property `ease` in `gems.txt`. It gives −20 % in a weapon. It gives −15 % in a helm, a body armour or a shield. A runeword made with a Hel rune gets its percent from that rune. Breath of the Dying is an example.

The game confirms two cases, with the Hel rune of a runeword:

- the −20 % in a weapon, on Breath of the Dying;
- the −15 % in a body armour, on Authority.

Two cases are still to check:

- a Hel rune in the socket of an item without a runeword;
- the −15 % in a helm or a shield. This value comes from `gems.txt`, as the one of the body armour.

`gems.txt` has no property `levelreq`. So no rune nor gem changes the required level through a statistic.

Examples checked against the game:

| Item | Base | Percent | Ethereal | Required |
|---|---|---|---|---|
| The Redeemer (a Mighty Scepter) | 125 strength, 65 dexterity | −60 % | yes | 40 strength, 16 dexterity |
| Dreadfang (a Legend Sword) | 175 strength, 100 dexterity | −33 % | yes | 108 / 57 |
| Breath of the Dying on a War Pike | 165 strength, 106 dexterity | −20 %, from its Hel rune | yes | 122 / 75 |
| Authority on a Mage Plate | 55 strength | −15 %, from its Hel rune | no | 47 strength |

These values hold for the item alone. A Warlock sees lower requirements on weapons. The game shows 104 / 55 for Dreadfang on a Warlock. These are its values with 2 % less requirements. [Levitation Mastery](#lines-of-the-passive-skills) gives this percent.

The dexterity of the War Pike confirms the order and the rounding:

1. The reduction is 106 × 20 / 100 = 21.2, truncated to 21.
2. The requirement becomes 106 − 21 = 85.
3. The ethereal item requires 10 less: 75, as the game shows.

Two other computations give a value that the game does not show:

- Removing the 10 points first gives 77.
- Rounding down the result instead of the reduction gives 74.

Examples computed by the rule, not checked in the game:

| Item | Base | Percent | Ethereal | Required |
|---|---|---|---|---|
| The Reaper's Toll (a Thresher) | 152 strength, 118 dexterity | −25 % | no | 114 strength, 89 dexterity |
| The Reaper's Toll (a Thresher) | 152 strength, 118 dexterity | −25 % | yes | 104 / 79 |

Two more rules:

- 0 is shown as no requirement.
- The strength and dexterity warnings of the move use the same values ([`RG-DEP-08`](functional-specification.md#rg-dep-08), see [Requirements](#requirements)).

### Required class

([`RG-OBJ-03`](functional-specification.md#rg-obj-03))

The required class of an item is the class its type is restricted to: the column `Class` of `itemtypes.txt`, on the type of its base.

- The application gives the identifier of the class and its name in the item language, from the strings of the game (`Amazon` … `Warlock`).
- A type without a class gives no required class.

## Game rules about items (from the game data)

Rules about items that the application takes from the game.

### Where the rules come from

| Origin | Detail |
|---|---|
| the data tables of the game | embedded in the application |
| the save format | established on reference saves, copies of real saves |
| outside sources | when the data hold no rule |

Where the tables and the reference saves are in the repository: [Implementation, Game rules about items](../technical/rules-implementation.md#game-rules-about-items).

Where the tables come from:

- The Expansion and Reign of the Warlock each have their own tables. The application embeds both sets. Each save is described with the tables of its kind of game (see [Tables of each kind of game](#tables-of-each-kind-of-game)). A few tables are kept once for both kinds, such as the catalogue of the collection (see [the tables kept once](../technical/rules-implementation.md#tables-of-each-kind-of-game), in the section Tables of each kind of game).
- The tables of Reign of the Warlock are at patch 3.4. The patches 3.3 and 3.4 changed some values in Reign of the Warlock only, never in the Expansion.

| Tables | Taken from |
|---|---|
| most tables of Reign of the Warlock | the game files of ResurrectedTrader/D2ItemToolkit (MIT), with the values of blizzhackers/d2data (MIT, commit `85b25c06`) applied on them |
| `hireling.txt`, `automagic.txt` of Reign of the Warlock | extracted from a copy of the archives of D2R 3.4.95032 |
| `missiles.txt`, `states.txt` of both kinds of game | extracted from a copy of the archives of D2R 3.4.95032 |
| `gems.txt`, `properties.txt`, `experience.txt` of Reign of the Warlock | converted from blizzhackers/d2data (see [Active items](#active-items) and [Experience of a character](#experience-of-a-character)) |
| the other tables of the Expansion | the game files of D2ItemToolkit `base/` |
| the six tables of the Expansion that D2ItemToolkit does not have | the file of Reign of the Warlock, with the values of d2data `base/` applied |

The detail of each table, and what differs between the two kinds of game: [game-data-update.md](../procedures/game-data-update.md#tables-of-each-kind-of-game).

### Tables of each kind of game

The application reads every save with the reading tables of its save version. These tables are the same for both kinds of game. The Expansion and Reign of the Warlock write their items with the same fields and widths. Source: the tables of both kinds compared.

The application then describes each save with the tables of its kind of game. These tables give:

- the name of an item;
- its properties and their order;
- its requirements;
- the bonuses of its set;
- the statistics of the wearer;
- the skills;
- the placement;
- the export;
- the messages.

| Save | Its kind of game | Source |
|---|---|---|
| a character | its game version: 2 the Expansion, 3 Reign of the Warlock | save format |
| a character of another game version | Reign of the Warlock, the latest kind | a choice of the application |
| a shared stash | its file name (see [Mode of a save](#mode-of-a-save)) | D2R behaviour |

What changes for an item of the Expansion:

| What | Expansion | Reign of the Warlock | Source |
|---|---|---|---|
| required level of The Battlebranch | 25 | 17 | `uniqueitems.txt` `lvl req` |
| required level of The Atlantean | 42 | 35 | `uniqueitems.txt` `lvl req` |
| bonus of the whole set Angelical Raiment | no skill bonus | +1 to all skills | `sets.txt` `FCode5`, `FMin5` |
| bonus of the whole set Isenhart's Armory | +20% run and walk speed | +30% run and walk speed, +25% faster hit recovery | `sets.txt` `FCode5` to `FMax6` |
| order of "Indestructible" and "x% chance to cast…" | in the order of the stats in the item | "Indestructible" first | `itemstatcost.txt` `descpriority` |

Content of Reign of the Warlock only:

- A unique of Reign of the Warlock only is unknown to the tables of the Expansion. In a save of the Expansion, such a unique is described as an item of its quality, without its unique name. Source: a choice of the application.
- A skill of Reign of the Warlock only is unknown too. These are the skills of `*Id` 373 to 428 of `skills.txt`. They are the skills of the Warlock and some monster skills. The Expansion keeps the rows 373 to 426 without their `*Id`. It does not have 427 and 428. Source: `skills.txt` of both kinds.

  | Where such a skill appears in a save of the Expansion | What the application shows | Source |
  |---|---|---|
  | a property of an item that gives it (`item_nonclassskill`, `item_singleskill`) | the skill named by its identifier: "+2 to #376" | a choice of the application |
  | the skills that the items of a character give | a skill named "?", without an icon. Its levels still count | a choice of the application |
  | the skill trees of a character | no tree: no class of the Expansion has these skills | `skills.txt` `charclass` |

  A Warlock in a save of the Expansion comes from a damaged file. It shows no skill tree.

- A base of Reign of the Warlock only is unknown too. Such an item is ignored (see [Item of a base unknown to its kind of game](#item-of-a-base-unknown-to-its-kind-of-game)).
- The game never puts this content in a save of the Expansion. It only comes from a renamed or damaged file. Source: deduced from the game.

The collection of the Expansion is the exception. Its catalogue comes from the tables of Reign of the Warlock (see [One catalogue per kind of game](#one-catalogue-per-kind-of-game)).

Each rule gives its source, one of:

- a table and its columns;
- "save format";
- "D2R behaviour": what the game does, not written in a table;
- "outside sources".

A rule that is a choice of the application, not of the game, says so.

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#game-rules-about-items).

### Item of a base unknown to its kind of game

One base exists only in Reign of the Warlock: the Crafted Sunder Charm (code `cs2`, 1 × 3 cells). The application still reads such an item in a save of the Expansion. Otherwise it would read the items after it at the wrong place.

The application then ignores the item. An item that holds such an item in a socket is ignored too.

| What | For an ignored item | Source |
|---|---|---|
| list, search, counters, collection, export | the item is left out | deduced from the game |
| move and buffer | the item is not found | deduced from the game |
| its statistics and its skills | they count neither for the character nor for its mercenary | deduced from the game |
| the items a wearer cannot use | the item is never among them | a choice of the application |
| the limit of one per inventory (Gheed's Fortune, Annihilus, Hellfire Torch, sunder charms) | the item does not count: it makes no conflict and refuses no move | deduced from the game |
| its cells in a grid | they stay taken: no item is placed on them | deduced from the game |
| size of its cells | the size of its base in the tables of Reign of the Warlock | `misc.txt` `invwidth`, `invheight` |
| the save file | unchanged: the item stays in it | a choice of the application |

The game never writes this base in a save of the Expansion. So the item has no place in the data of that kind of game.

When the application reads the save, the log names each ignored item (see [Logs](../technical/configuration.md#what-the-logs-record)).

```mermaid
flowchart TD
    read[Item read from a save] --> known{Do the tables of its kind of game know its base<br/>and the bases of its socketed items?}
    known -->|yes| described[Described with the tables of its kind:<br/>listed, searched, counted, movable]
    known -->|no| ignored[Ignored: not listed, searched, counted, exported nor moved;<br/>no statistics, no skills, not counted in the one-per-inventory limit]
    ignored --> cells[Its grid cells stay taken,<br/>at its size in Reign of the Warlock]
```

### Item bases

A base is one kind of item of the game: a Short Sword, a Ring, a Minor Healing Potion. Each base has a row in `weapons.txt`, `armor.txt` or `misc.txt`. The three tables are read in this order, and the first row of a code wins.

| What the base gives | Column |
|---|---|
| the type of the item | `type` |
| its name | `namestr` |
| its tier: normal, exceptional, elite | `normcode` / `ubercode` / `ultracode` |
| its required level | `levelreq` |
| its required strength and dexterity (empty, negative or invalid = 0) | `reqstr`, `reqdex` |
| two-handed | `2handed` |
| can be held in one hand by a barbarian ([its damage](#two-handed-sword-of-a-barbarian)) | `1or2handed` |
| its size in a grid, width × height | `invwidth` × `invheight` |
| whether a quantity is saved | `stackable` |
| quest item | `quest`, `questdiffcheck` |

### Item types

The types of `itemtypes.txt` form a tree: a type derives from the types of its columns `Equiv1` and `Equiv2`.

**Category of an item.** It is the first type of this list that the type of the item descends from, and `misc` otherwise:

| Order | Type code | Category |
|---|---|---|
| 1 | `rune` | rune |
| 2 | `gem` | gem |
| 3 | `jewl` | jewel |
| 4 | `char` | charm |
| 5 | `ring` | ring |
| 6 | `amul` | amulet |
| 7 | `helm` | helm |
| 8 | `tors` | body armour |
| 9 | `shld` | shield |
| 10 | `glov` | gloves |
| 11 | `boot` | boots |
| 12 | `belt` | belt |
| 13 | `weap` | weapon |
| 14 | `poti` | potion |
| 15 | `misc` | miscellaneous |

**Category of a type in the interface of the game.** The column `UICategory` of `itemtypes.txt` gives a type the category the game uses to sort items in its interface. Its value is also the key of the label of that category in the game strings (`item-names.json`). Each type has its own value: it is not inherited from its parent types. A type without one has none. The collection sorts the unique weapons and armour by it (see [The wall of the collection](#the-wall-of-the-collection)). Every weapon type and every armour type of the game has one. The weapon types:

| `UICategory` | Label (en / fr) | Weapon types (`type`) |
|---|---|---|
| `axes` | Axes / Haches | `axe` |
| `wands` | Wands / Baguettes | `wand` |
| `maces` | Maces / Masses | `club`, `mace`, `hamm` |
| `scept` | Scepters / Sceptres | `scep` |
| `sword` | Swords / Épées | `swor` |
| `daggs` | Daggers / Dagues | `knif` |
| `spear` | Spears / Lances | `spea` |
| `poles` | Polearms / Armes d’hast | `pole` |
| `stave` | Staves / Bâtons | `staf` |
| `bows` | Bows / Arcs | `bow` |
| `xbows` | Crossbows / Arbalètes | `xbow` |
| `amazo` | Amazon / Amazone | `abow`, `aspe`, `ajav` (Amazon bows, spears and javelins) |
| `sorce` | Sorceress / Sorcière | `orb` |
| `assas` | Assassin / Assassin | `h2h`, `h2h2` (claws) |
| `throw` | Throwing / Lancer | `tkni`, `taxe`, `tpot` (throwing knives, axes and potions) |
| `javel` | Javelins / Javelots | `jave` |

The armour types, in the order of `armor.txt`. The column `Class` of the type (see the class of a type below) restricts five of them to a class: `pelt` (`dru`), `phlm` (`bar`), `ashd` (`pal`), `head` (`nec`) and `grim` (`war`). Circlets (`circ`) belong to no class, but have their own `UICategory`:

| `UICategory` | Label (en / fr) | Armour types (`type`) | Category of the base |
|---|---|---|---|
| `helms` | Helms / Heaumes | `helm` | helm |
| `armor` | Armor / Armures | `tors` (body armour) | body armour |
| `shlds` | Shields / Boucliers | `shie` | shield |
| `glove` | Gloves / Gants | `glov` | gloves |
| `boots` | Boots / Bottes | `boot` | boots |
| `belts` | Belts / Ceintures | `belt` | belt |
| `druid` | Druid / Druide | `pelt` (druid pelts) | helm |
| `barbh` | Barbarian / Barbare | `phlm` (barbarian primal helms) | helm |
| `palad` | Paladin / Paladin | `ashd` (paladin auric shields) | shield |
| `necro` | Necromancer / Nécromancien | `head` (necromancer voodoo heads) | shield |
| `circl` | Circlets / Bandeaux | `circ` (circlets) | helm |
| `warlo` | Warlock / Démoniste | `grim` (warlock grimoires) | shield |

**Families.** The rules below name families of items. A family is a type and all its descendants:

| Type code | Family |
|---|---|
| `weap` | weapons |
| `h2h` | claws |
| `bow` | bows |
| `xbow` | crossbows |
| `bowq` | arrows |
| `xboq` | bolts |
| `grim` | grimoires |
| `misl` | arrows and bolts |
| `char` | charms |
| `scro` / `book` | scrolls and tomes |
| `helm`, `tors`, `bow`, `spea`, `pole`, `swor`, `shld` | the families a mercenary can wear: helms, body armours, bows, spears, polearms, swords, shields |

**Class of a type.** The column `Class` restricts a type to a class: Amazon bows, spears and javelins, voodoo heads, auric shields, primal helms, pelts, claws… The class codes, in the order of the class identifiers of the saves:

| Identifier | Code | Class |
|---|---|---|
| 0 | `ama` | Amazon |
| 1 | `sor` | Sorceress |
| 2 | `nec` | Necromancer |
| 3 | `pal` | Paladin |
| 4 | `bar` | Barbarian |
| 5 | `dru` | Druid |
| 6 | `ass` | Assassin |
| 7 | `war` | Warlock |

### Grids

(source: D2R behaviour)

| Grid | Columns × rows |
|---|---|
| inventory | 10 × 4 |
| personal stash | 10 × 10 |
| Horadric Cube | 3 × 4 |
| normal tab of a shared stash | 10 × 10 |

- An item covers `invwidth` × `invheight` cells from its top left cell. Columns and rows are counted from 0.
- The first free cell is searched column by column from the left, top to bottom in each column ([`RG-DEP-05`](functional-specification.md#rg-dep-05)). The code gives this as the game's order. It was not checked in the game.
- Hidden items, never listed, still take their cells ([`RG-OBJ-01`](functional-specification.md#rg-obj-01), [`RG-MULE-01`](functional-specification.md#rg-mule-01)).
- An item whose base is unknown or of size 0 takes one cell where it lies, and cannot be moved (a choice of the application).
- The free room of mules packs each size from the top left corner ([`RG-MULE-01`](functional-specification.md#rg-mule-01)).

### Where an item lies

(source: save format)

**Mode.** Each item has a mode, on 3 bits:

| Mode | Meaning |
|---|---|
| 0 | stored |
| 1 | equipped |
| 2 | in the belt |
| 3 | on the ground |
| 4 | on the cursor |
| 5 to 7 | other |

**A stored item** is placed by its page, its column and its row:

| Page | Place |
|---|---|
| 0 | inventory |
| 3 | Horadric Cube |
| 4 | personal stash |
| anything else | "other" |

**An equipped item** is placed by its body slot, 1 to 12. The game writes its column equal to its slot, row 0 and no page. A stored item has the body slot 0.

**Bits of the position.** The position is bits 35 to 52 of every item. This holds in every version 97 to 105 and every format (complete, compact, ear). The exception is an item on the ground: its coordinates take 16 bits each.

**Item lists of a character file (`.d2s`).** Each list starts with the letters `JM` and a 16-bit count of its top-level items. In order:

1. the character;
2. its corpses;
3. its mercenary, only for an expansion character that has one;
4. its iron golem.

The items of a list are contiguous. Each one starts and ends on a byte boundary, and its socketed items follow it.

**Size and checksum of a `.d2s`.**

| Field | Where | Value |
|---|---|---|
| size | 32 bits at offset 8 | the size of the file |
| checksum | 32 bits at offset 12 | computed over the whole file, its own four bytes counted as zero |

How the checksum is computed: for each byte, the sum is rotated one bit to the left, then the byte is added.

The values of `location` and the slot numbers served by the API: [data-model.md](../technical/data-model.md#itemrecord).

### Equipment slots

([`RG-DEP-06`](functional-specification.md#rg-dep-06))

The slots that take a type are those whose code is in the columns `BodyLoc1` or `BodyLoc2` of `itemtypes.txt`:

| Code | Slot | Number |
|---|---|---|
| `head` | head | 1 |
| `neck` | neck | 2 |
| `tors` | torso | 3 |
| `rarm` | right hand | 4 for weapon set I, 11 for weapon set II |
| `larm` | left hand | 5 for weapon set I, 12 for weapon set II |
| `rrin` | right ring | 6 |
| `lrin` | left ring | 7 |
| `belt` | belt | 8 |
| `feet` | feet | 9 |
| `glov` | gloves | 10 |

- So a shield goes in either hand, and a ring on either ring slot.
- The numbers follow [the tabs of the game](#the-two-tabs-of-weapons), not the slots of the save.
- Slots 11 and 12 are the hands of weapon set II. Every character the application reads has one. Only a Classic character lacks it (D2R behaviour), and Classic is not supported (see [Classic is not supported](#classic-is-not-supported)).

**First free slot.** A choice of the application. When the slot is not chosen (by dragging, or by the destination), the item goes to the first free slot that takes it:

1. the slots are tried in the order of their numbers, 1 to 12:
   - for a character, the two hands of the weapon set that was not in hand at the last save come last;
   - the check uses the simulated destination of the series;
   - the slots taken by the earlier items of the series count as taken;
2. each slot is checked with every equipment rule:
   - the body locations of the item type;
   - the slot is free;
   - the two-handed weapons and the other hand;
   - two weapons;
   - the quivers;
   - the slots and item types of the mercenary, and the class items it refuses.

When no slot is both free and accepted, the item is refused. The refusal depends on the case:

| Case | Refusal |
|---|---|
| a rule refuses the item on at least one slot that takes its type | the refusal of that rule |
| every slot that takes its type is taken, and no rule refuses the item | the slot is taken |
| no slot takes the item | the reason of the situation, in the list below |

The first case concerns these rules:

| Rule | Slots on which it counts |
|---|---|
| the other hand of a two-handed weapon, two weapons, a quiver | a free slot only. A taken slot is refused as taken, before these rules |
| a class item that the mercenary refuses | a free slot or a taken one |

When rules refuse the item on several slots, the refusal of the first of these slots counts.

No slot takes the item in these situations:

- the base of the item is unknown;
- the item goes on no slot;
- the mercenary uses none of this type. Only the slots a mercenary has count here;
- the character has no mercenary;
- the type of the mercenary is unknown.

### Hands

([`RG-DEP-06`](functional-specification.md#rg-dep-06); source: D2R behaviour, with the columns of the bases and the types above)

| Case | Rule |
|---|---|
| a two-handed weapon (`2handed`) | the other hand of its weapon set must be free, except for its quiver or for the grimoire of a Warlock |
| a two-handed weapon and a grimoire (`grim`) | only for a Warlock, and never with a bow or a crossbow. A barbarian holds a `1or2handed` sword in one hand, so it can also hold a grimoire (see [Two-handed weapon of a Warlock](#two-handed-weapon-of-a-warlock)) |
| a sword that is `1or2handed` | a barbarian holds it in one hand. Its damage depends on the other hand: see [Two-handed sword of a Barbarian](#two-handed-sword-of-a-barbarian) |
| two weapons (both of the family `weap`) | only for a barbarian |
| two claws (both of the family `h2h`) | only for an assassin |
| a claw and another weapon | never |
| arrows (`bowq`) | only with a bow (`bow`) |
| bolts (`xboq`) | only with a crossbow (`xbow`) |

- The two pairs quiver / weapon are written in the code. They are the same pairs as the columns `Shoots` / `Quiver` of `itemtypes.txt`, which are not read.
- An item of the other hand whose base is unknown does not block (a choice of the application).

#### Two-handed weapon of a Warlock

(source: deduced from the game)

A Warlock can hold a two-handed weapon with a grimoire. The two items are in the two hands of the same weapon set. Either item can be equipped first. No column of the game tables gives this rule.

| Item in one hand | Item in the other hand | Warlock | Other classes |
|---|---|---|---|
| a two-handed weapon, except a bow, a crossbow or a `1or2handed` sword | a grimoire | accepted | refused |
| a `1or2handed` sword | a grimoire | accepted | accepted for a barbarian, with the class warning of the grimoire. Refused for the others |
| a two-handed weapon, except a bow or a crossbow | a shield, a weapon or any other item, except arrows and bolts | refused | the rules above |
| a two-handed weapon, except a bow or a crossbow | arrows or bolts | refused by the rule of the quivers | refused by the rule of the quivers |
| a bow or a crossbow | a grimoire | refused | refused |
| a one-handed weapon | a grimoire | accepted, like a shield | accepted, with the class warning |
| nothing | a grimoire | accepted, like a shield | accepted, with the class warning |

- [`RG-DEP-06`](functional-specification.md#rg-dep-06) gives the message of each refusal.
- A grimoire is an item of the type `grim` or of a type that descends from it. `armor.txt` has 15 bases of this type, for example Old Book, Burnt Text and Forgotten Volume.
- A barbarian holds a `1or2handed` sword in one hand. Its other hand follows the general rule of the class items: a grimoire is accepted there with a warning. The damage of the sword has [its own rule](#two-handed-sword-of-a-barbarian).
- The rule does not concern the mercenaries. A grimoire is a class item. No mercenary takes it.

### Class items

([`RG-DEP-07`](functional-specification.md#rg-dep-07), [`RG-DEP-08`](functional-specification.md#rg-dep-08))

An item whose type is restricted to a class (column `Class` of `itemtypes.txt`), equipped on another class:

| Wearer | Result |
|---|---|
| a character | a warning |
| a mercenary | a refusal, unless the class is its equivalent class |

### Requirements

([`RG-DEP-08`](functional-specification.md#rg-dep-08))

**What an item requires.**

- The required level is the game's complete rule ([`RG-OBJ-02`](functional-specification.md#rg-obj-02), see [Required level](#required-level)).
- The required strength and dexterity are the complete requirements of the item: the values of its description. They count the percent, then 10 less when ethereal, then the highest with its socketed items (see [Required strength and dexterity](#required-strength-and-dexterity)). The rule is written in a single place. The warnings carry that value.

**What the wearer has.** As the game does (D2R behaviour), the move compares the requirements with the **effective** strength and dexterity of the wearer:

- its base values. For a character, the points given: statistics 0 and 2 of the `.d2s`. For a mercenary, see [Mercenaries](#mercenaries);
- plus the statistics of its active items that it can use (see [Active items](#active-items)). An active item whose level, class, strength or dexterity the wearer does not meet gives nothing. An item's own bonus never helps it meet its own strength or dexterity (see [An item counts only if its wearer can use it](#an-item-counts-only-if-its-wearer-can-use-it));
- never below 0.

A warning gives both the effective value and the base value.

**The moved item.**

- It is out of the save that is checked: it left its place, or comes from another file. So it never counts for itself.
- In a series, each item is checked on the save left by the previous ones.

**Warnings, not refusals.** The class, the level, the strength and the dexterity do not refuse a move: they are warnings. The interface does not move an item with warnings.

### Active items

The active items are the items whose stats a wearer receives.

Sources: save format and `itemstatcost.txt`; D2R behaviour.

**Words used in this section and the next.**

| Word | Meaning |
|---|---|
| statistic (stat) | one numbered value an item gives, a row of `itemstatcost.txt`: for example statistic 0 `strength`, statistic 39 `fireresist`. An item saves its statistics |
| parameter of a statistic | what the statistic applies to, when it needs it: a skill, a class, a skill tree, an element |
| property | what the tables of the uniques, sets, runes and gems name instead of a statistic: a code of `properties.txt`, such as `str` (strength) or `dmg-fire` (fire damage). A property becomes one or several statistics |
| per level statistic | a statistic whose value grows with the level of the wearer |
| `op`, `op param`, `op stat1` | three columns of `itemstatcost.txt`: how a statistic is computed from another value, with which divisor, and towards which statistic |
| source | what gives statistics to a wearer: an item, the own set bonuses of a set item, or a whole set |

```mermaid
flowchart TD
    A[Items of the wearer] --> B[Active items:<br/>worn items, with the hands of one weapon set,<br/>and inventory charms for a character]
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

A character has two weapon sets, I and II. Its active items are worked out once for each set. For each set, only the two hands of that set count.

Set I of the application is tab I of the game. Set II is tab II (see [The two tabs of weapons](#the-two-tabs-of-weapons)).

| Wearer | Active | Not active |
| --- | --- | --- |
| Character, weapon set I | the items worn on slots 1 to 3 and 6 to 10, the two hands of set I (slots 4 and 5), and the charms (category `char`) stored in its inventory (page 0) | the hands of set II (slots 11 and 12), the charms of its personal stash or its cube, the items of its mercenary |
| Character, weapon set II | the same items, with the two hands of set II (slots 11 and 12) instead of slots 4 and 5 | the hands of set I (slots 4 and 5), the charms of its personal stash or its cube, the items of its mercenary |
| Mercenary | the items it wears | |

This follows the game.

The application gives the statistics, the skill levels and the items the character cannot use for each weapon set ([Weapon sets](#weapon-sets)).

The application shows warnings when an item goes on a character. These warnings use one weapon set:

| Slot that receives the item | Weapon set of the warnings |
| --- | --- |
| a hand of set I (slots 4 and 5) | set I |
| a hand of set II (slots 11 and 12) | set II |
| any other slot | the set in hand at the last save |

Which set the warnings use is a choice of the application.

#### The two tabs of weapons

The game shows two tabs of weapons, I and II. The save does not keep them in this order:

| What the save holds | Set in hand at the last save | Other set |
| --- | --- | --- |
| hands of the character | slots 4 and 5 | slots 11 and 12 |
| skills of the two buttons | first pair, left then right | second pair, left then right |

When the player changes the weapon set, the game exchanges the items and the skills in the save.

The header of the `.d2s` tells which tab is in hand. The 32-bit number at offset 16 gives it:

| Value | Tab in hand |
| --- | --- |
| 0 | tab I |
| 1 | tab II |

Source: checked in the game, on characters saved with each tab in hand.

The application puts the weapons and the skills back in the order of the tabs:

```mermaid
flowchart TD
    A["Number at offset 16"] --> B{"Is it 1?"}
    B -->|no| C["Tab I in hand:<br/>slots and buttons as in the save"]
    B -->|yes| D["Tab II in hand:<br/>4 and 11 exchanged, 5 and 12 exchanged,<br/>the two pairs of buttons exchanged"]
```

- The application reads any value other than 1 as tab I. The save stays readable. This is a choice of the application.
- The items of the mercenary keep their slots. The mercenary has a single weapon set.
- The items of a corpse keep the slots of the save.

When an item is moved to a hand of the character:

- The item goes to the tab chosen.
- The application writes the item in the slot of the save that holds this tab. Example: tab II is in hand. An item for the right hand of tab I is written in slot 11.

A move never changes the tab in hand.

#### The stats counted on an active item

Three groups of statistics are read on an active item:

- its own statistics;
- those of its runeword;
- those of the complete items in its sockets (jewels).

For the strength and the dexterity of the wearer:

| Statistic | Number | What it gives |
|---|---|---|
| `strength` | 0 | strength. "+all attributes" is saved as this statistic too |
| `dexterity` | 2 | dexterity. "+all attributes" is saved as this statistic too |
| `item_strength_perlevel` | 220 | strength per level of the wearer: the values of the active items added, × the level of the wearer / 8, rounded down (`op param` 3) |
| `item_dexterity_perlevel` | 221 | dexterity per level of the wearer, computed the same way |

#### Own set bonuses of a set item

A set item can have bonuses of its own. Most of them count only when other pieces of its set are worn. Example: Civerb's Ward gives more when the Icon is worn. Two items follow another rule: Civerb's Cudgel and Trang-Oul's Claws ([below](#own-set-bonuses-without-a-list)).

- In the tables: the columns `aprop1a` to `aprop5b` of `setitems.txt`, five bonuses of two properties each.
- In the save: one list of statistics per bonus, announced by a 5-bit mask, one bit per list (save format). An item without `add func` has no list: this is deduced, see [below](#own-set-bonuses-without-a-list).

The lists count when the active pieces unlock them. The column `add func` of `setitems.txt` gives the condition (D2R behaviour, as the game data guide describes the column):

The last two columns give the number of set items in `setitems.txt`, for each kind of game.

| `add func` | The list `n` counts | Reign of the Warlock | Expansion |
| --- | --- | --- | --- |
| 2 | with `n + 1` pieces of its set worn | 95 | 87 |
| 1 | with the `n`-th other piece of its set worn, in the order of their `*ID`. This is Civerb's Ward only: the Icon, then the Cudgel | 1 | 1 |
| empty | there is no list | 44 | 52 |

<a id="own-set-bonuses-without-a-list"></a>**The two items without a list.** Two items whose `add func` is empty have own set bonuses: Civerb's Cudgel and Trang-Oul's Claws.

- **In the save**: the bonus is in the list of the ordinary statistics of the item. This is deduced. The application shows the line among the ordinary properties of a Cudgel and of Claws read in real saves. No reference save holds one of these two items.
- **Cudgel**: its bonus counts even when the Cudgel is worn alone. This is checked in the game.
- **Claws**: their bonus counts even when the Claws are worn alone. This is checked in the game. Urdyl wears no other piece of the set. The Claws raise [his poison damage](#poison-damage) by 25%.

| Item | Column | Bonus |
| --- | --- | --- |
| Civerb's Cudgel | `aprop1a` | `dmg/lvl` 8: +1 to the maximum damage per level of the wearer |
| Trang-Oul's Claws | `aprop3a` | `extra-pois` 25: +25% to the damage of the poison skills |

**Checked in the game on Civerb's Vestments.** Urdyl is a Druid of level 90. He has 170 strength and 56 dexterity. The first table gives the bonuses the game shows with each group of pieces worn:

| Pieces worn | Own set bonuses | Bonuses of the whole set (`sets.txt`) |
| --- | --- | --- |
| Cudgel | the maximum damage per level of the Cudgel | none |
| Cudgel and Icon | the maximum damage per level of the Cudgel, list 1 of the Icon | fire resistance +25% |
| Ward and Cudgel | the maximum damage per level of the Cudgel, list 2 of the Ward | fire resistance +25% |
| Ward and Icon | list 1 of the Ward, list 1 of the Icon | fire resistance +25% |
| Ward, Cudgel and Icon | the maximum damage per level of the Cudgel, both lists of the Ward, both lists of the Icon | fire resistance +25%, strength +15, lightning resistance +25%, attack rating +25%, defense +50 |

The full set also gives +200% damage to undead (`dmg-undead`, column `FCode2` of `sets.txt`). The character screen of the game does not show it, so these captures do not check it.

Each list holds one bonus:

| Item | List 1 | List 2 |
| --- | --- | --- |
| Civerb's Ward | mana +22 | poison resistance +25% |
| Civerb's Icon | cold resistance +25% | defense +25 |

The last table gives the values the game shows with the same groups. A dash marks a value this document does not give.

| Pieces worn | Damage | Attack rating | Defense | Mana |
| --- | --- | --- | --- | --- |
| Cudgel | 21–348 | 325 | 14 | 248 |
| Cudgel and Icon | 21–348 | 325 | 14 | 248 |
| Ward and Cudgel | – | – | 41 | 248 |
| Ward and Icon | – | – | 41 | 270 |
| Ward, Cudgel and Icon | 22–367 | 406 | 116 | 270 |

- For `add func` 1, each list of the Ward follows one piece. The mana comes with the Icon. The poison resistance comes with the Cudgel.
- For `add func` 2, the lists of the Icon follow the number of pieces. The cold resistance comes with two pieces. The defense comes with three.
- With the Cudgel alone, the game shows a damage of 21–348. The maximum of the weapon is 18 + 21 + 90 = 129. These numbers are its base, its own bonus and its bonus per level. The 170 strength then gives 129 × 270% = 348.3.
- With the Icon, the damage stays 21–348. With the three pieces, the strength is 185: 129 × 285% = 367.65, and the game shows 22–367. So the bonus per level of the Cudgel still counts.
- The damage with the Ward and the Cudgel was not noted. The bonus of the Cudgel in this row is deduced.

The pieces worn are the set items among the active items. A set item is found by the column `*ID` of `setitems.txt`, and its set by the column `set`. Each piece counts once at most: a piece in the other weapon set, in a grid or worn twice counts once or not at all.

#### Runes and gems in sockets

The runes and gems in sockets are compact items: they save no statistic. They give the properties of their row of `gems.txt`, found by its column `code`. The columns read depend on the kind of the item whose socket they fill (D2R behaviour):

| Item whose socket they fill | Columns of `gems.txt` |
| --- | --- |
| a weapon (category `weap`) | `weaponMod1Code` to `weaponMod3Code` |
| a shield (`shld`) | `shieldMod1Code` to `shieldMod3Code` |
| otherwise (helms and body armours) | `helmMod1Code` to `helmMod3Code` |

Each property comes with three more columns: its parameter (`…Param`), its minimum (`…Min`) and its maximum (`…Max`).

Examples: the rune Fal (base code `r19`) gives +10 strength and the rune Ko (`r18`) +10 dexterity, in every kind of item. No gem gives strength or dexterity.

#### Bonuses of the whole set

Source: `sets.txt`. The row of a set is the one whose column `index` equals the column `set` of its pieces in `setitems.txt`.

They come with the number of distinct pieces of that set among the active items:

| Pieces | Columns of `sets.txt` |
| --- | --- |
| 2 to 5 pieces: the partial bonuses | the properties `PCode2a` to `PCode5b`, each with its parameter, minimum and maximum (`PParam…`, `PMin…`, `PMax…`) |
| every piece of the set (the rows of `setitems.txt` of the same `set`) is worn: the full bonuses | the properties `FCode1` to `FCode8` (`FParam…`, `FMin…`, `FMax…`) |

The mercenary counts only its own pieces.

#### From a property code to stats

The uniques, the sets, the runes and the gems name properties, not statistics. A property becomes statistics through its row of `properties.txt`:

| Column of `properties.txt` | What it holds |
|---|---|
| `code` | the code of the property, by which its row is found |
| `stat1` to `stat7` | up to seven statistics the property gives, each named as in the column `Stat` of `itemstatcost.txt` |
| `func1` to `func7` | for each of them, the number of a function of the game: how the value and the parameter of the statistic are taken from the property |
| `val1` to `val7` | for each of them, a fixed value used by some functions |

**Value of each stat.**

| Function | The stat takes | Example |
| --- | --- | --- |
| in general | the value of the property: its minimum. The tables read give a fixed value, except for a range of damage | |
| 16 | its maximum (a maximum damage) | the property `dmg-fire` (fire damage) of the rune Ral, 5 to 30, gives the statistics `firemindam` 5 and `firemaxdam` 30 |
| 17 | its parameter (a value per character level) | the properties `str/lvl` and `dex/lvl` (strength, dexterity per level); the length of `dmg-pois` and `dmg-cold` (poison, cold damage) |

**Parameter of each stat** (called the layer of the stat in the save).

| Function | Parameter | Example |
| --- | --- | --- |
| 21 | the `val1` to `val7` of the row | the properties `ama`, `sor` … `war` (+N to the skills of a class) give the statistic `item_addclassskills` with the class as parameter: 0 for `ama`, 1 for `sor` … 7 for `war`. The property `fireskill` gives `item_elemskill` with the parameter 1 (fire) |
| 10 | the parameter of the property | the property `skilltab` (+N to a skill tree) gives `item_addskill_tab` |
| 11 | the skill × 64 + its level | the property `gethit-skill` (chance to cast a skill when struck) gives `item_skillongethit` |
| 22 | the parameter of the property | the property `oskill` (+N to a skill, for any class) gives `item_nonclassskill`; the property `aura` gives `item_aura` |
| otherwise | 0 | |

- Example: the full set bonus "+3 to Sorceress Skill Levels" of Tal Rasha's Wrappings (column `FCode2`, property `sor`) gives `item_addclassskills` with the parameter 1, the Sorceress.
- Function 11 gives a chance to cast a skill. The parameter of the property is the skill. The minimum of the property is the chance. The maximum of the property is the level of the skill. Example: the full set bonus of Cow King's Leathers holds `gethit-skill` with 42, 25 and 5. It gives a 25 % chance to cast Static Field (the skill 42) at level 5.
- A parameter of `sets.txt` that is not a number names a skill by its column `skill` in `skills.txt`. Example: the column `PParam2b` of Trang-Oul's Avatar holds `Fire Ball`, the skill 47. Any other text gives 0: for example the property `state` with the parameter `fullsetgeneric`.

**Functions whose rows name no stat.** The functions 5, 6 and 7 give the stats the game saves for them in an item (D2R behaviour, as the saved items show them):

| Function | Property, rune | Stats |
| --- | --- | --- |
| 5 | `dmg-min` (minimum damage), given by the rune Sol | the three minimum damages: `mindamage`, `secondary_mindamage` and `item_throw_mindamage` |
| 6 | `dmg-max` (maximum damage), given by the rune Ith | the three maximum damages |
| 7 | `dmg%` (enhanced damage), given by the rune Ohm | `item_maxdamage_percent` and `item_mindamage_percent` |

**Attribute properties.**

| Property | Gives |
|---|---|
| `str` | strength |
| `dex` | dexterity |
| `all-stats` | strength, energy, dexterity and vitality |

#### Source of `gems.txt` and `properties.txt`

- **Where they come from**: converted from `json/gems.json` and `json/properties.json` of [blizzhackers/d2data](https://github.com/blizzhackers/d2data) (MIT, `LICENSE-d2data.txt`), at commit `85b25c06` (2026-11-14, "Updated for new patch"). Only the columns read are kept.
- **Checked against the game**: they equal the raw tables of build 3.4.95032 on every cell. The only difference: they do not have the `Expansion` separator row.
- **The other tables of Reign of the Warlock** carry the values of the same commit of d2data. These values hold the patches 3.3 and 3.4.
  - On the columns that the application reads, these patches change:
    - the required level of two uniques;
    - the full bonuses of two sets;
    - the element of two skills.
  - The full bonuses of Angelical Raiment and Isenhart's Armory reach the statistics of the wearer: all skills, run and walk speed, hit recovery. None changes strength or dexterity.
  - The two skills are Summon Tainted and Sigil Death. They become fire skills (`EType` of `skills.txt`).
    - They are skills of the Warlock.
    - A bonus to fire skills now raises them for a character who has them. This bonus is the property `item_elemskill`, such as "+1 to Fire Skills" of Magefist.
    - The Expansion has no Warlock. It does not know these skills. No item of the Expansion gives them. So the change has no effect on a save of the Expansion.
  - The list of these changes: [game-data-update.md](../procedures/game-data-update.md#tables-of-each-kind-of-game).

#### An item counts only if its wearer can use it

D2R behaviour, checked in the game on Eikar. His Ondal's Wisdom and Sandstorm Trek are beyond him and give nothing. His statistics with weapon set I then match the game's exactly.

These follow this rule:

- every statistic;
- the detail by source;
- the defense, damage and skill level of the mercenary;
- the effective strength and dexterity of the move warnings.

**The three conditions.**

| Requirement of the item | Condition | Source in the game |
| --- | --- | --- |
| its **complete required level** ([`RG-OBJ-02`](functional-specification.md#rg-obj-02)) | at most the level of the wearer | |
| its **class** | that of the character, and for a mercenary its equivalent class | `itemtypes.txt` `Class`; `hireling.txt`: the rogue the amazon, the barbarian the barbarian, none for the others |
| its **complete required strength and dexterity** (the values of its card) | at most the base strength and dexterity of the wearer raised by the stats of the **other** items counted, never by the item's own bonus | |

The class condition is the class rule of the move. That rule refuses a mercenary any other class item. It is a decision of the application: the game does not let a mercenary wear such an item, so one found on it does not count.

**How the items are dropped.**

1. Every active item counts at first.
2. The items whose level or class is not met are dropped.
3. Then come rounds. In each round, the items whose strength or dexterity is not met with the other items still counted are dropped together.
4. The remaining items are checked again, until a round drops none.

This always ends and always gives the same result. Dropping an item can make another one drop: an item whose strength came from a dropped one.

**A dropped item gives nothing.**

- neither its stats, its runeword, its sockets, its own set bonuses;
- nor is it a worn piece of its set (the set bonuses count the pieces counted only);
- a mercenary's dropped weapon gives no base damage.

**Other cases.**

- The charms follow the same rule (a grand charm above the level of the character does not count).
- An item of an unknown base (which the reading refuses) never counts.

### Statistics of a wearer

Character statistics (Backlog task TASK-4).

The same active items give the totals of **every** statistic: for each statistic number, the sum of the active items.

#### Weapon sets

For the statistics, the character has two **weapon sets**, [the tabs I and II of the game](#the-two-tabs-of-weapons). The set displayed is the active one.

| Weapon set | Slots counted |
| --- | --- |
| I | slots 1 to 10 (hands 4 and 5) |
| II | the same slots with the hands of slots 11 and 12 instead of 4 and 5 |

- The charms of the inventory count in both.
- The set pieces are counted on the active items of the weapon set chosen. A set weapon of the other weapon set is no piece, for the own and for the whole-set bonuses.
- When a hand receives the item, the equipment warnings use the set of this hand. For any other slot, they use the set in hand at the last save ([Which items are active](#which-items-are-active)).
- The mercenary has no second set.

#### Per character level stats

A per character level statistic is a statistic whose `op` is 2 in `itemstatcost.txt`. It is resolved into the statistic named by its column `op stat1`:

1. the values of the active items are added;
2. the sum is multiplied by the level of the wearer and divided by 2^`op param`, rounded down;
3. each per level statistic is resolved on its own;
4. the per level statistic itself then gives 0.

| `op param` | Unit | Stats |
| --- | --- | --- |
| 3 | eighths | life 216, mana 217, strength 220, dexterity 221, energy 222, vitality 223, resistances 230 to 233, gold find 239, magic find 240 |
| 1 | halves | attack rating 224, 225, 245, 246 |

**Exception: `item_stamina_perlevel` (242).** In `itemstatcost.txt`, its `op` is 2, towards `maxstamina`. It is **not resolved**: it does not raise the maximum stamina, so it gives no part to its detail either.

- Deduced from the game, on Ilda's Sandstorm Trek. At level 91, its card shows "+91 Maximum Stamina (Based on Character Level)". The game shows a maximum stamina of 515, not 606: the 483 of the save + 32 for the 32 points of vitality of her items.
- One observation, to confirm with another item.
- Seen again in the game on 2026-12-14: still 515.

**Not resolved in the totals.**

| `op` | Stats | Why |
| --- | --- | --- |
| 4 and 5 | defense and damage per level, 214, 215, 218, 219 | the defense and the damage of a wearer resolve 214 and 218 themselves (below) |
| 6, 7 | the stats by time | |
| 8, 9 | vitality and energy turned into life, mana and stamina by class | done by the statistics themselves |

The defense and the damage resolve two of these statistics, for the character and for its mercenary:

| Statistic | What it is | Character | Mercenary |
| --- | --- | --- | --- |
| 214 `item_armor_perlevel` | the defense per level | [Defense of the character](#defense-of-the-character) | [Defense of the mercenary](#defense-of-the-mercenary) |
| 218 `item_maxdamage_perlevel` | the maximum damage per level | [Damage of the character](#damage-of-the-character) | [Damage of the mercenary](#damage-of-the-mercenary) |

Nothing resolves the statistics 215 (enhanced defense per level) and 219 (enhanced maximum damage per level).

Values are the item values as saved (life +X, not the ×256 of the character's `maxhp`).

#### The statistics themselves

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#statistics-of-a-wearer).

They are computed from the base values and these totals.

#### Attributes

Each attribute is its base value plus the statistic of the active items:

| Attribute | Statistic of the items |
|---|---|
| strength | 0 `strength` |
| energy | 1 `energy` |
| dexterity | 2 `dexterity` |
| vitality | 3 `vitality` |

The base values come from the save for the character, and from [Mercenaries](#mercenaries) for its mercenary.

#### Life, mana and stamina

([`RG-PERS-04`](functional-specification.md#rg-pers-04))

The maximum is the sum of five parts, summed with their fractions, then rounded down once:

| Part | Source |
| --- | --- |
| the base value | the maximum life, mana and stamina saved with the character, with their fraction. For the mercenary, see [Mercenaries](#mercenaries) |
| + the flat bonus of the items | the statistics `maxhp` (life), `maxmana` (mana), `maxstamina` (stamina) |
| + the bonus per character level of the items | the statistics `item_hp_perlevel` (life), `item_mana_perlevel` (mana), resolved as [Per character level stats](#per-character-level-stats). The stamina per level `item_stamina_perlevel` is not counted |
| + the vitality (life, stamina) or energy (mana) of the items × the rate of the class in quarters | `charstats.txt`, columns `LifePerVitality`, `StaminaPerVitality`, `ManaPerMagic` |
| + the percent of the items | the statistics `item_maxhp_percent` (life) and `item_maxmana_percent` (mana). Each is a percent of the **base value and of the flat bonus of the items**. Stamina: none |

- The percents of the life and of the mana have the same `op` in `itemstatcost.txt`: 11. They follow [the same rule](#percent-of-the-life-and-of-the-mana).
- The items give no percent of the stamina. The passive skill Increased Stamina gives one ([Passive skills in the statistics](#passive-skills-in-the-statistics)).
- The fraction of the base value counts. The save counts in 256ths of a point. A capture of the game confirms this rule. Valhara has 148.5 of mana in her save. Her items give 221 points of mana. They also give 25 points of energy, so 25 × 6 / 4 = 37.5 of mana. The game shows 407. Without the fraction, the sum would give 406.
- The vitality and the energy of its items give the mercenary no life nor mana (its mana, stamina, vitality and energy are not shown).

##### Percent of the life and of the mana

The rule is the same for the life and for the mana. The percent applies to these parts:

| Part | Raised by the percent? |
|---|---|
| the base value | yes |
| the flat bonus of the items (`maxhp`, `maxmana`) | yes |
| what the vitality (life) or the energy (mana) of the items gives | no |
| the bonus per character level (`item_hp_perlevel`, `item_mana_perlevel`) | no |

The percents of the items are added. The whole is rounded down once.

Source: deduced from the game. The characters of the tables below confirm it.

**Life, checked in the game on Eikrud.** He is a Warlock of level 96. The rune Jah of his runeword Enigma gives the 5 %.

| Character | Base value | Flat bonus | Not raised | Percent | Computation | Life shown by the game |
|---|---|---|---|---|---|---|
| Eikrud, weapon set I | 1649 | 47: 5 from a ring and 42 from a charm | 408: 288 per level and 120 from the vitality | 5 % | 2104 + 1696 × 5 / 100 | 2188 |
| Eikrud, weapon set II | 1649 | 47 | 330: 144 per level and 186 from the vitality | 5 % | 2026 + 1696 × 5 / 100 | 2110 |

**Mana, checked in the game on Picsou, on Eikar and on Eikrud.**

| Character | Base value | Flat bonus | Not raised | Percent | Computation | Mana shown by the game |
|---|---|---|---|---|---|---|
| Picsou, weapon set I | 84 | 40, from Raven Frost | 18, from the energy | none | 84 + 40 + 18 | 142 |
| Picsou, one Suicide Branch | 84 | 40 | 18 | 10 % | 142 + 124 × 10 / 100 | 154 |
| Picsou, two Suicide Branch | 84 | 40 | 18 | 20 % | 142 + 124 × 20 / 100 | 166 |
| Eikar, Arachnid Mesh | 161 | none | 156: 142 per level and 14 from the energy | 5 % | 317 + 161 × 5 / 100 | 325 |
| Picsou, two items of 10 % and more flat mana | 84 | 65 | 18 | 20 % | 167 + 149 × 20 / 100 | 196 |
| Picsou, one item of 10 % and the same flat mana | 84 | 65 | 18 | 10 % | 167 + 149 × 10 / 100 | 181 |
| Eikrud, weapon set I | 162 | 49: 20 from a ring and 29 from a charm | 250: 144 per level and 106 from the energy | 30 %: 25 and 5 | 461 + 211 × 30 / 100 | 524 |
| Eikrud, weapon set II | 162 | 148: the same 49 and 99 from Spirit | 250 | 30 % | 560 + 310 × 30 / 100 | 653 |

The capture of Picsou with 65 of flat mana checks the rounding. The percents are added, then rounded down once: 149 × 20 / 100 gives 29. If the percent of each item were rounded down on its own, the two items would give 14 each. The mana would be 195.

**With Battle Orders.** This skill gives a percent of the life and of the mana. The application adds it to the percent of the items when the skill [is active](#how-an-active-skill-changes-a-value). The game confirms it for the mana of Picsou, with weapon set I:

- An item gives 10 % and Battle Orders gives 125 %. The game shows 368.
- The computation is 167 + 149 × 135 / 100 = 368. The two percents are added, then rounded down once.
- If each percent were rounded down on its own, the mana would be 367.

**To check.** The percent of the life for a mercenary follows the same rule. This is deduced from the game. The vitality of its items gives it no life.

#### Resistances

([`RG-PERS-02`](functional-specification.md#rg-pers-02))

A resistance is computed in this order:

1. the base: 0 for the character, the values of its type for the mercenary;
2. + **Anya's scrolls** (character only, see below);
3. + the resistances of the items: the statistics `fireresist` (fire), `coldresist` (cold), `lightresist` (lightning), `poisonresist` (poison);
4. minus the penalty of the difficulty: 0 in Normal, 40 in Nightmare, 100 in Hell. It applies to the mercenary too;
5. capped at the maximum resistance: 75 + the maximum resistance of the items (the statistics `maxfireresist`, `maxcoldresist`, `maxlightresist`, `maxpoisonresist`), at most 95;
6. and never below −100.

**Anya's scrolls.** Character only. Each scroll of resistance read gives +10 to fire, cold, lightning and poison. The scroll comes from the quest "Prison of Ice" (act 5). A scroll counts in **every difficulty**. The difficulty where it was read does not matter. Three scrolls read give +30 in Normal, in Nightmare and in Hell. With the penalty of the difficulty, the base values are then 30, −10 and −70.

They are counted in the base values, not in the maximum resistances. They never count for the mercenary.

Sources:

- the scrolls read: the quest flags of the save (save format);
- the count in every difficulty: deduced from the game.

**How it was checked in the game.** Baltazar read the three scrolls. His items give 15 to fire and 15 to lightning. The game shows:

| Difficulty | Fire | Cold | Lightning | Poison |
|---|---|---|---|---|
| Normal | 45 | 30 | 45 | 30 |
| Nightmare | 5 | −10 | 5 | −10 |
| Hell | −55 | −70 | −55 | −70 |

A character that read one or two scrolls was not checked. Other checks:

- Clood read the three scrolls. For cold and for poison, the game shows 30 in Normal and −10 in Nightmare.
- Ilda read the three scrolls. With weapon set I, in Hell, the game shows 64 for fire and 75 for cold, lightning and poison.
- Eikar read the three scrolls. With weapon set I, in Hell, the game shows −18 for fire, 46 for cold, 32 for lightning and 10 for poison.
- Lydia read the three scrolls. Her resistances were not checked in the game.
- Qarom, with weapon set I, in Hell: the game shows −40 for fire, −37 for cold, −41 for lightning and −38 for poison.

#### Speeds, find and reductions

These statistics are the totals of the active items, with no other computation:

| Group | Statistic of `itemstatcost.txt` | Its text on an item, in the game | Unit |
|---|---|---|---|
| speeds | `item_fasterattackrate` | "+N% Increased Attack Speed" | percent |
| speeds | `item_fastercastrate` | "+N% Faster Cast Rate" | percent |
| speeds | `item_fastergethitrate` | "+N% Faster Hit Recovery" | percent |
| speeds | `item_fastermovevelocity` | "+N% Faster Run/Walk" | percent |
| speeds | `item_fasterblockrate` | "+N% Faster Block Rate" | percent |
| find (magic find) | `item_magicbonus` | "N% Better Chance of Getting Magic Items" | percent |
| find (gold find) | `item_goldbonus` | "N% Extra Gold from Monsters" | percent |
| reductions | `normal_damage_reduction` | "Damage Reduced by N" | points |
| reductions | `damageresist` | "Physical Damage Received Reduced by N%" | percent |
| reductions | `magic_damage_reduction` | "Magic Damage Reduced by N" | points |

The texts are strings of the game, in `item-modifiers.json`. The column `descstrpos` of each statistic in `itemstatcost.txt` names its string: `ModStr4m`, `ModStr4v`, `ModStr4p`, `ModStr4s`, `ModStr4y`, `ModStr1x`, `ModStr1w`, `ModStr2u`, `ModStr2uPercent`, `ModStr2t`, in the order of the table.

#### Detail by source

([`RG-PERS-05`](functional-specification.md#rg-pers-05); "Detail by source" and "Detail of a derived value" of Backlog task TASK-4)

Each statistic with items (each weapon set of the character, and the mercenary) is split into parts that add up exactly to its value. A part is a source and a value.

**Order of the parts.**

1. the base value;
2. each active item. Its part holds its own statistics, those of its runeword and of the items in its sockets, and the properties of the runes and gems there:
   - the worn items by their slot;
   - then the charms of the inventory in the order of the save;
   - a set item that has active own set bonuses is followed by them, as a part of their own;
3. then each whole set, by its first active piece. Its part holds the partial and the full bonuses together.

**Parts by kind of statistic.**

- **Life, mana and stamina.**
  1. Each source gives its flat bonus plus its vitality (life, stamina) or energy (mana) × the rate of the class in quarters.
  2. Then comes a percent part:
     - life and mana: the percent of the items summed × (the base value + the flat bonus of the items) / 100 ([Percent of the life and of the mana](#percent-of-the-life-and-of-the-mana));
     - stamina: none.
- **Resistances, for each difficulty.** In order:
  1. the base value;
  2. Anya's scrolls: character only, +10 per scroll read, the same in every difficulty, left out at 0;
  3. the sources;
  4. the penalty of the difficulty (0, −40, −100);
  5. the cap: down to the maximum resistance, or up to −100.
- **Maximum resistances.** The base 75 and the sources, then the cap (down to 95).

**Empty parts.**

- A part of 0 is left out (a base of 0 too). A part under one point that gets no point is left out too.
- A statistic that has no value (vitality, energy, mana and stamina of the mercenary) has no detail.

**The totals and the values themselves are unchanged**: the raw stats of every source are summed, then the per level stats resolved once.

Choices of the application:

- the order of the parts as above, the own set bonuses of an item right after it;
- the whole sets in the order of their first piece;
- the maximum resistances detailed too.

**What is shown.** One line per part. An item is named as its description names it, and a set by its name, in the item language. The maximum resistances are not shown.

##### Whole points of the parts

This rule holds for every detail: statistics, defense, attack rating, damage, advanced statistics and selected skills. It is the same for a character and for its mercenary.

The game usually rounds a value down once, at the end. The parts often have decimals. The application shows them in whole points that add up exactly to the value of the game. No value changes. No part is named "rounding".

1. Compute the exact value of each part, with its decimals.
2. Round each part down.
3. Count the missing points: the value of the game minus the sum of these parts.
4. Give the missing points one by one to the parts with the largest decimals. When two parts have the same decimals, the first one in the detail gets the point.

Two rules follow. Their only exception is a value that needs a share at each step (below).

- A part without decimals does not change.
- A part stays less than one point from its exact value.

Particular cases:

- The minimum and the maximum of a damage are shared separately.
- A negative part is rounded down to the lower number. Example: −2.5 gives −3, with 0.5 as its decimals.
- The base part of the life, of the mana and of the stamina can have decimals too. It can then be 1 above the base value shown.
- The penalty and the cap of a resistance come after the sharing. They are real differences, without decimals.

Example: the mercenary of Qarom with its Might. Its damage is 266–304.

| Part | Exact minimum | Shown | Exact maximum | Shown |
|---|---|---|---|---|
| base | 56 | 56 | 64 | 64 |
| strength, 185 % | 103.6 | 104 | 118.4 | 118 |
| Might, 190 % | 106.4 | 106 | 121.6 | 122 |
| **total** | **266** | **266** | **304** | **304** |

Without Might, the total is 159.6–182.4, so 159–182 in the game. The strength then shows 103–118. No point is missing.

**Values rounded down at several steps.** The game can round down before the end. Its value can then be lower than the sum of the exact parts, rounded down. There are two ways to share the points. The second one is used only when the first one is impossible.

- **A single share.** The points of the value of the game are shared once, from the exact values of the parts. A part without decimals does not change. Each part stays less than one point from its exact value.
- **A share at each step.** The single share is impossible when the parts rounded down already exceed the value of the game. The points are then shared at each step. After each step, the parts add up to the value of the game. The next step starts from these whole numbers.

The steps of each value:

| Value | Steps |
|---|---|
| a statistic per level | the sum of the sources, rounded down to whole points |
| the own damage of a skill | the synergies, the percents, then the points. For Blessed Hammer, Concentration comes last |
| the damage of an aura around its bearer, and of a missile per second | the whole points of one hit, then their multiplication |
| the damage of a skill that keeps a [part of the damage of the weapon](#part-of-the-damage-of-the-weapon) | the percents, then the part |
| the damage of the weapon with the own damage of the skill | each of the two in whole points, then their sum |

- The life that a vitality per level gives starts from the whole points of this vitality.
- The synergies and the percents of a skill are computed in 256ths of a point.

Example of a single share: Holy Fire 29 of Qarom, with 20 points in Resist Fire and in Salvation. One hit does 572.4 at most, so 572. The screen shows twice these points, 1144.

| Part | Exact maximum of one hit | Exact maximum, × 2 | Shown |
|---|---|---|---|
| Holy Fire | 79.5 | 159 | 159 |
| Resist Fire, 420 % | 333.9 | 667.8 | 667 |
| Salvation, 200 % | 159 | 318 | 318 |
| **total** | **572.4** | **1144.8** | **1144** |

Example of a share at each step: Holy Shock 22, with 6 points in Resist Lightning. One hit does 302.72 at most, so 302. The screen shows 604. The parts rounded down, 352 and 253, already make 605.

| Part | Exact maximum of one hit | Whole points of one hit | Exact maximum, × 2 | Shown |
|---|---|---|---|---|
| Holy Shock | 176 | 176 | 352 | 352 |
| Resist Lightning, 72 % | 126.72 | 126 | 253.44 | 252 |
| **total** | **302.72** | **302** | **605.44** | **604** |

Some numbers are rounded down before they enter a detail. They stay so. Examples:

- the damage of an ethereal weapon;
- the enhanced damage of a weapon;
- the maximum damage per level of an item;
- the percent that the strength gives.

The defense needs no sharing without the skills. Its parts are already whole. The dexterity part is the difference between two whole quarters.

#### Advanced statistics

The game has a screen named "Advanced Stats". It lists the statistics that the active items give to the wearer. The advanced statistics of the application are the lines of that screen, with the differences given below. The character has them, with the weapon set chosen. Its mercenary has them too.

**What the application adds.** The application adds lines for the auras, the chances to cast and the reanimations. The game shows none of these lines.

<a id="advanced-statistics-left-out"></a>**What the application leaves out.** The application gives no line to the four statistics of this screen that vary with the time of day in the game. This changes nothing for the player. No item of the game gives them:

- The properties by time of day have a code that ends in `/time` (`properties.txt`).
- Only two suffixes use such a property: "of Dawn" and "of Sunlight" (`magicsuffix.txt`).
- Their column `spawnable` is empty and their `frequency` is 0. So no item gets them.
- No unique item, set, runeword, gem, recipe nor other affix uses such a property.

**Lines of the mercenary.** The mercenary of Ilda confirms them in the game. The lines of his items are the same in the game and in the application, in the same order. The game also shows "Regenerate Mana 575%". This is the effect of the Meditation aura that his weapon Insight gives. The application [does not count it](#auras-that-act-on-the-mercenary) in the lines of the mercenary.

**Which statistics.** The column `advdisplay` of `itemstatcost.txt` chooses the statistics of the screen. A statistic is chosen when this column is neither empty nor 0. 97 statistics are chosen. The strength, the life and the resistances are not.

Two groups of these 97 statistics are exceptions:

- The game does not show the auras, the chances to cast nor the reanimations.
- Four statistics of this screen vary with the time of day in the game. They are the absorbed cold, fire, lightning and poison. Example: `item_absorb_cold_bytime` is the absorbed cold. The application [leaves them out](#advanced-statistics-left-out). No item of the game gives them, so the game cannot show them.

The values come from the table. The role of the column is deduced from the game. Captures of the game confirm it for the statistics that they show:

- Eikar has 12 lines with weapon set II.
- Valhara has 25 lines with weapon set I and 20 lines with weapon set II.
- Ilda, Urdyl and two mercenaries confirm it too.

In each capture, the lines of the items are the same in the game and in the application, in the same order. This comparison leaves out three things:

- what the auras give, such as the "Regenerate Mana 575%" of the mercenary of Ilda;
- the lines that the application adds;
- what the skills give. Example: the game shows "Regenerate Mana 75%" for Ilda. Her items give 45 %. Her skill [Warmth](#warmth-counts-the-invested-points-only) gives 30 %.

The other statistics of the table are to check.

**Order.** The lines follow the order of the rows of `itemstatcost.txt`. The lines of one statistic follow the order of its parameter. The order of the parameter is a choice of the application.

**Value.** The value of a line is the total of the active items, as for every statistic of a wearer. The items count. The own set bonuses and the bonuses of the whole set count too. The game confirms it on Ilda, with the whole set of Tal Rasha. An item whose requirements are not met gives nothing.

<a id="advanced-statistics-with-two-weapons"></a>**Two weapons in hand.** The statistics of a weapon that act on the hits count for the right hand only. Captures prove it for the life and the mana stolen. It is deduced for most of the others. The other statistics of the two weapons add up. The rule, its captures and its exceptions are in [What the sheet gives once](#what-the-sheet-gives-once).

**Kinds of statistic.**

| Kind | Statistics | Lines | Source of the rule |
|---|---|---|---|
| plain | most of them, such as `item_magicbonus` (magic find) | one line, the sum | deduced from the game. The 12 lines of Eikar confirm it |
| per level | those with `op` 2, such as `item_find_magic_perlevel` (magic find per level) | no line of their own. Their value counts in the line of their target | `itemstatcost.txt` `op`, `op param`, `op stat1`. See [Per character level stats](#per-character-level-stats). A capture of the game confirms that this value and its target share one line. See the example under this table |
| aura | `item_aura` ("Level 12 Meditation Aura When Equipped") | one line per skill. The levels of the same aura are added | the parameter of the statistic is the skill (save format). The application adds these lines. The game does not show them. This is checked on Valhara, with the Fanaticism of her bow |
| chance to cast | `item_skillonattack`, `item_skillonkill`, `item_skillondeath`, `item_skillonhit`, `item_skillonlevelup`, `item_skillongethit`: a chance to cast a skill when the wearer attacks, kills, dies, strikes, gains a level or is struck | one line per skill and level. The chances of the same skill at the same level are added | the parameter is the skill × 64 + its level (save format). The application adds these lines. The game does not show them. This is checked on Valhara, with each weapon set |
| reanimation | `item_reanimate` ("4% Reanimate as: Returned") | one line per monster. The chances for the same monster are added | the parameter is the monster (save format). The application adds these lines. The game does not show them. This is checked on a mercenary with Tomb Reaver |
| by time of day in the game | those with `op` 6, such as `item_absorb_cold_bytime` (cold absorbed, by time) | no line. The saved value packs several numbers, so a sum has no meaning | `itemstatcost.txt` `op`. The missing line is a choice of the application. [No item gives these statistics](#advanced-statistics-left-out) |

Example of a per level statistic: Urdyl wears Skullder's Ire. This armour gives 112 % magic find per level. His other items give 19 %. The game shows one line of 131 %.

**What gives no line.**

- A sum of 0 gives no line. This is checked in the game on Urdyl. His Goblin Toe gives -1 to Light Radius and his belt Lenymo gives +1. The game shows no line. A sum that is not 0 has its line. For example, a mercenary shows "+4 to Light Radius".
- A sum that the text would show as 0 gives no line either, such as 1/128 of `item_howl` (monsters that flee). This is a choice of the application.
- A statistic without text gives no line. Its column `descfunc` is empty.

**Text.** The text of a line is the text of the game for the statistic, with the sum. The columns `descfunc`, `descstrpos` and `descstrneg` of `itemstatcost.txt` give it.

**Sign.** The value of a line and the values of its parts have the sign that the text shows. This is a choice of the application. The sum chooses the text. So it also chooses the sign of all the parts.

| Case | Two items have | Text | Value | Parts |
|---|---|---|---|---|
| the text writes a minus before the number | 9 and 9 | "-18% to Enemy Physical Damage Resistance" | -18 | -9 and -9 |
| the sum of `damageresist` (physical damage reduced, in percent) is negative | 5 and -15 | "Physical Damage Received Increased by 10%" | 10 | -5 and 15 |
| the others | 10 and 15 | "25% Better Chance of Getting Magic Items" | 25 | 10 and 15 |

The strings of the game hold the words of these texts. The column `descstrneg` of `itemstatcost.txt` names the string of a negative sum. That the second text shows no minus is deduced from the game, to check.

**Parts of a line.** The parts follow [Detail by source](#detail-by-source). There is no base value. The parts share the points of the sum ([Whole points of the parts](#whole-points-of-the-parts)). A percentage in 128ths is rounded toward 0, like its text. The parts of a negative sum are shared without its sign.

**How it was checked in the game.** Eikar with weapon set II has exactly 12 lines, in this order:

| Statistic | Value |
|---|---|
| `manarecoverybonus` (mana regeneration) | 25 |
| `magic_damage_reduction` (magic damage reduced) | 2 |
| `damageresist` (physical damage reduced, in percent) | 10 |
| `lifedrainmindam` (life stolen per hit) | 7 |
| `item_goldbonus` (gold find) | 156 |
| `item_magicbonus` (magic find) | 111 |
| `item_reducedprices` (prices of the vendors reduced) | 11 |
| `item_fastercastrate` (faster cast rate) | 60 |
| `item_poisonlengthresist` (poison length reduced) | 25 |
| `item_manaafterkill` (mana after each kill) | 1 |
| `item_slow` (target slowed) | 10 |
| `item_pierce_fire_immunity` (fire immunity of the monsters sundered) | 300 |

None of these 12 statistics has a parameter. So Eikar confirms the plain statistics and the order of the rows. The game does not show the lines of an aura, of a chance to cast or of a reanimation. The application adds them.

A character can lose two lines of its items: Deadly Strike (`item_deadlystrike`) and Piercing Attack (`item_pierce`). They leave the list when a passive skill gives the same chance. One case keeps Deadly Strike: a skill that only counts for the throws. The game keeps the two lines. They give the part of the items alone. See [Critical strike and pierce](#critical-strike-and-pierce).

The lines of the items leave out the skills. The passive skills and the auras give lines of their own. See [Passive skills in the statistics](#passive-skills-in-the-statistics) and [How an active aura changes a value](#how-an-active-aura-changes-a-value).

#### Damage of the mercenary

The damages of the mercenary with the items it wears.

- There is one damage per kind that is not 0. The order is: physical, fire, cold, lightning, poison.
- The magic damage of the items [does not count](#magic-damage-of-the-items).
- Each damage has its parts, adding up to its minimum and to its maximum. A part at 0 on both is left out.
- The skills are not counted ([`RG-PERS-03`](functional-specification.md#rg-pers-03)).
- The damage with the items counts no aura. The [auras](#auras-that-act-on-the-mercenary) give a second value.

Every rule below is **deduced from the game**, unless a table or a capture is named. The source is the D2 mechanics as the community documents them: Arreat Summit, Amazon Basin. Each rule is to be checked against the mercenary panel of the game.

##### Physical damage

The physical damage is computed in four steps.

**Step 1: the sum of the parts.**

| Part | Value |
|---|---|
| the base: the damage of its type | `hireling.txt`, `Dmg-Min` and `Dmg-Max` raised by `Dmg/Lvl` eighths per level (see [Mercenaries](#mercenaries)). Without a weapon, add the 1–2 of the [bare hands](#bare-hands-of-the-mercenary) |
| each source, in the order of the detail by source | its `mindamage` and `maxdamage`, plus `item_maxdamage_perlevel` (statistic 218, `op` 4) × the level of the mercenary / 2^`op param` (8), rounded down |
| the weapon, added to its own line | its base damage raised by its own enhanced damage, rounded down |

With a weapon, the base part is added to the damage of the weapon. The game keeps it in the mercenary's own `mindamage` / `maxdamage`. The damages of the mercenary of Valhara [confirm it](#what-the-game-confirms-for-the-mercenary).

The weapon:

- it is the weapon (category `weap`) the mercenary wears on a hand (slot 4 or 5), if it can use it (see [Active items](#active-items)). Otherwise there is no weapon;
- without a weapon, the mercenary has [bare hands](#bare-hands-of-the-mercenary);
- its own enhanced damage is `item_mindamage_percent` on the minimum and `item_maxdamage_percent` on the maximum, those of its source: its statistics, its runeword, its socketed items and runes;
- an ethereal weapon has half more base damage, rounded down, before its enhanced damage.

A Barbarian can hold two swords ([What each kind wears](#what-each-kind-wears)):

- The mercenary holds two weapons when it can use the sword of each hand.
- Each sword then has its own damage. There is no single damage.
- The rules are in [Two weapons of a mercenary](#two-weapons-of-a-mercenary).

The base damage of the weapon, in `weapons.txt`:

| Weapon | Columns |
|---|---|
| held in both hands (`2handed`) | `2handmindam` / `2handmaxdam` |
| any other | `mindam` / `maxdam` |
| a sword a barbarian holds in one hand (`1or2handed`): the mercenary of act 5 holds a two-handed sword in one hand | `mindam` / `maxdam` |

**Step 2: three percents.** Each of these lines is its percent of the sum, rounded down.

| Line | Percent | Values of the game |
|---|---|---|
| strength | `weapons.txt` `StrBonus` × the strength of the mercenary with its items / 100, rounded down | 100 for the polearms and the spears: 1 % per point. 100 for the [bare hands](#bare-hands-of-the-mercenary) too |
| dexterity | `weapons.txt` `DexBonus` × the dexterity / 100 | 75 for the daggers and the javelins, 100 for the bows |
| percent | the enhanced damage of the sources other than the weapon: their `item_mindamage_percent` on the minimum, `item_maxdamage_percent` on the maximum. See the exception below | for example the runeword Fortitude in an armour |

**Exception: an item that adds damage.** The enhanced damage of an item other than the weapon gives nothing when this item also adds damage:

| The item, its socketed items included, adds | Its enhanced damage gives nothing on |
|---|---|
| minimum damage (`mindamage`) | the minimum |
| maximum damage (`maxdamage`), or maximum damage per level (`item_maxdamage_perlevel`) | the maximum |

- This percent is lost. It does not raise the damage that the item adds either.
- Deduced from one capture of the game, on Valhara. The jewel in her helm has 49 % enhanced damage and adds 10–30 damage. The 49 % do not count. The 300 % of her armour Fortitude count.
- A possible reason is in `itemstatcost.txt`. The two enhanced damages have the `op` 13. One is a percent of the `mindamage` of the item that carries it. The other is a percent of its `maxdamage`. Each bound has its own statistic, so the rule takes each bound apart. This is to check.

Other readings give the same damage of Valhara. They are to check in the game:

| Reading | An item that would show it, in an armour or a helm |
|---|---|
| the enhanced damage of a jewel never counts outside a weapon | a jewel with enhanced damage alone |
| the percent is lost on both bounds as soon as the item adds any damage | a jewel with enhanced damage and maximum damage alone |
| only the damage that the jewel itself adds cancels its percent. The damage that the item adds does not | a jewel with enhanced damage alone, in an item that adds damage |

**Step 3: the raise.** The sum × (100 + the three percents) / 100, rounded down once. The lines share its points ([Whole points of the parts](#whole-points-of-the-parts)).

**Step 4: the normal damage.** The normal damage (`item_normaldamage`, "+400 Damage" of the runeword Grief) is added after the percents. No percent raises it. It is in the line of the item that gives it.

- A capture of the game confirms this step for Picsou, who holds [two weapons](#values-of-two-weapons). The capture shows what the Character screen displays, not what a hit does.
- With one weapon, the game confirms it too: [Picsou with Grief alone](#mastery-of-a-weapon).
- With bare hands and for a mercenary, this step is deduced from these captures. It is to check.

**Not counted.**

- `item_maxdamage_percent_perlevel` (statistic 219).
- The damage by time.
- The minimum raised to the maximum + 1 when it exceeds it.
- The `secondary_*` damages: they hold the same values as the primary ones in the saved items.

##### Bare hands of the mercenary

A mercenary has bare hands when it has no weapon that it can use. Two rules then differ:

- Its base part is the damage of its type plus 1–2. The 1–2 is the damage of the bare hands of a character.
- One point of strength gives 1 % of damage. The dexterity gives nothing.

These values are checked in the game on two desert mercenaries of act 2 and on a Barbarian of act 5. They wear no item. No table gives these values.

The damage of their type comes from `hireling.txt`:

- Desert mercenary: 48–55 at level 75, plus 1 per level above 75. It is the same in every difficulty.
- Barbarian of type 38: 61–65 at level 80, plus 1 per level above 80.

| Mercenary | Damage of its type | Active aura | Damage shown by the game | Computation |
|---|---|---|---|---|
| level 86, 192 strength | 59–66 | none, in town | 175–198 | 60–68 × (100 + 192) % |
| the one of Lydia: level 94, 206 strength | 67–74 | none, in town | 208–232 | 68–76 × (100 + 206) % |
| the same | 67–74 | its Might 19: 220 % | 357–399 | 68–76 × (100 + 206 + 220) % |
| the Barbarian: level 91, 220 strength | 72–76 | none, in town | 233–249 | 73–78 × (100 + 220) % |

##### Fire, cold and lightning damage

The damage of an element is the sum over the sources. The detail has one line per source. For a character, a percent then raises this sum. For a mercenary, [no percent raises it](#elements-of-a-mercenary).

| Kind | Damage | Percent |
|---|---|---|
| fire | `firemindam` / `firemaxdam` | `passive_fire_mastery`, "+x% to Fire Skill Damage" |
| cold | `coldmindam` / `coldmaxdam` | `passive_cold_mastery`, "+x% to Cold Skill Damage" |
| lightning | `lightmindam` / `lightmaxdam` | `passive_ltng_mastery`, "+x% to Lightning Skill Damage" |

The maximums per level of these damages (`op` 2) are resolved as for the other statistics.

###### Percent of an element

The statistics of the table above are in `itemstatcost.txt`. The percents count for a character only. The computation has three steps:

1. Add the damages of the element that the active items give. An active [elemental aura](#percent-of-the-element-of-an-aura) also gives a damage. So does [Enchant or Venom](#percent-of-the-element-of-enchant-and-of-venom). In the values with the skills, add these damages too.
2. Add the percents of the element that the active items give. In the values with the skills, also add those of the [elemental masteries](#passive-skills-in-the-statistics). These masteries are the skills Fire Mastery and Lightning Mastery.
3. Compute `sum of the damages × (100 + sum of the percents) / 100`. Each bound is rounded down once.

- A percent raises its own element only. It gives nothing without a damage of this element.
- The percents of a weapon count for [both weapons](#two-weapons-in-hand).
- The detail has one line for the percents of the items, after the items. Each mastery has its own line. The lines share the points of the damage ([Whole points of the parts](#whole-points-of-the-parts)).

Captures of the game confirm this computation, with one kind of percent and with both. Anjali and Eikrud show the percents of the items alone. Ilda shows the percent of a mastery alone. Azula shows the two kinds together, with an [aura](#percent-of-the-element-of-an-aura). Another character shows the percent of the items for the [poison](#poison-damage).

**Anjali**, an Assassin of level 97, holds a Mosaic claw in each hand. Only her items give percents:

| Element | Damage of the items | Percents of the two claws | Damage |
|---|---|---|---|
| cold | 15–45 | 12 + 8 = 20 % | 18–54 |
| lightning | 2–18 | 15 + 14 = 29 % | 2.58–23.22, so 2–23 |

| Claw | Physical damage with the skills | Total | Shown by the game |
|---|---|---|---|
| right hand | 178–377 | 198–454 | yes |
| left hand | 181–386 | 201–463 | yes |

**Ilda**, a Sorceress of level 91, uses weapon set I. Only her masteries give a percent for these elements:

| Element | Damage of the items | Mastery | Damage |
|---|---|---|---|
| fire | 1–6 | Fire Mastery 11: 100 % | 2–12 |
| lightning | 5–67 | Lightning Mastery 29: 386 % | 24.3–325.62, so 24–325 |

Her physical damage is 48–112. The total is 74–449, as the game shows.

**Eikrud**, a Warlock of level 96, holds Mang Song's Lesson. His helm is a Harlequin Crest. The application lists +8% to Fire Skill Damage on it. This list includes what is socketed in the helm. The unique itself does not give this percent (`uniqueitems.txt`).

| Case | Fire damage | Total |
|---|---|---|
| without the percent | 22–68 | 264–360 |
| with the percent | 23.76–73.44, so 23–73 | 265–365, as the game shows |

###### Percent of the element of an aura

Holy Fire, Holy Freeze and Holy Shock add a damage of their element to the attacks of their bearer. The percent of the element counts twice in this damage:

1. **In the damage of the aura.** The [formulas](#elemental-damage-of-a-skill) of the auras use `enms` and `exms`, the damage "with Elemental Mastery". The percent raises these two symbols, in 256ths of a point, before the rest of the formula.
2. **In the damage of the attack.** The damage of the aura is added to that of the items. The percent raises the sum.

- The percent is the same both times: the items and the masteries added up.
- The origin of the aura does not matter: a skill of the character, or one of its items.
- The minimum of Holy Shock is the formula `1`. So the percent raises it the second time only.
- The rule is for a character. No percent counts for a [mercenary](#elements-of-a-mercenary).
- In the detail, the line of the aura holds the first percent. The lines of the percents and of the masteries hold the second one. They count what they add to the items and to the aura.
- The [damage around the bearer](#damage-of-an-aura-around-its-bearer) is another damage. The percent counts once in it.

**Azula**, a Sorceress of level 91, throws a Warshrike in town, with the skill Throw. Two items with the runeword Dream give her Holy Shock 30. Fire Mastery 7 gives 72 %. Lightning Mastery 32 gives 422 %. An item gives 6 % for the lightning.

| Damage | Calculation of the maximum | Damage |
|---|---|---|
| physical | | 280–509 |
| fire | 270 of the items × 1.72 | 240–464 |
| lightning of the aura | 278 × 5.28 × 6 = 8807 | 1–8807 |
| lightning | (75 of the items + 8807) × 5.28 | 10–46896 |
| poison | | 50 |
| total | | 580–47919 |

The game shows 580–48K. The capture confirms these points:

- The minimum is exact: (1 + 1) × 5.28 = 10.56. So the percent raises the minimum of the aura once.
- If the percent counted once, the maximum would be 9203 for the lightning and 10226 for the total.
- The 6 % of the item count in the first percent. Without them, the maximum of the total would be 47386. The game would show 47K.
- The aura of an item of the character acts in town.
- The damage of Throw adds up the physical damage, the fire, the lightning and the poison.

For Holy Fire and Holy Freeze, the rule is to check in the game. Their formulas are the same. So the application applies the rule to them too.

###### Percent of the element of Enchant and of Venom

Enchant adds a fire damage to the attacks. Venom adds a poison damage. Their formulas also use the damage "with Elemental Mastery". The symbols are `enma` and `exma` for Enchant, `enms` and `exms` for Venom. The percent of the element counts twice, as for an [aura](#percent-of-the-element-of-an-aura):

1. **In the damage of the skill.** The percent raises it. The damage of Enchant is then in whole points. That of Venom is in 256ths of a point per frame.
2. **In the damage of the attack.** The damage of the skill is added to that of the items. The percent raises the sum.

**Azula** has the same equipment as above. She casts Enchant 9 in town. The tooltip of the skill shows +92 % of attack rating and 54–79 of fire. The game shows the values of the columns "Without Enchant" and "With Enchant":

| Value | Without Enchant | With Enchant | Calculation |
|---|---|---|---|
| damage of Throw | 580–48K | 673–48K | fire: (140 + 54) × 1.72 = 333.68, so 280 + 333 + 10 + 50 |
| attack rating of Throw | 1171 | 2248 | 1171 × 1.92 |

The capture confirms these points:

- **Damage of the tooltip.** The table gives 22–32. The 5 points in Warmth raise it by 45 %. Fire Mastery then raises it by 72 %. The result is 54.87–79.8.
- **Second percent.** If the percent counted once, the minimum of the total would be 634.
- **Whole points before the second percent.** With 54.87 in place of 54, the minimum of the total would be 675.
- **Attack rating.** The 92 % of Enchant raise it.

The two pairs of symbols follow the rule. So the application applies it to Venom too.

**Venom, checked in the game.** Eikrop uses the charges of Venom 3 of his Arachnid Mesh, with weapon set I. His Trang-Oul's Claws give 25 % to the poison skill damage.

| Value | Without Venom | With Venom 3 | Calculation |
|---|---|---|---|
| damage of the normal attack | 285–367 | 425–538 | 90–110 of poison × 1.25 × 1.25 = 140–171 |

If the percent counted once, the damage would be 397–504.

###### Elements of a mercenary

The damage of a mercenary counts the elemental damages of its items without any percent. Its items can give "+x% to Fire Skill Damage". This percent does not change its damage.

This is checked in the game on Durga, the desert mercenary of Urdyl, at level 90. He has two items that matter here:

- the weapon Demon's Arch adds 232–323 fire damage and 23–333 lightning damage;
- the armour Ormus' Robes gives +10% to Fire Skill Damage, +15% to Lightning Skill Damage and +11% to Cold Skill Damage.

| Physical | Fire | Lightning | Total | Shown by the game |
|---|---|---|---|---|
| 553–870 | 232–323 | 23–333 | 808–1526 | yes |

For the cold and the poison, the rule is deduced from this capture. The application applies it to them too.

##### Magic damage of the items

The magic damage of an item (`magicmindam`, `magicmaxdam`) counts only when the skill used deals magic damage. The application shows the damage of a normal attack. So this magic damage is neither in the total nor in the detail. The rule is the same for a mercenary and for a character.

Berserk, Concentrate and Frenzy deal a [magic damage](#part-of-the-physical-damage-turned-into-another-damage). The magic damage of the items may count for them. The application does not add it. This is a limit, to check in the game.

Source: knowledge of the game, not measured in the game.

##### Poison damage

The same rule applies to a mercenary, to a character and to the card of an item. Two points differ:

- **The rounding of the damage.** The card rounds it half up.
- **The percent of the poison.** It counts for a character only.

One item can hold several sources of poison:

- its own properties are one source;
- its runeword is another one;
- each rune, gem or jewel in its sockets is one more.

The computation has three steps:

1. Add the damages per frame of the sources (`poisonmindam`, `poisonmaxdam`). They are in 256ths.
2. Average the lengths of the sources (`poisonlength`). A source without a length is left out. The average is in whole frames, rounded down.
3. Compute the damage: `sum × average length / 256`, rounded down.

- The length shown is the average length in seconds of 25 frames, rounded down.
- The detail of the damage has one line per item, even when the item has several poisons. The set bonuses have their own lines.
- The part of a line is its own damage per frame over the average length. The lines share the points of the damage ([Whole points of the parts](#whole-points-of-the-parts)).

**Percent of the poison.** The active items of a character can give "+x% to Poison Skill Damage" (`passive_pois_mastery` of `itemstatcost.txt`). The sum of these percents raises the damage of step 3, before the rounding. The damage is then `sum × average length / 256 × (100 + percents) / 100`.

- The percents have their own line in the detail, after the items.
- The card of an item does not count them.
- They do not count for a [mercenary](#elements-of-a-mercenary).

The game confirms this percent on Urdyl, with bare hands. His physical damage is 2–5. A small charm gives 175 poison damage over 6 seconds. Trang-Oul's Claws give +25% to Poison Skill Damage. The poison damage is 175 × 1.25 = 218.75, so 218. The total is 220–223, as the game shows.

Example: Picsou has two poison charms. One gives 21 over 75 frames. The other gives 86 over 150 frames. The average length is 112 frames. The damage is 107 × 112 / 256 = 46.

What supports this rule:

- The capture of Picsou, with [two weapons](#values-of-two-weapons), confirms the 46. The cards of the two charms show 6 and 50. Their sum would be 56.
- A capture of Valhara, with one weapon, confirms the sum. A Small Charm of Pestilence shows "+25 poison damage over 5 seconds". It gives 52 over 125 frames: 52 × 125 / 256 = 25. Her damage goes from 919–6302 to 944–6327. So the total of the poison is added to the minimum and to the maximum, after the percents.
- Captures of Eikard and of Hoku confirm the sum of several poisons and the place of the rounding. The tables below give the values.
- A poison can have two different damages per frame. The total of the lower ones goes to the minimum. The total of the higher ones goes to the maximum. This is deduced from the game, to check.

**Several poisons, checked in the game on Eikard and on Hoku.** Eikard is a Warlock with bare hands. Hoku is a Barbarian mercenary with two swords.

| Item | Poison on its card | Damage per frame | Length in frames |
|---|---|---|---|
| charm of Venom | 15 over 4 seconds | 39 | 100 |
| Wormskull | 80 over 8 seconds | 102 | 200 |
| charm of Anthrax | 50 over 6 seconds | 86 | 150 |
| War Sword of Blight | 7 over 3 seconds | 24 | 75 |

| Wearer | Items that count | Computation | Poison shown by the game |
|---|---|---|---|
| Eikard | charm of Venom | 39 × 100 / 256 | 15 |
| Eikard | charm of Venom, Wormskull | 141 × 150 / 256 | 82 |
| Eikard | the two charms, Wormskull | 227 × 150 / 256 | 133 |
| Hoku, War Sword of Blight | the sword, Wormskull | 126 × 137 / 256 | 67 |
| Hoku, Dimensional Blade | Wormskull | 102 × 200 / 256 | 79 |

The rounding comes once, after the sum. If each poison were rounded down on its own, the sums would be 81, 131 and 66 instead of 82, 133 and 67.

Sources of the damages per frame: `uniqueitems.txt` for Wormskull, `magicsuffix.txt` for the others.

**Several poisons in one item, checked in the game on a mercenary.** The mercenary is a desert mercenary of level 90 with 199 strength. It holds a Trident with a Tal rune and a Perfect Emerald.

| Source | Damage per frame | Length in frames |
|---|---|---|
| Tal | 154 | 125 |
| Perfect Emerald | 143 | 179 |
| the Trident, in total | 297 | (125 + 179) / 2 = 152 |

The poison is 297 × 152 / 256 = 176. Its length is 152 / 25 = 6 seconds.

| What the game shows | Value | Computation |
|---|---|---|
| the card of the Trident | "+176 poison damage over 6 seconds" | 176 over 6 seconds |
| the damage without a weapon | 191–215 | no poison |
| the damage with the Trident | 391–430 | physical 215–254, plus 176 of poison |

Sources of the damages per frame and of the lengths: `gems.txt`, the columns `weaponMod1Code` to `weaponMod3Max`.

Two other cases are deduced from the same rule. They are to check in the game:

| Case | Example | Average length | Computation | Poison |
|---|---|---|---|---|
| an item has a poison of its own and one in a socket | a Trident of Blight (24 over 75 frames) with Tal | (75 + 125) / 2 = 100 | 178 × 100 / 256 | 69, and 70 on the card |
| an item with several poisons is worn with another poison | the Trident with Tal and a Perfect Emerald, and Wormskull | (125 + 179 + 200) / 3 = 168 | 399 × 168 / 256 | 261 |

In the second case, each length counts once in the average. The average of the Trident is not computed first. `itemstatcost.txt` has a statistic `poison_count`. Its name suggests that the game counts the poisons, not the items.

The card of an item rounds its own poison damage half up. So the damage of a single source can be 1 below its card.

##### What the game confirms for the mercenary

The mercenary of Valhara has level 90, 199 strength and the runeword Pride. The game shows one line of damage. This line is the physical damage plus the elemental damages. Pride gives 50–280 of lightning damage.

| Active auras | Damage shown by the game | Computation |
|---|---|---|
| Concentration 20 of Pride, in town | 842–1832 | 123–241 × (100 + 199 + 345) % = 792–1552, plus 50–280 |
| Concentration 20 and its Might 18 | 1100–2338 | 123–241 × (100 + 199 + 345 + 210) % = 1050–2058, plus 50–280 |
| the same, and Fanaticism 1 of Valhara | 1131–2398 | 123–241 × (854 + 25) % = 1081–2118, plus 50–280 |

These numbers confirm these rules:

- the damage of the type is added to the damage of the weapon;
- the percents of the strength and of the auras are added, then applied once;
- the result is rounded down;
- the lightning damage is in the line of the game;
- the percents of the strength and of the auras do not raise the lightning damage.

##### Reference values

The game confirms the values of the mercenary of Ilda. It shows a damage of 591–3048. This is the sum of the three kinds of the table: 511 + 5 + 75 = 591 and 2943 + 30 + 75 = 3048.

| Mercenary | Kind | Damage |
|---|---|---|
| Ilda's: desert mercenary of act 2 in Hell, level 90, ethereal Insight Colossus Voulge | physical | 511–2943: base 63–70, Insight 92–822, strength +356–2051. Without the damage of its type: 303–2712 |
| | fire | 5–30 |
| | poison | 75 over 5 seconds |
| Eikar's: level 94, no item | physical | 208–232. The game shows these values for the [mercenary of Lydia](#bare-hands-of-the-mercenary). Both have the same level and the same strength |

#### Damage of the character

The damages of the character with its active items, for each [weapon set](#weapon-sets).

- They have the same kinds, the same order and the same parts as the [damage of the mercenary](#damage-of-the-mercenary).
- The skills that are cast are not counted ([`RG-PERS-03`](functional-specification.md#rg-pers-03)).
- The damage with the items counts no aura. The [auras](#auras-that-act-on-a-character) give a second value.
- The damage with the items counts no mastery. The damage with the skills counts the [mastery of the weapon](#mastery-of-a-weapon).
- The throwing damage (`minmisdam` and `maxmisdam` of `weapons.txt`) is not counted here. It counts for the [skills that throw a weapon](#thrown-weapons).

##### Weapon in hand

A weapon is an item of category `weap` on a hand of the weapon set. A shield, a grimoire and a quiver are not weapons.

| Case | Base damage | Attribute bonus | Source |
|---|---|---|---|
| bare hands: no weapon | 1–2 | strength: 100 | the game confirms the two values for a character and for a [mercenary](#bare-hands-of-the-mercenary). No table gives them. See [below](#what-the-game-confirms-for-the-bare-hands) |
| a weapon the character cannot use (see [Active items](#active-items)) | as bare hands | as bare hands | checked in the game on Eikar: [2–10](#what-the-game-confirms-for-the-bare-hands) |
| a one-handed weapon, with or without a shield | `mindam` / `maxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. The capture of Picsou, with [two weapons](#two-weapons-in-hand), confirms the choice of the columns. A capture of Urdyl with an axe confirms it too. The damage of Urdyl is the same with and without a shield. A capture of Anjali, with [two claws](#mastery-of-a-weapon), confirms `DexBonus` |
| a two-handed weapon (`2handed`) | `2handmindam` / `2handmaxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. A capture of Urdyl with the axe Ethereal Edge confirms the choice of the columns |
| a two-handed weapon held by a Warlock with a grimoire in the other hand (see [Two-handed weapon of a Warlock](#two-handed-weapon-of-a-warlock)) | `2handmindam` / `2handmaxdam`, as without the grimoire | `StrBonus` and `DexBonus` | `weapons.txt`. Two captures of Eikrud confirm the choice of the columns. His damage is the same with and without the grimoire |
| a bow or a crossbow | `2handmindam` / `2handmaxdam` | `DexBonus` | `weapons.txt`: `StrBonus` is empty for these weapons. A capture of Valhara with a bow and a capture of Urdyl with a crossbow confirm the choice of the columns |
| a two-handed sword (`1or2handed`) held by a Barbarian, the other hand empty | `2handmindam` / `2handmaxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. The choice of the columns is seen in the game: see [below](#two-handed-sword-of-a-barbarian) |
| the same sword held by a Barbarian, a shield that he can use in the other hand | `mindam` / `maxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. The choice of the columns is seen in the game: see [below](#two-handed-sword-of-a-barbarian) |
| the same sword held by a Barbarian, a shield that he cannot use in the other hand | `mindam` / `maxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. The choice of the columns is seen in the game: see [below](#two-handed-sword-of-a-barbarian) |
| the same sword held by a Barbarian, any other item of a known base in the other hand, usable or not, such as a second weapon or a grimoire | `mindam` / `maxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. The choice of the columns is deduced from the game. The two cases of the shield are the basis |
| the same sword held by a Barbarian, an [item of an unknown base](#two-handed-sword-of-a-barbarian) in the other hand | `mindam` / `maxdam` | `StrBonus` and `DexBonus` | a choice of the application |
| the same sword held by another class | `2handmindam` / `2handmaxdam` | `StrBonus` and `DexBonus` | `weapons.txt`. A capture of Urdyl, a Druid, with The Patriarch confirms the choice of the columns |
| two weapons the character can use, one in each hand | those of each weapon | those of each weapon | one damage per weapon: see [Two weapons in hand](#two-weapons-in-hand) |

- Eikar checks the case of the unusable weapon with weapon set I. He cannot use his staff. He holds a grimoire in the other hand.
- With one usable weapon and one unusable weapon, only the usable one counts. This is checked in the game on Picsou. He holds Grief and a Blade of Ali Baba. The Blade of Ali Baba asks for 70 strength, and he has 48. The capture shows one line: an attack rating of 1742 and a damage of 541–632. The skill of his right mouse button is not known. These are the values of Grief alone. They are the same with Grief in the right hand and in the left hand.
- With one unusable weapon and nothing in the other hand, the character has the values of its bare hands. This is checked in the game on Eikard with Buriza-Do Kyanon, with weapon set II. The game and the application show an attack rating of 1251 and a damage of 281–416. The game shows two identical lines. The application shows one, as for bare hands.
- An ethereal weapon has half more base damage, rounded down, as for the mercenary. This is checked in the game on an ethereal Berserker Axe. Its base damage is 24–71, and its card shows 36–106. No table gives this bonus.

##### Two-handed sword of a Barbarian

Three captures of Picsou show the choice of the columns. He holds Shadowfang, a two-handed sword. Its card gives a one-hand damage of 4–18 and a two-hand damage of 16–34.

| Other hand | Damage of the sword | Physical damage | Damage of every kind, in the game |
|---|---|---|---|
| empty | 16–34 | 32–68 | 116–230 |
| the shield Stormguild | 4–18 | 8–36 | 93–204 |
| a plain Monarch, a shield he cannot use | 4–18 | 8–36 | 92–198 |

- The game shows the damage of the sword on its card. The three captures show the damage of every kind.
- The physical damage is computed. It counts in the damage of every kind.
- The physical damage and the damage of every kind count his skills. His strength adds 48 % to the physical damage. Blade Mastery adds 53 %.
- The elemental damages of his items give 84–162. This value is computed too. Stormguild adds 1–6 lightning damage.
- The other hand belongs to the same weapon set.
- The sword has its two-hand damage only when the other hand holds nothing. With any item there, the sword has its one-hand damage. This is true even for an item that the character cannot use.
  - The case of the unusable shield is seen in the game. The Monarch asks for 156 strength, and Picsou has 48.
  - The cases of the unusable weapon and of the grimoire are deduced from the case of the shield. A Barbarian cannot use a grimoire.
  - Such an item counts for nothing else ([Active items](#active-items)). With the Monarch, the game shows a defense of 354. This is his defense without a shield.
  - The other hand can hold an item of a later version of the game. The application does not know the base of this item. The sword keeps its one-hand damage. The bonuses of this item count for nothing ([Active items](#active-items)). This is a choice of the application. No capture of the game shows this case.
- This rule is for the character. The mercenary of act 5 has [its own rule](#physical-damage).

##### What the game confirms for the bare hands

The game shows 2–10 for Eikar, with each weapon set. He has no weapon that he can use, so he has bare hands ([Reference values](#reference-values-of-the-character)). The computation gives the same total. It is the sum of two damages:

- his physical damage, 1–4. It comes from his bare hands, from the +1 maximum damage of a ring and from his strength;
- his fire damage, 1–6. It comes from his gloves.

So these captures only confirm these rules together:

- the base 1–2;
- the strength bonus of 100;
- the rounding down;
- the fire damage in the line of the game.

They confirm none of them alone. Other values can give the same total. The mercenary of Lydia confirms the 1–2, the bonus of 100 and the rounding down for a [mercenary](#bare-hands-of-the-mercenary). A capture of Urdyl confirms the same three rules for a character. He wears no item and has 170 strength. The game shows 2–5. The computation is 1–2 × 270 / 100 = 2.7–5.4.

##### Computation

The four steps of the [physical damage](#physical-damage) of the mercenary apply, with these differences:

- The base part is the damage of the bare hands alone. It is absent with a weapon.
- The bonus of an attribute is its percent for 100 points. With a bonus of 100, one point gives 1 % of damage.
- The strength, the dexterity and the level are those of the character. The strength and the dexterity include its active items.
- In the damage with the skills, the [mastery of the weapon](#mastery-of-a-weapon) gives one more percent. It is added to the percents of step 2.

What supports the rules of this computation:

| Rule | Source |
|---|---|
| the damage is rounded down | confirmed by the game with the [auras of Valhara](#what-the-game-confirms-for-the-auras) |
| the rounding comes once, after the percents | confirmed by the same numbers |
| the bonus of the strength, on bare hands | confirmed by the game for a [mercenary](#bare-hands-of-the-mercenary) and for a [character without items](#what-the-game-confirms-for-the-bare-hands) |
| the bonus of a weapon by the dexterity | confirmed by a capture of the game on Valhara, with a bow. A capture of Anjali confirms it with [two claws](#mastery-of-a-weapon) |
| the bonus of a weapon by the strength | confirmed by the capture of Picsou, with [two weapons](#two-weapons-in-hand). The capture confirms it together with his mastery |
| the flat damage of the items is in the sum, so the attribute bonuses raise it too | confirmed by the capture of Valhara |
| the enhanced damage of the weapon raises its base damage alone. The enhanced damage of the other items raises the whole sum, except that of an item that [adds damage](#physical-damage) | confirmed by a capture of the game on Valhara, together with the bonus of the dexterity and the flat damage of the items. The exact limits of the exception are to check |
| the maximum damage per level counts as flat damage | confirmed by the capture of Valhara. Her bow has 270 at level 90 |
| the percent of the mastery is added to the other percents | confirmed by the captures of Picsou, with [two weapons](#two-weapons-in-hand) and with [one weapon](#mastery-of-a-weapon) |
| the normal damage is added after the percents | confirmed by the captures of Picsou, with [two weapons](#two-weapons-in-hand) and with [one weapon](#mastery-of-a-weapon). To check with bare hands |

The capture of Picsou shows that the percent of the mastery is added. He has 48 % for the strength and 53 % for Blade Mastery. Added, the two percents give 201 %. Multiplied, they would give 226 %.

The elemental damages follow the rules of the mercenary, with one difference. The items of a character can [raise them by a percent](#percent-of-an-element). In the damage with the skills, Fire Mastery and Lightning Mastery raise them too. See [Fire, cold and lightning damage](#fire-cold-and-lightning-damage), [Magic damage of the items](#magic-damage-of-the-items) and [Poison damage](#poison-damage). Captures of the game confirm the sum of the fire, cold, lightning and poison damages for a character. The table below names them.

**Lines of the Character screen.** The game shows one line of damage per skill of the two mouse buttons. This was seen on Clood, a Paladin with bare hands, with weapon set II:

| Place | Left skill | Right skill | Damage lines | Attack rating lines |
|---|---|---|---|---|
| in town | Attack | Attack | two identical lines "Attack Damage": 2–8 | two identical lines: 570 |
| out of town | Attack | an aura | one line "Attack Damage". The second damage line has the name of the aura. It gives the damage of the aura itself | one line: 570 |

This rule is deduced from these captures.

With two weapons, each button has two lines, one per weapon. Captures of Anjali and of Picsou show it. Anjali has Blades of Ice on one button and Claws of Thunder on the other. Some skills show [fewer values](#examples-of-a-selected-skill).

**Lines of the application.** With one weapon or bare hands, the application shows one line. With two weapons, it shows one line per weapon. This is a choice of the application ([`RG-PERS-07`](functional-specification.md#rg-pers-07)). The line gives the damage with the items. It also gives the damage with the skills when a mastery or an aura changes it. Each value is the total of every kind. Its detail gives each kind.

A damage line of the game includes the elemental damages:

| Kind | Source |
|---|---|
| fire, cold, lightning | confirmed by two captures of the game: the damage of Valhara and the damages of Picsou. The two damages of Picsou with weapon set I differ by the fire damage and by the +400 damage of Grief, one of his weapons |
| poison | confirmed by captures of Picsou with [two weapons](#two-weapons-in-hand), of Valhara with [one weapon](#poison-damage), of Picsou with [Grief alone](#mastery-of-a-weapon) and of Eikard with [bare hands](#poison-damage) |
| magic | not in the line: see [Magic damage of the items](#magic-damage-of-the-items) |

##### Colour of the damage

The colour of a damage value tells which elemental damages it counts. The rule is the same for a character and for a mercenary, but for Enchant. The first case that applies gives the colour:

1. the damage of the character counts an active Enchant: red. This case is for the character only. Its Enchant [does not reach the mercenary](#skills-with-a-duration-that-reach-the-mercenary). An Enchant that an item of the mercenary casts does not give this colour in the application. No capture shows the colour of the game in this case;
2. a poison damage counts: green;
3. a cold damage counts: blue;
4. a lightning damage counts: yellow;
5. a fire damage counts: red;
6. the damage is physical only: the usual colour of the text.

The largest element does not decide. Examples:

| Wearer | Elemental damages | Colour in the game |
|---|---|---|
| Valhara, with one more poison charm | poison 25, fire 13–46, lightning 1–30, cold 3–7 | green |
| Valhara | fire 13–46, lightning 1–30, cold 3–7 | blue |
| the mercenary of Valhara | lightning 50–280 | yellow |
| Azula | poison 50, fire 240–464, lightning 10–46896 | green |
| Azula, with Enchant active | poison 50, fire 333–600, lightning 10–46896 | red |

Source: deduced from the game. Six captures show Valhara and her mercenary. Two show Azula. A single capture shows the colour with Enchant.

**Dragon Talon and Dragon Flight.** These two [kicks](#smite-and-the-kicks) are an exception. Their damage is physical only. The game does not show it in the usual colour of the text. It has the colour of the damage of the normal attack:

- The normal attack is the one of the same weapon set. It counts the items, the auras and the active skills. An active Enchant makes it red. The kick is then red too.
- With two weapons in hand, the elements of both weapons count. Take the cases above in their order. The first one that applies to one of the weapons gives the colour.
- When the normal attack is physical only, the kick has the usual colour of the text.
- Only the colour changes. The value of the kick and its detail stay physical.

| Rule | Source |
|---|---|
| Dragon Talon has the colour of the normal attack | deduced from a capture of Anjali with her weapon set II. Dragon Talon shows 98–146 in blue. This value is physical only. Her normal attack counts cold and lightning, so it is blue |
| Dragon Flight has the colour of the normal attack | deduced from Dragon Talon, to check in the game |
| the elements of both weapons count | choice of the application. The two claws of the capture have the same elements |
| an active Enchant makes the kick red | deduced from the colour of the normal attack, to check in the game |

Dragon Tail follows the general rule. Its own damage counts elements. The game shows it in blue for Anjali. Her items give cold.

**Vengeance.** [This skill](#vengeance) is an exception too. It always adds fire, cold and lightning. With the general rule alone, it would be blue or green. The first case that applies gives its colour:

1. an Enchant of the character is active: red;
2. the normal attack of the same weapon set counts an elemental damage: the colour of the normal attack. As for the kicks above, the items, the auras, the active skills and both weapons count;
3. the normal attack is physical only: the general rule, with the damages of Vengeance itself. They count cold, so the colour is blue.

Only the colour changes. The value of Vengeance and its detail keep all its damages.

| Rule | Source |
|---|---|
| Vengeance has the colour of the normal attack when an item gives an element | seen in the game with Clood, with bare hands. A charm "Adds 1-6 lightning damage" is his only item with an element. Vengeance is yellow |
| Vengeance is blue when the normal attack is physical only | seen in the game with Clood, with the charm out of his inventory |
| the elements that an aura or an active skill gives count too | deduced from the element of the charm, to check in the game |
| an active Enchant makes Vengeance red | deduced from the colour of the normal attack, to check in the game |

##### Two weapons in hand

A character holds two weapons when it can use the weapon of each hand. This section gathers what is known about two weapons. Each table gives the source of its facts. A report of a player is not a proof. The table then says "reported".

**Summary.** A statistic of a weapon can count for the hits of this weapon only. The sheet then shows one value for the two weapons: that of the right hand.

| Statistic of a weapon | Counts for the hits of | The sheet shows | Status |
|---|---|---|---|
| damage, attack rating, enhanced damage | this weapon | one value per weapon | captures |
| life and mana stolen | this weapon | the right hand only | captures for the value shown |
| attack speed | not known for each hit | the right hand only | a capture proves that one weapon counts. Players report that it is the right hand |
| crushing blow, Open Wounds, slow | this weapon | the right hand only | deduced from the tables |
| Deadly Strike, pierce | this weapon | alone: the right hand only. With a [passive skill](#two-weapons-and-critical-strike): one line per weapon when the chances differ | deduced from the tables, and from the guide of Maxroll |
| chances to cast a spell, reanimations | this weapon | both weapons | reported for the spells, choice of the application for the reanimations |
| every other statistic: attributes, life, resistances, cast rate, light radius… | everything | the sum of the two weapons | captures for the cast rate and the light radius, deduced for the others |

**Who can hold two weapons.**

| Wearer | Weapons | Source |
|---|---|---|
| Barbarian | two weapons that he can hold in one hand | behaviour of the game ([Hands](#hands)) |
| Assassin | two claws | behaviour of the game ([Hands](#hands)) |
| mercenary of act 5, a Barbarian | two swords | [What each kind wears](#what-each-kind-wears) |

**The hands on the screen.** The character faces the player. So its right hand is on the left of the screen.

| Hand | Cell of the equipment | Slot, weapon set I | Slot, weapon set II | Source |
|---|---|---|---|---|
| right | the left one | 4 | 11 | captures of Picsou, whose two weapons changed hands. The [captures of a mercenary](#what-the-game-confirms-for-the-two-swords) agree |
| left | the right one | 5 | 12 | the same captures |

**What the Character screen of the game shows.**

| Skill | Attack rating | Damage | Source |
|---|---|---|---|
| Attack | one per weapon, the right hand first | one per weapon, the right hand first | captures of Picsou, below. The order is also checked [for a mercenary](#what-the-game-confirms-for-the-two-swords) |
| Berserk | one per weapon, the right hand first | the right hand only | captures of Picsou, below |
| Tiger Strike, Royal Strike | one value | the right hand only | captures of [Anjali](#charges-of-the-assassin) |
| Fists of Fire, Claws of Thunder, Blades of Ice, Dragon Claw | one per weapon | one per weapon | captures of [Anjali](#charges-of-the-assassin) |

The application shows the damage of each weapon that the skill can use. This is a choice of the application.

Two captures of Picsou show Berserk 26, with Shadowfang and Suicide Branch. The two weapons change hands from one capture to the other:

| Right hand | Left hand | Damage shown | Attack ratings shown |
|---|---|---|---|
| Shadowfang | Suicide Branch | 127–356 | 6417, then 5566 |
| Suicide Branch | Shadowfang | 155–316 | 5566, then 6417 |

The rules of the plain Attack come from two other captures of the Character screen. Both show Picsou:

- **Weapon set I.** He holds the runeword Grief in the right hand. He holds a Phase Blade with six Lem runes in the left hand. This section calls it "the capture of Grief".
- **Weapon set II.** He holds two wands Suicide Branch. The game shows 85–158 and an attack rating of 968, twice.

**What counts for each weapon.**

| Bonus | Counts for | Source |
|---|---|---|
| the statistics of a weapon that act on the hits, such as the attack rating, the enhanced damage or the maximum damage | this weapon alone | `itemstatcost.txt`, column `damagerelated` = 1. The capture of Grief confirms it for the fire damage and for the normal damage. A [capture of Anjali](#mastery-of-a-weapon) confirms it for the percent of the attack rating and for the enhanced damage. The others are to check |
| the percents of a weapon for the damage of an element, such as "+x% to Cold Skill Damage" | both weapons | `damagerelated` is empty for them. [Confirmed by a capture of Anjali](#percent-of-an-element) for the cold and the lightning |
| the other statistics of a weapon, such as the strength | both weapons | deduced from the same column, to check |
| the other items, the charms and the bonuses of a whole set | both weapons | confirmed by the capture of Grief for the attack rating and for the fire, cold, lightning and poison damages. The bonuses of a whole set are to check |

The statistics that act on the hits include those of the runeword of the weapon, of its sockets and of its own set bonuses.

The enhanced damage is checked on the two Mosaic of Anjali. Both are Scissors Quhab, so they have the same base damage. Their enhanced damages are 223 % and 230 %. The game shows two damages, 198–454 and 201–463.

The bonus "+400 Damage" of Grief counts for Grief alone. This is checked in the game.

The next table gives the details for the statistics that act on the hits:

| Statistic of a weapon | Counts for | Source |
|---|---|---|
| damage and attack rating | the hits of this weapon | the table above |
| life and mana stolen, Open Wounds, slow | the hits of this weapon | deduced from the column `damagerelated`. The application shows no value per weapon for them |
| Deadly Strike, pierce | the hits of this weapon | the guide [Attack Modifiers](https://maxroll.gg/d2/resources/attack-modifiers) of Maxroll. It says that a percent of the weapon of the left hand only applies when this weapon hits. Not checked in the game |
| chances to cast a spell when the wearer attacks, kills or strikes | the hits of this weapon. Each weapon would cast its own | reported by players, not proven: [first discussion](https://us.forums.blizzard.com/en/d2r/t/how-does-dual-wielding-work-in-d2r/66063), [second discussion](https://diablo2.io/forums/chance-to-cast-stacking-t1208085.html) |
| reanimations | the hits of this weapon | no source. Choice of the application |

**Skills that strike several times.** A [report of a player](https://us.forums.blizzard.com/en/d2r/t/dual-wielded-sequence-skills-only-use-primary-hands-chance-to-hit/137434) describes a bug. With a skill that strikes in sequence, both weapons would use the chance to hit of the right hand. This is not checked. The application does not follow this report. Each weapon keeps its own attack rating.

**Damage.** The [computation](#computation) of the character applies to each weapon. So do the normal damage, the [poison damage](#poison-damage) and the [mastery of the weapon](#mastery-of-a-weapon). The capture of Grief confirms these three rules.

The value with the items alone leaves the mastery out. The value with the skills counts it.

###### Values of two weapons

| Character | Weapon | Attack rating with the items | with the skills | Damage with the items | with the skills | Shown by the game |
|---|---|---|---|---|---|---|
| Picsou, weapon set I | right hand: Grief | 968 | 1742 | 524–613 | 541–632 | yes: 1742 and 541–632 |
| | left hand: Phase Blade | 968 | 1742 | 119–183 | 136–202 | yes: 1742 and 136–202 |
| Picsou, weapon set II | right hand: Suicide Branch | 968 | none | 85–158 | none | yes |
| | left hand: Suicide Branch | 968 | none | 85–158 | none | yes |

A third capture of the plain Attack shows two different weapons with weapon set I. Picsou has one more level of mastery than in the reference save:

| Weapon | Attack rating | Damage |
|---|---|---|
| right hand: Shadowfang | 1819 | 92–199 |
| left hand: Suicide Branch | 968 | 85–158 |

The damages with the skills of weapon set I:

| Kind | Grief | Phase Blade |
|---|---|---|
| physical | 31–35 × 201 / 100 = 62–70, + 400 = 462–470 | 31–35 × 201 / 100 = 62–70 |
| fire | 17–63: 5–30 from its Ral rune, 12–33 from the boots | 12–33: the boots |
| cold | 15–45 | 15–45 |
| lightning | 1–8 | 1–8 |
| poison | 46 | 46 |
| total | 541–632 | 136–202 |

Suicide Branch is a wand. The mastery of the wands is Mace Mastery. Picsou has no level in it. So no skill changes the values of weapon set II.

###### What the sheet gives once

The advanced statistics and the attack speed have one value for the two weapons. The statistics of a weapon that act on the hits (`damagerelated` = 1) then count for the right hand only. Captures prove it for the life and the mana stolen. The attack speed, the crushing blow, the open wounds, the Deadly Strike and the pierce follow the same rule. The last table of this part gives the source of each. The other statistics of the two weapons add up.

Captures of the Advanced Stats screen:

| Character | Right hand | Left hand | Shown by the game |
|---|---|---|---|
| Anjali, weapon set II | Mosaic: 20 % of attack speed, 7 % of life stolen, 50 % of chance that a finishing move consumes no charge | Mosaic: the same | attack speed 60 %, of which 40 from two other items. Life stolen 7 %. Chance to consume no charge 100 % |
| Picsou, weapon set I | Shadowfang: 9 % of life and of mana stolen | Suicide Branch: cast rate 50 % | life and mana stolen 9 %, cast rate 50 %, light radius +12 |
| Picsou, weapon set I | Suicide Branch | Shadowfang | no life nor mana stolen, cast rate 50 %, light radius +12 |

| Rule | Source |
|---|---|
| the life and the mana stolen are those of the right hand | the captures above |
| the attack speed is that of the right hand | the capture of Anjali proves that one weapon counts. Her two weapons are the same, so it does not tell which one. The column `damagerelated` points to the right hand. [Players](https://diablo2.io/forums/question-about-attack-speed-with-frenzy-t662818.html) report it too |
| the attack speed of the statistics and its detail follow the same rule | it is the same statistic |
| the other statistics with `damagerelated` at 1 follow the same rule | deduced from the column |
| the chances to cast and the reanimations of both weapons stay, although their `damagerelated` is 1 | choice of the application. Players report that each weapon casts its own spells. The reanimations have no source. The game shows none of these lines |
| a weapon alone gives all its statistics, in either hand, with or without a shield | deduced: no other weapon hits |
| a mercenary with two swords follows the same rules | deduced from the character. No capture and no source |

The [chances of critical strike and of pierce](#two-weapons-and-critical-strike) of the skills have their own rules.

**Simulated exchange.** The application can compute the values of a character with its two weapons exchanged. The same rules apply, with the other weapon in the right hand.

###### Two weapons of a mercenary

The Barbarian is the only mercenary that can hold two swords ([What each kind wears](#what-each-kind-wears)). Each sword has its own attack rating and its own damage. The sword of the right hand comes first.

These rules are deduced from those of a character. A capture confirms the [damage of each sword](#what-the-game-confirms-for-the-two-swords). The normal damage of a sword is to check in the game. The game does not show the [attack rating of a mercenary](#attack-rating-of-the-mercenary). So the attack rating of each sword cannot be checked in the game.

- The table "What counts for each weapon" applies to each sword, except the row of the percents of an element. These percents [do not count for a mercenary](#elements-of-a-mercenary).
- The advanced statistics and the attack speed follow the [rule of the right hand](#what-the-sheet-gives-once).
- The [damage](#physical-damage) of a sword follows the steps of the mercenary. The damage of the type of the mercenary counts for each sword.
- The normal damage of a sword counts for this sword alone. It is added after the percents.
- The poison damage of a sword counts for this sword alone. The poison damage of the other items counts for both swords. The [rule of the poison damage](#poison-damage) stays the same.
- The [attack rating](#attack-rating-of-the-mercenary) of a sword starts from the base of the mercenary.
- The skills of the mercenary do not count, except the [auras](#auras-that-act-on-the-mercenary). So a sword has a value with the skills only when an aura changes it.

No reference save has a mercenary with two swords. The example below is made up. It is a Barbarian hired in Hell, at level 92. It holds the two swords of Picsou. It wears nothing else. Its strength is 222.

| Sword | Attack rating | Physical damage | Fire damage |
|---|---|---|---|
| right hand: Grief | 2745 | (73–77 + 31–35) × 322 / 100 = 334–360, + 400 = 734–760 | 5–30 |
| left hand: Phase Blade | 2745 | (73–77 + 31–35) × 322 / 100 = 334–360 | none |

The attack rating of 2745 has two parts:

- its type: 1520 + 45 × 12 = 2060;
- its dexterity: 5 × (144 − 7) = 685.

###### What the game confirms for the two swords

The mercenary is a Barbarian of type 38 at level 91. The damage of its type is 72–76. Three captures show it with the same armour and the same two swords. Only its helm changes.

**First capture: a helm that changes no damage, in town.** Its strength is 220. The game shows two damage lines:

| Sword | Physical damage | Elemental damage | Damage shown by the game | Colour |
|---|---|---|---|---|
| right hand: War Sword, 8–20 | (72–76 + 8–20) × 320 / 100 = 256–307 | poison 7 | 263–314 | green |
| left hand: Dimensional Blade, 13–35 | (72–76 + 13–35) × 320 / 100 = 272–355 | lightning 1–94 | 273–449 | yellow |

This capture confirms these points:

- The damage of the type counts for each sword. The 1–2 of the bare hands does not count.
- The poison damage of a sword counts for this sword alone. So does its lightning damage.
- Each line has [its own colour](#colour-of-the-damage).
- The sword of the right hand comes first. The game draws the right hand on the left of the window.

**The two other captures.**

| Helm | Damage of the War Sword | Damage of the Dimensional Blade | What the capture confirms |
|---|---|---|---|
| Wormskull, 80 of poison on its card | 323–374, green | 352–528, green | the [poison damage](#poison-damage) of another item counts for both swords. A line with poison is green, even with lightning damage |
| Harlequin Crest, +2 to the strength | 264–316, green | 274–451, yellow | the strength of the items raises the damage of both swords. The strength is 222 |

##### Mastery of a weapon

A mastery is a passive skill (`passive` = 1 in `skills.txt`) that meets two conditions:

- it asks for a type of weapon (`passiveitype`);
- it gives an attack rating (`passive_mastery_melee_th`) or a damage (`passive_mastery_melee_dmg`) to the hits of this weapon.

Weapon Block and Throwing Mastery ask for a type of weapon too. They give neither of these two statistics. So they are not masteries of a weapon in the hand. Throwing Mastery counts for the [skills that throw a weapon](#thrown-weapons). Both have [lines of their own](#lines-of-the-passive-skills).

A mastery counts in the values with the skills only. It counts the same way with one weapon and with [two weapons](#two-weapons-in-hand).

| Rule | Source |
|---|---|
| the mastery counts when the type of the weapon is its `passiveitype`, or descends from it | `skills.txt`, `itemtypes.txt`. Confirmed by the capture of Picsou for Blade Mastery and two swords |
| its level includes the items of the weapon set. The mastery counts from level 1 | the [level of the skill](#level-of-a-skill-of-the-class). Confirmed by the capture: Blade Mastery counts at level 6, with 1 point invested |
| it adds `passive_mastery_melee_th` to the percent of the attack rating | `skills.txt`. Confirmed by the capture |
| it adds `passive_mastery_melee_dmg` to the percents of the damage | `skills.txt`. Confirmed by the capture |

The capture shows a character with two weapons. The game confirms the four rules with one weapon too, in the example below.

| Mastery | Class | `passiveitype` | Attack rating | Damage |
|---|---|---|---|---|
| Blade Mastery, Axe Mastery, Mace Mastery | Barbarian | `blde` (swords, daggers), `axe`, `blun` (maces, clubs, wands…) | `ln12`: 40, 8 | `ln34`: 28, 5 |
| Pole Arm Mastery, Spear Mastery | Barbarian | `pole`, `spea` | `ln12`: 44, 8 | `ln34`: 28, 5 |
| Claw Mastery | Assassin | `h2h` | `ln12`: 30, 10 | `ln34`: 35, 4 |
| Levitation Mastery | Warlock | `weap` (every weapon) | `ln56`: 40, 5 | `ln34`: 25, 4 |

Captures of the game confirm three masteries. Each one has an example below:

- Picsou confirms Blade Mastery.
- Anjali confirms Claw Mastery.
- Eikrop confirms Levitation Mastery.

The other masteries have the same two statistics. Axe Mastery, Mace Mastery, Pole Arm Mastery and Spear Mastery are to check.

**Levitation Mastery** is the name in the game and on the sheet. In `skills.txt`, the name of this skill is `Levitate`.

Levitation Mastery asks for one weapon. Its column `passivereqweaponcount` is 1. A Warlock cannot hold two weapons. A bow or a crossbow is a weapon too. So Levitation Mastery counts for it. This is to check.

**Example with one weapon, checked in the game.** Picsou holds Grief as his only weapon. The game shows an attack rating of 1742 and a damage of 541–632. Grief has the same values when he holds his two weapons. A shield can add its own bonuses.

**Example with a staff, checked in the game.** Eikrop holds Ondal's Wisdom, with weapon set I. His Levitation Mastery is at level 10.

| Value | What Levitation Mastery gives | Computation | Shown by the game |
|---|---|---|---|
| attack rating | 40 + 9 × 5 = 85 % | 374 × (100 + 51 + 85) / 100, where 51 % comes from his items | 882 |
| damage | 25 + 9 × 4 = 61 % | the percent is added to the others | 285–367 |

So the percent of a mastery is added to the percent of the items.

**Example with two claws, checked in the game.** Anjali holds a Mosaic claw in each hand. Her Claw Mastery is at level 7. With her items, she has 82 strength and 98 dexterity.

| Percent of the damage | Computation | Value |
|---|---|---|
| strength | `StrBonus` 75 × 82 / 100 | 61 % |
| dexterity | `DexBonus` 75 × 98 / 100 | 73 % |
| Claw Mastery 7 | 35 + 6 × 4 | 59 % |
| total | | 193 % |

| Claw | Damage of the claw | Physical damage | Total with the [elements](#percent-of-an-element) | Shown by the game |
|---|---|---|---|---|
| right hand | 61–129 | × 293 / 100 = 178–377 | 198–454 | yes |
| left hand | 62–132 | × 293 / 100 = 181–386 | 201–463 | yes |

- Without the percent of the dexterity, the right claw would have 134–283 physical damage. The total would be too low.
- The attack rating is 766 before the percents. Each claw gives 20 %. Claw Mastery gives 30 + 6 × 10 = 90 %. The result is 766 × 210 / 100 = 1608. The game shows 1608 for each claw. So the percent of a claw counts for this claw alone. With the percents of both claws, the result would be 766 × 230 / 100 = 1761.

**Effects of a mastery that the attack rating and the damage do not count:**

- the critical chance (`passive_mastery_melee_crit`), for every mastery of the table;
- the lower requirements of the weapon (`passive_mastery_item_req_percent`), for Levitation Mastery.

The critical chance is in the [chances of critical strike](#critical-strike-and-pierce). The lower requirements are in the [lines of the passive skills](#lines-of-the-passive-skills). The game lowers the requirements that the card of the weapon shows. This is seen on [Dreadfang](#required-strength-and-dexterity). The application does not lower them. So it can say that a Warlock cannot use a weapon, while he can use it in the game. This last point is to check.

**What has no mastery:**

| Case | Mastery | Source |
|---|---|---|
| bare hands | none | no mastery of `skills.txt` is for the bare hands |
| a weapon the character cannot use | none: the character has the values of its bare hands | the values are checked in the game on [Eikar](#weapon-in-hand). The absence of the mastery is to check |
| a weapon at the moment it is thrown | Throwing Mastery only, and only for a [skill that throws](#thrown-weapons) | deduced from the names of the statistics, to check |

Eikar has no level in a mastery. So his values do not show that a mastery is absent.

**Weapons that can be thrown.** The sheet gives their values in the hand. Their types descend from those of the other weapons (`itemtypes.txt`). So the masteries of these other weapons count for them. This is to check.

| Weapon | Mastery that counts |
|---|---|
| a throwing knife | Blade Mastery |
| a throwing axe | Axe Mastery |
| a javelin | Spear Mastery |

**Throwing Mastery** (`passiveitype` `thro`) does not count for a weapon in the hand. It gives statistics of its own.

Two of them count for a [skill that throws a weapon](#thrown-weapons): the attack rating (`passive_mastery_throw_th`) and the damage (`passive_mastery_throw_dmg`). The others have lines of their own:

- the critical chance of a thrown weapon (`passive_mastery_throw_crit`) and the chance to pierce (`skill_pierce`) are in [critical strike and pierce](#critical-strike-and-pierce);
- two statistics about the number of weapons left (`passive_mastery_noconsume`, `passive_mastery_replenish_oncrit`) are in the [lines of the passive skills](#lines-of-the-passive-skills).

##### Reference values of the character

| Character | Kind | Damage | Checked |
|---|---|---|---|
| Eikar: strength 54, no usable weapon in either weapon set | physical | 1–4: base 1–2, +1 maximum damage of a ring, × 154 % | together with the fire damage of the next row |
| | fire | 1–6: the gloves Magefist | the game shows 2–10 with each weapon set. It is the sum of the two lines |
| Valhara: weapon set I, the bow Eternity, dexterity 436 | physical | 902–6219: sum 108–744, × 836 % (dexterity 436, enhanced damage of Fortitude 300) | together with the next three rows |
| | fire | 13–46 | the same |
| | cold | 3–7 | the same |
| | lightning | 1–30 | the game shows 919–6302 (capture). It is the sum of the four lines |

#### Limits

Not done, limits of the application:

- no floor at 0 for the attributes, life, mana and stamina;
- the damage reduced in percent is not capped at 50;
- the skills that are cast are not counted ([`RG-PERS-03`](functional-specification.md#rg-pers-03));
- the passive skills, the [masteries of a weapon](#mastery-of-a-weapon) and the [auras](#auras-that-act-on-a-character) only count in the [values with the skills](#passive-skills-in-the-statistics).

### Experience of a character

Source: the table `experience.txt`, converted with every column from [blizzhackers/d2data](https://github.com/blizzhackers/d2data) `json/experience.json`, commit `85b25c06` (`LICENSE-d2data.txt`).

**Reading the table.** The row `Level` N gives the experience that reaches level N + 1. So the experience that reaches level L is the value of the row L − 1:

| Level reached | Experience |
|---|---|
| 1 | 0 |
| 2 | 500 |
| 99 | 3,520,485,254 |

- The row `MaxLvl` gives the highest level, 99, which has no next level.
- Every class has the same values (checked by a test on the embedded table): the column `Amazon` is read.

**Level of the character.**

- The level is the one saved in the `.d2s`. It is not recomputed from the experience.
- A level outside 1 to 99, which the game does not write, gives no experience bounds.

### Mercenaries

Source: the table `hireling.txt`, one row per type of mercenary and per level step.

#### Type and kind

- The type of the mercenary saved in the `.d2s` is the column `Id`.
- Only the rows whose `Version` is 100 (expansion) count.
- The column `Class` gives its kind.
- The column `equivalentcharclass` gives the class whose items it may use.

| `Class` | Kind | Act | Class whose items it may use |
|---|---|---|---|
| 271 | Rogue | 1 | `ama` (Amazon) |
| 338 | Desert mercenary | 2 | — |
| 359 | Iron Wolf | 3 | — |
| 560, 561 | Barbarian | 5 | `bar` (Barbarian) |

#### Level

The level of a mercenary comes from its experience.

- The experience needed for level L is `Exp/Lvl × L² × (L + 1)`.
- `Exp/Lvl` is read on the last row of its type whose `Level` is at most its current level, and on the first row otherwise.
- The level goes up one level at a time from level 1, at most 98.

Source: the rule of the game as reconstructed by D2MOO, checked in the game on two mercenaries of level 94.

The level is served with the statistics of the mercenary, for the requirements of its items.

#### What each kind wears

([`RG-DEP-07`](functional-specification.md#rg-dep-07))

This is not in the game data. Source: **outside sources** (Maxroll, Amazon Basin, DiabloBytes).

| Kind | Right hand | Left hand |
|---|---|---|
| Rogue | a bow | nothing |
| Desert mercenary | a spear, a polearm or a javelin | nothing |
| Iron Wolf | a one-handed sword | a shield |
| Barbarian | a sword, one- or two-handed | a second one-handed sword, when the first is one-handed |

- Every kind wears any helm and any body armour.
- No kind wears a neck item, rings, a belt, boots or gloves, nor has a second weapon set.

#### Base values at level L

All the base values are computed on the same row of `hireling.txt`: the row of the level L of the mercenary, chosen as for the experience. Below its first row, the values of that row are taken.

In the formulas, `Level` is the level of that row.

| Value | Formula | Unit of the `…/Lvl` column | Rounding |
|---|---|---|---|
| strength ([`RG-DEP-08`](functional-specification.md#rg-dep-08)) | `Str` + `Str/Lvl` × (L − `Level`) / 8 | eighths | down: a **hypothesis of the application** |
| dexterity ([`RG-DEP-08`](functional-specification.md#rg-dep-08)) | `Dex` + `Dex/Lvl` × (L − `Level`) / 8 | eighths | down. A capture of the game confirms it. See below |
| life ([`EF-PERS-09`](functional-specification.md#ef-pers-09)) | `HP` + `HP/Lvl` × (L − `Level`) | whole points | none |
| minimum and maximum damage | `Dmg-Min` and `Dmg-Max`, each + `Dmg/Lvl` × (L − `Level`) / 8 | eighths | down |
| attack rating | `AR` + `AR/Lvl` × (L − `Level`) | whole points | none. The formula is deduced from the game. The game does not show this value. So the formula cannot be checked in the game |
| each resistance | `ResistFire` + `ResistFire/Lvl` × (L − `Level`) / 4, the same for `ResistCold`, `ResistLightning`, `ResistPoison` | quarters | down: a **hypothesis** |

What supports each formula:

- **Strength, dexterity, in the game**: a capture confirms them for one type at one level. The mercenary of Ilda has the type 12 and the level 90. The game shows 230 strength and 166 dexterity, with its items.
  - Strength: 173 + 14 × 15 / 8 = 199.25, so 199. Andariel's Visage adds 26 and Insight adds 5.
  - Dexterity: 139 + 12 × 15 / 8 = 161.5, so 161. Insight adds 5. Rounded up, the total would be 167. So the dexterity is rounded down.
  - The capture does not tell how the strength is rounded. Rounded to the nearest, 199.25 also gives 199.
  - The other types and the other levels are to check.
- **Strength, dexterity, in the tables**: the formula is not checked in D2MOO. The rows of the table are consistent with the formula for the dexterity. For the strength, some rows are one point above the formula. Example: for the Rogue at level 36, the formula gives 76. Its row gives 77.
- **Strength, dexterity**: the mercenaries of Eikar and Lydia (types 34 and 11, level 94) have 206 strength and 167 dexterity.
- **Damage**: the rows of the table follow from each other so. The desert mercenary has 24–31 at level 43, that is 7–14 + 4 × 34 / 8, and 67–74 at level 94 in Hell.
- **Attack rating**: the formula is deduced from the game. The game does not show the attack rating of a mercenary. So the formula cannot be checked in the game. The rows of the table follow from each other so. The Rogue has 406 at level 36, that is 10 + 12 × 33.
- **Resistances**: the rows of the table follow from each other so. The desert mercenary has 86 at level 43, that is 18 + 8 × 34 / 4.

- The strength and the dexterity of a mercenary are not read in the save.
- Without a known experience, a mercenary gets no strength nor dexterity warning.
- The base damage is the base line of its physical damage (see [Damage of the mercenary](#damage-of-the-mercenary)).

### Mercenary identity

([`EF-PERS-10`](functional-specification.md#ef-pers-10))

What the application shows of who the mercenary is.

| Information | Where it comes from |
|---|---|
| dead | bit 16 of the 32-bit flags of the mercenary in the `.d2s` (`0x0001_0000`), as read by the library d2s-rs |
| name | a name number of the save, turned into a text of the game (see below) |
| kind | the column `Hireling` of its row, in the interface language (see below) |
| act | the column `Act` of its row |
| difficulty | the column `Difficulty` of its row: the difficulty in which it was hired |
| variant | the skill of the column `Skill2` of its row (see below) |

#### Name

The save holds a name number, relative to the mercenary's row of `hireling.txt`.

1. The key of the first name is the column `NameFirst` of the row.
2. The key is raised by the name number, counted from 0, keeping its prefix and its digit width: `merca201` + 1 → `merca202`.
3. The key is bounded by the column `NameLast`. Outside the list, the name is `?`.
4. The text is read in the game's `mercenaries.json` (from D2ItemToolkit), in the interface language.

Why the number is counted from 0:

- it follows d2s-rs, where the number 0 is valid;
- it is the only reading that reaches the last name of a list;
- the reference saves (act 2, numbers 1, 9, 14, 16, 17, 18 and 19) cannot tell it apart from counting from 1;
- checked in the game on 2026-12-14: Ilda's mercenary, shown as Zanarhi, has that name in the game.

#### Kind

| Kind | Text |
|---|---|
| Desert Mercenary | the game string `DesertMerc` of `ui.json` |
| Barbarian | the game string `Barbarian` of `ui.json` |
| Rogue Scout | a text of the application: "Rogue Scout" / "Éclaireuse rogue" (the French game's text) |
| Iron Wolf | a text of the application: "Iron Wolf" / "Loup de fer" |

The game has strings for the Rogue Scout and the Iron Wolf in `monsters.json` only: the keys `RogueScout` and `Iron Wolf`. The application embeds this file, but does not read it for the kind of a mercenary. The two texts of the application are the same as those of the game.

#### Variant

The variant of a mercenary is the skill of the column `Skill2`, named from `skills.json` in the interface language.

| Kind | Variants |
|---|---|
| Rogue | Fire Arrow / Cold Arrow |
| Desert mercenary | Prayer / Defiance / Blessed Aim / Thorns / Holy Freeze / Might |
| Iron Wolf | Fire Ball / Chilling Armor / Lightning |
| Barbarian | Stun / Iron Skin |

The column `Skill1` is the same for every variant of the Rogue (Inner Sight) and of the desert mercenary (Jab), so it does not tell them apart.

#### Experience of a level

`Exp/Lvl` × L² × (L + 1), with `Exp/Lvl` read on the row of level L − 1 (the rule of the level).

- 0 up to level 1.
- None above 98.

#### Level of the variant skill

The level is 0 when the mercenary has no `Skill2` skill known to `skills.txt`. Otherwise:

**Base.** `Level2 + floor((L − Level) × LvlPerLvl2 / 32)`.

- The row is the one of its type (`Id`) whose level step holds its level L: the last row whose `Level` is at most L, otherwise the first. It is the same row as for its experience and its attributes.
- The difference L − `Level` is never below 0.
- Source: columns `Level2`, `LvlPerLvl2`, `Level` of `hireling.txt`; deduced from the game.

| Example | Computation | Level |
|---|---|---|
| Holy Freeze in Hell (type 34), at every level from 75 | `LvlPerLvl2` is 0 | 16 |
| Might in Nightmare (type 11), at level 94 | 15 + floor(19 × 8 / 32) | 19 |

**With its items.** The base, plus the bonuses of:

- the items it wears: their own statistics, their runeword, their socketed items, the runes and gems in their sockets;
- the set bonuses they make active: own and whole set, as for its statistics ([`EF-PERS-09`](functional-specification.md#ef-pers-09)).

| Bonus of an item | Counts? |
|---|---|
| `item_allskills`: +N to all skills | yes. [Checked in the game](#passive-skill-of-the-mercenary) on Iron Skin |
| `item_nonclassskill` whose parameter is the identifier of that skill (column `*Id` of `skills.txt`): "+N to <skill>" | yes |
| `item_addclassskills`: the skills of a class | no |
| `item_addskill_tab`: a skill tree | no |
| `item_singleskill`: a single class skill | no |

The last three do not count because a mercenary has no class (deduced from the game). The items of the character never count.

**Detail.** The lines add up to the level with its items:

1. the base line;
2. one line per item, own set bonus or whole set that adds levels, in the order of the statistics: the worn items by slot, each followed by its own set bonuses, then the whole sets.

A line at 0 is left out.

### Defense of the mercenary

(Backlog task TASK-10)

The defense as the mercenary panel of the game shows it, to be checked against it.

#### Base

`Defense + (L − Level) × Def/Lvl`, plus `floor(dexterity / 4)` of its base dexterity (its dexterity without items).

- The row is the one of its type (`Id`) whose level step holds its level L, the same row as its attributes.
- Source: columns `Defense`, `Def/Lvl`, `Level` of `hireling.txt`. The rows follow from each other so: the desert mercenary has 45 at level 9, + 11 per level, 419 at level 43.

Example: type 12 (act 2, Hell) at level 90: 1027 + 15 × 28 = 1447, + 40 for its dexterity: 1487.

#### With its items

The defense of its type, plus what each source of its items gives. The sources are those of its statistics:

- each item worn, with its runeword, its socketed items and the runes and gems in its sockets;
- its own set bonuses;
- each whole set.

| What | What it gives | Source |
|---|---|---|
| an **armour**: an item with a defense of its own, saved in the item | its defense raised by its enhanced defense: `floor(defense × (100 + item_armor_percent) / 100)`, as its card in the game shows it | `itemstatcost.txt`, `item_armor_percent`, `op` 13: a percent of the defense of the item itself |
| the own set bonuses of an armour | what their enhanced defense adds to it: the `floor` with all of them, minus the value of the item without them | |
| every source | its defense (`armorclass`) | |
| every source | its defense per level: `floor(value × L / 8)`, L the level of the mercenary | `item_armor_perlevel`, `op` 4, `op param` 3 |
| the dexterity with its items | `floor(dexterity / 4)`, as for a character. The dexterity is the one of its statistics with items, item and per-level dexterity included | checked in the game |

The ethereal bonus is already in the saved defense of an armour: Ilda's mercenary's ethereal Loricated Mail has 721, above the 496 of the base.

Checked in the game on 2026-12-14: Ilda's mercenary Zanarhi (level 90, dexterity 166 with its items) shows 2,568 = 2,527 + floor(166 / 4).

#### What gives nothing

| Not counted | Why |
|---|---|
| the enhanced defense of an item without a defense of its own (a weapon, a ring, an amulet) | `op` 13 enhances the item that carries it, not the wearer (`itemstatcost.txt`). The whole sets of `sets.txt` give no enhanced defense |
| `item_armorpercent_perlevel` (`op` 5) | it is only on a prefix that cannot appear (`magicprefix.txt`, "Paradox") |
| the defense against melee or missiles (`armorclass_vs_hth`, `armorclass_vs_missile`) | [`RG-PERS-03`](functional-specification.md#rg-pers-03) |
| the auras (Defiance…) and the passive skill | they count in the value with the skills only ([`RG-PERS-03`](functional-specification.md#rg-pers-03)). See [Passive skill of the mercenary](#passive-skill-of-the-mercenary) and [Auras that act on the mercenary](#auras-that-act-on-the-mercenary) |
| the skills that are cast | [`RG-PERS-03`](functional-specification.md#rg-pers-03) |

#### Detail

The lines add up to the defense with its items:

1. the base line, equal to the base, its base dexterity included;
2. one line per item, own set bonus or whole set that adds defense, in the order of the statistics;
3. a dexterity line: what the dexterity of its items adds, `floor(dexterity with items / 4) − floor(base dexterity / 4)`.

A line at 0 is left out, the dexterity line included.

Example, Ilda's mercenary (level 90), as in the game:

| Line | Defense |
|---|---|
| base | 1487 |
| Andariel's Visage (Demonhead of 155, + 132 %) | + 359 |
| Loricated Mail of Treachery | + 721 |
| dexterity (41 − 40) | + 1 |
| **total** | **2568** |

### Defense of the character

(Backlog task TASK-194)

This rule gives the defense of a character with one weapon set, without its skills. The game shows it on its Character screen. What its passive skills add is in [Passive skills in the statistics](#passive-skills-in-the-statistics).

The same items count as for the statistics of the character ([Active items](#active-items)). An item whose requirements are not met gives nothing.

#### Base of the character

The base is `floor(dexterity / 4)`. The dexterity is the one of the character without its items. The classes have no other defense of their own. The game confirms it for every class. The Barbarian confirms it [with Iron Skin](#examples-of-values-with-the-skills). Qarom confirms it for the Paladin. With weapon set I, his defense is 471. His base gives 30 of it.

#### What its items add

Each source adds its part to the base. A source is an item with what its sockets hold, the own set bonuses of an item, or a whole set.

| What | What it gives | Source |
|---|---|---|
| an **armour**: an item with a defense of its own, saved in the item | `floor(defense × (100 + item_armor_percent) / 100)`. The statistic `item_armor_percent` is the enhanced defense of this item alone | `itemstatcost.txt`, `item_armor_percent`, column `op` (13). It is a percent of the defense of the item itself |
| a shield or a grimoire in hand | the same as an armour, with the weapon set that holds it | checked in the game with the grimoire of Eikar, in the example below. It is also checked with a shield. With 54 dexterity, Civerb's Ward raises the defense of Urdyl from 13 to 40 |
| the own set bonuses of an armour | what their enhanced defense adds to this armour | the same as an armour. This enhanced defense is deduced from the game, to check. The game confirms the flat defense of an own set bonus, on Ilda with the whole set of Tal Rasha |
| every source | its flat defense, the statistic `armorclass` | `itemstatcost.txt`, `armorclass` |
| every source | its defense per level, the statistic `item_armor_perlevel`. It gives `floor(value × L / 8)`. L is the level of the character | `itemstatcost.txt`, `item_armor_perlevel`, columns `op` (4) and `op param` (3). The game confirms the use of the level. See the example under this table |
| the dexterity of its items | `floor(dexterity with items / 4) − floor(dexterity without items / 4)` | deduced from the game. The defense of Eikar confirms it |

Example of a defense per level: Urdyl has level 90 and wears Darksight Helm. The helm gives 16 × 90 / 8 = 180. Its card shows a defense of 261. These 261 already hold the 180. So the 180 count once.

The enhanced defense of an item without a defense of its own gives nothing, as for the mercenary. What gives nothing to the mercenary gives nothing to the character either. See [What gives nothing](#what-gives-nothing).

#### Lines of the detail

The lines add up to the defense with the items:

1. the base line;
2. one line per item, own set bonus or whole set that adds defense, in the order of the statistics;
3. the dexterity line: what the dexterity of the items adds.

A line at 0 is left out.

Example: the reference character Eikar, a level 95 warlock. Its dexterity is 20 without its items and 27 with them.

| Line | Weapon set I | Weapon set II |
|---|---|---|
| base, `floor(20 / 4)` | 5 | 5 |
| helm of 102 | + 102 | + 102 |
| grimoire of 49, + 154 % | + 124 | |
| belt of 63, + 100 % | + 126 | + 126 |
| gloves of 12, + 25 %, then + 10 | + 25 | + 25 |
| dexterity (6 − 5) | + 1 | + 1 |
| **total** | **383** | **259** |

- The game shows 383 with weapon set I and 259 with weapon set II.
- The boots of Eikar and the staff of its weapon set I give nothing. Eikar does not meet their requirements. The total of 383 confirms it.

### Attack rating of the character

(Backlog task TASK-194)

The attack rating decides the chance to hit of an attack. This rule gives the attack rating of a character with one weapon set, without its skills. The game shows it on its Character screen. A character with a weapon in each hand has one attack rating per weapon. See [Two weapons in hand](#two-weapons-in-hand). What its passive skills add is in [Passive skills in the statistics](#passive-skills-in-the-statistics).

The same items count as for the statistics of the character ([Active items](#active-items)). An item whose requirements are not met gives nothing.

#### Computation of the attack rating

1. **Base**: 5 × (dexterity without items − 7) + the bonus of the class.
2. **Flat bonus**: add the attack rating of the items.
3. **Dexterity**: add 5 × the dexterity of the items.
4. **Percent**: multiply the whole by (100 + the percent of the items) / 100. Round down once.

| Term | Where it comes from |
|---|---|
| 5 points per point of dexterity | confirmed by two captures of the game on Urdyl. See the examples under this table |
| 7 points of dexterity taken away | confirmed by the same captures, with the bonus of the class read in `charstats.txt` |
| the bonus of the class | `charstats.txt`, column `ToHitFactor`. The game confirms its use for every class |
| the attack rating of the items | `itemstatcost.txt`, the statistic `tohit` |
| the attack rating per level of the items | `itemstatcost.txt`, the statistic `item_tohit_perlevel`. Its column `op stat1` names `tohit`. See [Per character level stats](#per-character-level-stats). A capture of the game confirms that it counts in this line. See the examples under this table |
| the percent of the items | `itemstatcost.txt`, the statistic `item_tohit_percent` |
| the percent applies to the whole, the base included | confirmed by captures of the game, with the [percent of Penetrate](#examples-of-values-with-the-skills) and with the percent of an item. See the examples under this table |

Examples on Urdyl, a Druid of level 90. The bonus of his class is 5.

- **Points per point of dexterity**: he wears no item that gives attack rating. He has 250 with 56 dexterity and 240 with 54 dexterity. Two points of dexterity give 10. So one point gives 5.
- **Points taken away**: with 54 dexterity, 5 × 54 + 5 = 275. The game shows 240. The difference is 35, that is 5 × 7.

In the next two examples, he has 54 dexterity. His attack rating is 240 without the item of the example:

- **Per level**: the crossbow Pus Spitter gives 5 per level. With it, he has 690.
- **Percent**: Atma's Scarab gives 20 %. With it, he has 288.

The total of Eikar, a Warlock, confirms three terms together. The game shows 209 for him. This total is 5 × (27 − 7) + 5 + 104:

- 27 is his dexterity with his items;
- the last 5 is the bonus of his class;
- 104 is the attack rating of his two rings.

This total confirms the 5 points, the 7 points and the bonus of the class together. It confirms none of them alone. The captures of Urdyl separate the 5 points from the two other terms.

Other rules:

- The bonus of the class is negative for some classes. The table below gives the bonus of each class and what confirms it.
- The percent per level `item_tohitpercent_perlevel` counts in `item_tohit_percent`. Its column `op stat1` of `itemstatcost.txt` names this target. That the game counts it in this line is deduced from the game, to check.
- The percents of the items are added. This is checked in the game on Urdyl. With 54 dexterity, he has 240 without the two items of this example. Atma's Scarab gives 20 %. Grim Master gives 5 % and 33 points. The game shows 341, that is (240 + 33) × 125 / 100. If the two percents were multiplied, the result would be 343.

| Class | Bonus | What confirms it |
|---|---|---|
| Amazon | 5 | the total of Valhara, [with Penetrate](#examples-of-values-with-the-skills) |
| Barbarian | 20 | the total of Picsou, [with Blade Mastery](#values-of-two-weapons) |
| Druid | 5 | the total of Urdyl without items: 250 with 56 dexterity |
| Necromancer | −10 | a total of the game |
| Sorceress | −15 | a total of the game |
| Assassin | 15 | a total of the game, with Claw Mastery |
| Warlock | 5 | the total of Eikar, above |
| Paladin | 20 | the total of Clood, under this table |

The total of Clood, a Paladin, is 5 × (93 − 7) + 20 + 120 = 570:

- 93 is his dexterity without his items;
- 20 is the bonus of his class;
- 120 comes from his items. His two rings give 33 and 82. One point of dexterity from his items gives the last 5.

#### What gives no attack rating

| Not counted | Why |
|---|---|
| the bonuses against demons or undead: `item_demon_tohit`, `item_undead_tohit` and their values per level | they only count against these monsters. The line of the game leaves them out. The game confirms it on Urdyl. His Gravepalm gives 195 against the undead, and his attack rating does not change. His Heart of the Oak gives 100 against the demons, and the game shows 220 without them. For the values per level, this is deduced from the game, to check |
| the skills that are cast | [`RG-PERS-03`](functional-specification.md#rg-pers-03) |
| the auras | they count in the value with the skills only. See [Auras that act on a character](#auras-that-act-on-a-character) |
| the masteries of a weapon | they count in the value with the skills only. See [Mastery of a weapon](#mastery-of-a-weapon) |
| the passive skill Penetrate | it counts in the value with the skills only. See [Passive skills in the statistics](#passive-skills-in-the-statistics) |

#### Lines of the attack rating

The lines add up to the attack rating with the items:

1. the base line;
2. one line per item, own set bonus or whole set that adds attack rating, in the order of the statistics;
3. the dexterity line: what the dexterity of the items adds;
4. the percent line: what the percent of the items adds.

The lines share the points of the attack rating ([Whole points of the parts](#whole-points-of-the-parts)). A line at 0 is left out.

Example: the reference character Eikar, a warlock. The bonus of its class is 5. Its dexterity is 20 without its items and 27 with them.

| Line | Weapon set I | Weapon set II |
|---|---|---|
| base, 5 × (20 − 7) + 5 | 70 | 70 |
| first ring | + 28 | + 28 |
| second ring | + 76 | + 76 |
| dexterity, 5 × 7 | + 35 | + 35 |
| **total** | **209** | **209** |

- The game shows 209 with each weapon set.
- Eikar has no percent. So this example does not check the percent.

### Attack rating of the mercenary

(Backlog task TASK-194)

This rule gives the attack rating of a mercenary, without its skills. The whole computation is **deduced from the game**. The game does not show the attack rating of a mercenary. So this rule cannot be checked in the game.

The computation is the one of the [character](#computation-of-the-attack-rating), with another base:

1. **Base**: the attack rating of its type at its level + 5 × (dexterity without items − 7).
2. **Flat bonus, dexterity and percent**: the same steps as for the character, with the items of the mercenary.

A Barbarian can hold two swords. Each sword then has its own attack rating, as for its [damage](#two-weapons-of-a-mercenary). The mercenary also keeps a single attack rating. It counts all its items, both swords included. The rule is the same for a character.

| Term | Where it comes from |
|---|---|
| the attack rating of its type at its level | `hireling.txt`, columns `AR`, `AR/Lvl` and `Level`. See [Base values at level L](#base-values-at-level-l) |
| 5 × (dexterity − 7) | deduced from the game. It cannot be checked in the game. It is the term of the character. No table says that a mercenary has it |
| no bonus of a class | deduced from the game. It cannot be checked in the game. A mercenary is not a character of its equivalent class |
| the bonuses of the items | the same statistics as for the character |

What gives no attack rating is the same as for the character. The lines are the same too.

Example: Ilda's mercenary, a desert mercenary hired in Hell, at level 90. Its dexterity is 161 without its items and 166 with them. These attack ratings are deduced. The game does not show them.

| Line | Attack rating |
|---|---|
| base: 1196 + 36 × 15 = 1736 for its type, and 5 × (161 − 7) = 770 for its dexterity | 2506 |
| dexterity, 5 × 5 | + 25 |
| percent: the 182 % of its runeword Insight | + 4606 |
| **total** | **7137** |

### Horadric Cube

(base code `box`; source: D2R behaviour)

- The game opens a cube only from the inventory or the personal stash. So a character has a cube grid only when a `box` lies there ([`RG-DEP-04`](functional-specification.md#rg-dep-04)).
- The cube stays with its character. This is a choice of the application, not a rule of the game ([`RG-DEP-01`](functional-specification.md#rg-dep-01)).
- The cube is not a miscellaneous item ([`RG-OBJ-01`](functional-specification.md#rg-obj-01)): the full export includes it, in "Runes, gems and materials" ([`RG-EXP-01`](functional-specification.md#rg-exp-01)).

### One unique per inventory

([`RG-DEP-02`](functional-specification.md#rg-dep-02); source: `uniqueitems.txt`, column `carry1`)

The column `carry1` is a group number, not a flag. The inventory holds at most one unique of each non-empty group.

The group is read by the row of the unique (its column `*ID`), never by its name.

| Unique | `*ID` | Group |
|---|---|---|
| Gheed's Fortune | 359 | 1001 |
| Annihilus | 381 | 1002 |
| Hellfire Torch | 400 | 1003 |
| Renewed Cold Rupture | 427 | 1004 |
| Renewed Flame Rift | 433 | 1004 |
| Renewed Crack of the Heavens | 434 | 1004 |
| Renewed Rotting Fissure | 435 | 1004 |
| Renewed Bone Break | 436 | 1004 |
| Renewed Black Cleft | 437 | 1004 |

- The six renewed sunder charms are the `Crafted …` rows of the table.
- The latent sunder charms (`PreCrafted …` rows, 426, 428 to 432) and the original ones (401 to 406) have no group.
- The personal stash, the cube and the shared stashes are not limited.

### Shared stashes

(source: save format)

**Tabs.** A shared stash file (`.d2i`) is a sequence of tabs. Each tab has its own version and a 64-byte header:

| In the header | Where |
|---|---|
| the size of the tab, header included, on 16 bits | offset 16 |
| the type of the tab: normal, materials of *Reign of the Warlock*, chronicle | offset 20 |

- Normal tabs are numbered from 1 among themselves, as in the game.
- A chronicle tab has no item list.

**Materials tab.**

- It holds stacks: a quantity per item (runes, gems, other materials).
- It is shown as three tabs by category, empty stacks ignored ([`EF-COF-03`](functional-specification.md#ef-cof-03)).
- Its stacks cannot be moved ([`RG-DEP-03`](functional-specification.md#rg-dep-03)).

**Stack size, by version of the save.**

| Version | A stack size is saved |
|---|---|
| up to 99 | never |
| 100 and 101 | for a fixed list of codes: rejuvenation potions, gems, skulls, runes, the three keys, the organs, the token and the essences |
| from 102 | when a bit of the item announces it: the advanced stack size of the materials tab |

### Hidden items

(see [Miscellaneous items](#miscellaneous-items), [`RG-OBJ-01`](functional-specification.md#rg-obj-01))

- The hidden items of the grids and the equipment of a character, and of the normal tabs of a shared stash, are moved from the layouts ([`RG-DEP-18`](functional-specification.md#rg-dep-18)).
- Their identifier follows the same scheme as every item (see [Item id](#item-id)): a compact one is named by its save and its order number in the file, hidden items counted.

While the setting "Show miscellaneous items in the item lists" is off:

| Action | Result |
|---|---|
| move to the inventory, the personal stash, the cube or the equipment of a character, its own or another | allowed |
| move to a shared stash, its own included | refused |
| wear a potion | refused: a potion has no body location |
| move to the belt | never a destination |
| put in the buffer | refused |

- A reference added to the buffer while the items were listed stays in the buffer.
- With the setting on, nothing is refused for being a miscellaneous item.

### Socketed items

(source: save format)

- They follow their parent in the list and belong to its bytes.
- They are described with it ([`EF-OBJ-01`](functional-specification.md#ef-obj-01)), their bonuses added to its properties (see [Properties of an item with its socketed items](#properties-of-an-item-with-its-socketed-items)).
- They move with it, and are never named nor looked for alone ([`RG-DEP-03`](functional-specification.md#rg-dep-03), [`RG-DEP-15`](functional-specification.md#rg-dep-15)).
- The number of sockets is the statistic 194 of `itemstatcost.txt`.

### Copies of a runeword

(source: `runes.txt`, columns `itype1` to `itype6`; `itemtypes.txt`, columns `Equiv1` and `Equiv2`; the grouping is a choice of the application)

A runeword is made in a base. The item type of that base descends from one of the item types allowed by the row of the runeword in `runes.txt`, columns `itype1` to `itype6`. The application gathers the copies of a runeword by two things ([`RG-OBJ-06`](functional-specification.md#rg-obj-06)):

1. the name of the runeword;
2. the category of the base it is made in (see [Item types](#item-types)): weapon, body armour, helm or shield.

| Two copies of | Bases | Copies of each other |
|---|---|---|
| Insight | a polearm and a staff | yes: both are weapons |
| Phoenix | a weapon and a shield | no |

- The category is that of the item type of the base, never deduced from a name.
- The game makes no such difference: it is a choice of the application, so that the copies listed together are interchangeable.
- The grouping serves the box of the copies under the card of a runeword ([`EF-OBJ-06`](functional-specification.md#ef-obj-06)) and the rows of the search results ([`EF-RECH-05`](functional-specification.md#ef-rech-05)).

Five runewords of the game allow bases of two categories. Every other runeword allows one:

| Runeword | Item types allowed (`itype1` to `itype6`) | Categories |
|---|---|---|
| Dragon | `tors`, `shld` | body armour, shield |
| Dream | `helm`, `shld` | helm, shield |
| Fortitude | `weap`, `tors` | weapon, body armour |
| Phoenix | `weap`, `shld` | weapon, shield |
| Spirit | `swor` (swords), `shld` | weapon, shield |

Exile allows the item type `pala` (paladin items). This type descends from no category. Its bases are paladin auric shields (`ashd`), so its copies are shields.

### Identifier and ethereal

(source: save format)

**Identifier.**

- A complete item carries a 32-bit unique identifier, after its number of socketed items.
- A compact item and an item bought from the player have none.
- The buffer uses it to find an item again ([`RG-DEP-15`](functional-specification.md#rg-dep-15)).

**Ethereal.**

- The ethereal flag does not change the required level ([`RG-OBJ-02`](functional-specification.md#rg-obj-02)).
- It lowers the required strength and dexterity by 10, in the description ([`RG-OBJ-03`](functional-specification.md#rg-obj-03)) as in the move warnings, which use the same values ([`RG-DEP-08`](functional-specification.md#rg-dep-08)).

### Read error in an item list

(source: save format)

An item that cannot be read (unknown base or statistic, end of the file…) makes its whole list unreadable. This includes the items of that list read before it. The reason: the next item cannot be found without it.

| File | What is kept | What is lost |
|---|---|---|
| a character file (`.d2s`), whose lists are read in order: character, corpses, mercenary, iron golem | the lists before the error. The error is kept with the save, as a partial read ([`EF-SCAN-03`](functional-specification.md#ef-scan-03)) | the failing list and those after it |
| a shared stash (`.d2i`), whose tabs are each read on their own | the other tabs | the items of the tab whose list fails. The tab keeps its error |

An unknown quality is not an error by itself: the item has no data specific to the quality.

### Versions

(source: save format)

- Character files (`.d2s`) of versions 97 to 105 are read.
- Each tab of a shared stash (`.d2i`) has its own version.
- An item moves only between saves, or tabs, of the same version ([`EF-SCAN-02`](functional-specification.md#ef-scan-02), [`RG-DEP-09`](functional-specification.md#rg-dep-09); a choice of the application).

## Quests and waypoints

Rules of the quests of a character, taken from the save format (feature "Quests and waypoints", Backlog task TASK-13).

Source of the bits: the d2s library ([dschu012/d2s](https://github.com/dschu012/d2s), `src/d2/types.ts` and `src/d2/versions/default_header.ts`, `_readQuest`).

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#quests-and-waypoints).

### Quest word

(source: save format)

Each quest of each difficulty is a little-endian 16-bit word of the quests section of the save.

**Numbers.** The 27 quests are numbered 0 to 26, in save order:

| Act | Numbers | Quests named in the rules below |
|---|---|---|
| I | 0 to 5 | 2 Tools of the Trade |
| II | 6 to 11 | |
| III | 12 to 17 | |
| IV | 18 to 20 | 18 The Fallen Angel, 19 Terror's End, 20 Hell's Forge |
| V | 21 to 26 | 21 Siege on Harrogath, 22 Rescue on Mount Arreat, 23 Prison of Ice, 24 Betrayal of Harrogath, 25 Rite of Passage, 26 Eve of Destruction |

**Bits used.** The other bits are not interpreted.

| Bit | Meaning |
|---|---|
| 0 | completed: the reward is received |
| 1 | requirements met: the reward is not collected yet |
| 2 | quest received |
| 7 | for Prison of Ice only: Anya's scroll of resistance is read |
| 12 | closed |
| 13 | done in the current game |

### Quest state

([`RG-QUE-01`](functional-specification.md#rg-que-01); to be confirmed in the game)

| Word | State |
|---|---|
| bit 0 or bit 1 is set | done |
| otherwise, the word is not 0 | started |
| the word is 0 | not started |

### Reward not collected yet

([`RG-QUE-01`](functional-specification.md#rg-que-01); to be confirmed in the game)

A quest whose bit 1 is set and bit 0 clear has a reward to collect:

| Quest | Reward to collect |
|---|---|
| Tools of the Trade (quest 2) | Charsi's imbue |
| Siege on Harrogath (quest 21) | Larzuk's socket |
| Betrayal of Harrogath (quest 24) | Anya personalizes an item. Found after Eikar's word `0x801E` in Nightmare and Hell. To be confirmed in the game |
| any other quest | a pending reward, not named |

One more case: Prison of Ice (quest 23) completed (bit 0) with bit 7 clear has Anya's scroll of resistance still to read.

Otherwise, no reward. Akara's respecialisation is not shown (no source).

### What each quest gives

([`RG-QUE-02`](functional-specification.md#rg-que-02); **deduced from the game, to be checked by the user**)

Shown in the detail of a chosen quest.

| Act | Quest | What it gives |
|---|---|---|
| I | Den of Evil | Akara: one skill point |
| I | Sisters' Burial Grounds | Kashya: a free Rogue mercenary |
| I | Tools of the Trade | Charsi imbues an item |
| I | The Search for Cain | Cain identifies items for free |
| I | The Forgotten Tower | the Countess's treasure (runes) |
| I | Sisters to the Slaughter | access to Act II |
| II | Radament's Lair | a Book of Skill: one skill point |
| II | The Horadric Staff | opens Tal Rasha's Tomb |
| II | Tainted Sun | no reward (story) |
| II | Arcane Sanctuary | no reward (story) |
| II | The Summoner | no reward (story) |
| II | The Seven Tombs | access to Act III |
| III | Lam Esen's Tome | Alkor: five stat points |
| III | Khalim's Will | opens the Durance of Hate |
| III | Blade of the Old Religion | Ormus, a magic ring, and Asheara, a free Iron Wolf mercenary |
| III | The Golden Bird | the Potion of Life (Alkor): +20 life |
| III | The Blackened Temple | no reward (story) |
| III | The Guardian | access to Act IV |
| IV | The Fallen Angel | Tyrael: two skill points |
| IV | Terror's End | access to Act V |
| IV | Hell's Forge | gems and runes from the Hellforge |
| V | Siege on Harrogath | Larzuk adds sockets to an item |
| V | Rescue on Mount Arreat | Qual-Kehk: runes and free Barbarian mercenaries |
| V | Prison of Ice | Anya's scroll of resistance: +10 to all resistances |
| V | Betrayal of Harrogath | Anya personalizes an item |
| V | Rite of Passage | experience |
| V | Eve of Destruction | completes the difficulty |

### Waypoints

(source: save format)

- Each difficulty has 39 bits, from bit 0 (Rogue Encampment) to bit 38 (Worldstone Keep Level 2).
- A set bit is an active waypoint.
- Each act has nine waypoints, except act IV, which has three.
- The waypoints are shown grouped by act, with the quests of the act, in bit order.

## Skills

Rules of the skills of a character, taken from the game data (feature "Skill trees", Backlog task TASK-15).

Where the code is: [Implementation of the business rules](../technical/rules-implementation.md#skills).

### Layout of the skill trees

Each of the 8 classes, Warlock included, has 30 skills. The class of a skill is the column `charclass` of `skills.txt`.

| What | Where it comes from |
|---|---|
| the tree of a skill, 1 to 3 | `skilldesc.txt`, column `SkillPage` |
| its row, on a grid of 6 rows | `skilldesc.txt`, column `SkillRow` |
| its column, on a grid of 3 columns | `skilldesc.txt`, column `SkillColumn` |
| its prerequisites | `skills.txt`, columns `reqskill1` to `reqskill3`, in that order |
| the level required to learn it | `skills.txt`, column `reqlevel` |

The row of `skilldesc.txt` is found through the column `skilldesc` of `skills.txt`.

- A cell holds one skill.
- A prerequisite is a skill named by its column `skill`. It is always in the same tree, on a row above or on the same row. Examples: Skeleton Mastery after Raise Skeleton, Demonic Mastery after Summon Goatman.
- A prerequisite whose name the table does not know is left out.

### Order of the skills in a save

(source: save format)

The skills section of a `.d2s` holds 30 bytes, one per skill of the class, sorted by the identifier of the skill (column `*Id` of `skills.txt`).

The identifiers of each class are consecutive:

| Class | Identifiers |
|---|---|
| Amazon | 6 to 35 |
| Sorceress | 36 to 65 |
| Necromancer | 66 to 95 |
| Paladin | 96 to 125 |
| Barbarian | 126 to 155 |
| Druid | 221 to 250 |
| Assassin | 251 to 280 |
| Warlock | 373 to 402 |

### Names

**A skill** is named by the column `str name` of its `skilldesc.txt` row, in the strings of the game.

**The trees of a class** are named by the keys `SkillCategory<Cl><n>` of `skills.json`: the titles of the skill tree tabs of the game. The key of a page `p` (deduced from the game, by the skills of each page):

| Classes | Key of page `p` | Example |
|---|---|---|
| the seven classes of Diablo II | `SkillCategory<Cl>(4 − p)` | Amazon, page 1: `SkillCategoryAm3`, Bow and Crossbow |
| the Warlock | `SkillCategoryWa<p>` | page 1: Demon |

It is the same order as the modifiers `StrSkillTab1` to `StrSkillTab3` of `charstats.txt`.

**Language.**

- The game texts of the Skills tab (skill and tree names) follow the item language, like an item card.
- The titles and labels of its summary and of its skill detail follow the interface language.

An unknown skill, class or page is named `?`.

### Icon of a skill

The file of the icon is the `skill` name in lower case, without what is not an ASCII letter or digit: `Holy Freeze` → `holyfreeze`.

### Damage element of a skill

(source: `skills.txt`, column `EType`)

The rule holds for every skill, of the 8 classes (Warlock included) and outside them.

| `EType` | Element | Examples |
|---|---|---|
| `fire` | fire | Fire Bolt |
| `cold` | cold | Frost Nova, Holy Freeze |
| `ltng` | lightning | Nova |
| `pois` | poison | Poison Javelin |
| `mag` | magic | Blessed Hammer, Bone Spear |
| empty | none | Teleport, Bash |
| a code that is no damage element | none | `stun`, the only other code of the table: Stun, Mind Blast, Goatman Stun |

An unknown skill has no element.

### Level of a skill of the class

For a weapon set I or II, the level of a skill is:

- the **points invested**, read in the save;
- plus the skill bonuses of the **active items the character can use**.

The items are the same items and set bonuses as for its statistics (see [Active items](#active-items)):

- worn on slots 1 to 10, with the hands of the weapon set;
- the charms of the inventory;
- the own set bonuses and the whole sets;
- an item it cannot use gives nothing.

#### The bonuses

Source: `itemstatcost.txt`.

| Statistic | Number | What it is | Raises |
|---|---|---|---|
| `item_allskills` | 127 | +N to all skills | every skill |
| `item_addclassskills` | 83 | +N to the skills of a class | every skill, when its parameter is the class of the character |
| `item_addskill_tab` | 188 | +N to a skill tree | the skills of one tree. Its parameter is the class × 8 + the tab; the tab 0 to 2 is the tree 1 to 3 |
| `item_elemskill` | 126 | "+N to Fire Skills" | every skill of one element, of any class. Its parameter is the element |
| `item_singleskill` | 107 | "+N to <skill> (<class> Only)" | one skill. Its parameter is the identifier of the skill |
| `item_nonclassskill` | 97 | "+N to <skill>" | one skill. Its parameter is the identifier of the skill |

**About the tab of `item_addskill_tab`.** The tree is the column `SkillPage` of `skilldesc.txt`, in the order of `StrSkillTab1` to `StrSkillTab3` of `charstats.txt`. Checked two ways:

- on the reference saves: Lydia's "+1 to Bow and Crossbow Skills" grand charms, tab 0, raise her tree 1. Her Fire Arrow goes from 20 to 25 with her +1 amulet;
- for every class and tab, by a test. The game gives the statistic a text through `StrSkillTab<tab + 1>`. That text names the tree of page tab + 1, and the first skill of that tree in the game is raised.

| Class, tab 0 | Text | Tree | Skill raised |
|---|---|---|---|
| Sorceress | "+1 to Fire Skills" | Fire Spells | Fire Bolt |
| Necromancer | "+1 to Curses" | Curses | Amplify Damage |
| Warlock | "+1 to Demon Skills" | Demon | Summon Goatman |

**About the element of `item_elemskill`.**

- The element is a row of `elemtypes.txt`: 1 fire, 2 lightning, 3 magic, 4 cold, 5 poison…
- In `properties.txt`, the property is `fireskill`, with `val1` 1. Example of an item: Magefist.
- A skill has the element of its `EType` (`skills.txt`). Warmth and Fire Mastery are fire skills; Lightning Mastery and Cold Mastery have no element.
- The game words this statistic "to Fire Skills" whatever its element: its column `descstrpos` in `itemstatcost.txt` names the string `ModStr3i`.
- Deduced from the game on 2026-12-15: Ilda's Magefist raises her Warmth to 10 and her Fire Mastery to 11, as the game shows them, and Eikar's raises his Ring of Fire.
- It cannot be checked in the game for cold and lightning: no item of the game gives "+N to Cold Skills" or "+N to Lightning Skills".

#### Skill without points

| Skill of the class | Level |
|---|---|
| with points invested | the points, plus every bonus that applies to it |
| without points, and at least one active bonus **names** it (an `item_singleskill` or `item_nonclassskill` whose parameter is that skill) | the sum of every bonus that applies to it (see below) |
| without points, and no bonus names it | 0, without sources, whatever the other bonuses |

For a skill without points that a bonus names:

- the bonuses that apply to it are the named ones, plus `item_allskills`, `item_addclassskills`, `item_addskill_tab` of its tree and `item_elemskill` of its element;
- each source is listed in its detail.

Examples, as the game shows them:

| Character | Skill, without points | Bonuses | Level |
|---|---|---|---|
| Ilda, weapon set I | Fire Mastery, named by Tal Rasha's Lidless Eye (+2 to Fire Mastery and Cold Mastery) | her +2 Sorceress skills amulet, the +1 Sorceress skills set bonus of the Lidless Eye, Spirit's +2 to all skills, Magefist's +1 to Fire Skills, the +3 to Sorceress skills of the full Tal Rasha's Wrappings | 0 → 11 |
| Ilda, weapon set I | Cold Mastery, of no element, named by the same Lidless Eye | the same, without Magefist's, since the skill has no element | 0 → 10 |
| Lydia | Guided Arrow, named by nothing | her +1 all skills amulet and four +1 Bow and Crossbow grand charms do not count | stays at 0 |
| Eikar | Abyss, named by nothing | | stays at 0 |

#### Detail of a level

The lines add up to the level with the items:

1. a base line when points are invested, none for a skill without points;
2. one line per source that adds levels, its bonuses summed, in the order of the statistics: the worn items by slot, each followed by its own set bonuses, then the charms, then the whole sets.

A line at 0 is left out.

### Skills from items outside the class

An `item_nonclassskill` of the active items can name a skill that is not a skill of the class of the character. These skills are the skills from items outside the class. Example: Teleport of Enigma on a Barbarian.

- They have no points. They are named by these bonuses (see [Skill without points](#skill-without-points)).
- Their level is the sum of these bonuses, of the `item_allskills` and of the `item_elemskill` of their element. Example: a Fire Ball of Trang-Oul's Avatar with Magefist.
- Their detail has one line per source, as above.
- Only those whose level is above 0 are listed, sorted by identifier.

### Item auras

(source: `item_aura`, statistic 151 of `itemstatcost.txt`, "Level N <aura> Aura When Equipped", deduced from the game)

The parameter of the statistic is the skill of the aura, its value the level.

An item aura is an aura that an active item of the character gives when equipped. Examples: Fanaticism on a weapon, and the auras of runewords such as Insight's Meditation, Infinity's Conviction, Dragon's Holy Fire, Doom's Holy Freeze, Beast's Fanaticism.

**Which items.** For a weapon set I or II, the same active items as for the levels:

- an item the character cannot use gives none;
- the items of the mercenary are the mercenary's, never the character's: the Concentration of Valhara's mercenary's Pride is not hers.

**Level.**

- The level is the value of the statistic alone.
- `item_allskills`, `item_addclassskills`, `item_addskill_tab`, `item_elemskill` and the skill bonuses do not raise an item aura. It cannot be checked in the game yet: no item of the game gives both.
- The same aura from several items: the levels add up. The detail has one line per item, in the order of the statistics. A level at 0 is left out.

**Listed apart.** An item aura is a line of its own among the skills from items, sorted by identifier, even when:

- the skill is a skill of the class. A Paladin with an Insight: his Meditation and the aura of the item are two things;
- the skill is also given as a skill by an `item_nonclassskill`. The skill line comes first, then the aura line.

Reference save: Valhara's Mania, in the hand of weapon set II, "Level 1 Fanaticism Aura When Equipped": Fanaticism at level 1 with set II only.

### Item auras of the mercenary

The auras that the items the mercenary wears give when equipped, by the same rules:

- the level is the one of the statistic alone;
- the levels of a same aura are summed;
- the detail has one line per item.

The items are those that count for its statistics: an item whose requirements it does not meet gives none ([`RG-PERS-01`](functional-specification.md#rg-pers-01)).

Its own aura, the variant of an act 2 mercenary, is not one of them.

Reference save: the Concentration 20 of Valhara's mercenary's Pride.

### Skill bonuses of the items

The summary of the Skills tab, shown while no skill is chosen.

For a weapon set I or II, it lists the skill bonuses of the same active items and set bonuses as the levels. Each line has a source, a kind and a target.

**Sources.** One line per source, named as the lines of the detail: an item, the own set bonuses of a set item, or a whole set with its active pieces.

**Kinds**, in this order:

| # | Kind | Statistic | Target |
|---|---|---|---|
| 1 | all skills | `item_allskills` | |
| 2 | class skills | `item_addclassskills` whose parameter is the class of the character | |
| 3 | tree | `item_addskill_tab` of the class of the character and of a tab 0 to 2 | its tree |
| 4 | element skills | `item_elemskill`, listed when a skill of the class, or a skill from items outside the class, has that element | the text of the game without its value: "to Fire Skills" / « aux compétences de Feu » |
| 5 | skill | `item_singleskill` of a skill of the class | the skill |
| 6 | other skill | `item_nonclassskill`, any skill, of the class or not | the skill |
| 7 | aura | `item_aura` | the skill; the value is the level of the aura |

An aura has one line per item, even when another item gives the same aura with a higher level: the summary says what each item gives.

**Not listed.** The bonuses that count for no skill of the character, whatever its points:

- the class skills or a tab of another class;
- an element none of its skills has (Magefist on a Barbarian);
- an `item_singleskill` of a skill of another class (the levels never count them);
- anything from an item it cannot use.

**Listed without points.** A bonus of the kinds all skills, class skills, tree or skill is listed even when it raises none of the skills it targets. This happens when these skills have no point invested and no bonus naming them (see [Skill without points](#skill-without-points)). The summary says what the items give.

**Sum.**

- The statistics of a same source, kind and target are summed: an item giving the same bonus twice, a runeword and its runes.
- A line at 0 is left out.
- Two copies of the same item are two lines.

**Order.** By kind in the order above, then by value from the highest, then by the name of the source, then by the name of the target. Names are in the item language.

### Formulas of a skill

A passive skill or an aura gives statistics to its wearer. `skills.txt` holds the name of each statistic and the formula of its value. The [passive skills in the statistics](#passive-skills-in-the-statistics) use these formulas. The [auras that act on a character](#auras-that-act-on-a-character) use them too.

#### Columns of a skill

Source: `skills.txt`. Each kind of game has its own table. The kinds are the Expansion and Reign of the Warlock. The two tables have the same columns, except `periodicClearAura`. Only Reign of the Warlock has it. The application does not read it. The numbered columns have the same first and last numbers in both. Example: `Param1` to `Param20`.

| Columns | What they hold |
|---|---|
| `Param1` to `Param20` | the parameters of the skill, the numbers that its formulas use. An empty one is 0 |
| `passive` | 1 for a passive skill |
| `passivestate` | the state of the wearer while the passive statistics are active |
| `passiveitype` | the type of the weapon that the passive statistics ask for, as a code of `itemtypes.txt`. It is empty for any weapon or none |
| `passivereqweaponcount` | the number of weapons that the passive statistics ask for |
| `passivestat1` to `passivestat14` | the names of the passive statistics (`Stat` of `itemstatcost.txt`) |
| `passivecalc1` to `passivecalc14` | the formula of each passive statistic |
| `aura` | 1 for an aura |
| `aurastate` | the state of those the aura reaches |
| `aurafilter` | a number whose bits tell whom the aura reaches |
| `aurastat1` to `aurastat6` | the names of the statistics of the aura |
| `aurastatcalc1` to `aurastatcalc6` | the formula of each statistic of the aura |
| `ToHit`, `LevToHit` | the attack rating of the skill: at level 1, then what each level adds |
| `ToHitCalc` | a formula that gives the attack rating instead of `ToHit` and `LevToHit` |
| `EMin`, `EMinLev1` to `EMinLev5` | the minimum elemental damage of the skill: at level 1, then what each level adds ([brackets](#elemental-damage-of-a-skill)) |
| `EMax`, `EMaxLev1` to `EMaxLev5` | the maximum elemental damage, in the same way |
| `HitShift` | the unit of the damage. 8 stands for whole points, 7 for half points |
| `EDmgSymPerCalc` | the formula of the percentage that other skills add to the elemental damage. It is the synergy of the skill |
| `MinDam`…, `MaxDam`…, `DmgSymPerCalc`, `ELen`…, `SrcDam` | the physical damage, the length of the elemental damage and the share of the weapon ([columns of a spell](#columns-of-the-damage-of-a-spell)) |
| `calc1` to `calc10` | numbered formulas. The other formulas of the skill can use them |

- The meaning of `passivestate`, `passiveitype`, `passivereqweaponcount`, `aurastate` and `aurafilter` is deduced from the game, to check.
- Only four skills have a `passivereqweaponcount`: Levitation Mastery, Hex Bane, Hex Siphon and Hex Purge of the Warlock. It is 1 for each of them.
- Blade Mastery, Axe Mastery and Mace Mastery of the Barbarian have `aura` at 1 too. So do some skills of no class.
- A formula has the number of its statistic: `passivecalc2` is the formula of `passivestat2`.
- A formula without a statistic is left out. Example: `aurastatcalc2` of Holy Shield. The [skills with a duration](#skills-with-a-duration) count this defense with `calc1`.
- The table puts some formulas between double quotes. The quotes are not part of the formula. Example: `"-1*min(ln78,50)"` of Levitation Mastery.
- An aura of the Paladin can also have passive statistics. Examples: Blessed Aim, Fanaticism, Resist Fire.

#### Symbols of a formula

A formula is a calculation on whole numbers. The level is the one of the skill whose formula is read.

| Symbol | Value | Source |
|---|---|---|
| `+`, `-`, `*`, `/`, parentheses | the four operations. Multiplications and divisions come first, then left to right | the formulas of `skills.txt`. The order is deduced from the game, to check |
| `/` | the division drops the remainder: 7 / 2 = 3, and −7 / 2 = −3 | deduced from the game, to check |
| `-` before a value | the opposite of the value. Example: `-dm34` of Holy Freeze | the formulas of `skills.txt` |
| `min(a,b)`, `max(a,b)` | the lower and the higher of two values | the formulas of `skills.txt` |
| `par1` to `par9`, `pa10` and above | one parameter, by its number | `skills.txt`, `Param…` |
| `lvl` | the level of the skill with the items | deduced from the game, to check |
| `blvl` | the points invested in the skill | confirmed by the game ([examples](#what-an-aura-gives-when-it-is-not-active)) |
| `lnXY` | X + (level − 1) × Y. X and Y are two parameters | confirmed by captures of the game ([examples](#examples-of-values-with-the-skills)) |
| `dmXY` | X + (Y − X) × P / 100, with P = 110 × level / (level + 6). Each division drops its remainder | confirmed by a capture of the game at level 6 ([examples](#examples-of-values-with-the-skills)) |
| `skill('Name'.lvl)`, `skill('Name'.blvl)` | the level of another skill, with the items or as the points invested. The name is the column `skill` | deduced from the game, to check |
| `skill('Name'.ln34)` | the value `lnXY` of the skill named, with its own parameters and its level with the items. It is 0 for a skill of level 0. Example: `skill('Shape Shifting'.ln34)` of Werewolf, the life that Lycanthropy gives | the formulas of `skills.txt`. The 0 is deduced from the game, to check |
| `skill('Name'.par8)` | a parameter of the skill named. Example: `skill('Abyss'.par8)` | the formulas of `skills.txt` and `missiles.txt` |
| `miss('name'.par1)` | a parameter of the missile named (`Param1` to `Param5` of `missiles.txt`). Example: `miss('abysscenter'.par1)` of Abyss | `misscalc.txt` of the game, which describes each symbol of a missile |
| `toht` | the attack rating of the skill: `ToHit` + (level − 1) × `LevToHit` | `skills.txt`. The [attack ratings](#examples-of-a-selected-skill) marked "yes" confirm the calculation, such as Berserk 26: 475 % |
| `enms`, `exms` | the minimum and the maximum [elemental damage of the skill](#elemental-damage-of-a-skill), in 256ths of a point | `skills.txt`. The game confirms the calculation with [Holy Fire 29](#what-the-game-confirms-for-holy-fire) |
| `edmn` | the minimum elemental damage of the skill, in whole points: `enms` / 256 | `skills.txt`. The calculation is deduced from the game, to check |
| `a < b`, `a > b` | 1 when the comparison is true, else 0. It comes after the additions | the formulas of `skills.txt` and `skilldesc.txt`. The value is deduced from the game, to check |
| `a ? b : c` | `b` when `a` is not 0, else `c`. Example: `(lvl < 5) ? 0 : ((lvl-4) * par4)` of Zeal | the formulas of `skills.txt` and `skilldesc.txt`. The meaning is deduced from the game, to check |
| `clc1` to `clc9`, `clc0` | the value of the formula `calc1` to `calc9`, or `calc10` for `clc0` | `skillcalc.txt` of the game, which describes each symbol |

Two texts of `skills.txt` agree with these readings:

- for `lnXY`, the descriptions of the parameters: a value at level 1, then a value per level;
- for `dmXY`, the formula `calc2` of Berserk. It writes the same percentage and the same divisions in full.

**A parenthesis left open.** The formula of the synergy of Fire Wall misses its last parenthesis: `(skill('Warmth'.blvl)*par8+skill('Inferno'.blvl)*par7`. The end of a formula closes what is left open. This is deduced, to check: the description of Fire Wall shows both synergies.

The two digits after `ln` or `dm` name two parameters that follow each other:

| Digits | X | Y |
|---|---|---|
| `12` | `Param1` | `Param2` |
| `34` | `Param3` | `Param4` |
| `56` | `Param5` | `Param6` |
| `78` | `Param7` | `Param8` |
| `91` | `Param9` | `Param10` |
| `21` | `Param11` | `Param12` |
| `43` | `Param13` | `Param14` |

The last three pairs come from the descriptions of the parameters in `skills.txt`:

| Skill | Symbol | Its two parameters |
|---|---|---|
| Throwing Mastery | `dm91` | 9 and 10: the minimum and the maximum of one chance |
| Summon Goatman | `ln21` | 11 and 12: an attack speed and its increase per level |
| Bind Demon | `ln43` | 13 and 14: a flat damage and its increase per level |

**The percentage of `dmXY`.** P is 15 at level 1, 84 at level 20 and 100 at level 60. It stays at 100 up to level 67. It goes on above 100: 101 at level 68, 103 at level 99. So the value can pass Y from level 68. The dropped remainder can delay it. Natural Resistance (0, 80) still gives 80 at level 76. It gives 81 at level 77. The game may stop at Y. This is to check. The formula of Berserk writes its own stop, with `min`.

#### What the character screen shows for a skill

The character screen of the game shows the attack rating and the damage of the selected skill. `skilldesc.txt` tells how.

| Column of `skilldesc.txt` | What it holds |
|---|---|
| `descatt` | the number of the calculation of the attack rating. It is empty when the screen shows none |
| `descdam` | the number of the calculation of the damage. It is empty when the screen shows none |
| `ddam calc1`, `ddam calc2` | two formulas that the calculation of the damage uses. They have the [symbols](#symbols-of-a-formula) of the other formulas |
| `descmissile1` | the missile whose [damage per second](#spell-that-leaves-a-missile) counts, for four skills of the Warlock |
| `desccalca1` to `desccalca6` | the formulas of the description. `m1nm` in one of them tells that the damage of this missile has the percent of its element |

- The meaning of these columns is deduced from their names and their values. A [third-party guide](#values-of-a-selected-skill) describes them too. Captures of the game confirm it for the skills marked "yes" in the [examples](#examples-of-a-selected-skill). It is to check for the others.
- The application uses these columns for the [values of a selected skill](#values-of-a-selected-skill). It does not calculate every number.
- One formula reads a missile: `miss('abysscenter'.par1)` of Abyss. It serves the [damage per second](#spell-that-leaves-a-missile) of this skill.

Examples of `ddam calc1`, from the tables:

| Skill | Level | Points in other skills | Calculation | Value |
|---|---|---|---|---|
| Berserk | 20 | 20 in Howl, 5 in Battle Orders | 150 + 19 × 15 + 25 × 10 | 685 |
| Zeal | 4 | none | 0 up to level 4 | 0 |
| Zeal | 20 | 20 in Sacrifice | 16 × 6 + 20 × 12 | 336 |
| Strafe | 20 | 20 in Guided Arrow, 10 in Multiple Shot | 5 + 19 × 5 + 20 × 10 + 10 × 5 | 350 |
| Jab | 20 | none | −15 + 19 × 3 | 42 |

#### Elemental damage of a skill

The damage is calculated in three steps. Each division drops its remainder.

1. Take the damage of the table at the level of the skill, with the items.
2. Multiply it by 2 to the power of `HitShift`. The result is in 256ths of a point.
3. Add the percentage of the synergy: damage + damage × percentage / 100.

**The brackets of levels.** `EMin` and `EMax` hold the damage at level 1. The table then gives five amounts per level. Each amount counts for the levels of its bracket:

| Columns | Levels that add this amount |
|---|---|
| `EMinLev1`, `EMaxLev1` | 2 to 8 |
| `EMinLev2`, `EMaxLev2` | 9 to 16 |
| `EMinLev3`, `EMaxLev3` | 17 to 22 |
| `EMinLev4`, `EMaxLev4` | 23 to 28 |
| `EMinLev5`, `EMaxLev5` | 29 and above |

No column gives these levels. They are deduced from the game. The damage of Holy Fire at level 29 confirms their sum up to this level. See [below](#what-the-game-confirms-for-holy-fire).

**The synergy.** `EDmgSymPerCalc` is a formula like the others. It uses the parameters of the skill and the points invested in other skills. An empty one adds nothing. Example: `skill('Resist Fire'.blvl)*par8+skill('Salvation'.blvl)*par7` of Holy Fire.

**The unit.** The tables agree with the 256ths of a point:

- Holy Fire and Holy Freeze divide `enms` and `exms` by 256 to give a damage. Holy Shock divides only `exms`. Its minimum is the formula `1` (`passivecalc1`).
- Prayer gives `edns` to the life. `edns` is the minimum elemental damage of the skill, in 256ths of a point, like `enms`. For Prayer, the columns `EMin…` hold a life, not a damage. The game counts the life in 256ths of a point (`ValShift` 8 of `itemstatcost.txt`). The description of Prayer shows `edmn` for the same number (`skilldesc.txt`).

**Where the synergy applies.** The synergy applies to the 256ths, before the last division. The game confirms it with the Holy Fire 29 of Qarom. The game shows 457–1144. On the whole points of the table, the synergy would give 453–1136. Another example: Holy Fire is at level 1, with one point in Salvation. Its maximum is 19. On the whole points, it would be 18.

**The percent of the element.** A character can have a [percent of the element](#percent-of-an-element), such as "+x% to Fire Skill Damage". The damage that the aura adds to the attacks [counts it](#percent-of-the-element-of-an-aura). The game confirms it for Holy Shock. For Holy Fire and Holy Freeze, it is to check in the game. The values of the examples below do not count it. Two symbols stand for the damage that Holy Fire adds:

- its formula in `skills.txt` uses `enms`;
- its description in `skilldesc.txt` uses `edns`.

So the two symbols differ by this percent. The game describes them so. See [Symbols that may hold the mastery](#symbols-that-may-hold-the-mastery).

#### Examples

| Skill | Formula | Parameters | Level | Value |
|---|---|---|---|---|
| Lightning Mastery | `ln12` | 50, 12 | 29 | 50 + 28 × 12 = 386 |
| Penetrate | `ln12` | 35, 10 | 8 | 35 + 7 × 10 = 105 |
| Natural Resistance | `dm12` | 0, 80 | 1 | 80 × 15 / 100 = 12 |
| Natural Resistance | `dm12` | 0, 80 | 20 | 80 × 84 / 100 = 67 |
| Levitation Mastery, requirements of the items | `-1*min(ln78,50)` | 2, 2 | 1 | −2 |
| Levitation Mastery, requirements of the items | `-1*min(ln78,50)` | 2, 2 | 30 | −50, since 2 + 29 × 2 = 60 is over 50 |

These values follow from the table and the symbols. Captures of the game confirm those of Lightning Mastery and of Penetrate. The others are to check in the game.

The next table gives examples of auras. Its values are to check in the game. The level is the one with the items:

| Aura | What it gives | Synergy | Level 1 | Level 20 | Level 31 |
|---|---|---|---|---|---|
| Fanaticism | attack rating | none | 40 % | 135 % | 190 % |
| Thorns | damage returned | none | 4 | 144 | 324 |
| Holy Fire | fire damage of the attacks | none | 6–18 | 195–264 | 429–531 |
| Holy Fire | fire damage of the attacks | 520 %: 20 points in Resist Fire, 10 in Salvation | 37–111 | 1209–1636 | 2659–3292 |
| Holy Freeze | cold damage of the attacks | none | 10–15 | 185–190 | 410–415 |
| Holy Freeze | cold damage of the attacks | 370 %: 20 points in Resist Cold, 10 in Salvation | 46–70 | 869–892 | 1926–1950 |
| Holy Shock | lightning damage of the attacks | none | 1–60 | 1–936 | 1–1758 |
| Holy Shock | lightning damage of the attacks | 280 %: 20 points in Resist Lightning, 10 in Salvation | 1–228 | 1–3556 | 1–6680 |

Calculation of Holy Fire at level 20, without a synergy:

1. The minimum is 2 + 7 × 1 + 8 × 4 + 4 × 6 = 65.
2. `HitShift` is 7: 65 × 128 = 8320.
3. The formula is `enms*par5/256`, with `Param5` = 6: 8320 × 6 / 256 = 195.

#### What the game confirms for Holy Fire

Qarom has Holy Fire at level 29 with his weapon set I. He has 20 points in Resist Fire and 20 in Salvation. The tooltip of the skill shows two damages:

| Damage | Shown by the game | Computation |
|---|---|---|
| added to the attacks | 2743–3434 | 127–159 × 128 × 720 % × 6 / 256 |
| around him | 457–1144 | 127 × 128 × 720 % / 256 = 457, and 159 × 128 × 720 % / 256 × 2 = 1144 |

- 127 and 159 are the damages of the table at level 29.
- 720 % is 100 % plus the synergy: 20 × 21 + 20 × 10 = 620 %.
- The synergy counts the points invested alone. The levels from the items do not count for it.
- `Param6` is 100. It doubles the maximum of the damage around him, for the closest enemies. This damage is the one of the [selected aura](#damage-of-an-aura-around-its-bearer).

#### Formulas left out

A formula has no value in these cases:

- it has a symbol other than those above;
- it closes a parenthesis that it does not open;
- it divides by zero;
- it asks for the level of a skill that does not exist;
- it uses the elemental damage, and the synergy of the skill asks for the level of a skill that does not exist;
- it uses `toht` and the skill has a `ToHitCalc`. Example: Valkyrie;
- it uses a numbered formula (`clc1`) that is empty, or that uses itself.

The passive skills of the classes have no such formula. The auras have three. This count includes the auras of the Paladin and those of no class. The three formulas are the same in both kinds of game:

| Aura | Statistic | Formula |
|---|---|---|
| Prayer | `hitpoints` (life) | `edns` |
| Cleansing, Meditation | `hitpoints` | `skill('Prayer'.edns)` |

For Prayer, `edns` is the life that each pulse of the aura gives back ([unit of `edns`](#elemental-damage-of-a-skill)). This meaning is deduced from the game, to check. This life is not a number of the character sheet. So the application does not calculate `edns`.

### Damage of a missile

A skill can launch a missile, or leave one on the ground. The fire that Meteor leaves on the ground is a missile. `missiles.txt` gives the damage of each missile. Each kind of game has its own table, with the same columns.

The description of a skill names up to three missiles: the columns `descmissile1` to `descmissile3` of `skilldesc.txt`. Upper and lower case do not matter in the name of a missile.

#### Columns of a missile

Source: `missiles.txt`.

| Columns | What they hold |
|---|---|
| `Missile` | the name of the missile |
| `MinDamage`, `MinLevDam1` to `MinLevDam5` | the minimum physical damage: at level 1, then what each level adds |
| `MaxDamage`, `MaxLevDam1` to `MaxLevDam5` | the maximum physical damage, in the same way |
| `EType` | the element: `fire`, `cold`, `ltng` (lightning), `pois` (poison), `mag` (magic). `frze` (freeze) and `burn` also exist |
| `EMin`, `MinELev1` to `MinELev5` | the minimum elemental damage: at level 1, then what each level adds |
| `EMax`, `MaxELev1` to `MaxELev5` | the maximum elemental damage, in the same way |
| `HitShift` | the unit of both damages |
| `EDmgSymPerCalc` | the formula of the percentage that other skills add to the elemental damage |
| `ELen`, `ELevLen1` to `ELevLen3` | the length of the elemental damage: at level 1, then what each level adds |
| `Range` | the range of the missile, as a formula. Example: `7 +  (lvl *  2)` of `firewallmaker` |
| `SrcDamage` | the share of the damage of the weapon that the missile adds. 128 stands for the whole damage. This unit is deduced from the game, to check |
| `Skill` | the skill that gives the damage of the missile |
| `Param1` to `Param5` | the parameters of the missile |

- `DmgSymPerCalc` is the synergy of the physical damage. This meaning is deduced from its name. The column is empty for every missile. The application does not read it.
- `EDmgSymPerCalc` can use a parameter of the skill: `skill('Abyss'.par8)`. Some formulas of `Range` and of the radius use more than the [symbols of a formula](#symbols-of-a-formula), such as `>=`. The application does not calculate them.
- The parameters `par1` to `par5` of a `Range` are those of the missile. The game's table `misscalc.txt` says so.
- Four missiles have a `SrcDamage` of −1. Its meaning is unknown.

#### Damage of a missile at a level

The damage follows the rule of the [elemental damage of a skill](#elemental-damage-of-a-skill). The physical damage follows it too.

1. Take the damage of the table at the level of the missile. The brackets of levels are the same: 2 to 8, 9 to 16, 17 to 22, 23 to 28, 29 and above.
2. Multiply it by 2 to the power of `HitShift`. The result is in 256ths of a point.
3. Divide it by 256 to get whole points. The division drops its remainder.

This rule is deduced from the rule of the skills, to check in the game.

- An empty `HitShift` counts as 0. The table would then hold 256ths of a point. This is a hypothesis, to check. `andarielspray` agrees with it: its physical damage is 1792 to 2560, which is 7 to 10 points.
- The [synergy](#elemental-damage-of-a-skill) applies between the steps 2 and 3. The values below do not count it.
- A missile without a damage in the table gives 0.

Examples, computed from the table without a synergy:

| Missile | Skill | Unit | Level 1 | Level 16 | Level 28 |
|---|---|---|---|---|---|
| `abysscenter`, Reign of the Warlock | Abyss | `HitShift` 8, whole points | 20–40 | 89–132 | 215–300 |
| `meteorfire`, both kinds of game | Meteor | 256ths of a point, `HitShift` 3 | 120–200 | 664–744 | 1240–1320 |
| `meteorfire`, both kinds of game | Meteor | whole points | 0–0 | 2–2 | 4–5 |

#### Length of the elemental damage of a missile

The table gives three amounts per level:

| Column | Levels that add this amount |
|---|---|
| `ELevLen1` | 2 to 8 |
| `ELevLen2` | 9 to 16 |
| `ELevLen3` | 17 and above |

No column gives these levels. They are deduced from the brackets of the damage, to check in the game. The unit is the frame, 25 per second. This is deduced from the game, to check too.

Example: `royalstrikechaosice` has the lengths 100, then 10, 15 and 20 per level. It lasts 170 at level 8, 290 at level 16 and 310 at level 17.

#### A missile that takes its damage from a skill

The column `Skill` names a skill for some missiles. The damage then comes from that skill, not from the missile. This is deduced from the table, to check: most of these missiles have no damage of their own. Example: `fireball` names Fire Ball and has no damage.

A few missiles have both a skill and a damage of their own. Example: `abyssexplode` names Abyss and has 10 to 15 at level 1. Which one the game uses is to check.

### Skills of the two buttons

The game has two skill buttons, the left one and the right one. Each weapon set has its own two skills. The save holds these four skills. They are the skills selected by default. The user can ask for another skill on a button.

#### Skills that a character can use

These skills can go on a button with a weapon set:

| Skill | Condition | Level |
|---|---|---|
| Attack | none. Every character has it | none |
| Throw | a weapon to throw in the right hand, or as the only weapon | none |
| Left Hand Throw | a weapon to throw in the left hand | none |
| a skill of the class | its [level with the items](#level-of-a-skill-of-the-class) is 1 or more | points and level with the items |
| a [skill from an item](#skills-from-items-outside-the-class) | its level is 1 or more | level with the items, no point |

- **Order.** The list follows the order of this table. The skills of the class keep the order of the save. The skills from items are sorted by identifier.
- **Passive skills.** They are not in the list. No button accepts them.
- **Item auras.** The [aura of an item](#item-auras) is not in the list. It acts without a button.
- **Skill that needs another weapon.** It stays in the list. It then [cannot be used](#weapon-of-a-selected-skill). Example: Strafe without a bow. The game keeps such a skill on its button. This is to check.
- **Left out.** The skills with charges, Unsummon, and the scrolls and tomes are not in the list. This is a choice of the application.
- **Skill of no class.** A skill that an item gives can belong to no class. It is in the list too. Example: the town portal that an item gives as a skill (`Townportal O Skill`), on the right button only.

The conditions of Throw and of Left Hand Throw are deduced from the [weapon that they ask for](#weapon-of-a-selected-skill). They are to check in the game.

#### Buttons that accept a skill

Two columns of `skills.txt` tell which buttons accept a skill. `leftskill` is 1 when the left button accepts it. `rightskill` is 1 when the right button accepts it. The meaning is deduced from the names and the values of the columns. It is to check in the game.

| Skills | Left button | Right button |
|---|---|---|
| Attack, Throw, Left Hand Throw, most attacks and missiles. Examples: Zeal, Blessed Hammer, Fire Ball | yes | yes |
| auras, curses, war cries, most summons, some spells. Examples: Concentration, Teleport, Holy Shield | no | yes |
| passive skills | no | no |

- The two kinds of game give the same buttons to the same skills.
- Every active skill of a class goes on the right button.
- An aura never goes on the left button. So a character has at most one aura on its buttons with a weapon set.

#### Skill that a button holds

The application chooses the skill of each button by itself, for each weapon set:

```mermaid
flowchart TD
    A["A button of a weapon set"] --> B{"Did the user ask for a skill?"}
    B -->|yes| C{"Can the character use it<br/>on this button?"}
    C -->|yes| D["The skill asked"]
    C -->|no| E{"Can the character use the skill<br/>of the save on this button?"}
    B -->|no| E
    E -->|yes| F["The skill of the save"]
    E -->|no| G["Attack"]
```

- An unknown skill counts as a skill that the character cannot use.
- The save can hold a skill that the character does not have any more. Example: the Teleport of an item that it has put away. The button then holds Attack.
- An aura asked for on the left button is refused. The button keeps the skill of the save.
- These rules are a choice of the application.

#### Aura of the buttons

The aura that the right button holds is the active aura of the character itself. It acts with this weapon set only. It changes every value with the skills of this weapon set:

- the statistics;
- the values of each weapon;
- the values of a selected skill;
- the values of the mercenary.

The other auras do not depend on the buttons. The user [switches them on and off](#auras-counted-by-default).

An aura without an invested point can go on the button too, when an item gives it. It then [counts like any other](#where-the-auras-come-from), at the level that the items give. Example: a scepter gives Concentration to a Paladin who has no point in it. What the game does is to check.

#### Examples of the buttons

| Character | Weapon set I: left, right | Weapon set II: left, right | Active aura |
|---|---|---|---|
| Baltazar | Blessed Hammer, Concentration | Attack, Attack | Concentration with the weapon set I only |
| Clood | Fist of the Heavens, Holy Shield | the same | none |
| Picsou | Berserk, Battle Command | the same | none |
| Ilda | Chain Lightning, Telekinesis | the same | none |

Baltazar has two values of Blessed Hammer: 4648–4719 with the weapon set I, and 1709–1735 with the weapon set II. Captures of the game confirm both. The capture of the second one has Vigor on the right button. So Concentration does not count in it.

### Values of a selected skill

The application calculates what the character screen shows for a selected skill. There are three families of skills:

- **A skill that hits with a weapon.** It has an attack rating and a damage. They start from the values with the skills. These values count the items, the passive skills, the mastery of the weapon and the active auras. The selected skill adds its own percents, then its own damage.
- **A skill that hits with the shield or with a kick.** The shield or the boots take the place of the weapon. The rules are in [Smite and the kicks](#smite-and-the-kicks).
- **A spell.** It has a damage only. It takes nothing from the weapon.

```mermaid
flowchart TD
    A["Selected skill"] --> B{"Calculation of descdam known?"}
    B -->|no| N["No value"]
    B -->|yes| H{"Does it ask for a shape<br/>that the character does not have?"}
    H -->|yes| N
    H -->|no| K{"Calculation 10, 15 or 16?"}
    K -->|yes| M["Smite or a kick:<br/>see its own diagram"]
    K -->|no| L{"Calculation 8, 9 or 27?"}
    L -->|yes| P["Spell that lasts:<br/>its damage per second"]
    L -->|no| C{"Calculation 5, 6, 12, 23 or 25,<br/>SrcDam and descatt empty?"}
    C -->|yes| Q{"Does the spell ask for<br/>a weapon it does not have?"}
    Q -->|yes| U
    Q -->|no| V{"Do the tables give<br/>its own damage?"}
    V -->|"no: Thorns, Enhanced Entropy"| N
    V -->|yes| S["Spell: its own damage alone"]
    C -->|no| W{"Weapon of an accepted type?"}
    W -->|no| U["The skill cannot be used"]
    W -->|yes| E{"Is descatt filled?"}
    E -->|yes| R["Attack rating"]
    E -->|"no: Impale, Guided Arrow, Charged Strike,<br/>Lightning Strike, Lightning Fury, Lightning Bolt"| O["No attack rating"]
    R --> D{"Is every part of the damage known?"}
    O --> D
    D -->|yes| T["Damage of the weapon<br/>+ own damage of the skill.<br/>Rabies: its own damage alone.<br/>Calculation 11: + parts of the physical damage.<br/>Calculations 17, 22 and 26: own damage apart.<br/>Calculation 21: the damage as lightning"]
    D -->|no| X["No damage. The attack rating<br/>stays when there is one"]
```

**A damage is always complete.** When a part of the damage is not known, the application gives no damage. It never gives a part as if it were the total. The [cases](#skills-without-a-value) are listed below.

**Numbers of the calculations.** The meaning of the numbers comes from a third-party guide, the [D2R Data Guide](https://locbones.github.io/D2R_DataGuide/). It describes the files of the game. The formulas come from the tables. The [examples of a selected skill](#examples-of-a-selected-skill) list the values that the game confirms. The game also confirms the damage of [Throw](#percent-of-the-element-of-an-aura). The other values are to check in the game.

| `descdam` | Calculation of the damage | Skills |
|---|---|---|
| 1 | the damage of the weapon, with the percent of `ddam calc1` | Attack, Whirlwind, Maul |
| 3 | the damage of the thrown weapon | Throw |
| 4 | the damage of the weapon thrown with the left hand | Left Hand Throw |
| 5 | the damage of the weapon, then the physical and the elemental damage of the skill. A [spell](#damage-of-a-selected-spell) takes nothing from the weapon | most spells, Magic Arrow, Fire Arrow, Cold Arrow, Ice Arrow, Power Strike, Poison Dagger, Conversion, Fire Claws, Tiger Strike, Cobra Strike, Blade Sentinel, Blade Shield |
| 6 | the same as 5. The own damage is the one of the explosion of the missile. [Blade Warp](#blade-warp) is a spell | [Exploding Arrow, Immolation Arrow, Freezing Arrow](#arrows-that-explode), Blade Warp |
| 7 | the damage of the weapon, with the percent of `ddam calc1` and the flat damage of `ddam calc2` | Jab, [Multiple Shot](#part-of-the-damage-of-the-weapon), Impale, Guided Arrow, Strafe, Fend, Sacrifice, Zeal, Charge, Bash, Stun, Concentrate, Berserk, Feral Rage, Fury, Cleave, Mirrored Blades |
| 8 | the [damage per second](#damage-per-second-of-a-spell) of a flame that the character channels | Inferno, Arctic Blast, Inferno Sentry |
| 9 | the [damage per second](#damage-per-second-of-a-spell) of a fire on the ground | Blaze, Fire Wall, Firestorm |
| 10 | the [damage of the shield](#smite-and-the-kicks), with the one of Holy Shield and the percent of the skill | Smite |
| 11 | the damage of the weapon, then [three parts of the physical damage](#vengeance) as fire, cold and lightning | Vengeance |
| 12 | the damage of the skill, raised when Concentration is active. The formula `calc1` of the skill gives this bonus | Blessed Hammer |
| 13 | the damage of the two thrown weapons, with the percent of `calc1` of `skills.txt` | Double Throw |
| 15 | the physical [damage of a kick](#smite-and-the-kicks), with the percent of the skill | Dragon Talon, Dragon Flight |
| 16 | the [damage of a kick](#smite-and-the-kicks), then a part of it as fire, and the elemental damages of the items, the auras and the active skills | Dragon Tail |
| 17 | the damage of the weapon, then the [lightning of the skill](#charged-strike-and-lightning-strike) as a second value | Charged Strike, Lightning Strike |
| 18 | the damage of the weapon, with the percent of `ddam calc1`, which is empty. The value is the one [without a charge](#charges-of-the-assassin) | Royal Strike |
| 19 | the damage of each of the two weapons, with the percent of `ddam calc1` | Double Swing, Frenzy, Dragon Claw |
| 20 | the damage of each weapon, elemental damages included. The value is the one [without a charge](#charges-of-the-assassin) | Fists of Fire, Claws of Thunder, Blades of Ice |
| 21 | the damage of the [thrown weapon as lightning](#lightning-bolt), with the lightning of the skill | Lightning Bolt |
| 22 | the damage of the thrown weapon, then the [own damage of the skill](#javelins-of-the-amazon) as a second value | Poison Javelin, Plague Javelin, Lightning Fury |
| 23 | the physical damage and the elemental damage of the skill, each one apart. The weapon adds nothing | [Rabies](#rabies), [Blood Boil](#blood-boil) |
| 24 | [a part of the damage of the weapon](#part-of-the-damage-of-the-weapon), then the physical damage of the skill, as for the calculation 5 | Blade Fury |
| 28 | a [part of the damage of the weapon](#part-of-the-damage-of-the-weapon) and the physical damage of the skill, with the percents on both. `ddam calc1` gives a percent of the whole damage | Echoing Strike |
| 25 | the [damage around the bearer](#damage-of-an-aura-around-its-bearer). The weapon adds nothing | Holy Fire, Holy Freeze, Holy Shock, Sanctuary |
| 26 | the damage of the weapon with the percent of `ddam calc1`, then the own damage of the skill as a second value | Leap Attack |
| 27 | the [damage per second](#spell-that-leaves-a-missile) of the missile that the skill leaves | Miasma Bolt, Flame Wave, Miasma Chains, Abyss |

- Enhanced Entropy has the calculation 5 and Thorns the calculation 6. They [have no value](#skills-without-a-value).
- The guide does not describe the numbers 27 and 28. The meaning of the number 27 is deduced from the tables. The meaning of the number 28 is deduced from the tables and from a capture.

| `descatt` | Attack rating shown |
|---|---|
| empty | none: Impale, Guided Arrow, Charged Strike, Lightning Strike, Lightning Fury, Lightning Bolt, Smite, and the spells |
| 1 | the attack rating of the first weapon only |
| 2 | the attack rating of each weapon |
| 3 | the attack rating of the thrown weapon |
| 4 | the attack rating of the weapon thrown with the left hand |
| 5 | the attack rating of a finishing move. It is one value, whatever the weapons. Examples: the kicks |

#### Attack rating of a selected skill

A skill with an empty `descatt` has no attack rating. For the others:

1. Take the percent of the skill. It is `ToHitCalc` when this column is filled. Otherwise it is `ToHit` + (level − 1) × `LevToHit`.
2. Add it to the other percents of the attack rating.
3. Apply the sum once, as in the [attack rating of the character](#attack-rating-of-the-character).

#### Damage of a selected skill

The items can add two different damages:

| Name | Example | When it is added |
|---|---|---|
| flat damage (`mindamage`, `maxdamage`, and the maximum damage per level) | "+10 to Maximum Damage" | before the percents, which raise it |
| normal damage (`item_normaldamage`) | "+400 Damage" of Grief | after the percents, which [do not raise it](#computation) |

1. Take the damage of the weapon with the flat damage of the items.
2. Add the flat damage of the skill. Only Bash has one.
3. Add the percent of the skill to the other percents of the physical damage: strength, dexterity, items, mastery and auras.
4. Apply the sum of the percents once. Drop the remainder.
5. Add the normal damage of the items.
6. Add the elemental damages of the items and of the auras. The skill does not change them. Some skills, such as Multiple Shot, then keep [a part of the whole](#part-of-the-damage-of-the-weapon).
7. Add the [own damage of the skill](#own-damage-of-a-skill-that-uses-the-weapon), for the calculations 5, 6 and 24. For the calculations 17, 22 and 26, it is a second value.

- **Level.** The level of the skill counts the items. A synergy counts the invested points only, as its formula says.
- **Skill of an item.** A skill that an item gives counts too.
- **Unknown skill.** A skill that the character does not have has no value.
- **Detail.** The skill has its own line in the detail of the attack rating and of the damage.

| Rule | Source |
|---|---|
| the percent of the skill adds to the other percents | the captures of the game that the [examples](#examples-of-a-selected-skill) list, such as Strafe, Berserk and Mirrored Blades |
| the percents raise the flat damage of Bash | deduced from the flat damage of the items. To check. The game may add it after the percents |
| the percent of Dragon Claw is the one of `ddam calc1` | `skilldesc.txt`. The formula `calc1` of `skills.txt` also has a synergy with Claw Mastery. `ddam calc1` does not have it. A [capture of Anjali](#charges-of-the-assassin) confirms it. She has a point in Claw Mastery |
| the percent of Mirrored Blades is the whole result of `ddam calc1`. This formula multiplies by the number of attacks | `skilldesc.txt`. A [capture of Eikard](#examples-of-a-selected-skill) confirms it |
| Whirlwind has the percent of its `ddam calc1` | `skilldesc.txt`. To check |

#### Part of the damage of the weapon

The column `SrcDam` of `skills.txt` gives the part of the damage of the weapon that a skill keeps. It is in 128ths. 128 is the whole damage, 96 is three quarters. An empty cell counts as the whole damage for a skill that hits with the weapon.

| Skills | Part | Order |
|---|---|---|
| Multiple Shot, Blade Shield, Blade Sentinel, Blade Fury | 96/128 | the percents, then the part. This is deduced for Blade Sentinel and Blade Fury |
| Echoing Strike | 116/128 | the part, then the percents |
| Lightning Bolt | 96/128 | the percents, then the part, with [its own steps](#lightning-bolt) |

For Multiple Shot and the blades, the part comes after the step 6 above. Echoing Strike has its own order. The branch "yes" of this diagram gives it:

```mermaid
flowchart TD
    A["Damage of the weapon<br/>and flat damage of the items"] --> Q{"Echoing Strike?"}
    Q -->|"no: Multiple Shot<br/>and the blades"| P["× percents, rounded down"]
    P --> N["+ normal damage of the items"]
    N --> B["× part, not rounded"]
    Q -->|yes| C["× part, rounded down"]
    C --> D["+ own damage of the skill, in full"]
    D --> G["× percents, not rounded"]
    G --> H["+ normal damage of the items × part,<br/>not rounded"]
    B --> S["Sum, rounded down once.<br/>Echoing Strike: × percent of ddam calc1<br/>before the rounding"]
    H --> S
    E["Each elemental damage"] --> F["× part, not rounded"]
    F --> S
    S --> K["The types of damage share the whole points of the sum"]
    K --> O["+ own damage of the skill, in full:<br/>the three skills of blades"]
```

| Rule | Source |
|---|---|
| Multiple Shot: the part applies after the percents | a capture of Multiple Shot 26: 293–1220. With the part before the percents, it would be 285–1220 |
| Multiple Shot and the blades: the damage is rounded down after the percents, before the part | a capture of Blade Shield: 975–1144. Without this rounding it would be 976–1145 |
| Echoing Strike: the part applies before the percents. The result is rounded down | a capture of Echoing Strike: 1609–2397. Without this rounding it would be 1610–2398 |
| the elemental damages of the items have the part too | a capture of Multiple Shot 29: 884–6066. With the whole elements it would be 888–6086 |
| the sum is rounded down once | the same capture. With a rounding for each type of damage it would be 882–6064 |
| the poison, and the elemental damages of the auras and of the active skills, have the part | deduced from the elemental damages of the items. To check |
| the normal damage is added after the percents. It has the part | deduced from the order of the steps. To check |
| the own damage of Blade Shield counts in full. The percents of the weapon do not raise it | the capture of Blade Shield |
| the percents of the weapon raise the own damage of Echoing Strike | the capture of Echoing Strike |
| `calc1` of Echoing Strike does not count on the character screen. It is the line "Damage" of its description | the same capture. With `calc1`, the values are far too high |
| `ddam calc1` of Echoing Strike is a percent of the whole damage | deduced. It is 100 in the capture. To check with another number of points in Mirrored Blades. For example, 10 points give 96 |
| Blade Sentinel and Blade Fury follow Blade Shield | deduced. Their columns and their description are the same. To check |

- **Types of damage.** Each type is rounded down. The missing points go to the types with the largest decimals. A minimum never goes above its maximum. This share is a choice of the application: the game only shows the sum.
- **Type without a point.** A type of damage that has 0 on both bounds is left out.
- **Detail.** The line of the skill holds the percent of the skill. The line subtracts what the skill does not keep. So it is negative for an elemental damage. It is negative for the physical damage too, when the skill takes away more than its percent gives.

Calculation of Multiple Shot 29 of Valhara, weapon set I:

1. Her bow and her items have 108–744.
2. The percents are 836 % without the skill. The skill gives 20 × 12 = 240 %, for her 20 points in Guided Arrow. This is the formula `ddam calc1`.
3. 108–744 × 1076 / 100 = 1162.08–8005.44, so 1162–8005.
4. The part is 1162 × 96 / 128 = 871.5 and 8005 × 96 / 128 = 6003.75.
5. The elements have 17–83. The part is 12.75–62.25.
6. The sum is 884.25–6066. The damage is 884–6066.

Calculation of Multiple Shot 26 of Valhara, weapon set II, with the Fanaticism 1 of her bow:

1. Her bow and her items have 33–136.
2. The percents are 846 % without the skill and the aura. The skill gives 240 % and Fanaticism gives 50 %. The sum is 1136 %.
3. 33–136 × 1136 / 100 = 374.88–1544.96, so 374–1544.
4. The part is 374 × 96 / 128 = 280.5 and 1544 × 96 / 128 = 1158.
5. The elements have 17–83. The part is 12.75–62.25.
6. The sum is 293.25–1220.25. The damage is 293–1220.

Calculation of Blade Shield 31 of an Assassin with bare hands. She has 81 % for her strength. The game shows 41–73 for Attack and 975–1144 for Blade Shield. The attack rating of both is 1667:

1. The skill has 189–218 of its own. She has 40 points in Blade Sentinel and Blade Fury. Each point gives 10 %. The own damage is 189–218 × (100 + 400) / 100 = 945–1090.
2. Her hands have 1–2. The percents give 1.81–3.62, so 1–3.
3. The part is 0.75–2.25.
4. Her items have 15–45 of cold and 25 of poison. The part is 11.25–33.75 and 18.75.
5. The sum of the weapon is 30.75–54.75, so 30–54.
6. The damage is 945 + 30 = 975 and 1090 + 54 = 1144.

Calculation of Echoing Strike 27 of a Warlock. The game shows 285–367 for Attack and 1609–2397 for Echoing Strike. The attack rating of Echoing Strike is 1892:

1. The skill has 127–194 of its own. He has 20 points in Mirrored Blades and 20 in Blade Warp. Each point gives 5 %. The own damage is 127–194 × (100 + 200) / 100 = 381–582.
2. His weapon and his items have 80–102. The part is 80 × 116 / 128 = 72 and 102 × 116 / 128 = 92.
3. The percents are 355 %: 100, 110 for his strength, 84 for his items and 61 for Levitation Mastery.
4. (381 + 72) × 355 / 100 = 1608.15 and (582 + 92) × 355 / 100 = 2392.7.
5. His items have 1–5 of lightning. The part is 0.91–4.53.
6. The sum is 1609.06–2397.23. The damage is 1609–2397.

The whole lightning would give the same totals. The part comes from the capture of Multiple Shot.

#### Weapon of a selected skill

These columns of `skills.txt` tell which weapon a skill uses. Their meaning comes from the same guide.

| Column | What it holds |
|---|---|
| `itypea1` to `itypea3` | the types of weapon that the skill accepts. Empty accepts every weapon |
| `etypea1`, `etypea2` | the types that the skill refuses |
| `itypeb1` to `itypeb3`, `etypeb1`, `etypeb2` | the same for the weapon of the left hand, for a skill that uses both |
| `weapsel` | the hand. 1 is the left hand. 3 is both hands. The other values accept either hand |
| `range` | `h2h` for a melee skill, `rng` for a ranged skill, `both` or `none` |
| `requiresweapon` | 1 when the skill never works with bare hands |

| Case | Result |
|---|---|
| one weapon of an accepted type | one value |
| two weapons, a skill of either hand | one value for each weapon of an accepted type |
| a skill of both hands and an accepted weapon in each hand | one value for each weapon |
| a skill of both hands with one weapon missing or refused | the skill cannot be used |
| a skill of both hands with an empty `itypeb1` (Fists of Fire, Claws of Thunder, Blades of Ice) | one value for each weapon of an accepted type. A single claw is enough. Bare hands are not |
| no weapon of an accepted type | the skill cannot be used |
| bare hands, a melee skill whose `itypea1` to `itypea3` are empty or hold `weap` (any weapon) or `mele` (any melee weapon) | the values of the bare hands |
| bare hands, a skill that asks for another type: `spea` (Jab, Power Strike, Impale, Charged Strike, Fend, Lightning Strike) or `knif` (Poison Dagger) | the skill cannot be used |
| bare hands, a ranged skill or a skill with `requiresweapon` (Cleave, Mirrored Blades) | the skill cannot be used |

- A skill that cannot be used has no attack rating and no damage.
- A weapon the character cannot use counts as [bare hands](#weapon-in-hand).
- Captures confirm the bare hands for Attack (`weap`) and for Berserk (`mele`). Picsou without his wands has 75–134 for Attack and 84–152 for Berserk. The other skills that ask for `mele` follow Berserk. This is deduced.
- The game shows no value for Charged Strike when the character cannot use her javelin. It shows no value for Poison Dagger without a dagger. The other skills that ask for `spea` follow Charged Strike. This is deduced.
- The types of the table do not bind a mercenary. It uses Jab with any weapon and with bare hands. This is a choice of the application.
- **Two weapons.** The application shows the attack rating and the damage of each weapon that the skill uses. This is a choice of the application. What the game shows, with its captures, is in [Two weapons in hand](#two-weapons-in-hand).
- Throw looks at the right hand, or at the only weapon. This is to check.
- Blade Fury accepts every weapon and is ranged. So the application refuses bare hands for it. This is to check.
- With an empty `itypeb1`, the table names no type for the other hand. The single claw is deduced from it. Dragon Claw fills this column and asks for two claws. This is to check.

#### Own damage of a skill that uses the weapon

Some skills of the calculations 5, 6 and 24 have a `SrcDam`. This column gives the [part of the damage of the weapon](#part-of-the-damage-of-the-weapon) that the skill keeps.

| Skills | Share of the weapon | Own damage |
|---|---|---|
| Fire Arrow, Exploding Arrow, Immolation Arrow, Fire Claws | whole | fire |
| Cold Arrow, Ice Arrow, Freezing Arrow | whole | cold |
| Power Strike | whole | lightning |
| Poison Dagger | whole | poison |
| Magic Arrow | whole | physical, 1 point per level |
| Conversion, Tiger Strike, Cobra Strike | whole | none |
| Blade Sentinel, Blade Shield, Blade Fury | three quarters | physical |

The own damage follows the [steps of a spell](#steps-of-the-calculation): synergies, then percent of the element. Then it joins the damage of the weapon:

1. Calculate the damage of the weapon, as for the other skills.
2. Add the own damage to the damage of the same kind. A kind that the weapon does not have gets a damage of its own.

| Rule | Source |
|---|---|
| the own damage adds to the damage of the weapon | the guide, for the calculation 5. The game confirms it for Magic Arrow, for Cold Arrow and for [Blade Shield](#part-of-the-damage-of-the-weapon). To check for the others |
| the percents of the weapon do not raise the 1 point per level of Magic Arrow | deduced from its description, which shows it apart from the damage of the weapon. The game confirms it. The flat damage of Bash is raised |
| the percent of the element of the items raises the damage of the items and the own damage | deduced from the damage of the items and from the damage of the spells. To check |
| Tiger Strike and Cobra Strike have the value without a charge | choice of the application, as for Maul. The table gives the bonus of each charge. It is not counted |

**What the game confirms.** Two captures of Valhara, with her weapon set I, show an attack rating of 7864 for both arrows. Her plain attack has 919–6302.

| Skill | Own damage | Damage shown by the game |
|---|---|---|
| Magic Arrow 10 | 10 | 929–6312 |
| Cold Arrow 10 | 22–23 of cold | 941–6325 |

- **Rounding.** The two damages are whole points before their sum. The game may round once. The sum can then be 1 below the value of the game.
- **Poison Dagger.** Its damage is given when the items have no poison. With a poison on the items, the skill has no damage. The game [averages the lengths](#poison-damage) of the poisons of the items. It is not known whether the length of the skill enters this average. The attack rating is still given.
- **Poison Dagger in the game.** Nekryo holds a dagger, with weapon set I. For Poison Dagger 25, the game and the application show an attack rating of 1561. The game shows a damage of 10K–11K. The computation gives 10119–10684 without the damage of the dagger. The rounding of the game hides the exact values.

##### Arrows that explode

Exploding Arrow, Immolation Arrow and Freezing Arrow have the calculation 6. The guide says that it is similar to the calculation 5. It adds that the elemental damage of the missile goes on into its explosion.

- The arrow has the whole damage of the weapon, then the damage of its explosion. This is one value.
- The explosion has the damage of the skill: `EMin` and `EMax` of `skills.txt`.
- The fire that Immolation Arrow leaves on the ground is not counted. It is another damage, per second. Its description shows it on its own line.

The sum is deduced from `SrcDam`, which is 128, and from the calculation 5. It is to check for the three arrows.

##### Javelins of the Amazon

Poison Javelin, Plague Javelin and Lightning Fury have the calculation 22. The game shows two values for them:

- **The hit of the thrown weapon.** It follows the rules of the [thrown weapons](#thrown-weapons), with every elemental damage of the items.
- **The own damage of the skill.** It is a poison or a lightning. It follows the [steps of a spell](#steps-of-the-calculation). It is not added to the hit.

The poison of the items stays in the hit, with its own length. The own poison of the skill keeps the length of the skill.

The own damage of Lightning Fury is the one of `skills.txt`. The number of bolts that the javelin releases does not count.

| Rule | Source |
|---|---|
| the weapon is thrown | the captures below. The skills ask for a javelin (`itypea1`) and are ranged (`range`) |
| the whole damage of the weapon counts | the captures, and `SrcDam` of `skills.txt`, 128 |
| the own damage is a second value | the captures |
| the synergies do not raise the [minimum](#minimum-that-never-grows) of Lightning Fury | its capture: 1–2414 |
| Poison Javelin follows Plague Javelin | deduced. The calculation is the same. To check |
| the poison of the items does not change the own poison of the skill | deduced from the two values. To check |

Two captures confirm the two values. The Amazon is the one of [Charged Strike](#charged-strike-and-lightning-strike), with 91 dexterity. Her spear has 10–23 when it is thrown:

| Skill | Attack rating | Hit | Own damage |
|---|---|---|---|
| Lightning Fury 32 | none | 41–193 | 1–2414 of lightning |
| Plague Javelin 13 | 2457 | 41–193 | 711–740 of poison |

#### Vengeance

Vengeance has the calculation 11. It adds three damages to the damage of the weapon. Each one is a percent of the physical damage.

| Damage | Percent | Skill that adds 10 % per point |
|---|---|---|
| fire | `calc1` of `skills.txt` | Resist Fire |
| cold | `calc2` | Resist Cold |
| lightning | `calc3` | Resist Lightning |

Each percent is 70 % at level 1, then 6 % per level. Salvation adds 2 % per point to the three.

1. Calculate the damage of the weapon, as for the other skills.
2. Take the percent of the physical damage of step 1. The elemental damages of the items do not count in this base.
3. Raise the result by the percent of the element. Drop the remainder once.
4. Add it to the damage of the same kind.

| Rule | Source |
|---|---|
| the three percents apply to the current damage of the weapon | the guide, for the calculation 11 |
| the base is the physical damage alone, after its percents | deduced, as for [Dragon Tail](#smite-and-the-kicks) |
| the percent of the element raises the three damages | deduced from the own damage of the other skills |

**What the game confirms.** Clood has Vengeance 3 with bare hands. With his present items, the game shows an attack rating of 798 and a damage of 4–14. The rule gives the same values. His reference save has other items. It gives 4–13.

These numbers are small. So these two rules are still to check in the game, with a weapon:

- **Base.** The three percents may instead apply to the damage of the weapon before the other percents. The three damages are then lower.
- **Rounding.** The physical damage is in whole points before step 2. The game may round once. Each damage can then be lower than the value of the game.

#### Charged Strike and Lightning Strike

These two skills have the calculation 17. The game shows no attack rating for them. They have two values:

- **The hit of the spear.** It is the damage of the weapon, with the elemental damages of the items.
- **The lightning of the skill.** It follows the [steps of a spell](#steps-of-the-calculation). The synergies do not raise [its minimum](#minimum-that-never-grows). It is the damage of one bolt. It is not added to the hit.

| Rule | Source |
|---|---|
| the two values are apart | two captures of Charged Strike, and the guide for the calculation 17 |
| the weapon counts in the first value, with the elemental damages of the items | the same captures |
| the lightning takes nothing from the weapon | `SrcDam` of `skills.txt`, empty, and the same captures |
| the synergies raise the maximum of the lightning, not its minimum | the same captures: 1–6191 |
| Lightning Strike follows Charged Strike | a capture of Lightning Strike 32: 24–173, then 1–4919. The Amazon is the one of the second row below |

Two captures of Charged Strike 32 confirm the two values. An Amazon of 62 strength holds a Short Spear of 2–14. Her items give 19–54 of cold, 1–75 of lightning and 21 % of lightning skill damage:

| Dexterity, items | Percent of the weapon | Hit | Lightning |
|---|---|---|---|
| 106, with 10 more of maximum damage | 225 % | 24–198 | 1–6191 |
| 91 | 214 % | 24–173 | 1–6191 |

#### Lightning Bolt

Lightning Bolt has the calculation 21. It throws a javelin as a bolt of lightning. The game shows one damage and no attack rating.

```mermaid
flowchart TD
    A["Physical damage of the thrown weapon,<br/>with its flat damages and its percents,<br/>rounded down"] --> S["Sum"]
    B["Lightning of the items and of the auras,<br/>without the percent of lightning skill damage of the items"] --> S
    C["Lightning of the skill:<br/>synergies on the maximum only,<br/>then percent of the element"] --> S
    S --> P["× 96 / 128, rounded down once"]
```

| Rule | Source |
|---|---|
| the weapon is thrown | `anim` of `skills.txt`, `TH`, and the captures below |
| the part 96/128 applies to the sum | `SrcDam` of `skills.txt`, 96, and the captures |
| the part comes after the percents and their rounding, as for [Multiple Shot](#part-of-the-damage-of-the-weapon) | the captures. With the part before the percents, the first one would be 17–1751 in place of 18–1752 |
| the own damage of the skill has the part, unlike that of the blades | the captures |
| the percent of the items does not raise their lightning here | the captures |
| the cold of the items does not count | the captures |
| the fire and the poison of the items, of the auras and of the active skills do not count | deduced from the cold: the skill keeps the damage of its own element. To check |
| the lightning of the auras counts | deduced from the lightning of the items. To check |
| the whole physical damage becomes lightning | its description in `skilldesc.txt`, `Convphy2magalt` with 100 in the second block of lines |

Two captures of Lightning Bolt 24 of the same Amazon confirm it. The spear has 10–23 when it is thrown. The skill has 1–532. The synergies give 240 % and the items 21 %. The lightning of the skill is then 1–2188:

| Dexterity, items | Physical damage | Sum | Damage |
|---|---|---|---|
| 106, with 10 more of maximum damage | 10–33 × 225 % = 22–74 | 22 + 1 + 1 and 74 + 75 + 2188 | 18–1752 |
| 91 | 10–23 × 214 % = 21–49 | 21 + 1 + 1 and 49 + 75 + 2188 | 17–1734 |

#### Charges of the Assassin

Fists of Fire, Claws of Thunder, Blades of Ice and Royal Strike build up charges. A finishing move releases them. The application gives the value of the hit without a charge, as for Tiger Strike.

Royal Strike is the name in the tables. The game and the application show "Phoenix Strike".

| Skill | Value |
|---|---|
| Royal Strike | the damage of the weapon, elemental damages included |
| Fists of Fire, Claws of Thunder, Blades of Ice | the damage of each claw, elemental damages included |

| Rule | Source |
|---|---|
| Royal Strike has the whole damage of the weapon | the guide, for the calculation 18, and `SrcDam`, 128. A capture of the game confirms it |
| Fists of Fire has the damage of each of the two weapons | the guide, for the calculation 20. A capture of the game confirms it |
| the elemental damages of the items count for Fists of Fire | a capture of the game. The guide names a calculation without elemental damages. This is about the damage of the skill, not about the one of the items |
| Claws of Thunder and Blades of Ice follow the same rules | the calculation is the same. Captures of the game confirm it |
| the damages of the charges are not counted | choice of the application. `p1dmmin` to `p3dmmax` of `skilldesc.txt` give them |

**What the game confirms.** Captures of Anjali show skills of the claws, with her weapon set II. She has a claw in each hand, no charge and no active skill. Her items add 18–54 of cold and 2–23 of lightning.

| Skill | Calculation | Attack rating | Damage shown by the game |
|---|---|---|---|
| Fists of Fire 34 | 20 | 4327, each claw | 198–454 and 201–463 |
| Claws of Thunder 38 | 20 | 4634, each claw | 198–454 and 201–463 |
| Blades of Ice 37 | 20 | 4557, each claw | 198–454 and 201–463 |
| Royal Strike 34 | 18 | 4327 | 198–454 |
| Dragon Claw 15 | 19 | 4596, each claw | 357–790 and 362–806 |
| Tiger Strike 15 | 5 | 2872 | 198–454 |

With two weapons, the game only shows the damage of the right hand for Royal Strike and Tiger Strike ([Two weapons in hand](#two-weapons-in-hand)). The application also gives the damage of the left hand, 201–463.

#### Part of the physical damage turned into another damage

| Skill | Damage that it becomes | Part of the physical damage | Source |
|---|---|---|---|
| Berserk | magic | 100 % | `calc4` of `skills.txt` |
| Concentrate, Frenzy | magic | 1 % per point invested in Berserk | `calc4` of `skills.txt` |
| Magic Arrow | magic | 5 % at level 1, then 2 % per level | its description in `skilldesc.txt` |
| Fire Arrow | fire | 3 % at level 1, then 2 % per level | its description in `skilldesc.txt` |
| Cold Arrow | cold | 3 % at level 1, then 2 % per level | its description in `skilldesc.txt` |
| [Lightning Bolt](#lightning-bolt) | lightning | 100 % | its description in `skilldesc.txt` |

- The total does not change. The application gives the percent and the kind beside the damage. This is to check.
- The percent stops at 100. This is deduced: a part cannot pass the whole.
- The missiles of the three arrows give the same percents and the kind of the damage (`dParam1`, `dParam2` and `EType` of `missiles.txt`). `dParam1` is the percent of the damage dealt as elemental damage at level 1. `dParam2` is what each level adds to it. The application does not read these two columns: it uses the descriptions.
- The magic damage of the items may count for the three skills of the Barbarian. The application [does not add it](#magic-damage-of-the-items).
- The meaning of `calc4` is deduced from its values. It is to check.

#### Thrown weapons

- The base damage is `minmisdam` and `maxmisdam` of `weapons.txt`. The attributes and the flat damage of the items count as in the hand.
- Throwing Mastery counts. The masteries of a weapon in the hand do not count.
- A throwing potion has an attack rating. Its damage is not calculated.

These rules are deduced from the names of the columns and of the statistics. Captures of the game confirm the base damage and the attributes, with the [javelins of Tanya](#javelins-of-the-amazon). The other rules are to check.

#### Own damage of Leap Attack

It is `MinDam` and `MaxDam` of `skills.txt` at the level of the skill, with the [brackets of levels](#elemental-damage-of-a-skill). The formula `DmgSymPerCalc` raises it by a percent. The result is a second value. It is not added to the damage of the weapon. This is to check.

#### Rabies

Rabies has the calculation 23. It has an attack rating and a poison.

- **Attack rating.** It is the one of a [selected skill](#attack-rating-of-a-selected-skill), with the percent of the [werewolf](#skills-of-a-shape).
- **Damage.** It is the poison of the skill alone. It is a total over its length, as for a [poison spell](#steps-of-the-calculation). Its description shows this total: `enms*edln/256`. `enms` is the minimum [elemental damage](#symbols-of-a-formula), in 256ths of a point. `edln` is the length.
- **Weapon.** The damage of the weapon does not count. The poison of the items does not count either.

This last rule is deduced. The sources do not all agree:

| Source | What it says |
|---|---|
| `SrcDam` of `skills.txt`, the share of the weapon | it is empty for Rabies. It is 128 for the other skills of the werewolf, Feral Rage and Fury |
| the description of Rabies | it shows the poison and the attack rating, and no damage of the weapon |
| the guide | the skill also attacks the target, and its `calc1` raises the physical damage. `calc1` is 0 |

It is to check in the game. The screen may show the damage of the weapon beside the poison.

#### Blood Boil

Blood Boil has the calculation 23. The application shows the whole damage of the skill: its physical damage and its fire. It does not show the plain attack.

The character screen of the game shows something else. It shows the plain attack, then the fire. The tooltip of the skill shows the two parts of its damage. The table compares them for Blood Boil at level 43:

| Damage | Character screen of the game | Tooltip of the game | Application |
|---|---|---|---|
| plain attack | 252–350 | not shown | not shown |
| physical damage of the skill | not shown | 3070–4500 | 3070–4500 |
| fire of the skill | 3315–4860 | 3315–4860 | 3315–4860 |
| whole damage of the skill | not shown | not shown | 6385–9360 |

The tooltip confirms the two parts. The whole damage is their sum.

[Rabies](#rabies) has the same calculation. These captures say nothing about it. What the character screen of the game shows for Rabies is to check in the game.

#### Smite and the kicks

Smite hits with the shield. Dragon Talon, Dragon Flight and Dragon Tail are kicks. The boots and the attributes give their damage. The weapon in hand does not hit.

- **Smite asks for a shield.** Without a shield that the character can use, Smite cannot be used. It has no value. The game shows no line for it either.
- **A kick asks for nothing.** Without boots, it has the damage of the attributes.

```mermaid
flowchart TD
    A{"Smite or a kick?"} -->|Smite| B{"Shield that counts?"}
    B -->|no| U["The skill cannot be used"]
    B -->|yes| C{"Ethereal shield, or weapon with<br/>a flat or a normal damage?"}
    C -->|yes| X["No value"]
    C -->|no| S["Damage of the shield<br/>+ Holy Shield if it is active,<br/>then the percents, then the normal damage.<br/>No attack rating"]
    A -->|kick| R["Attack rating,<br/>with the percent of one weapon in hand"]
    R --> D{"Ethereal boots?"}
    D -->|yes| Y["Attack rating alone"]
    D -->|no| K["Damage of the boots, 0 without boots,<br/>+ flat damage, then the percents,<br/>then the normal damage"]
    K --> G["+ damage of the attributes,<br/>with the same percents except the strength"]
    G --> F{"Dragon Tail?"}
    F -->|yes| T["+ a part of the kick as fire<br/>+ elemental damages of the items,<br/>of the auras and of the active skills"]
    F -->|"no: Dragon Talon, Dragon Flight"| Z["Physical damage alone"]
```

**Columns.** They are in `armor.txt`, for the shields and the boots:

| Column | What it holds |
|---|---|
| `mindam`, `maxdam` | the damage of the shield or of the boots |
| `StrBonus` | the percent that 100 points of strength give. It is 100 for the shields and 120 for the boots |
| `DexBonus` | the same for the dexterity. It is empty for all of them, so the dexterity gives nothing |

**Steps of the damage of Smite:**

1. Take the damage of the shield.
2. Add the damage of Holy Shield when it is active. Take the level of the active skill.
3. Add up the percents: strength, enhanced damage of the other items, auras and percent of the skill.
4. Apply the sum of the percents once. Drop the remainder.
5. Add the normal damage of the items other than the weapons in hand.

The [flat damage](#damage-of-a-selected-skill) of the items does not count. The [game confirms it](#flat-damage-of-the-items-and-smite).

**Steps of the damage of a kick:**

1. Calculate the damage of the boots:
   1. Take the damage of the boots. It is 0 without boots.
   2. Add the flat damage of the items other than the weapons in hand. Add their kick damage too (`item_kickdamage`, "+N Kick Damage"). No item of the game gives it today.
   3. Add up the percents: strength, enhanced damage of the other items, active skills, auras and percent of the skill. Without boots, the strength gives no percent.
   4. Apply the sum of the percents once. Drop the remainder.
   5. Add the normal damage of the items other than the weapons in hand.
2. Calculate the damage of the attributes:
   1. Add the strength and the dexterity, with the items. Subtract 20. The result is never below 0.
   2. Divide it by 4 for the minimum and by 3 for the maximum. Drop the remainder.
   3. Apply the percents of step 1, except the strength. Drop the remainder.
3. Add the two damages. The sum is the physical damage of the kick.
4. Stop here for Dragon Talon and Dragon Flight. They show no elemental damage. Their [colour](#colour-of-the-damage) is the one of the normal attack.
5. For Dragon Tail, add the fire of the skill. It is the percent of the skill, applied to the sum of step 3. Drop the remainder. The percent of fire skill damage does not raise it.
6. For Dragon Tail, add the elemental damages of the items, of the auras and of the active skills. Calculate them as for the [normal attack](#damage-of-a-selected-skill). The percents of the elements raise them.

In the detail of the damage, the line "Base" is the damage of the attributes before the percents.

| Skill | Percent of the skill | At level 1, then per level |
|---|---|---|
| Smite | parameters 3 and 4 of `skills.txt` | 15 %, then 15 % |
| Dragon Talon | parameters 1 and 2 | 5 %, then 7 % |
| Dragon Flight | parameters 1 and 2 | 100 %, then 35 % |
| Dragon Tail | `calc1`. It only gives the fire. It does not raise the kick | 50 %, then 20 % |

**Damage of Holy Shield.** It is `MinDam` and `MaxDam` of `skills.txt`, with the [brackets of levels](#elemental-damage-of-a-skill). It is 3–6 at level 1 and 26–29 at level 11. It has its own line in the detail.

In the game, this damage counts only while Holy Shield lasts. So it counts for Smite only when Holy Shield is one of the [active skills](#active-skill-and-selected-skill). The save does not tell whether it is active. So the user tells it.

Example: Smite of Qarom with his weapon set II gives 34–286 without Holy Shield, and 125–387 with it.

**Attack rating.** Smite always hits, so the game shows none. A kick has the percent of the skill, as the [other skills](#attack-rating-of-a-selected-skill). The percent of attack rating of one weapon in hand counts too. The weapon of the right hand gives it. When the right hand holds no weapon, the weapon of the left hand gives it.

**Weapons in hand.** They do not hit. A kick has one value, even with two weapons. Some of their statistics still count for a kick:

| Statistic of a weapon in hand | Does it count for a kick? |
|---|---|
| the percent of attack rating (`item_tohit_percent`) | yes, for one weapon only |
| the other statistics that act on the hits of the weapon (`damagerelated` of `itemstatcost.txt`): flat attack rating, enhanced damage, flat damage, normal damage, elemental damages | no |
| the strength | yes. It raises the damage of the boots and the damage of the attributes |
| the dexterity | yes. It raises the attack rating and the damage of the attributes |
| the levels of skills | yes. They raise the level of the kick |
| the percents of fire, cold, lightning and poison skill damage | yes, with Dragon Tail, for the elemental damages that are not the fire of the skill. They do not raise the fire of the skill |

The [masteries of the weapons](#mastery-of-a-weapon) do not count.

**Rules of the kicks that the game confirms.** Two captures of Anjali give them, with her weapon set II. She has two claws, each with 20 % of attack rating.

| Rule | Evidence |
|---|---|
| the percent of attack rating of one weapon counts | the attack ratings of the two captures, in the table below |
| the attributes give a base damage | Dragon Talon shows 98–146. The boots alone give 12–31 |
| the percent of the skill raises this base, the percent of the strength does not | the same capture |
| the two damages are rounded apart | the same capture. A single rounding gives 99 as the minimum |
| the percent of Dragon Tail applies to the whole kick and gives fire | Dragon Tail shows 222–386 |
| the percent of fire skill damage does not raise this fire | the same capture. Her claws give 24 % |
| the cold and the lightning of the items count for Dragon Tail, with their percents | the same capture |
| Dragon Talon shows no elemental damage | its capture. Her items give cold and lightning |

The game shows the attack ratings of the row "one":

| Claws whose percent counts | Dragon Talon | Dragon Tail |
|---|---|---|
| none | 5208 | 2527 |
| one | 5362 | 2681 |
| both | 5515 | 2834 |

The other rules of this section are to check in the game:

| Rule | Source |
|---|---|
| the percents of the items and of the auras count as for a weapon | deduced from the [damage of a weapon](#damage-of-a-selected-skill). The guide does not name them |
| the flat damage of the items counts for a kick | deduced from the damage of a weapon. It [does not count for Smite](#flat-damage-of-the-items-and-smite). No capture shows it for a kick |
| the normal damage of the items counts for Smite and for a kick | deduced from the damage of a weapon |
| the percents of the items, of the auras and of the active skills raise the damage of the attributes | deduced from the percent of the skill, which raises it |
| without boots, the flat damage of the items counts, without the percent of the strength | deduced. `StrBonus` comes from the boots |
| the elemental damages of the items and of the auras do not count for Smite | deduced. The guide names no elemental damage for this calculation. The `SrcDam` of Smite is empty |
| Dragon Flight shows no elemental damage | deduced from Dragon Talon. The `EType` of both is empty |
| the poison and the fire of the items, and the elements of the auras and of the active skills, count for Dragon Tail | deduced from the cold and the lightning of the items |
| the weapon of the right hand gives the percent of attack rating | deduced. The two claws of the captures give the same percent |
| the other statistics of the weapons that act on their hits do not count | deduced from the column `damagerelated`, as for [two weapons](#two-weapons-in-hand) |
| the enhanced damage of the shield or of the boots raises their base damage alone | deduced from the enhanced damage of a weapon |
| the dexterity gives no percent | `DexBonus` of `armor.txt`, empty for the shields and the boots. The guide names the dexterity for Smite |
| Holy Shield counts only when the user says that it is active | choice of the application |
| a kick has one value, whatever the weapons | `weapsel` of `skills.txt`, 4 for these skills, and `descatt` 5 |

- **Base of the attributes.** No table of the game gives it. The guide says that strength and dexterity give a base damage. The numbers 20, 4 and 3 come from the captures of one character.
- **Charges.** The kicks are finishing moves. They release the charges of the other skills. The application gives the value without a charge.
- **Number of kicks.** Dragon Talon gives several kicks. The value is the one of a single kick.
- **Unusable item.** A shield or boots that the character cannot use do not count.

##### Flat damage of the items and Smite

Captures of the game show that the flat damage of the items does not count for Smite. Qarom has 159 strength, Smite 4 and a Tower Shield (1–5) without a damage statistic. He holds no weapon. Holy Shield is not active.

In his inventory, he has a charm with "+2 to Maximum Damage" and "+1 to Offensive Auras". The second capture is taken without this charm:

| Charm | Smite 4 | Holy Fire |
|---|---|---|
| in the inventory | 3–15 | 457–1144, level 29 |
| taken out | 3–15 | 428–1080, level 28 |

- Holy Fire changes, so the charm counts for the character. Smite does not change.
- The percents are 159 % for the strength and 60 % for Smite 4. The damage is 1–5 × (100 + 159 + 60) / 100 = 3–15.
- With the 2 points of the charm, the maximum would be 7 × 319 / 100 = 22.

The captures show the rule for the maximum damage alone. The rule for the minimum damage and for the maximum damage per level is deduced from it.

##### Holy Shield and Smite

The game confirms two rules, with the same shield and Smite 4:

- The shield, Holy Shield and the percent of the skill give the damage of Smite. The guide gives this rule for the calculation 10.
- The percents raise the damage of Holy Shield.

| Holy Shield | Smite 4 | Calculation |
|---|---|---|
| not active | 3–15 | 1–5 × 319 % |
| level 9, 20–23 of damage | 66–89 | (1–5 + 20–23) × 319 % |

The same captures show the [defense of Holy Shield](#skills-with-a-duration). On the right button, Holy Shield itself shows no value.

#### Skills of a shape

Feral Rage, Fury and Rabies ask for the shape of the werewolf. Maul and Shock Wave ask for the shape of the werebear. Fire Claws and Hunger work in both shapes. Hunger [has no value](#skills-without-a-value).

`State1` and `State2` of `skills.txt` name the states in which the skill works. The application reads two of them: `wolf` for the werewolf and `bear` for the werebear. The skill that gives a shape has the same name in its `aurastate`.

| Shape | What it adds |
|---|---|
| Werewolf (`Wearwolf`) | its percent of attack rating |
| Werebear (`Wearbear`) | its percent of damage |

- The shape has its own line in the detail.
- A character without the skill of the shape has no value for these skills.
- Shock Wave is a spell. It asks for its shape like the others. The percent of damage of the werebear does not raise its damage. The [other percents of damage](#percent-of-the-element-of-a-spell), such as the one of Might, do not raise a physical spell either.
- A shape is possible for a skill when the skill accepts it and the character has the skill of this shape.
- Fire Claws asks for Feral Rage and Maul. These two skills ask for the two shapes. A Druid who invests a point in Fire Claws therefore has both shapes.
- The values depend on the shape. The save does not tell which one is used. So the user makes the skill of a shape active.
- The shape is the [active one](#active-skill-and-selected-skill). When none is active and both are possible, it is the werewolf. This is a choice of the application.
- When a single shape is possible, the skill has the values of this shape. The other shape does not count, even when it is active.
- Maul has the value without a charge. Each charge adds damage in the game. The application counts the charges only when Maul [is active](#active-skill-and-selected-skill).
- These rules are to check.

#### Skills without a value

The first rows are about the skill itself. The rows with a condition depend on the items of the character.

| `descdam` | Skill | What is missing | Reason |
|---|---|---|---|
| empty | Left Hand Swing, and every skill without a damage on the screen, such as Might | everything | the tables give no calculation |
| 5 | Enhanced Entropy | everything | it is a passive skill. The table gives it no damage |
| 6 | Thorns | everything | the table gives it a minimum damage, but no maximum and no element. It is not known what the calculation 6 shows then |
| 14 | Hunger | everything | it has a penalty of 75 %. It is not known how this penalty applies |
| 5 | Poison Dagger, with a poison on the items | the damage. The attack rating is given | [the length of the poison](#own-damage-of-a-skill-that-uses-the-weapon) is not known |
| 10 | Smite, with a weapon in hand that adds a [flat damage or a normal damage](#damage-of-a-selected-skill), such as Grief | the damage | the column `damagerelated` says that this damage belongs to the weapon. Players report that it counts for Smite. Nothing in the tables settles it. The captures without the flat damage of the items had no weapon in hand |
| 10, 15, 16 | Smite with an ethereal shield, a kick with ethereal boots | the damage. A kick keeps its attack rating | an ethereal weapon has half more base damage. It is not known whether a shield and boots do |
| any | a skill used with a throwing potion | the damage | the damage of a potion is the one of its explosion |

- Every other class skill with a number in `descdam` has a value, when the character has the skill, the [weapon](#weapon-of-a-selected-skill) and the [shape](#skills-of-a-shape) that it asks for.
- The application does not know the calculation 14. A new number would give no value either.

#### Examples of a selected skill

The captures of the game confirm these values:

- **Attack rating and damage.** The plain attack, Strafe, [Multiple Shot, Blade Shield and Echoing Strike](#part-of-the-damage-of-the-weapon), Berserk with bare hands, Cleave and Mirrored Blades.
- **Damage.** Two [arrows](#own-damage-of-a-skill-that-uses-the-weapon), [Lightning Bolt](#lightning-bolt), [Charged Strike and Lightning Strike](#charged-strike-and-lightning-strike), [Plague Javelin and Lightning Fury](#javelins-of-the-amazon).
- **Damage of the auras and of the spells.** [Four auras](#captures-of-the-damage-around-the-bearer) and [several spells](#examples-of-spells).
- **Other skills.** [Smite](#flat-damage-of-the-items-and-smite), the [skills of the claws](#charges-of-the-assassin) and two [kicks](#smite-and-the-kicks).

The other values are to check. "Not checked" means a value of the application that was not compared with the game. No aura is active, unless the row names it. The damage is the sum of all the kinds.

| Character, weapon set | Skill and level | Percents of the skill: attack rating, damage | Attack rating | Damage | Shown by the game |
|---|---|---|---|---|---|
| Picsou, I | Attack | none | 1742, each weapon | 541–632 and 136–202 | yes |
| Picsou, I | Berserk 25 | 460 %, 860 % | 6195, each weapon | 807–933 and 402–503 | not checked |
| Picsou, II | Attack | none | 968, each weapon | 85–158, each weapon | yes |
| Picsou, II, without his wands | Attack | none | 968 | 75–134 | yes |
| Picsou, II, without his wands | Berserk 25 | 460 %, 860 % | 5420 | 84–152 | yes |
| Picsou, II | Berserk 27 | 490 %, 890 % | 5711, each weapon | 157–318, each weapon | yes. The game shows the damage once |
| Picsou, I, with Shadowfang and Suicide Branch | Berserk 26 | 475 %, 875 % | 6417 with Shadowfang, 5566 with Suicide Branch | 127–356 with Shadowfang, 155–316 with Suicide Branch | yes. Each damage was read with its weapon in the right hand |
| Eikrop, I, with a staff | Attack | none | 882 | 285–367 | yes |
| Eikard, II, with a crossbow that he cannot use | Attack | none | 1251 | 281–416 | yes |
| Valhara, II, with Fanaticism | Attack | none | 6632 | 312–1301 | yes |
| Valhara, I | Attack | none | 5446 | 919–6302 | yes |
| Valhara, I | Strafe 29 | 282 %, 445 % | 12939 | 1400–9613 | yes |
| Valhara, I | Multiple Shot 29 | none, 240 % | 5446 | 884–6066: 871–6004 physical, 10–35 of fire, 2–5 of cold, 1–22 of lightning | yes |
| Valhara, II | Multiple Shot 26 | none, 240 % | 5549 | 281–1169 | not checked |
| Valhara, II, with the Fanaticism 1 of her bow | Multiple Shot 26 | none, 240 % | 6632 | 293–1220 | yes |
| Valhara, I | Magic Arrow 10 | 91 %, none | 7864 | 929–6312. 23 % of the physical damage is magic | yes, without the magic part |
| Valhara, I | Cold Arrow 10 | 91 %, none | 7864 | 941–6325. 21 % of the physical damage is cold | yes, without the cold part |
| Valhara, II | Magic Arrow 7 | 64 %, none | 7281 | 303–1240. 17 % of the physical damage is magic | not checked |
| Valhara, II | Cold Arrow 7 | 64 %, none | 7281 | 311–1249. 15 % of the physical damage is cold | not checked |
| Valhara, I, with Might 18 and Concentration 20 of her mercenary | Strafe 29 | 282 %, 445 % | 12939 | 1999–13742 | not checked |
| Valhara, II | Strafe 26 | 255 %, 430 % | 12452 | 438–1818 | not checked |
| Qarom, I, bare hands | Zeal 23 | 230 %, 150 % | 3580 | 21–71 | not checked |
| Qarom, II | Zeal 25 | 250 %, 162 % | 3797 | 21–71 | not checked |
| Clood, II, bare hands | Attack | none | 570 | 2–8 | yes |
| Clood, I and II, bare hands | Vengeance 3 | 40 %, none | 798 | 4–13: 1–2 physical, 1–2 of fire, 0–1 of cold, 2–8 of lightning | not this value. The game confirms the rule with [other items](#vengeance) |
| Qarom, I, with a Tower Shield | Smite 4, without Holy Shield | none, 60 % | none | 3–15 | [yes](#flat-damage-of-the-items-and-smite) |
| Qarom, I, with a Tower Shield | Smite 4, with Holy Shield 9 | none, 60 % | none | 66–89 | [yes](#holy-shield-and-smite) |
| Qarom, II | Smite 6, without Holy Shield | none, 90 % | none | 34–286 | not checked |
| Qarom, II | Smite 6, with Holy Shield 11 | none, 90 % | none | 125–387 | not checked |
| Eikard, a Warlock, I, with Wizardspike | Cleave 1 | 50 %, 20 % and his synergies | 2376 | 526–910, fire and poison of the items included | yes |
| Eikard, a Warlock, I, with Wizardspike | Mirrored Blades 20 | 385 %, the one of `ddam calc1` | 6567 | 504–867, fire and poison of the items included | yes |
| Anjali, I | Dragon Talon 13 | 440 %, 89 % | 4136 | 86–128 | not checked |
| Anjali, I | Dragon Tail 11 | 170 %, 250 % as fire | 2068 | 181–315: 47–72 physical, 117–180 of fire, 15–45 of cold, 2–18 of lightning | not checked |
| Anjali, II | Dragon Talon 17 | 580 %, 117 % | 5362 | 98–146 | yes |
| Anjali, II | Dragon Tail 15 | 230 %, 330 % as fire | 2681 | 222–386: 47–72 physical, 155–237 of fire, 18–54 of cold, 2–23 of lightning | yes |
| Anjali, I, bare hands | Royal Strike 30 | 315 %, none | 3178 | 18–66 | not checked |
| Anjali, II | Fists of Fire 34 | 355 %, none | 4327, each claw | 198–454 and 201–463, of which 18–54 of cold and 2–23 of lightning | yes |
| Anjali, II | Claws of Thunder 38 | 395 %, none | 4634, each claw | 198–454 and 201–463, with the same elements | yes |
| Anjali, II | Blades of Ice 37 | 385 %, none | 4557, each claw | 198–454 and 201–463, with the same elements | yes |
| Anjali, II | Royal Strike 34 | 355 %, none | 4327, first claw only | 198–454 and 201–463, with the same elements | yes, for the [first claw](#charges-of-the-assassin) |
| Anjali, II | Dragon Claw 15 | 390 %, 260 % | 4596, each claw | 357–790 and 362–806 | yes |
| Anjali, II | Tiger Strike 15 | 165 %, none | 2872, first claw only | 198–454 and 201–463 | yes, for the [first claw](#charges-of-the-assassin) |

Anjali has no claw in her weapon set I. Fists of Fire, Claws of Thunder and Blades of Ice cannot be used there.

Lydia does not have the strength nor the dexterity that her bow asks for. Her arrows cannot be used. A test puts a short bow without a bonus in its place, in memory. This case cannot be checked in the game with her save:

| Skill | Attack rating | Damage |
|---|---|---|
| Fire Arrow 25 | 3888 | 396–578, of which 377–428 of fire |
| Exploding Arrow 25 | 3992 | 1064–1328, of which 1045–1178 of fire |
| Freezing Arrow 25 | 4202 | 1433–1598, of which 1429–1493 of cold |

No reference character has a point in Immolation Arrow, in Blade Warp, nor in the skills of the calculations 17, 21, 22, 24 and 28.

No reference character has Dragon Flight. A test gives the three kicks to Qarom, in memory, at level 10. He wears War Boots (39–80). He has 159 strength and 154 dexterity. This case cannot be checked in the game with his save:

| Skill | Percents of the skill: attack rating, damage | Attack rating | Damage |
|---|---|---|---|
| Dragon Talon 10 | 335 %, 68 % | 4719 | 261–455 |
| Dragon Flight 10 | 285 %, 415 % | 4177 | 649–1077 |
| Dragon Tail 10 | 155 %, 230 % as fire | 2766 | 630–1157: 186–334 physical, 427–768 of fire, 15–45 of cold, 2–10 of lightning |

Calculation of Smite of Qarom, weapon set II, with Holy Shield active:

1. His Ancient Shield has 10–82. The 2 of maximum damage of his charm do not count.
2. Holy Shield 11 adds 26–29. The sum is 36–111.
3. The percents: 159 % for his strength of 159, and 15 + 5 × 15 = 90 % for Smite.
4. 36–111 × (100 + 159 + 90) / 100 = 125–387.

Calculation of Dragon Talon of Anjali, weapon set II:

1. Her Heavy Boots have 4–10. Her strength of 82 gives 82 × 120 / 100 = 98 %. Dragon Talon 17 gives 5 + 16 × 7 = 117 %.
2. The boots give 4–10 × (100 + 98 + 117) / 100 = 12–31.
3. Her dexterity is 98. The attributes give (82 + 98 − 20) / 4 = 40 and (82 + 98 − 20) / 3 = 53.
4. They become 40–53 × (100 + 117) / 100 = 86–115.
5. The sum is 98–146.
6. Her attack rating is 766 without a percent. The skill gives 580 % and one claw 20 %. The result is 766 × (100 + 580 + 20) / 100 = 5362.

Calculation of Dragon Tail of Anjali, weapon set II:

1. The boots give 4–10 × (100 + 98) / 100 = 7–19. The attributes give 40–53. The kick has 47–72.
2. Dragon Tail 15 gives 50 + 14 × 20 = 330 % of the kick as fire: 47–72 × 330 / 100 = 155–237.
3. Her items have 15–45 of cold and 2–18 of lightning. Her two claws give 20 % and 29 % of skill damage: 18–54 of cold and 2–23 of lightning.
4. The sum is 222–386.
5. The attack rating is 766 × (100 + 230 + 20) / 100 = 2681.

Calculation of Berserk of Picsou with Grief, weapon set I:

1. Percent of the damage: 150 + 24 × 15 + (15 + 20) × 10 = 860. The 15 and the 20 are his points in Howl and in Battle Orders.
2. The base and the other percents give 201. They are the 100 % of the weapon, the strength, the dexterity and Blade Mastery.
3. Physical damage: 31–35 × (201 + 860) / 100 = 328–371. The normal damage of Grief adds 400, after the percents.
4. The elemental damages add 79–162. The total is 807–933.
5. Attack rating: 968 × (180 + 460) / 100 = 6195.

#### Damage of a selected spell

A spell has the calculation 5, 6, 12, 23 or 25 of `descdam`. Its `SrcDam` and its `descatt` are empty.

| `descdam` | Spells |
|---|---|
| 5 | most spells. Enhanced Entropy has this calculation too, but [no value](#skills-without-a-value) |
| 6 | [Blade Warp](#blade-warp). Thorns has this calculation too, but [no value](#skills-without-a-value) |
| 12 | Blessed Hammer only |
| 23 | Blood Boil only |
| 25 | [four auras](#damage-of-an-aura-around-its-bearer) |

The spells of the calculations 8, 9 and 27 have a [damage per second](#damage-per-second-of-a-spell).

The formulas come from the tables. The order of the steps is deduced. The captures of the game confirm the steps for [four auras](#captures-of-the-damage-around-the-bearer) and for [several spells](#examples-of-spells). They also confirm the percent of the element. Blizzard and Ice Blast confirm the one of the items. The lightning spells confirm the one of a mastery. The spells without a capture follow the same steps.

##### Blade Warp

Blade Warp deals its own magic damage. The points in Echoing Strike and in Mirrored Blades raise it.

- It asks for a melee weapon (`requiresweapon` and `itypea1` of `skills.txt`). It cannot be used without a weapon. It cannot be used with a weapon in red either: the character does not meet its requirements. The game shows no value in these two cases.
- The damage of the weapon does not count. Its `SrcDam` is empty. A capture of Eikrop, weapon set I, confirms it. He has 1664–1685 for Blade Warp 27 and 285–367 for his plain attack. The application gives the same values.

##### Columns of the damage of a spell

Source: `skills.txt`. The [columns of a skill](#columns-of-a-skill) describe the elemental damage. These ones complete them:

| Columns | What they hold |
|---|---|
| `MinDam`, `MinLevDam1` to `MinLevDam5` | the minimum physical damage of the skill: at level 1, then what each level adds ([brackets](#elemental-damage-of-a-skill)) |
| `MaxDam`, `MaxLevDam1` to `MaxLevDam5` | the maximum physical damage, in the same way |
| `DmgSymPerCalc` | the formula of the percentage that other skills add to the physical damage |
| `ELen`, `ELevLen1` to `ELevLen3` | the length of the elemental damage, in frames. The brackets are those of a [missile](#length-of-the-elemental-damage-of-a-missile) |
| `SrcDam` | the [share of the damage of the weapon](#own-damage-of-a-skill-that-uses-the-weapon). It is empty for a spell |
| `EType` | the [element of the skill](#damage-element-of-a-skill) |

`HitShift` is the unit of both damages.

##### Steps of the calculation

A skill can have a physical damage, a damage of its element, or both. Each one is calculated on its own:

```mermaid
flowchart TD
    T["Damage of the table at the level with the items,<br/>in 256ths of a point"] --> S["+ percentage of the synergies<br/>(not on a minimum that never grows)"]
    S --> E{"Damage of an element?"}
    E -->|yes| P["+ percent of the element:<br/>items and masteries added up"]
    E -->|no, physical| O{"Poison?"}
    P --> O
    O -->|yes| L["× length in frames, / 256:<br/>whole points"]
    O -->|no| W["/ 256: whole points"]
    W --> H{"Blessed Hammer, with<br/>Concentration active?"}
    L --> R["Damage of the spell"]
    H -->|yes| C["+ half the percent of Concentration,<br/>rounded down"]
    H -->|no| R
    C --> R
```

- Each step drops its remainder.
- Concentration comes after the whole points. The other steps come before them.
- The synergies do not raise [a minimum that never grows](#minimum-that-never-grows).
- The points of the synergies are the points invested alone.
- The level 0 has no value. A skill that an item gives has a value from level 1.

| Rule | Source |
|---|---|
| the synergies come before the percent of the element | the description of Meteor in `skilldesc.txt`: `m1eo*25*3*(mael+100)/100/256`. `m1eo` is the minimum elemental damage, in 256ths of a point, of the missile that `descmissile1` names. `mael` is the elemental mastery. Both come from `skillcalc.txt`. The mastery multiplies the 256ths before the last division. The synergies are already in them: this is deduced, to check |
| the percent of the element counts | the descriptions of the spells show `enma` and `exma`. `skillcalc.txt` describes them as the damage "with Elemental Mastery" |
| the poison is a total over its length | the descriptions of the three poison skills: `enms*edln/256`. `edln` is the length |

##### Minimum that never grows

The minimum of some skills never grows with the level. Their `EMinLev1` to `EMinLev5` are 0 or empty. The synergies do not raise it. The percent of the element raises it. These skills all have a minimum of 1 point of lightning:

- Power Strike, Lightning Bolt, Charged Strike, Lightning Strike and Lightning Fury;
- Lightning and Chain Lightning;
- Holy Shock;
- Shock Field, Charged Bolt Sentry, Claws of Thunder, Lightning Sentry and Death Sentry;
- the missiles `clawsofthunderbolt`, `clawsofthundernova` and `royalstrikechainlightning` of `missiles.txt`.

Captures of Ilda, weapon set I, with 386 % of Lightning Mastery:

| Skill | Minimum of the table | Damage in the game | Calculation of the minimum |
|---|---|---|---|
| Chain Lightning 28 | 1 at every level | 4–6314 | 1 × 4.86 = 4, without the synergies |
| Lightning 28 | 1 at every level | 4–12783 | 1 × 4.86 = 4, without the synergies |
| Charged Bolt 28 | grows | 261–283 | with the synergies |
| Nova 24 | grows | 841–1173 | with the synergies |

- The captures of [Charged Strike and of Lightning Strike](#charged-strike-and-lightning-strike), of [Lightning Fury](#javelins-of-the-amazon) and of [Lightning Bolt](#lightning-bolt) fit too. The other skills of the list are deduced.
- Another rule fits the same captures. The synergies would not raise a minimum that is 1 point at the level of the skill. This rule would only change the level 1 of Nova, of Thunder Storm and of Holy Fire. This is to check.

##### Percent of the element of a spell

| Element | Statistic of the percent | From the items | From a passive skill |
|---|---|---|---|
| fire | `passive_fire_mastery` | "+x% to Fire Skill Damage" | Fire Mastery |
| lightning | `passive_ltng_mastery` | "+x% to Lightning Skill Damage" | Lightning Mastery |
| cold | `passive_cold_mastery` | "+x% to Cold Skill Damage" | none |
| poison | `passive_pois_mastery` | "+x% to Poison Skill Damage" | none |
| magic | `passive_mag_mastery` | "+x% to Magic Skill Damage" | none |

- Cold Mastery gives `passive_cold_pierce` (`skills.txt`). It lowers the cold resistance of the enemy. It raises no damage.
- The percents of the items and of a mastery are added up, as for the [damage of the items](#percent-of-an-element). This sum is to check in the game.
- A physical damage has no such percent. `skillcalc.txt` describes the physical damage that the descriptions show (`pnma`, `pxma`) as "Skill Only".
- The auras that raise the physical damage, such as Might, do not count for a physical spell. This is to check in the game.

##### Blessed Hammer and Concentration

Blessed Hammer takes a part of the percent of damage of Concentration. Its formula `calc1` gives this part in eighths. It is 4, so a half. The table describes it as "Damage % from Concentration (in 8ths)".

- Concentration counts when it is active on the character. Any [origin](#where-the-auras-come-from) of the aura counts. This last point is to check in the game.
- No other aura counts.
- The guide links the calculation 12 to this bonus and to `calc1`. A capture of the game confirms the bonus and its half.

Steps:

1. Calculate the damage with the synergies and the percent of the magic. Keep the whole points.
2. Take half of the percent of Concentration. Round it down to a whole percent.
3. Raise the whole points by this percent. Round the result down.

Without Concentration, the damage is the one of step 1.

**What the game confirms.** Baltazar has Blessed Hammer 25 and Concentration 20. In town, the game shows 4648–4719.

| Step | Minimum | Maximum |
|---|---|---|
| damage of the table | 259 | 263 |
| synergies, 560 % | 1709.4 | 1735.8 |
| whole points | 1709 | 1735 |
| Concentration, 345 % / 2 = 172.5 %, so 172 % | 1709 × 2.72 = 4648.48 | 1735 × 2.72 = 4719.2 |
| damage shown | 4648 | 4719 |

- With the half kept, 172.5 %, the minimum would be 4657.
- With the decimals of the points kept, 1709.4, the minimum would be 4649.
- Baltazar has no percent of the magic. This percent comes before Concentration. This order is to check in the game.

##### What the damage of a spell does not count

| Left out | Skills | Why |
|---|---|---|
| the damage of a missile that the skill leaves or launches | the fire on the ground of Meteor, Molten Boulder and Armageddon, the holy bolts of Fist of the Heavens | the description of the skill shows it on another line. It is not in the columns of the skill |
| the number of hits or of missiles | Charged Bolt, Teeth, Hydra, Blizzard | the description gives the damage of one |
| the damage of the items, magic damage included | every spell | a spell takes nothing from the weapon |
| the resistance of the enemy | all | the character screen does not know the enemy |

- A skill whose synergy cannot be calculated has no value.
- Shock Field shows an "average per second" in its description. It uses `edmn`, which `skillcalc.txt` describes without the mastery. The value here counts the "+x% to Lightning Skill Damage". This is to check in the game.

##### Lines of the detail of a spell

| Order | Line |
|---|---|
| 1 | the skill at its level with the items |
| 2 | each synergy, with the points invested in it |
| 3 | the percent of the items |
| 4 | each mastery, at its level |
| 5 | Concentration, for Blessed Hammer |

The lines share the points of the damage ([Whole points of the parts](#whole-points-of-the-parts)).

##### Examples of spells

These values come from the tables. The last column names those that a capture of the game confirms.

| Character | Skill and level | What raises it | Damage | Shown by the game |
|---|---|---|---|---|
| Ilda, weapon set I | Chain Lightning 28 | synergies 224 %, Lightning Mastery 29: 386 % | 4–6314 | yes |
| Ilda, weapon set I | Lightning 28, Charged Bolt 28, Nova 24 | synergies, Lightning Mastery 29: 386 % | 4–12783, 261–283, 841–1173 | yes |
| Ilda, weapon set II | Chain Lightning 22 | synergies 224 %, Lightning Mastery 22: 302 % | 4–4050 | to check |
| Nekryo, a Necromancer | Poison Nova 25 | synergies and the percents of poison | 3671–3925 | yes |
| Baltazar | Blessed Hammer 25 | synergies 560 % | 1709–1735 | yes |
| Baltazar, Concentration 20 active | Blessed Hammer 25 | synergies 560 %, [Concentration](#blessed-hammer-and-concentration) 172 % | 4648–4719 | yes |
| Clood | Fist of the Heavens 22 | synergy 140 % | 1836–1956 | yes |
| Azula, weapon set I | Chilling Armor 7 | synergy | 37–43 of cold | yes |
| Eikar, weapon set I | Ring of Fire 29 | synergies 400 % | 1250–1450 | yes |
| Yzurt, weapon set I | Tornado 24, physical | synergies 540 % | 2310–2476 | yes |
| Urdyl, weapon set II | Armageddon 17, physical and fire | synergies 360 % for the physical damage, 560 % for the fire | 2994–3599: 915–1025 physical, 2079–2574 of fire | yes, the sum |
| Urdyl, weapon set II | Volcano 21, physical and fire | his synergies | 798–818: 352–361 physical, 446–457 of fire | yes, the sum |
| Eikard, weapon set I | Eldritch Blast 20 | his synergies | 1230–1276 | yes |
| Zanya, weapon set I, with Death's Fathom | Blizzard 36 | synergies, percent of cold of the items | 9534–9944 | yes |
| Zanya, weapon set I, with Death's Fathom | Ice Blast 34 | synergies, percent of cold of the items | 4635–4776 | yes |
| Eikar, weapon set I | Flame Wave 29, its [damage at once](#examples-of-damages-per-second) | synergies 600 % | 2772–3101 | yes |

Armageddon and Volcano have a physical damage and a damage of an element. For these two spells, the game shows the sum alone. The application gives each damage. [Blood Boil](#blood-boil) has two damages too, but another calculation. The game shows it another way.

From 10000, the character screen of the game rounds a value to the nearest thousand. It shows 13K for 12783. The tooltip of the skill gives the whole value.

Calculation of the maximum of Chain Lightning 28 of Ilda:

1. The table gives 40 + 7 × 11 + 8 × 13 + 6 × 15 + 6 × 15 = 401.
2. Charged Bolt 20, Lightning 20 and Nova 16 give 56 × 4 = 224 %: 401 × 3.24 = 1299.24.
3. Lightning Mastery gives 386 %: 1299.24 × 4.86 = 6314.3.

#### Damage of an aura around its bearer

Holy Fire, Holy Freeze, Holy Shock and Sanctuary hurt the enemies around their bearer. When the aura is the selected skill, the application gives this damage. It is the calculation 25.

The aura counts as a spell. Its `SrcDam` is empty, so it takes nothing from the weapon. Its `descatt` is empty, so it has no attack rating.

The first three auras also [add a damage to the attacks](#elemental-damage-of-a-skill) of their bearer. That is another damage. It is in the damage of the attack when the aura is active. It is never in the damage around the bearer.

Steps:

1. Calculate the damage of the element, with the synergies and the percent of the element. The [steps](#steps-of-the-calculation) are those of a spell.
2. Keep the whole points.
3. Raise the minimum by the percent of `ddam calc1`. It is 0 for the four auras.
4. Raise the maximum by the percent of `ddam calc2`. It is 100 for the four auras. So the maximum is doubled.

- The game doubles the damage for the closest enemies. So the minimum is the damage to the farthest enemies. The maximum is the damage to the closest ones.
- The damage of Sanctuary is magic. The points in Cleansing raise it.
- An item can give one of these auras to a character of another class, as a skill. The rule is the same. The synergies count the points that this character has invested. A character of another class has none.
- An [aura that an item gives](#aura-that-an-item-gives) when equipped has this damage too.

| Rule | Source |
|---|---|
| the percents of the minimum and of the maximum | `ddam calc1` and `ddam calc2` of `skilldesc.txt`: `0` and `par6`, or `par7` for Sanctuary. The parameter is 100 |
| the damage depends on the distance of the enemy | the description of `Param6`, or `Param7` for Sanctuary, in `skills.txt`: from 100 % to 200 %, by how close the enemy is |
| the maximum is doubled after the whole points | the description in `skilldesc.txt`: `exma*((100+par6)/100)`. The game confirms it with Holy Shock and Sanctuary |
| the percent of the element counts, once | the description uses `enma` and `exma`, the damage "with Elemental Mastery" (`skillcalc.txt`). No capture has such a percent: to check in the game |
| the damage of Sanctuary | the same columns and the same formulas. A [capture of the game](#captures-of-the-damage-around-the-bearer) confirms it |

##### Aura that an item gives

The character cannot select an aura that an item gives when equipped. The aura still deals its damage around the character. The application gives this damage, with the steps above.

- **Level.** It is the [level of the aura of the items](#item-auras) with the weapon set. The levels of several items add up. Battle Command and the bonuses to the skills do not raise it.
- **Synergies.** They count the points that the character has invested.
- **Percent of the element.** It adds up the percents of the items and those of the masteries. It counts once. No active skill gives such a percent. Only Battle Command changes it, because it raises the level of the masteries.
- **Aura switched off.** An aura that the user leaves out of the [current choice](#auras-counted-by-default) has no value.
- **Sanctuary.** It changes no value of the sheet, so the choice does not offer it. So the user cannot leave it out. The Azurewrath and the runeword Lawbringer have it.
- **Same aura on the right button.** One aura acts, at its [highest level](#several-auras). At the same level, it is the one of the button.
- **Mercenary.** The auras of the items of a mercenary have no value around it.

Example: the reference character Ilda, a Sorceress. Holy Shock 15 is added to two of her items, as the runeword Dream gives it. Her save does not have it. One item counts with each weapon set. The other one counts with the weapon set II alone.

| Weapon set | Level | Maximum of the table | Lightning Mastery | Calculation | Damage |
|---|---|---|---|---|---|
| I | 15 | 108 | 29: 386 % | 108 × 4.86 = 524.88, then 2 × 524 | 4–1048 |
| II | 30 | 278 | 22: 302 % | 278 × 4.02 = 1117.56, then 2 × 1117 | 4–2234 |

The percent of the element counts once here. It counts twice in the damage that the aura [adds to the attacks](#percent-of-the-element-of-an-aura). No capture shows the damage around the character with such a percent. It is to check in the game.

##### Captures of the damage around the bearer

Clood has bare hands. The two lines of the screen are read with the aura active. The line of the attack is in [What the game confirms for the auras](#what-the-game-confirms-for-the-auras).

| Character | Aura and level | Synergy | Shown by the game | Application |
|---|---|---|---|---|
| Clood | Holy Freeze 3 | none | 4–10 | 4–10 |
| Clood | Holy Shock 22 | 72 %: 6 points in Resist Lightning | 1–604 | 1–604 |
| Clood | Holy Fire 3 | 147 %: 7 points in Resist Fire | 4–24 | 4–24 |
| Clood | Sanctuary 3 | 7 %: 1 point in Cleansing | 17–50 | 17–50 |
| Qarom, weapon set I | Holy Fire 29 | 620 % | [457–1144](#what-the-game-confirms-for-holy-fire) | 457–1144 |
| Qarom, weapon set I, [without a charm](#flat-damage-of-the-items-and-smite) | Holy Fire 28 | 620 % | 428–1080 | 428–1080 |

**Holy Fire of Clood.** The reference save has 6 points in Resist Fire. With 6 points, the application gives 4–22 around him and 29–75 for the attack. The game shows 4–24 and 31–82. Clood had 7 points when these values were read in the game. His save of that moment holds them. The reference save is an older copy. With 7 points, the application gives the four values of the game.

Calculation of the maximum of Holy Shock 22:

1. The table and the synergy give 176 × 172 / 100 = 302.72.
2. The whole points are 302.
3. 302 × 2 = 604. Without the step 2, the value would be 605.

This value comes from the application alone. It is to check in the game:

| Character | Aura and level | Damage |
|---|---|---|
| Qarom, weapon set II | Holy Fire 31 | 514–1274 |

#### Damage per second of a spell

Some spells hit again and again. Their description shows an "average" damage "per second". The application gives this damage, and says that it is per second. It is not a total.

The meaning of the calculations is deduced from the tables. Captures of the game confirm the values of [Flame Wave, Arctic Blast and Firestorm](#examples-of-damages-per-second). They confirm the × 12 of the calculation 8 and the × 75 of the calculation 9. The other values are to check in the game.

| `descdam` | Skills | Damage that counts | Times per second | Formula of the description (`skilldesc.txt`) |
|---|---|---|---|---|
| 8 | Inferno, Arctic Blast, Inferno Sentry | the one of the skill | × 12 | `enms*12/256` |
| 9 | Blaze, Fire Wall, Firestorm | the one of the skill | × 75 | `enms*25*3/256` |
| 27 | Miasma Bolt, Flame Wave, Miasma Chains | the one of the missile | × 1 | `m1nm`, or `m1en` for Flame Wave |
| 27 | Abyss | the one of the missile | × 25 / 12 | `(m1nm*25)/miss('abysscenter'.par1)` |

`skillcalc.txt` describes these symbols:

| Symbols | What they are |
|---|---|
| `enms`, `exms` | the elemental damage of the skill "with Elemental Mastery", in 256ths of a point |
| `m1en`, `m1ex` | the elemental damage of the missile `descmissile1` |
| `m1nm`, `m1xm` | the same "with Elemental Mastery" |

##### Spell that hits with its own damage

This is the case of the calculations 8 and 9.

1. Calculate the damage of the element in 256ths of a point, with the synergies and the percent of the element. The [steps](#steps-of-the-calculation) are those of a spell.
2. Multiply it by the times per second.
3. Divide it by 256. The division drops its remainder.

- `descmissile1` of Blaze and of Fire Wall names a missile without a damage. The damage comes from the skill.
- The length of the cold of Arctic Blast does not count.
- **Calculation 9.** The guide gives the same calculation as the descriptions: 25 frames, then × 3.
- **Calculation 8.** The two sources do not agree. The descriptions multiply by 12. The guide gives 25 frames, `ddam calc1` as a multiplier and `ddam calc2` as a divisor. Both cells are empty. So the value of the guide would be 25 / 12 of the one here. The application follows the descriptions. The game confirms it with Arctic Blast 5: 168–222 per second. The value of the guide would be 350–462.

##### Spell that leaves a missile

This is the case of the calculation 27. The skill has two damages. They do not add up:

- **The damage per second.** It is the damage of the missile `descmissile1`.
- **The damage at once.** It is the damage of the skill itself. Its [steps](#steps-of-the-calculation) are those of a spell.

The damage per second has these steps:

1. Take the [damage of the missile](#damage-of-a-missile-at-a-level) at the level of the skill.
2. Add the synergies of the missile (`EDmgSymPerCalc` of `missiles.txt`). They can differ from those of the skill.
3. Add the percent of the element, except for Flame Wave.
4. Divide by 256 and drop the remainder.
5. Multiply by `ddam calc1`, then divide by `ddam calc2` and drop the remainder. An empty formula counts as 1.

| Rule | Source |
|---|---|
| the missile has the level of the skill | a capture of the game confirms it for Flame Wave. To check for the three others |
| the screen shows the missile, not the damage at once | deduced from Abyss alone: its `ddam calc1` and `ddam calc2` are the 25 and the 12 of its damage per second. These two cells are empty for the three others. The game shows both damages of Flame Wave. To check for the others |
| the synergies are in `m1en` and `m1nm` | deduced from the synergies that the descriptions list. A capture of the game confirms it for `m1en`, with Flame Wave. To check for `m1nm` |
| the missile of Flame Wave does not have the percent of the fire | its description uses `m1en`, and the three others `m1nm`. To check with "+x% to Fire Skill Damage" on an item |
| the whole points come before × 25 / 12 for Abyss | its description, where `m1nm` is in whole points. To check |

##### Examples of damages per second

These values come from the tables. Captures of the game confirm both damages of Flame Wave 29, and the values of Arctic Blast 5, Firestorm 21 and Firestorm 24. The other values are to check in the game.

| Character | Skill and level | What raises it | Damage per second | Damage at once |
|---|---|---|---|---|
| Eikar, weapon set I | Flame Wave 29 | synergies 400 % for the missile, 600 % for the skill | 1085–1450 | 2772–3101 |
| Eikar, weapon set II | Flame Wave 26 | the same | 890–1190 | 2373–2660 |
| Yzurt, weapon set I | Arctic Blast 5 | synergy 300 % | 168–222 | none |
| Urdyl, weapon set II | Firestorm 21 | synergies 920 % | 1183–1374 | none |
| Urdyl, weapon set I | Firestorm 24 | his synergies | 1601–1828 | none |
| any | Inferno 20 | nothing | 217–238 | none |
| any | Blaze 20 | nothing | 435–510 | none |
| any | Fire Wall 20 | nothing | 1284–1307 | none |
| any | Fire Wall 20 | Warmth 10 and Inferno 5: 45 % | 1862–1896 | none |
| any | Abyss 20 | nothing | 260–375 | 125–180 |

Calculation of the minimum of Flame Wave 29 of Eikar, per second:

1. The missile gives 7 + 7 × 3 + 8 × 6 + 6 × 9 + 6 × 12 + 15 = 217.
2. Ring of Fire 20 and Apocalypse 20 give 10 % per point, so 400 %: 217 × 5 = 1085.

#### Symbols that may hold the mastery

`skillcalc.txt` of the game describes two families of symbols:

| Symbols | Description |
|---|---|
| `edmn`, `edmx`, `edns`, `edxs` | the elemental damage |
| `enma`, `exma`, `enms`, `exms` | the elemental damage "with Elemental Mastery" |

The mastery is the percent of the element. It adds up the percents of the items and of the elemental masteries. The auras Holy Fire, Holy Freeze and Holy Shock use `enms` and `exms` for the damage they add to the attacks. The application counts the percent in these symbols. Then the percent raises the damage of the attack [a second time](#percent-of-the-element-of-an-aura).

The capture of [Azula](#percent-of-the-element-of-an-aura) confirms it for Holy Shock. For Holy Fire and Holy Freeze, it is to check in the game. The capture of [Qarom](#what-the-game-confirms-for-holy-fire) does not answer, because he has no percent of the fire.

### Skills of the mercenary

A mercenary has its own skills. The application gives the values of one attack skill, and those of its aura when it has one ([`RG-PERS-09`](functional-specification.md#rg-pers-09)).

```mermaid
flowchart TD
    A["Skills of its row<br/>in hireling.txt"] --> B{"Is it an aura?"}
    B -->|yes| I{"Is it Holy Freeze?"}
    I -->|yes| C["Damage around the mercenary"]
    I -->|no| J["Aura without a value"]
    B -->|no| D{"Does the user ask<br/>for one of them?"}
    D -->|yes| E["The skill asked for"]
    D -->|no| F{"Does one of them<br/>deal damage?"}
    F -->|yes| G["The first one<br/>that deals damage"]
    F -->|no| H["Its first skill"]
```

#### Skills of each type of mercenary

The skills are the columns `Skill1` to `Skill6` of `hireling.txt`. The type of a mercenary (`Id`) has the same skills at every level.

| Act | Skills, in the order of the table |
|---|---|
| 1, fire | Inner Sight, Fire Arrow, Exploding Arrow |
| 1, cold | Inner Sight, Cold Arrow, Freezing Arrow |
| 2 | Jab, then one aura: Prayer, Defiance, Blessed Aim, Thorns, Holy Freeze or Might |
| 3, fire | Fire Bolt, Fire Ball, Enchant |
| 3, cold | Glacial Spike, Chilling Armor, Ice Blast |
| 3, lightning | Charged Bolt, Lightning, Static Field |
| 5, `Class` 561 | Bash, Stun, Battle Cry |
| 5, `Class` 560 | Frenzy, Iron Skin, Taunt |

- **Class.** `Class` is the number of the monster that the mercenary is (`*hcIdx` of `monstats.txt`). The numbers 560 and 561 are both Barbarians. They tell apart the two lists of skills of act 5.
- **Level.** Each skill `N` has its own columns `LevelN` and `LvlPerLvlN`. The calculation is the one of the [variant skill](#level-of-the-variant-skill), items included.
- **Skill without a value.** Inner Sight, Enchant, Static Field, Battle Cry, Iron Skin and Taunt have no value. Neither have the auras other than Holy Freeze. They are in the list all the same.
- **Choice.** The user can choose the attack skill among the skills of the row, except the aura. Any other choice is ignored. The mercenary then has its default skill. The save holds no choice.
- **Default skill.** It is the first skill of the row that deals damage. A skill deals damage when `descdam` of `skilldesc.txt` is filled. This column is the number of the damage calculation. When no skill deals damage, the default skill is the first skill of the row. No mercenary of the game is in this case.
- **Weapon and items.** They do not change the default skill. A mercenary of act 1 without a bow shows Fire Arrow or Cold Arrow. The application then tells that the skill needs another weapon. A skill whose damage is not given because of a [percent of an element](#values-of-a-skill-of-the-mercenary) still deals damage.
- **Classic characters.** The rows of `Version` 0 belong to a classic character. The fire mercenary of act 3 has Inferno and Fire Ball there. The application reads only the rows of `Version` 100, so Inferno is not in this table.

#### Values of a skill of the mercenary

The calculation is the one of a [selected skill of a character](#values-of-a-selected-skill). Only these parts differ:

| Part | For a mercenary |
|---|---|
| attack rating before the skill | the one [of the mercenary](#attack-rating-of-the-mercenary) |
| damage before the skill | the one [of the mercenary](#damage-of-the-mercenary): its type, its weapon, its strength or its dexterity, its items |
| auras | those that [act on the mercenary](#auras-that-act-on-the-mercenary) and that count |
| masteries | none. A mercenary has no mastery |
| synergies | none. A mercenary has no point in a skill |
| weapon | any weapon that the mercenary can use. See below |
| percent of an element on its items | the own damage of the skill is not given. See below |

**Weapon.**

- The table asks for a spear for Jab (`itypea1`). A mercenary of act 2 also uses Jab with a polearm. So the types of `skills.txt` do not limit a mercenary.
- An arrow still asks for a bow. Without a bow, the mercenary cannot use the skill.
- Frenzy still asks for two swords. It has one value for each sword.
- With bare hands, Jab, Bash and Stun have the values of the [bare hands](#bare-hands-of-the-mercenary).

**Percent of an element.** An item can give "+x% to Fire Skill Damage". This percent [does not raise](#elements-of-a-mercenary) the elemental damages of the items of a mercenary. It is not known whether it raises the damage of its skills. So the application gives no damage for a skill of this element. An arrow keeps its attack rating.

**Damage of the aura.** Holy Freeze hurts the enemies around the mercenary. The rule is the one of the [auras of a character](#damage-of-an-aura-around-its-bearer), at the level of the aura of the mercenary. This damage does not depend on the auras that count.

| Rule | Source |
|---|---|
| the skills and their levels | `hireling.txt` |
| no synergy between two skills of the same mercenary | deduced. The formulas read the points invested (`blvl`). A mercenary invests none. To check |
| Jab with a polearm | knowledge of the game: the desert mercenary attacks with Jab whatever its weapon. No table says it |
| the percent of the skill adds to the other percents | the same as for a character. To check |
| the attack rating | deduced. The game does not show the attack rating of a mercenary |

The rule about the synergies concerns these pairs of skills:

- Fire Arrow and Exploding Arrow;
- Cold Arrow and Freezing Arrow;
- Fire Bolt and Fire Ball;
- Charged Bolt and Lightning;
- Glacial Spike and Ice Blast;
- Bash and Stun;
- Frenzy and Taunt.

#### Examples of skills of the mercenary

The panel of the mercenary in the game shows the damage of its normal attack, not the damage of a skill. So the game cannot confirm the values of the skills below. The damage is the sum of all the kinds.

**Checked in the game on Ilzan.** Ilzan is the desert mercenary of Baltazar, of level 86, with the aura Holy Freeze. He has no weapon and wears only the armour Duriel's Shell. The panel was read in Hell. Without his aura, the application gives the same values:

| Row of the panel | Game | Application |
|---|---|---|
| Life | 1956 | 1956 |
| Strength | 207 | 207 |
| Dexterity | 155 | 155 |
| Damage | 184–208 | 184–208 for the normal attack, 214–243 for Jab |
| Defense | 2303 | 2303 |
| Fire, lightning and poison resistances | 73% | 73% |
| Cold resistance | 75% | 75%, its maximum |

**Checked in the game on the mercenary of Qarom.** He is a desert mercenary of level 82, with the aura Might. He wears only Tal Rasha's Horadric Crest. The panel was read in the camp of the Rogues, in Hell. Without the aura, the application gives the same values:

| Row of the panel | Game and application |
|---|---|
| Life | 1770 |
| Strength | 185 |
| Dexterity | 149 |
| Damage | 159–182 |
| Defense | 1368 |
| The four resistances | 64% |

So his aura was not active.

In a second capture, Qarom has his aura Resist Fire active, at level 23. The fire resistance of the mercenary is then 95%, as in the application. The 20 points of Qarom in Resist Fire raise the maximum of his mercenary from 75% to 95%. The other rows do not change. The damage stays 159–182. So the aura of the mercenary was still not active.

**Checked in the game with a weapon.** The mercenaries of Eikrud and Eikrop are desert mercenaries, of levels 96 and 97. Each one wears a helm, an armour and a runeword polearm. The panels were read in Hell. Without their aura, the application gives the same values:

| Row of the panel | Mercenary of Eikrud: Infinity, Chains of Honor, Cure | Mercenary of Eikrop: Insight, Fortitude, Andariel's Visage |
|---|---|---|
| Life | 2383 | 2419 |
| Strength, dexterity | 229, 170 | 245, 177 |
| Damage | 894–3319 | 957–4923: 877–4818 physical, 5–30 fire, 75 poison |
| Defense | 2779 | 4753 |
| Fire, cold, lightning and poison resistances | 75%, 75%, 75%, 75% | 75%, 75%, 80%, 85% |

**The aura of the mercenary, checked in the game.** The mercenary of Eikrop has Might, of level 22. Two captures of his panel differ only by this aura:

| Aura | Game | Application |
|---|---|---|
| not active | 957–4923 | 957–4923 |
| active, visible at his feet | 1297–6790 | 1297–6790 |

So the panel counts the aura of the mercenary as soon as it is active. The second capture was read in the camp of the Rogues (see [Auras in town](#auras-in-town)).

The mercenary of Eikrud has Defiance, of level 20. Two captures of his panel differ only by this aura:

| Aura | Game | Application |
|---|---|---|
| not active | 2779 of defense | 2779 |
| active | 10004 of defense | 10004 |

All the mercenaries of the reference saves come from act 2. "With the auras" counts the auras of the mercenary and of the items. The aura of the character does not count here. The weapon set is the first one.

| Character | Level | Jab | Attack rating | Damage without any aura | Damage with the auras |
|---|---|---|---|---|---|
| Anjali | 97 | 23 | 8664 | 257–285 | 382–415, with 125–130 of cold |
| Baltazar | 86 | 23 | 7182 | 214–243 | 339–373, with 125–130 of cold |
| Clood | 91 | 23 | 7860 | 228–256 | 353–386, with 125–130 of cold |
| Eikar | 94 | 23 | 8254 | 242–271 | 367–401, with 125–130 of cold |
| Ilda | 90 | 30 | 13996 | 703–3690, with 5–30 of fire and 75 of poison | the same |
| Lydia | 94 | 23 | 8254 | 242–271 | 392–438 |
| Picsou | 75 | 23 | 6717 | 1005–4747 | 1130–4877, with 125–130 of cold |
| Qarom | 82 | 23 | 6646 | 188–215 | 294–336 |
| Valhara | 90 | 23 | 15211 | 480–1123, with 50–280 of lightning | 1163–2461, with 50–280 of lightning |

The mercenaries of Anjali, Baltazar, Clood, Eikar and Picsou have Holy Freeze 16. It deals 25–52 around them:

- the minimum is 2 + 7 × 1 + 8 × 2 = 25;
- the maximum is 3 + 7 × 1 + 8 × 2 = 26, then doubled.

Calculation of Jab for Eikar, whose mercenary has bare hands:

1. The type gives 67–74 and the bare hands 1–2. The sum is 68–76.
2. The strength gives 206 %. Jab 23 gives −15 + 22 × 3 = 51 %.
3. 68 × 3.57 = 242 and 76 × 3.57 = 271.
4. The attack rating is 2680. Jab gives 10 + 22 × 9 = 208 %. The result is 2680 × 3.08 = 8254.

The other acts have no reference save. These values come from mercenaries made up for the tests. They have no item other than the weapon named:

| Mercenary | Skill and level | Attack rating | Damage |
|---|---|---|---|
| act 1 in Hell, level 67, Short Bow | Fire Arrow 22 | 5920 | 70–84 physical and 75–84 of fire |
| act 3 in Normal, level 15 | Fire Bolt 6 | none | 10–13 of fire |
| act 5 in Normal, level 28, Broad Sword | Bash 8 | 666 | 88–120 |
| act 5 in Hell, level 80, Cryptic Sword and Colossus Blade | Frenzy 13 | 6049 with each sword | 297–639 and 387–585 |

### Passive skills in the statistics

A passive skill changes some statistics of the character. This rule gives the value **with the skills** of each of them. What the application shows is in [`RG-PERS-03`](functional-specification.md#rg-pers-03).

#### Passive skills that count

A skill counts when all these conditions are met:

| Condition | Source |
|---|---|
| it is a passive skill | `skills.txt`, column `passive` = 1 |
| it asks for no type of weapon. A skill that asks for a type counts only as a [mastery of a weapon](#mastery-of-a-weapon) | `skills.txt`, column `passiveitype` empty |
| its level is 1 or more, with the items of the weapon set. [Warmth](#warmth-counts-the-invested-points-only) needs an invested point | the [level of the skill](#level-of-a-skill-of-the-class). Confirmed by a capture of the game (below), except for Warmth without an invested point: deduced, to check |
| the character has it from its class, or from an item | [skills from items outside the class](#skills-from-items-outside-the-class). Deduced from the game, to check |

- A skill without a point invested counts as soon as the items raise it to level 1. A capture of the game confirms it. Ilda has no point in Fire Mastery nor in Cold Mastery. The game shows what Fire Mastery gives at level 11 and what Cold Mastery gives at level 10.
- Blade Mastery, Axe Mastery and Mace Mastery also have the column `aura` at 1. They ask for a type of weapon, so they do not count here. See [Mastery of a weapon](#mastery-of-a-weapon).
- The level can change with the weapon set. So the values with the skills are computed for each weapon set.

#### What each passive skill gives

The [formula](#formulas-of-a-skill) of each statistic gives its value, at the level of the skill with the items. [Warmth](#warmth-counts-the-invested-points-only) is the exception. Source: `skills.txt`, columns `passivestat…`, `passivecalc…` and `Param…`. Both kinds of game have the same values.

| Skill | Class | Statistic | Formula and parameters | What it changes |
|---|---|---|---|---|
| Increased Stamina | Barbarian | `skill_passive_staminapercent` (maximum stamina, in percent) | `ln12`: 30, 15 | the maximum stamina |
| Natural Resistance | Barbarian | `fireresist`, `coldresist`, `lightresist`, `poisonresist` | `dm12`: 0, 80 | the four resistances |
| Iron Skin | Barbarian | `skill_armor_percent` (defense, in percent) | `ln12`: 30, 10 | the defense |
| Penetrate | Amazon | `item_tohit_percent` (attack rating, in percent) | `ln12`: 35, 10 | the attack rating |
| Warmth | Sorceress | `manarecoverybonus` (mana regeneration) | `ln12`: 30, 12 | a line of the [advanced statistics](#advanced-statistics) |
| Fire Mastery | Sorceress | `passive_fire_mastery` (fire skill damage) | `ln12`: 30, 7 | a line of the advanced statistics, and the [fire damage](#percent-of-an-element) of the items |
| Lightning Mastery | Sorceress | `passive_ltng_mastery` (lightning skill damage) | `ln12`: 50, 12 | a line of the advanced statistics, and the [lightning damage](#percent-of-an-element) of the items |
| Cold Mastery | Sorceress | `passive_cold_pierce` (cold resistance of the enemy) | `ln12`: 20, 5 | a line of the advanced statistics. It raises no damage |

#### How they add up

| Value | What the skill adds | Source |
|---|---|---|
| maximum stamina | its percent of the stamina of the save and of the flat bonus of the items | `itemstatcost.txt`, `op` 1 of `skill_passive_staminapercent` towards `maxstamina`. Confirmed by a capture of the game (Picsou) |
| resistances | its points, to those of the items | confirmed by a capture of the game (Picsou) |
| defense | its percent of the whole defense with the items | confirmed by a capture of the game (Picsou). No table gives it |
| attack rating | its percent, to the percent of the items | confirmed by a capture of the game (Valhara). Her items give no percent, so the sum of the percents of Penetrate and of the items is to check. For a [mastery](#mastery-of-a-weapon), the sum is confirmed (Eikrop) |
| advanced statistics | its value, to the sum of the items, in the same line | confirmed by a capture of the game (Ilda) for the three masteries and for [Warmth](#warmth-counts-the-invested-points-only) |
| fire damage, lightning damage | its percent, to the percents of the items | confirmed by a [capture of the game](#percent-of-an-element) (Ilda). The sum of the two percents is confirmed for the lightning by the [capture of Azula](#percent-of-the-element-of-an-aura). It is to check for the fire |

- **Maximum stamina**: `(stamina of the save + maxstamina of the items) × (100 + percent) / 100`. The vitality of the items also gives stamina. This stamina is added after, without the percent. The whole is rounded down once. The items have no such percent. Their `item_maxhp_percent` and `item_maxmana_percent` have the `op` 11. They have [their own rules](#life-mana-and-stamina).
- **Resistances**: the penalty of the difficulty and the maximum then apply, as in [Resistances](#resistances).
- **Defense**: `floor(defense with the items × (100 + percent) / 100)`. The [defense with the items](#defense-of-the-character) includes the flat defense and the dexterity. It is already a whole number.
- **Attack rating**: the sum of the percents multiplies the whole once. The result is rounded down.
- **Advanced statistics**: a statistic that no item gives has a line with the skill alone.

#### Warmth counts the invested points only

The mana regeneration of Warmth (`manarecoverybonus`) comes from the invested points only. The levels that the items add do not count for it.

| Character, weapon set I | Points in Warmth | Level with the items | Warmth gives | Items | Shown by the game |
|---|---|---|---|---|---|
| Ilda | 1 | 10 | 30 | 45 % | 75 % |
| Azula | 5 | 11 | 30 + 4 × 12 = 78 | 7 % | 85 % |

| Rule | Source |
|---|---|
| only the invested points count | the two captures of the Advanced Stats screen above |
| the three masteries of the Sorceress and the other passive skills count their full level | the capture of Ilda for the masteries. The captures of Picsou for three passive skills. The others are deduced |
| without an invested point, Warmth gives nothing, even when the items raise its level | deduced. To check |
| Battle Command does not raise the mana regeneration of Warmth | deduced: it adds levels, not points. To check |

- **Reason.** The reason is not known. Warmth and the masteries have the same `passive`, the same formula `ln12` and no `passiveitype`. The column `InTown` of `skills.txt` is 1 for Warmth. Among the passive skills, it is 1 for Pierce too. Nothing shows that this column plays a part.
- **Detail.** The line of Warmth shows the invested points as its level.
- **Skills tab.** It shows the full level of Warmth, with the items.
- **Synergies.** They do not change. The other skills already count the invested points of Warmth.

#### Lines of the detail with the skills

The lines are those of the value with the items, with one line per skill. This line has the name of the skill and its level. Its place depends on the value:

| Value | Place of the line of the skill |
|---|---|
| maximum stamina | after the items and the sets |
| resistance | after the items and the sets, before the penalty and the cap |
| maximum resistance | after the items and the sets, before the cap |
| maximum life and mana | after the percent of the items |
| defense | after the dexterity |
| attack rating | after the percent of the items |
| physical damage | after the percent of the items |
| elemental damage | after the percent of the items |
| advanced statistic | after the items and the sets |

The lines share the points of the value with the skills ([Whole points of the parts](#whole-points-of-the-parts)). So a line can be 1 above or below the same line of the value with the items. For the defense, only the lines of the skills share points.

A value that no skill changes has no value with the skills. A resistance that is already at its maximum has one. Its detail shows the points of the skill. The line of the cap then takes more points off.

A skill can raise the maximum resistance alone. The maximum without the skill can hold a resistance back. This resistance then has a value with the skills. Its detail has no line of the skill. The line of the cap takes fewer points off.

A resistance to an element has its values with the skills for the three difficulties together. A change in one difficulty is enough. In the two others, the values can then be the same as with the items.

#### Lines of the passive skills

Some passive skills have an effect that no value of the sheet shows. The chance to dodge is an example. The application lists these skills. Each one has its level and the lines of its effect. The sheet shows these effects nowhere else.

The chances of critical strike and of pierce are not in these lines. The items give such chances too. So the application groups the chances of the skills with those of the items: see [Critical strike and pierce](#critical-strike-and-pierce). A skill that gives nothing else is not in the list.

The speed of Increased Speed is not in these lines either. It is in the [speeds of the skills](#speeds-of-the-skills).

**Which skills count.** The conditions are those of the [passive skills that count](#passive-skills-that-count). A skill that asks for a type of weapon has one more condition.

| Skill | Weapon | Source |
|---|---|---|
| a skill with an empty `passiveitype` | any weapon, or none | `skills.txt` |
| a mastery, Throwing Mastery, Levitation Mastery | a weapon of the type `passiveitype`, in either hand | `skills.txt`, `itemtypes.txt` |
| Weapon Block | a claw (`h2h`) in each hand | `skills.txt`, description of the skill in the game |

**One hand is enough for a mastery.** No table says it. It is a choice of the application, to check.

**Critical Strike and Pierce count with any weapon.** Their `passiveitype` is empty. Their columns `itypea1` and `itypea2` still name weapons:

- Critical Strike: `spea` (spears) and `miss` (missile weapons);
- Pierce: `miss`.

Penetrate has the same two types as Critical Strike, and the application counts it with any weapon too. It is a choice of the application, to check with an Amazon who holds another weapon.

**Weapon Block asks for two claws.** This is to check. Two sources say it:

- The columns `itypea1` and `itypeb1` of `skills.txt` name the weapons of the two hands. Both are `h2h` for Weapon Block. Claw Mastery only has `itypea1`.
- The description of the skill in the game says "dual claw class weapons".

**Weapons and weapon sets:**

- The character must be able to use the weapon.
- The application computes the list for each weapon set. The levels and the weapons can change with the set.
- A Warlock can need the lower requirements of Levitation Mastery to use his weapon. The application then sees no usable weapon. So Levitation Mastery has no line. This is to check.

**What each skill gives.** The [formula](#formulas-of-a-skill) of the statistic gives the value. It uses the level of the skill with the items. Both kinds of game have the same values. Levitation Mastery only exists in Reign of the Warlock.

| Source | What it gives |
|---|---|
| `skills.txt` | the statistic, its formula and its parameters |
| `skilldesc.txt` | the text |

The texts of the table are examples: level 15 for Critical Strike, 8 for Pierce, 7 for Dodge, Avoid, Evade, Weapon Block and Claw Mastery, 6 for the skills of the Barbarian, 1 for Levitation Mastery.

| Skill | Class | Statistic | Formula and parameters | Text of the game, or grouped chance |
|---|---|---|---|---|
| Critical Strike | Amazon | `passive_critical_strike` (chance to deal double damage) | `dm12`: 5, 80 | grouped chance: 63 % |
| Dodge | Amazon | `passive_dodge` (chance to dodge a melee attack, while attacking or standing still) | `dm12`: 10, 65 | "42% chance" |
| Avoid | Amazon | `passive_avoid` (chance to dodge a missile, while attacking or standing still) | `dm12`: 15, 75 | "50% chance" |
| Evade | Amazon | `passive_evade` (chance to dodge an attack or a missile, while walking or running) | `dm12`: 10, 65 | "42% chance" |
| Pierce | Amazon | `skill_pierce` (chance that a missile passes through its target) | `dm12`: 10, 100 | grouped chance: 65 % |
| Increased Speed | Barbarian | `velocitypercent` (speed of movement) | `dm12`: 7, 50 | [line of speed](#speeds-of-the-skills): 30 % |
| Weapon Block | Assassin | `passive_weaponblock` (chance to block) | `dm12`: 20, 65 | "46% chance" |
| Blade Mastery, Axe Mastery, Mace Mastery, Pole Arm Mastery, Spear Mastery | Barbarian | `passive_mastery_melee_crit` (critical chance with the weapon) | `dm56`: 0, 35 | grouped chance: 19 % |
| Claw Mastery | Assassin | `passive_mastery_melee_crit` | `dm56`: 0, 25 | grouped chance: 14 % |
| Throwing Mastery | Barbarian | `passive_mastery_throw_crit` (critical chance of a thrown weapon) | `dm56`: 0, 35 | grouped chance: 19 % |
| Throwing Mastery | Barbarian | `skill_pierce` | `dm78`: 0, 55 | grouped chance: 30 % |
| Throwing Mastery | Barbarian | `passive_mastery_noconsume` (chance that a throw uses no weapon of the stack) | `dm91`: 0, 66 | "36% Chance to not consume Quantity" |
| Throwing Mastery | Barbarian | `passive_mastery_replenish_oncrit` (a critical hit gives a weapon back to the stack) | `pa11`: 1 | "Replenish Quantity on Critical Strike" |
| Levitation Mastery | Warlock | `passive_mastery_melee_crit` | `dm12`: 0, 35 | grouped chance: 5 % |
| Levitation Mastery | Warlock | `passive_mastery_item_req_percent` (requirements of the weapon) | `-1*min(ln78,50)`: 2, 2 | "Weapon Requirements -2%" |

- **What the game confirms.** The tooltips of Valhara give the values of Critical Strike 15, Dodge 7, Avoid 7 and Evade 7. The card of [Dreadfang](#required-strength-and-dexterity) confirms the −2 % of Levitation Mastery. The other values are to check.
- **Grouped chance.** The value is not in the lines of the skill. It is a source of a [grouped chance](#critical-strike-and-pierce).
- **Left out of the lines.** The attack rating and the damage of a mastery are in the statistics. Those of Throwing Mastery only count for a [skill that throws a weapon](#thrown-weapons).
- **Text.** It is the line of the description of the skill in the game, in the item language. Its columns are `desctexta1` to `desctexta6` of `skilldesc.txt`. The text "42% chance" does not say what the chance is. The name of the skill is beside it.
- **Value of 0.** It gives no line. A skill without a line is not listed.
- **Order of the skills.** The skills of the class come first, in the order of `skills.txt`. The skills that the items give come after.
- **Order of the lines of a skill.** It goes from the last line of `skilldesc.txt` to the first. The order of the game is to check on Throwing Mastery.
- **Mercenary.** It has no such line. Iron Skin is the [only passive skill](#passive-skill-of-the-mercenary) of `hireling.txt`. The defense counts it.

Examples, with the items of each weapon set:

| Character | Weapon set | Skills and lines |
|---|---|---|
| Valhara | I and II | Dodge 7: 42 %. Avoid 7: 50 %. Evade 7: 42 % |
| Picsou | I and II | none |
| Anjali | I, no weapon | none |
| Anjali | II, two claws | Weapon Block 7: 46 % |

##### Critical strike and pierce

A passive skill and an item can give the same chance. The application then groups them in one line, for each weapon set of the character. The line also exists when only the skill gives the chance. It replaces the line of the skill. It replaces the line of the items too, with one exception: see **No double** below.

These rules are a choice of the application. No table gives them.

**What the game shows.** The Advanced Stats screen gives the part of the items alone. It gives no total with the skills. Valhara shows it, with weapon set I:

| Line of the game | Source | Skill that the line leaves out | Total of the application |
|---|---|---|---|
| Deadly Strike 33 % | Highlord's Wrath | Critical Strike 15: 63 % | 75 % |
| Piercing Attack 33 % | Razortail | Pierce 8: 65 % | 98 % |

So the successive rolls and the sum of the pierce cannot be read on this screen. The game does not confirm the two totals. The application computes them.

**The lines.** Their order is that of the table. Both kinds of game have the same rules.

| Line | When it exists | Text of the game |
|---|---|---|
| critical strike | a skill gives `passive_critical_strike` or `passive_mastery_melee_crit`. Two weapons whose chances differ [have one line each](#two-weapons-and-critical-strike) | "75% Chance of Critical Strike" |
| critical strike of a thrown weapon | a skill gives `passive_mastery_throw_crit` (Throwing Mastery) | the same text |
| pierce | a skill gives `skill_pierce` | "98% Chance to Pierce" |

The texts are in `skilldesc.txt`, in the description of the masteries of the Barbarian. Their keys are `eskillincasemasteryX` and `StrSkillPiercingChance`.

**The rolls.** Successive rolls decide a critical strike. A roll only counts when the ones before it failed. The pierce has a single roll.

| Line | Roll 1 | Roll 2 | Roll 3 |
|---|---|---|---|
| critical strike | Critical Strike (`passive_critical_strike`) | the mastery of the weapon, or Levitation Mastery (`passive_mastery_melee_crit`) | Deadly Strike of the items (`item_deadlystrike`) |
| critical strike of a thrown weapon | Critical Strike (`passive_critical_strike`) | Throwing Mastery (`passive_mastery_throw_crit`) | Deadly Strike of the items (`item_deadlystrike`) |
| pierce | the skills (`skill_pierce`) and the items (`item_pierce`) | none | none |

- A roll that nothing gives is left out.
- The chance of a roll is the sum of its sources, at most 100. The line of the cap takes off what is above 100.
- The chance of the items is the value of their [advanced statistic](#advanced-statistics). So a Deadly Strike per level (`item_deadlystrike_perlevel`) counts. With two weapons, each weapon [has its own chance](#two-weapons-and-critical-strike).
- Throwing Mastery only counts for the throws. Its chance is never in the same line as the mastery of the weapon in the hand. The Deadly Strike of the items is in both lines.

**Computation:**

- the chance after the roll n is `100 − (100 − roll 1) × … × (100 − roll n) / 100^(n−1)`, rounded down;
- the whole chance is the chance after the last roll;
- the part of a roll is the chance after this roll minus the chance after the previous roll. So the parts add up to the whole chance.

| Character | Weapon set | Line | Computation |
|---|---|---|---|
| Valhara | I and II | critical strike 75 % | Critical Strike 63 %, then 33 % of the 37 % left: 75.21. The parts are 63 and 12 |
| Valhara | I and II | pierce 98 % | Pierce 65 + items 33 |
| Lydia | I and II | critical strike 51 % | Critical Strike 25 %, then 35 % of the 75 % left: 51.25. The parts are 25 and 26 |
| Lydia | I and II | pierce 75 % | Pierce 42 + items 33 |
| Picsou | I, two swords | critical strike 35 % for Grief, 19 % for the [other sword](#two-weapons-and-critical-strike) | Grief: Blade Mastery 19 %, then 20 % of the 81 % left: 35.2. The parts are 19 and 16 |
| Picsou | II, two wands | none | Blade Mastery does not count without a blade |
| Anjali | II, two claws | critical strike 14 % | Claw Mastery alone |

**No double.** A line that exists replaces the others for this weapon set. With two weapons, only the chance [of the right hand](#two-weapons-and-critical-strike) replaces them:

| Line | What leaves the sheet |
|---|---|
| critical strike | the line Deadly Strike of the advanced statistics |
| critical strike of a thrown weapon | nothing |
| pierce | the line Piercing Attack of the advanced statistics |

- Without such a skill, the line of the items stays in the advanced statistics. Example: Qarom, a Paladin, keeps his Deadly Strike of 15 %.
- With Throwing Mastery alone, the line Deadly Strike of the items stays. The line of the thrown weapon counts this chance too. But this chance also acts on the hits in the hand. No other line shows it for these hits.
- The mercenary has no such line. The advanced statistics keep the lines of its items.

###### Two weapons and critical strike

A hit uses one weapon. So each weapon has its own chances. The masteries of two weapons never add up. This is deduced: the game shows no total with the skills.

Each weapon counts:

- the skills that ask for no weapon, such as Critical Strike;
- its own mastery;
- its own Deadly Strike or pierce;
- the Deadly Strike or the pierce of the other items, the charms and the sets, without the other weapon.

The source of the last two points is the guide [Attack Modifiers](https://maxroll.gg/d2/resources/attack-modifiers) of Maxroll. It says that a percent of the weapon of the left hand only applies when this weapon hits. This is not checked in the game.

| Chances of the two weapons | Lines |
|---|---|
| different values | one per weapon: the right hand, then the left hand. Each line names its weapon |
| the same value, by different masteries, such as a sword and an axe | one per weapon |
| the same value, by the same skills | one, without the name of a weapon. Its detail shows the items of the right hand |
| only one weapon has the chance | one, with the name of this weapon |

The four cases apply to the critical strike, to the critical strike of a thrown weapon and to the pierce. The next table tells when a weapon has each chance:

| Line | The weapon has it when |
|---|---|
| critical strike | the character has Critical Strike, or a mastery of this weapon |
| critical strike of a thrown weapon | the character has Throwing Mastery, and this weapon can be thrown |
| pierce | a skill gives a pierce that counts for this weapon. That of Throwing Mastery only counts for a weapon that can be thrown |

A mastery that the character does not have counts as no mastery.

**Lines of the items.** The lines Deadly Strike and Piercing Attack of the advanced statistics are [those of the right hand](#what-the-sheet-gives-once). Such a line leaves the sheet only when a chance of the right hand counts it. Example: a Barbarian with Blade Mastery holds a mace in the right hand and a sword in the left hand. Only the sword has the chance of critical strike. The Deadly Strike of the mace keeps its line. This is a choice of the application.

**Limit.** A weapon of the left hand without such a skill has no line. Its own Deadly Strike is then not on the sheet.

Example: a Barbarian holds a sword in the right hand and an axe in the left hand. An amulet gives 20 % of Deadly Strike.

| Weapon | Mastery | Computation | Line |
|---|---|---|---|
| sword | Blade Mastery 6: 19 % | 19 %, then 20 % of the 81 % left: 35.2. The parts are 19 and 16 | 35 % |
| axe | Axe Mastery 12: 25 % | 25 %, then 20 % of the 75 % left: 40. The parts are 25 and 15 | 40 % |

Example with one mastery: Picsou holds two swords with weapon set I. Grief gives 20 % of Deadly Strike. The Phase Blade gives none.

| Weapon | Computation | Line |
|---|---|---|
| right hand: Grief | 19 %, then 20 % of the 81 % left: 35.2 | 35 % |
| left hand: Phase Blade | 19 % | 19 % |

#### What the passive skills do not change

These skills change no value of the sheet. The first two rows have [lines of their own](#lines-of-the-passive-skills), or a [chance grouped with that of the items](#critical-strike-and-pierce).

| Left out | Why |
|---|---|
| Critical Strike, Dodge, Avoid, Evade, Pierce (Amazon), Weapon Block (Assassin), Throwing Mastery (Barbarian) | the table gives them chances. The attack rating and the damage do not count these chances |
| Increased Speed (Barbarian) | it gives `velocitypercent` (speed of movement), not `item_fastermovevelocity` (faster run/walk of the items). This speed has a [line of its own](#speeds-of-the-skills) |
| Summon Resist (Necromancer), Blood Oath (Warlock) | they give a resistance to the summoned monsters, not to the character |
| Skeleton Mastery, Golem Mastery (Necromancer), Lycanthropy (Druid, `Shape Shifting` in `skills.txt`), Demonic Mastery, Enhanced Entropy (Warlock) | the table gives no passive statistic for them. They act on the summoned monsters, on a shape or on other skills |
| the auras | they are not passive skills. They have [their own rules](#auras-that-act-on-a-character), also when they [are not active](#what-an-aura-gives-when-it-is-not-active) |
| the skills that are cast | they are not passive skills |

Throwing Mastery also gives an attack rating and a damage. They only count for a [skill that throws a weapon](#thrown-weapons).

#### Passive skill of the mercenary

The mercenary keeps the passive skill of its type active. Its values with the skills count it.

- **Which skill.** Iron Skin is the only passive skill in `hireling.txt`. It is the `Skill2` of the Barbarian with two swords (`1hs`, types 36, 37 and 38). No other column of skill holds a passive skill. This is true in both kinds of game.
- **Level.** It is the [level of the variant skill](#level-of-the-variant-skill), with the items of the mercenary.
- **What it gives.** It raises the whole defense in percent, as for a character. The formula is the one of the [table above](#what-each-passive-skill-gives).
- **With the auras.** It counts with every choice of auras. Its percent and the one of Defiance [add up](#how-an-active-aura-changes-a-value).

Example: a Barbarian of type 38 at level 92, without items.

| Step | Computation | Result |
|---|---|---|
| Defense | 1332 + 12 × 35 + 144 / 4 | 1788 |
| Level of Iron Skin | 12 + 12 × 6 / 32 | 14 |
| Percent | 30 + 13 × 10 | 160 % |
| Defense with Iron Skin | 1788 × 260 / 100 | 4648 |

| Rule | Source |
|---|---|
| the skill and its level | `hireling.txt`, columns `Skill2`, `Level2` and `LvlPerLvl2` |
| a bonus to all skills raises the level | confirmed by the game |
| the percent applies to the whole defense | confirmed by the game for a character and for the mercenary |

**How it was checked in the game.** The mercenary is a Barbarian of type 38 at level 91. It has 142 dexterity. Its Iron Skin is at level 14. This level gives 160 %.

| Items | Place | Defense with the items | Defense shown by the game | Computation |
|---|---|---|---|---|
| none | in town and out of town | 1752 | 4555 | (1332 + 11 × 35 + 142 / 4) × 260 / 100 |
| one armour of defense 753 | in town | 2505 | 6513 | (1752 + 753) × 260 / 100 |
| the same armour, a helm of defense 184 and two swords | in town | 2689 | 6991 | (1752 + 753 + 184) × 260 / 100 |

**With a bonus to all skills.** This bonus raises the level of Iron Skin. The game confirms it on the same Barbarian. It wears the same armour, the two swords and one of these helms:

| Helm | Iron Skin | Defense with the items | Defense shown by the game |
|---|---|---|---|
| Wormskull, defense 34 | level 14: 160 % | 1752 + 753 + 34 = 2539 | 6601 |
| Hellwarden's Will, defense 247, +1 to all skills | level 15: 170 % | 1752 + 753 + 247 = 2752 | 7430 |
| Harlequin Crest, defense 141, +2 to all skills, +2 to the dexterity | level 16: 180 % | 1753 + 753 + 141 = 2647 | 7411 |

So the percent raises the base defense, the part of the dexterity and the defense of the items. The passive skill also counts in town.

#### Examples of values with the skills

A "yes" means that a capture of the game shows the value. The captures show the Character screen and the Advanced Stats screen, in Hell. The other values follow from the same rules.

| Character | Skill and level | With the items | With the skills | Shown by the game |
|---|---|---|---|---|
| Lydia, both weapon sets | Penetrate 2: 35 + 10 = 45 % | attack rating 1048 | 1048 × 145 / 100 = 1519 | not checked |
| Valhara, weapon set I | Penetrate 8: 35 + 7 × 10 = 105 % | attack rating 2657 | 2657 × 205 / 100 = 5446 | yes |
| Ilda, weapon set I | Warmth, 1 [invested point](#warmth-counts-the-invested-points-only): 30 | mana regeneration 45 % | 75 % | yes |
| Azula, weapon set I | Warmth, 5 invested points: 30 + 4 × 12 = 78 | mana regeneration 7 % | 85 % | yes |
| Ilda, weapon set I | Fire Mastery 11, without a point: 30 + 10 × 7 | no line | +100 % | yes |
| Ilda, weapon set I | Lightning Mastery 29: 50 + 28 × 12 | no line | +386 % | yes |
| Ilda, weapon set I | Cold Mastery 10, without a point: 20 + 9 × 5 | no line | −65 % | yes |
| Ilda, weapon set I | Fire Mastery 11 and Lightning Mastery 29 | damage 54–185 | 74–449 | yes |
| Picsou, weapon set I | Natural Resistance 6: 80 × 55 / 100 = 44 | cold resistance 75 in Normal, 48 in Nightmare, −12 in Hell | 75, 75 and 32. The maximum is 75 | yes, in Hell |
| Picsou, weapon set II | Natural Resistance 8: 80 × 62 / 100 = 49 | in Hell: 28 to fire, 8 to cold, −13 to lightning and to poison | 77, 57, 36 and 36. The maximum of fire is 85 | yes |
| Picsou, weapon set I | Iron Skin 6: 30 + 5 × 10 = 80 % | defense 197 | 197 × 180 / 100 = 354 | yes |
| Picsou, weapon set II | Iron Skin 8: 30 + 7 × 10 = 100 % | defense 197 | 197 × 200 / 100 = 394 | yes |
| Picsou, weapon set I | Increased Stamina 6: 30 + 5 × 15 = 105 % | stamina 526: 468 in the save, 40 from the items, 18 from their vitality | 508 × 205 / 100 + 18 = 1059 | yes |
| Picsou, weapon set II | Increased Stamina 8: 30 + 7 × 15 = 135 % | stamina 526 | 508 × 235 / 100 + 18 = 1211 | yes |

### Auras that act on a character

An aura is a skill. The one who has it is its **bearer**. The aura acts on those around its bearer. This rule tells which auras can act on a character and [on its mercenary](#auras-that-act-on-the-mercenary). It also tells what each one gives. The values with the skills count the auras of the current choice. The application starts from the [default choice](#auras-counted-by-default).

#### Where the auras come from

| Origin | Which auras | Level | Bearer |
|---|---|---|---|
| the character | a skill that it has at level 1 or more: a skill of its class, or a [skill from an item](#skills-from-items-outside-the-class) | the [level of the skill](#level-of-a-skill-of-the-class) with the items of the weapon set | the character |
| the items of the character | the [auras of its items](#item-auras) | the level of the statistic | the character |
| the mercenary | the skill of its type (`Skill2` of `hireling.txt`), when it is an aura | the level of its type at its level (`Level2`, `LvlPerLvl2`), raised by its items | the mercenary |
| the items of the mercenary | the [auras of its items](#item-auras-of-the-mercenary) | the level of the statistic | the mercenary |

- Only the items of the chosen weapon set count. An aura on a weapon of the other set is left out.
- The [other skills of a mercenary](#skills-of-the-mercenary) are `Skill1` and `Skill3` to `Skill6` of `hireling.txt`. None of them is an aura.
- The aura of the character itself is active when [one of its buttons holds it](#aura-of-the-buttons).
- An aura that only an item gives as a skill counts too, without an invested point. Example: a scepter with +3 to Concentration gives Concentration at level 3 to a Paladin who has no point in it. This is a choice of the application.
- Some auras change nothing on one of the two sheets. See [On whom an aura has an effect](#on-whom-an-aura-has-an-effect).
- The aura of a dead mercenary is in the list. It counts like that of a living one. The auras of its items too. This is a choice of the application.

#### Auras that help

There are two kinds of auras. Some help their bearer and its allies. The others act on the enemies. Two columns of `skills.txt` tell the two kinds apart:

| Column | What it holds | For an aura that helps |
|---|---|---|
| `srvdofunc` | the function of the game that applies the skill | 65 |
| `aurafilter` | bits that tell whom the aura reaches | the bit 65536 is present |

The two columns agree for every aura. Their meaning is deduced from the tables, to check in the game.

| Auras | Whom they reach |
|---|---|
| Might, Prayer, Resist Fire, Thorns, Defiance, Resist Cold, Blessed Aim, Cleansing, Resist Lightning, Concentration, Vigor, Meditation, Fanaticism, Salvation | the bearer and its allies |
| the spirits of the Druid: Barbs, Wolverine, Oak Sage | the bearer and its allies |
| Tainted Resist Fire, HeraldThorns | the bearer and its allies |
| Holy Fire, Holy Freeze, Holy Shock, Sanctuary, Conviction | the enemies |
| Redemption | neither the bearer nor its allies |

- In the game, Redemption acts on the corpses. No table says it. To check in the game.
- No origin above gives the spirits of the Druid, Tainted Resist Fire or HeraldThorns.
- Tainted Resist Fire and HeraldThorns exist only in Reign of the Warlock.

The table above does not hold every row of `skills.txt` with `aura` at 1. The table below holds the other rows. None of them has the bit 65536. No origin above gives them as an aura.

| Rows | Whom they reach |
|---|---|
| MonHolyFreeze, MonHolyFire, MonHolyShock (365, 368, 369), auras of monsters | the enemies of the monster |
| Talic's Fire Pierce, Madawc's Lightning Pierce, Korlic's Cold Pierce (423, 424, 425), only in Reign of the Warlock | the enemies |
| Blade Mastery, Axe Mastery, Mace Mastery (127, 128, 129) | the Barbarian alone |

- Talic's Fire Pierce, Madawc's Lightning Pierce and Korlic's Cold Pierce lower a resistance.
- Blade Mastery, Axe Mastery and Mace Mastery are [passive skills](#passive-skills-in-the-statistics). Their `srvdofunc` and their `aurafilter` are empty.

#### What an aura gives

`skills.txt` holds two groups of statistics for an aura:

| Columns | When they count | Who gets them |
|---|---|---|
| `aurastat…`, `aurastatcalc…` | while the aura is active, when the aura helps | the bearer and its allies |
| `passivestat…`, `passivecalc…`, with an empty `passivestate` | while the aura is active | the bearer alone |
| `passivestat…`, `passivecalc…`, with a `passivestate` | while the aura [is not active](#what-an-aura-gives-when-it-is-not-active) | the one who has points in the skill |

What supports each line:

- The last line is checked in the game.
- The first line is checked in the game for the damage of Might, of Concentration and of Fanaticism. See [What the game confirms for the auras](#what-the-game-confirms-for-the-auras). It is checked too for the defense of Defiance and for the stamina of Vigor. Its other statistics are deduced from the tables. The [examples](#examples-of-auras) name the values that the game confirms.
- The second line is checked in the game for the damage of Fanaticism. The damage that Holy Fire adds to the attacks is [checked in the game](#what-the-game-confirms-for-holy-fire). So are the damages that Holy Freeze and Holy Shock add. See [the captures of Clood](#what-the-game-confirms-for-the-auras).

- **Holy Fire, Holy Freeze and Holy Shock.** They act on the enemies. They also add elemental damage to the attacks of their bearer. So they count for a character that bears them. Only this damage counts. When a mercenary bears one of them, it gives nothing to the character.
- **Fanaticism.** Its damage is in both groups. The description of the skill (`skilldesc.txt`) gives a damage for the bearer. The party gets half of it. So the bearer gets its own damage alone, not the sum of both. Checked in the game at level 1: Valhara gets 50 %, and her mercenary gets 25 %.
- **Points in other skills.** A formula can ask for the points of the character in another skill. A skill without a point counts as 0. A mercenary has no points. So every other skill counts as 0 for its auras.
- **An item that gives an aura to a Paladin.** The points of the Paladin in the synergies count for this aura. To check in the game.

#### Statistics that count

Only the statistics that have a value on the character sheet count. An aura that gives none of them is not in the list. This is a choice of the application.

Some auras help, but no [origin](#where-the-auras-come-from) gives them. A star marks them.

| Statistic | Auras |
|---|---|
| `damagepercent`, the damage in percent | Might, Concentration, Fanaticism, Wolverine * |
| `item_tohit_percent`, the attack rating in percent | Blessed Aim, Fanaticism, Wolverine * |
| `skill_armor_percent`, the defense in percent | Defiance |
| `fireresist`, `coldresist`, `lightresist`, the resistances | Resist Fire, Resist Cold, Resist Lightning, Salvation, Tainted Resist Fire * |
| `maxfireresist`, `maxcoldresist`, `maxlightresist`, the maximum resistances | Resist Fire, Resist Cold, Resist Lightning |
| `skill_staminapercent`, the maximum stamina in percent | Vigor |
| `staminarecoverybonus`, the stamina recovery | Vigor |
| `manarecoverybonus`, the mana regeneration | Meditation |
| `velocitypercent`, the [speed of movement](#speeds-of-the-skills) | Vigor |
| `attackrate`, the [attack speed](#speeds-of-the-skills) | Fanaticism |
| `item_attackertakesdamage`, the damage returned | Thorns, Barbs *, HeraldThorns * |
| `firemindam`, `firemaxdam`, `coldmindam`, `coldmaxdam`, `lightmindam`, `lightmaxdam`, the elemental damage | Holy Fire, Holy Freeze, Holy Shock, for their bearer |

What is left out:

| Statistic | Auras | Why |
|---|---|---|
| `hitpoints`, the life of each pulse | Prayer, Cleansing, Meditation | it is not a number of the sheet |
| `thorns_percent`, the damage returned in percent | Thorns | the sheet has no value for it |
| `skill_concentration`, the chance of an attack that cannot be interrupted | Concentration | the sheet has no value for it |
| `item_poisonlengthresist`, the length of the poison | Cleansing | the formula and the description do not agree |
| `item_undeaddamage_percent`, `item_undead_tohit`, `skill_bypass_undead`, against the undead | Sanctuary | the sheet has no value for them |
| `missile_thorns_percent` | HeraldThorns | the sheet has no value for it |
| `item_maxhp_percent`, the maximum life in percent | Oak Sage | no origin gives this aura |

Example for Cleansing at level 1: the formula `100-dm34` gives 61. The description gives 39 %.

So Prayer, Cleansing, Sanctuary, Conviction and Redemption are not in the list of the auras that act on a character.

#### What an aura gives when it is not active

Four auras give a character a statistic when they are not active. In the game, the tooltip of the skill has two words:

- "Passive" is what the aura gives when it is not active;
- "Active" is what the active aura gives.

| Aura | Statistic | Formula |
|---|---|---|
| Blessed Aim | attack rating in percent | 5 % per point |
| Resist Fire, Resist Cold, Resist Lightning | maximum resistance to the element | half the points, rounded down |

- **Points.** Only the points invested count. The items raise the level of the skill, not this part. The formulas say so: they read `blvl`.
- **Without a point.** The aura gives nothing.
- **When the aura is active.** Only what the active aura gives counts. The two parts do not add up. The origin of the active aura does not matter. This last point is a choice of the application.
- **Under another aura.** This part counts.
- **For the mercenary.** This part counts for the character alone, not for its mercenary.
- **Resistance.** The maximum can hold a resistance back. A higher maximum then raises this resistance too. Example: the items and the quests of Qarom give him 100 to the fire in Normal, with his weapon set II. With his maximum of 85, he has 85 instead of 75.
- **Salvation.** It has no such part. The tables and the game agree.

What the tooltips of the game show:

| Character | Skill | Points and level | Active | Passive |
|---|---|---|---|---|
| Baltazar | Blessed Aim | 20, level 20 | +360 % | +100 % |
| Qarom | Resist Fire | 20, level 23 | +135 %, maximum +20 | maximum +10 |
| Qarom | Salvation | 20, level 23 | +110 % | nothing |
| Clood | Resist Fire, Resist Lightning | 6, level 8 | +106 %, maximum +6 | maximum +3 |
| Clood | Resist Fire | 6, level 9 | +110 %, maximum +6 | maximum +3 |
| Clood | Resist Fire | 7, level 9 | +110 %, maximum +7 | maximum +3.5 |
| Clood | Resist Fire | 7, level 10 | +113 %, maximum +7 | maximum +3.5 |
| Clood | Resist Cold | 1, level 1 | +52 %, maximum +1 | maximum +0.5 |

The formulas of the tables give all these values, except the half points. Two facts follow from the lines of Resist Fire:

- The active resistance follows the level with the items. The formula is `dm34` (`aurastatcalc1`).
- The active maximum follows the points invested alone. The formula is `skill('Resist Fire'.blvl)` (`aurastatcalc2`). At level 9, 6 points give 6 and 7 points give 7.

The tooltip writes a half point when the points are odd. The Character screen rounds it down. Checked in the game on Clood, in Normal. He has 7 points in Resist Fire:

| Resist Fire | Fire resistance shown | Maximum |
|---|---|---|
| active, level 9 | 82 % | 75 + 7 |
| not active, under Redemption | 78 %, in gold | 75 + 3 |

In the second line, an amulet gives +26 % and a charm gives +11 %. The gold colour means that the resistance is at its maximum.

| Rule | Source |
|---|---|
| the statistic and its formula | `skills.txt`, columns `passivestat1`, `passivecalc1` and `Param8`. Checked in the game, on the tooltips |
| the part counts when no aura is active | checked in the game: Baltazar has an attack rating of 525 without skills, and 1050 on the Character screen |
| the part counts under another aura, for Resist Fire | checked in the game on Qarom, see below |
| the active aura replaces this part, for Blessed Aim | checked in the game: Baltazar has 2415 with Blessed Aim active |
| the active aura replaces this part, for Resist Fire | checked in the game on Clood, see below |
| the active aura replaces this part, for Resist Cold and Resist Lightning | deduced from Resist Fire: the formulas are the same |

**Resist Fire under another aura.** Qarom has Salvation active, in Hell. The game shows his fire resistance:

| More charms of +11 % fire resistance | Sum | Shown by the game |
|---|---|---|
| none | 70 | 70 % |
| one | 81 | 81 % |
| two | 92 | 85 % |

So his maximum is 85, as in the computation: 75 + 10.

**Resist Fire active.** Clood has Resist Fire active, with 6 points. He carries two more charms of +11 % fire resistance. In Nightmare, his maximum holds his fire resistance back at 81 %. This is 75 + 6. With the 3 of the other part, it would be 84.

#### Several auras

- A character has one aura of its own active at a time. It can be another one with each weapon set. The auras of its items, of its mercenary and of the items of its mercenary act together with it. The last three act together: the game [confirms it](#what-the-game-confirms-for-the-auras).
- The same aura from two origins acts once, at its highest level. Example: Qarom has Might 12 with his weapon set II. His mercenary has Might 16. Only Might 16 acts. Deduced from the game, to check.
- An aura that gives nothing to the character is set aside before the levels are compared. Example: the Holy Freeze of a mercenary never replaces that of the character.
- At the same level, the first origin of this list counts: the character, its items, its mercenary, the items of its mercenary. This is a choice of the application.
- The levels are compared, not the values. Example: a character bears Fanaticism 1. This aura gives it 50 % of damage. An ally bears Fanaticism 2. The character then gets the share of an ally at level 2. This share is lower. To check in the game.
- The same aura on several items of one wearer is one aura. Its [levels add up](#item-auras).
- Different auras add up. Example: Might and Concentration add their percents of damage. [Checked in the game](#what-the-game-confirms-for-the-auras).

#### Auras counted by default

A choice of auras tells which auras are switched on. The application starts from the default choice:

| Origin | Counted by default | Why |
|---|---|---|
| the character | the one of its right button | it has one aura active at a time, [the one that this button holds](#aura-of-the-buttons) |
| the items of the character | yes | an item gives its aura as long as it is worn |
| the mercenary | yes | the mercenary keeps its aura active. A dead mercenary counts too: this is a choice of the application |
| the items of the mercenary | yes | an item gives its aura as long as it is worn |

- The choice is the same for the character and for its mercenary.
- The auras of the items and of the mercenary have the same choice for both weapon sets. An aura can come from one weapon set only. It then counts for this set only. Example: Valhara has Fanaticism with her weapon set II only.
- The aura of the character itself follows the button. It can be another one with each weapon set. To change it, the user asks for another skill on the button.
- This default choice is a choice of the application.
- The default choice gives the values outside town. [In town](#auras-in-town), the game counts fewer auras.
- Another choice of the user replaces the default one for the auras of the three other origins. Only those of this choice then count. The aura of the button counts all the same.

#### Auras in town

In town, the game shows lower values:

| Aura | In town |
|---|---|
| the own aura of the mercenary | usually not active. It starts a moment after the character leaves the town. One capture shows it active in town |
| an aura of the items of the mercenary | it acts on the mercenary. It does not reach the character |

Source: checked in the game on Valhara and her mercenary. The mercenary has Concentration in town, from its runeword Pride. Valhara does not get it. The own aura was also checked on the mercenaries of Lydia and of Qarom: not active. A capture of the mercenary of Eikrop shows [his Might active](#examples-of-skills-of-the-mercenary) in the camp of the Rogues. What keeps it active there is not known. An aura of the items of the character acts in town. The [Holy Shock of Azula](#percent-of-the-element-of-an-aura) shows it in the game. The own aura of a character acts in town too. The [Blessed Hammer of Baltazar](#blessed-hammer-and-concentration), with Concentration, shows it in the game.

The application always shows the values outside town, with the auras of the choice. This is a choice of the application. Another choice of auras gives the values of the town:

- for the character: neither the own aura of the mercenary nor the auras of the items of the mercenary;
- for the mercenary: its own aura is off. The auras of its items stay.

The choice is the same for the character and for its mercenary. An item of the mercenary can give an aura that acts on both. The values of the character in town then need this aura off. The values of the mercenary need it on. So one choice cannot always give the values of the town for both.

#### How an active aura changes a value

An active aura changes a value like a passive skill. The passive skills and the masteries keep their part. The table tells what each statistic of the aura is added to.

| Statistic of the aura | Value | Added to | Source |
|---|---|---|---|
| `item_tohit_percent` | attack rating | the percents of the items, of Penetrate and of the masteries | the same statistic as Penetrate. The game confirms on Valhara that the percents of [Fanaticism and of Penetrate](#what-the-game-confirms-for-the-auras) are added. With a percent of the items or of a mastery, to check. For a hex, the sum with these two percents is [confirmed](#captures-of-the-active-skills) |
| `damagepercent` | physical damage | the percents of the strength, of the dexterity, of the items and of the masteries | [checked in the game](#what-the-game-confirms-for-the-auras), with a mastery too (Eikrop, with Might) |
| `skill_armor_percent` | defense | the percent of Iron Skin | the same statistic as Iron Skin. The game [confirms](#examples-of-auras) the percent of Defiance. Its sum with Iron Skin is to check |
| `fireresist`, `coldresist`, `lightresist` | resistances | the points of the items | the same statistics as Natural Resistance |
| `maxfireresist`, `maxcoldresist`, `maxlightresist` | maximum resistances | 75 and the points of the items | the same statistics as those of the [items](#resistances) |
| `skill_staminapercent` | maximum stamina | the percent of Increased Stamina | `itemstatcost.txt`: `op` 1 towards `maxstamina`, like `skill_passive_staminapercent`. The game [confirms](#examples-of-auras) the percent of Vigor. The sum with Increased Stamina is to check |
| `firemindam`, `firemaxdam`, `coldmindam`, `coldmaxdam`, `lightmindam`, `lightmaxdam` | elemental damage | the damage of the same element of the items | the same statistics as those of the items. The sum of the two damages is checked in the game for the lightning, with the [Holy Shock of Clood](#what-the-game-confirms-for-the-auras). For the fire and the cold, it is to check |
| `staminarecoverybonus`, `manarecoverybonus`, `item_attackertakesdamage` | lines of the [advanced statistics](#advanced-statistics) | the sum of the items | the same statistics as those of the items. The game confirms the stamina recovery of Vigor on Baltazar: 525 %. The others are to check |

How each value is then computed:

- **Attack rating.** The sum of the percents multiplies the whole once. The result is rounded down.
- **Physical damage.** The sum of the percents multiplies the damage once. The result is rounded down. The normal damage comes after.
- **Defense.** The sum of the percents applies to the whole defense with the items. It is rounded down once. Adding the two percents is a choice. The game may multiply them.
- **Resistances.** The penalty of the difficulty and the maximum apply after the points.
- **Maximum resistances.** The maximum stays at most 95.
- **Maximum stamina.** The sum of the percents applies to the stamina of the save and to the flat bonus of the items. The stamina from the vitality of the items is added after.

Particular cases:

- **Bare hands.** The auras also count for a character without a usable weapon. The percents of the auras raise its [damage](#damage-of-the-character) of 1–2. The auras also add their elemental damage.
- **Two weapons.** An aura counts for each of the two weapons, even when one of them gives the aura.
- **Detail.** An aura has its own line, with its name and its level. When two origins give the same aura, only the origin that counts has a line.
- **Mana regeneration of Meditation.** The computation adds it to the value of [Warmth](#warmth-counts-the-invested-points-only). It counts the full level of the aura.
- **Fire, lightning and cold skill damage.** The items can give these three percents. Fire Mastery also gives the fire percent. Lightning Mastery also gives the lightning percent. The cold percent comes from the items only. These percents raise the [damage of the items](#percent-of-an-element). They also raise the damage of Holy Fire, Holy Shock and Holy Freeze, [twice](#percent-of-the-element-of-an-aura). They change nothing for a [mercenary](#elements-of-a-mercenary).

#### Auras that act on the mercenary

The auras that act on the mercenary have the same four [origins](#where-the-auras-come-from). A choice of auras is the same for the character and for its mercenary. An active aura acts on both when it helps both.

| Origin | Who bears the aura | What the mercenary gets |
|---|---|---|
| the mercenary | the mercenary | what a bearer gets |
| the items of the mercenary | the mercenary | what a bearer gets |
| the character | the character | what an ally gets |
| the items of the character | the character | what an ally gets |

- **Weapon set.** The auras of the character depend on the items of its weapon set. So the values of the mercenary depend on this weapon set too.
- **Only for its bearer.** Holy Fire, Holy Freeze and Holy Shock give their elemental damage to their bearer alone. The Holy Freeze of a mercenary gives nothing to the character. The Holy Fire or the Holy Shock of a character gives nothing to its mercenary.
- **Fanaticism of the character.** The mercenary gets the damage that the aura gives to an ally. It does not get the damage of the bearer. [Checked in the game](#what-the-game-confirms-for-the-mercenary).
- **Points of the character.** They count in the formulas of the auras of the character. This also holds for what the mercenary gets. Example: Qarom has 20 points in Resist Fire. They raise the maximum fire resistance of his mercenary by 20. The game [confirms it](#examples-of-skills-of-the-mercenary): 95%. Resist Cold and Resist Lightning do the same for the cold and for the lightning. These two are still to check.
- **Same aura from two origins.** Only one acts. These steps tell which one:
  1. An aura that gives nothing to the mercenary is set aside. Example: a Holy Freeze 20 of the character does not replace the Holy Freeze 16 of the mercenary.
  2. The highest level acts. The levels are compared, not the values, as [for the character](#several-auras).
  3. At the same level, the first origin of this list counts: the mercenary, its items, the character, the items of the character.
- **Other skills.** The [passive skill](#passive-skill-of-the-mercenary) of the mercenary counts too. The skills that it casts do not count.
- **Values.** Each statistic of an aura changes the values of the mercenary as [for the character](#how-an-active-aura-changes-a-value). A mercenary has no mastery.
- **Mana and stamina.** The sheet of a mercenary has neither. So the maximum stamina, the stamina recovery and the mana regeneration of Vigor and Meditation show nothing for it. This is a choice of the application.
- **Two swords.** An aura counts for each sword of a [mercenary with two swords](#two-weapons-of-a-mercenary).
- **Dead mercenary.** Its values are computed in the same way.

Where these rules come from:

| Rule | Source |
|---|---|
| what a bearer and an ally get | deduced from the tables. The game [confirms](#what-the-game-confirms-for-the-mercenary) the damage of Might, of Concentration and of Fanaticism |
| the auras that help only their bearer | deduced from the tables, to check in the game |
| the auras of the character reach its mercenary | [checked in the game](#what-the-game-confirms-for-the-mercenary) with the Fanaticism of the bow of Valhara |
| the highest level acts | deduced from the game, to check |
| one choice of auras for the character and its mercenary | a choice of the application |
| the order of the origins at the same level | a choice of the application |
| the values of a dead mercenary | a choice of the application |
| the weapon set of the character changes the values of its mercenary | follows from the auras of the items of this weapon set. Checked in the game with Valhara |
| an aura changes the values of the mercenary as those of the character | the same statistics of the tables. Checked in the game for the damage. The other values are to check |
| an aura counts for each of two swords | deduced from the game, to check |
| the auras [counted by default](#auras-counted-by-default) | a choice of the application |

#### On whom an aura has an effect

An aura of the items or of the mercenary has an effect on the character when it changes a value of its sheet. It has an effect on the mercenary when it changes a value of the sheet of the mercenary. A change with one of the two weapon sets is enough. The application can then leave out an aura that changes nothing on the sheet shown.

| Aura | Who bears it | Effect on the character | Effect on the mercenary |
|---|---|---|---|
| Holy Fire, Holy Freeze, Holy Shock | the character | yes | no: only the bearer gets the damage |
| Holy Fire, Holy Freeze, Holy Shock | the mercenary | no | yes |
| Meditation | either one | yes | no: the sheet of a mercenary has no mana |
| every other aura of the list | either one | yes | yes |

- Vigor has an effect on the mercenary. It gives it the [speed of movement](#speeds-of-the-skills).
- The game has a second row for Holy Fire, Holy Freeze and Holy Shock. The name of this row starts with `Mon`. These rows follow the same rule.
- An aura that changes nothing on either sheet is not in the list. Example: Conviction.
- Two origins can give the same aura. Only one acts. The other one still has an effect: it acts as soon as the first one is switched off.
- A character without a known mercenary has no sheet for it. No aura then has an effect on the mercenary.
- The choice of auras stays the same for both. An aura without an effect on a sheet changes no value of it.

#### What the game confirms for the auras

Valhara bears Fanaticism 1 with her weapon set II. Her mercenary has Might 18 and Concentration 20. The line of the game is her physical damage plus her fire, cold and lightning damages. These elemental damages are 17–83 together.

| Weapon set | Active auras | Value shown by the game | Computation |
|---|---|---|---|
| I | none, in town | damage 919–6302 | 902–6219, plus 17–83 |
| I | Might and Concentration | damage 1519–10K | 1502–10349, plus 17–83 |
| II | Fanaticism, Might and Concentration | damage 495–2056 | 478–1973, plus 17–83 |
| II | Fanaticism, in town | damage 312–1301 | 295–1218, plus 17–83 |
| II | Fanaticism | attack rating 6632 | 2707 × (100 + 105 of Penetrate + 40) % |

The game shows 10K for the 10432 of the computation.

The [mercenary of Lydia](#bare-hands-of-the-mercenary) and the [mercenary of Valhara](#what-the-game-confirms-for-the-mercenary) confirm the same rules for a mercenary.

**Holy Freeze, Holy Shock and Holy Fire, checked in the game on Clood.** He is a Paladin of level 91 with bare hands, with weapon set II. The table compares the line "Attack Damage" of the game with the damage of the application:

| Active aura | Attack Damage in the game | Application |
|---|---|---|
| none, in town | 2–8 | 2–8 |
| Holy Freeze 3 | 22–33 | 22–33 |
| Holy Shock 22 | 3–1824 | 3–1824 |
| Holy Fire 3 | 31–82 | 31–82 |

- The attack rating is 570 in the four cases.
- The game also has a line for the damage of the aura itself: 4–10 for Holy Freeze, 1–604 for Holy Shock and 4–24 for Holy Fire. These are the values of the [selected aura](#captures-of-the-damage-around-the-bearer).
- The reference save alone does not give the values of Holy Fire. The reason is in [the captures of the damage around the bearer](#captures-of-the-damage-around-the-bearer).

#### Examples of auras

| Character | Aura and level | What it gives |
|---|---|---|
| Baltazar | Concentration 20 | 60 + 19 × 15 = 345 % of damage |
| Baltazar | Blessed Aim 20 | 75 + 19 × 15 = 360 % of attack rating |
| Baltazar | Vigor 20 | 50 + 19 × 25 = 525 % of maximum stamina and of stamina recovery |
| Qarom, weapon set II | Holy Fire 31, with 20 points in Resist Fire and 20 in Salvation | 3088–3823 of fire damage |
| Qarom, weapon set II | Salvation 25 | 50 + 70 × 88 / 100 = 111 to the three resistances |
| Clood | Holy Shock 22, with 6 points in Resist Lightning | 1–1816 of lightning damage |
| Valhara, weapon set II | Fanaticism 1 of her weapon | 40 % of attack rating, 50 % of damage |
| Valhara | Might 18 of her mercenary | 40 + 17 × 10 = 210 % of damage |
| Valhara | Concentration 20 of the Pride of her mercenary | 345 % of damage |
| Lydia | Might 19 of her mercenary | 40 + 18 × 10 = 220 % of damage |
| Picsou | Holy Freeze of his mercenary | nothing to Picsou: it acts on the enemies, and he is not its bearer |
| Ilda | Meditation 12 of the Insight of her mercenary | 300 + 11 × 25 = 575 % of mana regeneration |

These values follow from the tables. The game confirms those of Blessed Aim, of Fanaticism, of Might and of Concentration 20 on Valhara. It also confirms the formula of Holy Fire, [at level 29](#what-the-game-confirms-for-holy-fire), and the Holy Shock 22 of Clood. It confirms the defense of Defiance 1 and the stamina of Vigor 20 on Baltazar. The others are to check in the game.

The next table tells what some of these auras change. Each line names its active auras. It gives the values for these auras. These auras are not always those of the [default choice](#auras-counted-by-default).

| Character | Active auras | With the items | With the auras |
|---|---|---|---|
| Baltazar | Concentration 20 | bare hands 1–2 | 1–2 × (100 + 25 + 345) % = 4–9 |
| Baltazar | Blessed Aim 20 | attack rating 525 | 525 × 460 / 100 = 2415 |
| Baltazar | Defiance 1 | defense 27 | 27 × 170 / 100 = 45 |
| Baltazar | Vigor 20 | stamina 534 | 534 × 625 / 100 = 3337 |
| Zanya, weapon set I | Defiance of her mercenary: 240 % | defense 1568 | 1568 × 340 / 100 = 5331 |
| Eikrud, weapon set I | Defiance of his mercenary: 260 % | defense 1315 | 1315 × 360 / 100 = 4734 |
| Eikrop, weapon set I | Might of his mercenary: 250 % | damage 285–367 | 80–102 × (355 + 250) % + 1–5 = 485–622 |
| Qarom, both weapon sets | Might 16 of his mercenary, stronger than his own | bare hands 2–10 | 1–4 × (100 + 159 + 190) % = 4–17 |
| Qarom, weapon set I | Holy Fire 29 | no fire damage | 2743–3434 |
| Qarom, weapon set II | Holy Fire 31 | no fire damage | 3088–3823 |
| Qarom, weapon set II | Resist Fire 25: 136, and 20 to the maximum | fire resistance 75, 60 and 0 | 95 in the three difficulties |
| Qarom, weapon set I | Resist Fire 23: 135, and 20 to the maximum | in Hell: fire resistance −40 | 95 |
| Qarom, weapon set I | Salvation 23: 110 | in Hell: fire −40, cold −37, lightning −41 | 70, 73 and 69 |
| Clood | Holy Shock 22 | lightning damage 1–6 | 2–1822 |
| Valhara, weapon set I | Might 18 and Concentration 20 | physical damage 902–6219 | 108–744 × (100 + 436 + 300 + 210 + 345) % = 1502–10349 |
| Valhara, weapon set II | Fanaticism 1 | physical damage 279–1150 | 33–136 × (100 + 446 + 300 + 50) % = 295–1218 |
| Valhara, weapon set II | Fanaticism 1, Might 18 and Concentration 20 | physical damage 279–1150 | 33–136 × (100 + 446 + 300 + 605) % = 478–1973 |
| Valhara, weapon set II | Fanaticism 1 | attack rating 2707 | 2707 × (100 + 105 of Penetrate + 40) % = 6632 |
| Lydia | Might 19 of her mercenary | physical damage 1–25 | 1–19 × (100 + 32 + 220) % = 3–66 |
| Ilda, weapon set I | Meditation 12 of the Insight of her mercenary | mana regeneration 45 % | 45 + 30 of Warmth + 575 = 650 % |

The game confirms these lines:

- 2415 for Baltazar with Blessed Aim;
- the defense of 45 for Baltazar with Defiance and his stamina of 3337 with Vigor;
- the defenses of Zanya and of Eikrud with the Defiance of their mercenary;
- the damage of Eikrop with the Might of his mercenary;
- 95 in Hell for Qarom with Resist Fire at level 23 (weapon set I);
- the resistances of Qarom with Salvation;
- the damage of 2743–3434 that Holy Fire 29 adds to the attacks of Qarom, on the tooltip of the skill;
- the damages of Valhara with Might and Concentration;
- the attack rating of 6632 of Valhara;
- the lightning damage of Clood with Holy Shock 22, in his total of 3–1824.

For Valhara and Clood, see [What the game confirms for the auras](#what-the-game-confirms-for-the-auras).

The last table does the same for the mercenaries.

| Mercenary of | Active auras | With its items | With the auras |
|---|---|---|---|
| Lydia | its Might 19 | bare hands 208–232 | 68–76 × (100 + 206 + 220) % = 357–399 |
| Valhara | its Might 18 and the Concentration 20 of its Pride | physical damage 367–720 | 123–241 × (100 + 199 + 210 + 345) % = 1050–2058 |
| Valhara, weapon set II | the same, and Fanaticism 1 of Valhara | physical damage 367–720 | 123–241 × (854 + 25) % = 1081–2118 |
| Valhara, weapon set II | Fanaticism 1 of Valhara | attack rating 9998 | 2506 × (100 + 299 + 40) % = 11001 |
| Qarom, weapon set II | Might 12 of Qarom | bare hands 159–182 | 56–64 × (100 + 185 + 150) % = 243–278 |
| Qarom, weapon set II | Might 12 of Qarom and Might 16 of the mercenary | bare hands 159–182 | 56–64 × (100 + 185 + 190) % = 266–304 |
| Qarom, weapon set II | Resist Fire 25 of Qarom: 136, and 20 to the maximum | in Hell: fire resistance 64 | 95 |
| Baltazar | Defiance 1 of Baltazar | defense 2303 | 2303 × 170 / 100 = 3915 |
| Baltazar | Blessed Aim 20 of Baltazar | attack rating 2332 | 2332 × 460 / 100 = 10727 |
| Baltazar | its Holy Freeze 16 | no cold damage | 125–130 |

The game confirms the damages of the mercenaries of Lydia and of Valhara.

### Skills with a duration

Some skills change the values of the one who uses them for some time. Shout is an example. The save does not tell which ones are active. So the user chooses them:

- None is active at first.
- Several can be active together, unless [they exclude each other](#skills-that-exclude-each-other).
- An active skill changes every value that it touches. These values are the life, the mana, the stamina, the resistances, the defense, the attack rating, the damage, the [advanced statistics](#advanced-statistics) and the [selected skill](#values-of-a-selected-skill).

The rules of this section come from the tables. Captures of the game confirm these points:

- Enchant: its [fire damage and its attack rating](#percent-of-the-element-of-enchant-and-of-venom), and the [red](#colour-of-the-damage) of the damage.
- A skill of an item: its [fixed level](#skills-that-the-items-cast-or-hold-in-charges), the defense that Chilling Armor gives, the poison that Venom gives and the resistances that Fade gives.
- Skills of the character: Battle Orders, Shout, the three cold armors, Cloak of Shadows, Holy Shield, Venom, the attack rating of Hex Bane and the life of Consume. The values are in the [captures of the active skills](#captures-of-the-active-skills).
- Battle Command cast first: it raises the skills cast after it.
- The level: it is the one of the [weapon set in hand at the cast](#weapon-set-that-gives-the-level).

The other rules are to check in the game. The sections below add what is less certain.

#### Which skills can be active

| Condition | Rule |
|---|---|
| level | the skill has a level of 1 or more with one of the two weapon sets |
| skill of an item | it counts without an invested point. Example: Call to Arms gives Battle Command to every class |
| skill that an item casts or holds in charges | it has [a line of its own](#skills-that-the-items-cast-or-hold-in-charges). Example: Fortitude casts Chilling Armor |
| shield | Holy Shield asks for a shield in hand (`itypea1` = `shld`) |
| weapon | the three hexes ask for a weapon in hand (`itypea1` = `weap`). A claw is refused (`etypea1`) |
| two weapons | Frenzy asks for a melee weapon in each hand (`itypea1` and `itypeb1` = `mele`) |
| shape | Feral Rage and Mark of the Wolf ask for the werewolf. Maul and Mark of the Bear ask for the werebear (`State1`) |

- A skill that asks for a shape counts only when the skill of this shape is active too.
- The shield and the weapons are those of the weapon set shown. The character needs them to use the skill, as the table says. The table does not tell whether the skill ends when the character no longer holds them. To check in the game.
- Concentrate and Berserk hit with one weapon. Their bonus stays after the hit. So the application does not look at the weapon for them.
- Frenzy hits with both weapons. So the application counts it only with the two weapons in hand. To check in the game.

#### Skills that the items cast or hold in charges

Some items cast a skill by themselves. Others hold charges of a skill. The statistics of the item tell it, whatever the item (`itemstatcost.txt`):

| Statistic | What casts the skill |
|---|---|
| `item_skillonattack` | an attack |
| `item_skillonhit` | a hit, "on striking" |
| `item_skillonkill` | a kill |
| `item_skillongethit` | a hit taken, "when struck" |
| `item_charged_skill` | the character, with a charge |

The parameter of these statistics holds the skill and its level. The first four have a chance in percent. The last one holds the charges left.

- **Items that count.** They are those whose statistics count for the character. They are the items worn that it can use, and the charms. The runewords, the items in the sockets and the set bonuses count too.
- **Skills that count.** They are those of the list above. Example: the Nova of an item has no value on the sheet.
- **Conditions.** They are the same as for the skill of the character. They only matter for the two marks below. No item of the tables casts Holy Shield, Frenzy or a hex.
- **Charges.** An item without a charge left gives nothing.
- **Left out.** The casts at a new level (`item_skillonlevelup`) and at the death (`item_skillondeath`) do not count. They are too rare. This is a choice of the application.

A skill can have two lines in the list: the one of the character and the one of an item. The user chooses one of them. This is a choice of the application.

| Line | Level |
|---|---|
| the character | the [level of its skill](#weapon-set-that-gives-the-level), whatever the items cast |
| an item | the highest level among the items. At the same level, the highest chance counts, then the first item |

- **Fixed level.** The bonuses to the skills do not raise the level of an item. Two captures of the game confirm it, in town:
  - **A cast.** Fortitude casts Chilling Armor 15 on Valhara. Its Harlequin Crest gives +2 to all skills. The game shows a defense of 6097, the value of level 15. Level 17 would give 6481.
  - **Charges.** Kara, a Sorceress of level 95, uses the charges of Venom 3 of her Arachnid Mesh. The damage of her normal attack goes from 6–60 to 96–170. So Venom adds a poison of 90–110, the value of level 3. Her attack rating stays 75.
- **Battle Command.** It does not raise the level of an item either. To check in the game.
- **Synergies and masteries.** The formulas are those of the skill of the character. So the invested points of the other skills count. Example: Warmth raises the Enchant of an item. The percents of the element count too, such as Fire Mastery. To check in the game.
- **Mercenary.** The skills that its own items cast have [rules of their own](#skills-that-the-items-of-the-mercenary-cast).

Two runewords cast three skills that no class has (`skills.txt`). These skills have the same values at every level:

| Skill | Runeword | Shape that it asks for | What it gives |
|---|---|---|---|
| Mark of the Wolf | Metamorphosis | werewolf | attack rating 30 %, maximum life 40 % |
| Mark of the Bear | Metamorphosis | werebear | attack speed 25 %, physical damage reduced 20 % |
| Delirium (`Delerium Change`) | Delirium | none | speed of movement 33 %, attack speed 33 % |

- **Delirium.** The skill changes the shape of the character for 60 seconds (`auralencalc` = 1500 frames). Its state has the group of the shapes of the Druid. So it excludes them. The game gives it the name of the runeword (`skilldesc.txt`).
- The values of the three skills come from the tables. They are to check in the game.

#### Weapon set that gives the level

In the game, a skill stays active after a change of weapons. So its level does not depend on the weapon set shown.

**In the game**, the level is the one of the weapon set in hand at the cast. Two captures confirm it:

| Character | Cast with weapon set I | In the game | With the level of weapon set II |
|---|---|---|---|
| Qarom | Holy Shield 9 | defense 1153, Smite 66–89 | level 11: defense 1295, Smite 86–108 |
| Azula | Frozen Armor 7 | defense 2286 | level 8: defense 2357 |

**In the application**, the level is the highest one of the two sets. The save does not tell which set was in hand at the cast. So this is a choice of the application. The value of the application is higher than the one of the game when the skill was cast with the weaker set. This is the case of the two captures.

| Case | Level of the active skill in the application |
|---|---|
| one weapon set gives the skill. Example: Call to Arms in the second set | the level with this set |
| both sets give it, at two levels | the highest level |
| both sets give it at the same level | this level. The set shown gives it |
| an item of one set casts the skill | the level of the item, with both sets |

- The level is the [level of the skill](#level-of-a-skill-of-the-class) with all the items that count with the set.
- **Values of the skill.** The application calculates them with the set that gives the level. A formula can read the level of another skill. This level is also the one of this set. Example: the life of Werewolf reads the level of Lycanthropy in this set. The invested points are the same in both sets.
- **Values that the skill changes.** They are those of the set shown. Example: Battle Orders at the level of the second set raises the life that the character has with the first set.
- **Percents of a damage.** Fire Mastery and the fire skill damage raise the fire of Enchant. The poison skill damage raises the poison of Venom. The rule is in [Percent of the element of Enchant and of Venom](#percent-of-the-element-of-enchant-and-of-venom). The formulas of the two skills name the damage "with Elemental Mastery". The tables do not say which weapon set gives these percents. The application takes those of the set shown. This choice of the set is to check in the game.
- **Battle Command.** It is active when one set gives it. It then adds 1 to the level of the skills of both sets.
- **Mercenary.** The same rule gives the level of the skills that reach it.

#### What each skill with a duration gives

The table gives the formula, then the value at level 1 and at level 20. No synergy counts in these two values. The level is written `L`.

| Skill | Class | Statistic | Formula | Level 1 | Level 20 |
|---|---|---|---|---|---|
| Frozen Armor | Sorceress | defense in percent | 30 + 5 × (L − 1) | 30 | 125 |
| Blaze | Sorceress | speed of movement in percent | 2 + 2 × (L − 1) | 2 | 40 |
| Shiver Armor | Sorceress | defense in percent | 45 + 6 × (L − 1) | 45 | 159 |
| Chilling Armor | Sorceress | defense in percent | 60 + 9 × (L − 1) | 60 | 231 |
| Enchant | Sorceress | fire damage | the [damage of its element](#elemental-damage-of-a-skill), raised by Warmth | 8–10 | 68–89 |
| Enchant | Sorceress | attack rating in percent | 20 + 9 × (L − 1) | 20 | 191 |
| Holy Shield | Paladin | defense in percent | 25 + 15 × (L − 1), and 15 for each point in Defiance | 25 | 310 |
| Shout | Barbarian | defense in percent | 100 + 10 × (L − 1) | 100 | 290 |
| Concentrate | Barbarian | defense in percent | 100 + 10 × (L − 1) | 100 | 290 |
| Battle Orders | Barbarian | maximum life, mana and stamina in percent | 35 + 3 × (L − 1) | 35 | 92 |
| Battle Command | Barbarian | level of the other skills | 1 at every level | 1 | 1 |
| Berserk | Barbarian | defense | the defense becomes 0 | 0 | 0 |
| Frenzy | Barbarian | speed of movement in percent | from 20 towards 200 (`dm34`) | 47 | 171 |
| Frenzy | Barbarian | attack speed in percent | from 0 towards 50 (`dm56`) | 7 | 42 |
| Werewolf (`Wearwolf`) | Druid | maximum life in percent | 25, and what Lycanthropy gives | 25 | 25 |
| Werewolf | Druid | maximum stamina in percent | 25 at every level | 25 | 25 |
| Werewolf | Druid | attack rating in percent | 50 + 15 × (L − 1) | 50 | 335 |
| Werewolf | Druid | attack speed in percent | from 10 towards 80 (`dm34`) | 20 | 68 |
| Werebear (`Wearbear`) | Druid | maximum life in percent | 75, and what Lycanthropy gives | 75 | 75 |
| Werebear | Druid | damage in percent | 55 + 15 × (L − 1) | 55 | 340 |
| Werebear | Druid | defense in percent | 40 + 10 × (L − 1) | 40 | 230 |
| Feral Rage | Druid | life stolen per hit in percent | 4 for each [charge](#charges-of-feral-rage-and-of-maul) | 12 | 52 |
| Feral Rage | Druid | speed of movement in percent | from 10 towards 70 (`dm34`), by the charges | 31 | 55 |
| Maul | Druid | damage in percent | 30 for each charge | 90 | 390 |
| Maul | Druid | attack speed in percent | 3 for each charge | 9 | 39 |
| Cloak of Shadows | Assassin | defense in percent | 10 + 3 × (L − 1) | 10 | 67 |
| Burst of Speed (`Quickness`) | Assassin | speed of movement in percent | from 15 towards 70 (`dm12`) | 23 | 61 |
| Burst of Speed | Assassin | attack speed in percent | from 15 towards 60 (`dm34`) | 21 | 52 |
| Fade | Assassin | the four resistances | from 10 towards 75 (`dm12`) | 19 | 64 |
| Fade | Assassin | physical damage reduced in percent | L | 1 | 20 |
| Venom | Assassin | poison damage | the [damage of its element](#elemental-damage-of-a-skill) per frame, during 10 frames. The two values are the total of the 10 frames | 60–80 | 425–445 |
| Consume | Warlock | maximum life in percent | 5 + L − 1 | 5 | 24 |
| Consume | Warlock | speed of movement in percent | from 10 towards 46 (`dm56`) | 15 | 40 |
| Hex Bane, Hex Siphon, Hex Purge | Warlock | attack rating in percent | 20 + 9 × (L − 1) | 20 | 191 |
| Hex Siphon | Warlock | life and mana after each kill | L, and 1 for each point in Engorge | 1 | 20 |
| Hex Purge | Warlock | attack speed in percent | 10 + L − 1, 30 at most | 10 | 29 |

- **Same rows.** The Expansion and Reign of the Warlock have the same formulas for these skills. Consume and the hexes only exist in Reign of the Warlock.
- **Source.** The statistics are `aurastat1` to `aurastat6` of `skills.txt`. Their formulas are `aurastatcalc1` to `aurastatcalc6`.
- **Skills that also act on the enemies.** Cloak of Shadows and the hexes put a state on the enemies (`auratargetstate`). Their `aurastat…` go to the enemies. The one who uses them gets `passivestat1` to `passivestat14`.
- **Blaze.** Its speed is `passivestat1`. The row has no `aurastat…`.
- **Frenzy.** Its description gives two bounds for each speed. The speeds grow with the hits. The table above gives the highest bound. The application counts this bound. The row holds no number of charges.
- **Cloak of Shadows.** Its statistic is `item_armor_percent`, the percent of an armour. The description of the skill writes "Defense". So the application counts it as a percent of the whole defense. A capture of the game confirms it. Cloak of Shadows 8 gives 31 %. The defense of Anjali goes from 308 to 403, with weapon set II.
- **Lycanthropy.** It gives 20 + 5 × (L − 1) % of life to the two shapes, `L` being its own level. It gives nothing at level 0. Example: at level 5, Werewolf gives 65 % and Werebear 115 %.
- **Holy Shield.** The table gives the formula of the defense without the name of a statistic. The description of the skill writes "Defense" with the same formula (`calc1`). So the application counts it as a percent of the whole defense. A capture of the game confirms it. Holy Shield 9 gives 145 %. The defense of Qarom goes from 471 to 1153.

#### Charges of Feral Rage and of Maul

These two skills grow with their charges. The application counts the highest number of charges. This is a choice of the application.

- The highest number of charges is `calc2`: half the level, rounded down, and 3. It is 3 at level 1 and 13 at level 20.
- The level `lvl` of the formulas of the statistics is the number of charges. This is deduced from the description of Maul. This description gives 30 × (L / 2 + 3) as the highest percent.
- The description of Feral Rage gives another highest value for the life stolen: 4 × L + 8. It is 88 % at level 20. The charges give 52 %. The application counts the charges. To check in the game.

#### Skills that exclude each other

Each skill puts a state on the one who uses it (`aurastate`). Some states have a group (`group` of `states.txt`). Two states of the same group cannot be active together.

| Group | Skills of the list |
|---|---|
| 1 | Frozen Armor, Shiver Armor, Chilling Armor |
| 2 | Burst of Speed, Fade |
| 3 | Werewolf, Werebear, Feral Rage, Maul, Delirium |
| 4 | Mark of the Bear, alone |
| 5 | Mark of the Wolf, alone |
| 6 | Hex Bane, Hex Siphon, Hex Purge |
| 9 | Consume, alone |

- A skill does not exclude the shape that it asks for. So Feral Rage goes with Werewolf, and Maul with Werebear.
- The line of the character and the line of an item for the same skill exclude each other. This holds for a skill without a group too, such as Venom.
- The list can hold both lines of a shape. A skill that asks for this shape counts with either one.
- The other skills of the list have no group. They can all be active together. The table does not tell whether Berserk and Concentrate exclude each other.
- When a choice holds two skills that exclude each other, the first one counts. The order is that of the skills of the class, then that of the skills of the items. The line of an item comes right after the one of the character for the same skill. This is a choice of the application.

#### Battle Command

- It adds 1 to the level of every other skill of the character that has a level of 1 or more. The level of a skill that an item casts does not change.
- It does not raise its own level. To check in the game.
- It raises the other active skills too. In the game, this depends on the order of the casts. The application counts Battle Command as the first one. A [capture](#captures-of-the-active-skills) of Picsou confirms this case: Battle Command raises the Battle Orders and the Shout cast after it. The other order was not read.
- It raises the skills of the mercenary and the auras that come from a skill. It does not raise an aura that an item gives.
- It raises the passive skills. So it raises the chances and the lines that they give. The game confirms it for Iron Skin and Increased Stamina, on Picsou.
- It raises the selected skill. The level shown with its values counts Battle Command. The lists to choose a skill show the level without it. So do the skill trees.
- It adds no invested point. So the [synergies](#symbols-of-a-formula) do not change.
- The table gives the same number at every level (`Param3`).

#### Skills with a duration that reach the mercenary

Shout, Battle Orders and Battle Command act on the party. Their `auratargetstate` is the same as their `aurastate`. So they change the values of the mercenary too. They keep [the level](#weapon-set-that-gives-the-level) that they have for the character. The other skills act on the character alone. So the Enchant of the character changes nothing for the mercenary.

The sheet of the mercenary shows no mana and no stamina. So Battle Orders only changes its life.

#### Skills that the items of the mercenary cast

The items that the mercenary wears can cast a skill by themselves too. Example: Treachery casts Fade and Venom. The user chooses the active ones in a list of their own. They change the values of the mercenary alone.

| Point | Rule |
|---|---|
| items that count | those that the mercenary wears and can use |
| skills that count | those of the [list](#which-skills-can-be-active) that give a value of the sheet |
| what casts the skill | an attack, a hit, a kill or a hit taken, but not the charges |
| level | the one of the item. Nothing raises it |
| same skill on several items | the highest level counts, as for the character |
| points and masteries of the character | they do not count |
| percents of an element on the items of the mercenary | they raise neither the fire of Enchant nor the poison of Venom |
| shape | a skill that asks for a shape is in the list only when an item of the mercenary casts this shape |
| skills that exclude each other | the [same groups](#skills-that-exclude-each-other). The first one of the list counts |

- A mercenary does not use the charges of its items. So they do not count.
- The mercenary has no point in these skills. So the points and the masteries of the character do not count.
- The percents of an element follow the same rule for the [other elements of a mercenary](#elements-of-a-mercenary).
- The active skills of the character that [reach the mercenary](#skills-with-a-duration-that-reach-the-mercenary) go on. Their values are added to these.
- A skill can come from the character and from an item of the mercenary. It counts once, at the highest level.
- The mercenary has one weapon set. So the choice holds for the two weapon sets of the character.
- These rules are deduced from those of the character. Captures of the game confirm [Venom and Fade](#captures-of-the-skills-cast-by-an-item-of-a-mercenary). To check in the game: the other skills, the charges, and the percents of an element.

Example: the mercenary of Ilda wears Treachery. Its helm holds charges of Venom, which do not count.

| Active skill and level | Value without it | Value with it |
|---|---|---|
| Fade 15: 60 | resistances in Hell 27, 75, 57 and 85 | 75, 75, 75 and 85, the maximum |
| Venom 15 | poison 75 of its weapon, in 5 seconds | 311–331, in 0.4 second |

The values of this example are to check in the game.

##### Captures of the skills cast by an item of a mercenary

Hoku is a Barbarian of act 5, of level 91, with Iron Skin 16. He wears Treachery. One hand holds the War Sword of Blight, with a poison of 7 over 3 seconds. The other one holds the Static Dimensional Blade, with 1–94 of lightning. The game shows these values while Venom 15 of Treachery is active:

| Value | Without Venom, by the application | With Venom 15, in the game |
|---|---|---|
| damage of the War Sword | 264–316 | 562–634 |
| damage of the Dimensional Blade | 274–451 | 579–776 |
| defense | 7411 | 7411 |

The application gives the same values with Venom. This capture confirms these points:

- Venom adds 305–325 to each weapon.
- Venom sets the length of the poison of the War Sword. This poison then leaves less than one point.

Another capture shows the fire resistance of Hoku in Hell, with Fade 15 of Treachery active. The tooltip of the game gives these values:

| Line of the tooltip | In the game | Calculation of the application |
|---|---|---|
| Bonus | +234 % | 159 of the mercenary + 15 of Harlequin Crest + 60 of Fade 15 |
| Difficulty Penalty | −100 % | −100 |
| resistance | 75 % | 234 − 100 = 134, lowered to the maximum of 75 |

Without Fade, the bonus would be 174 and the resistance 74 %. So the capture confirms the 60 points of Fade 15.

#### How an active skill changes a value

| Value | Rule |
|---|---|
| maximum life and mana | the percent applies to the base value and to the flat bonus of the items, as the [percent of the items](#percent-of-the-life-and-of-the-mana). The percents are added |
| maximum stamina | the percent is added to those of Increased Stamina and of Vigor |
| resistances | the points are added before the penalty and the maximum |
| defense | the percents of the skills and of the auras are added. They apply to the whole defense. Berserk then lowers it to 0 (`armor_override_percent` = −100) |
| attack rating, damage | the percents are added to the others |
| fire damage of Enchant | it is added to that of the items. Fire Mastery and the fire skill damage of the items raise it [twice](#percent-of-the-element-of-enchant-and-of-venom) |
| poison damage of Venom | it is added to the [poison of the items](#poison-damage), per frame. The poison skill damage of the items raises it [twice](#percent-of-the-element-of-enchant-and-of-venom) |
| advanced statistics | the value is added to the sum of the items |
| speeds | [lines of their own](#speeds-of-the-skills) |

- **Length of the poison.** Venom replaces the length of every poison by its own length, 10 frames (`skill_poison_override_length`). So the poison of the items deals less damage in total while Venom is active. This rule is deduced from the name of the statistic. The [capture of Vara](#captures-of-the-active-skills) confirms it. So does the [capture of Hoku](#captures-of-the-skills-cast-by-an-item-of-a-mercenary), a mercenary.
- **Length shown.** 10 frames are 0.4 second. A length under one second is in tenths of a second, rounded down. A longer one stays in [whole seconds](#poison-damage).
- **Detail.** Each active skill has its own line, with its name and its level. The lines add up to the value.

##### Captures of the active skills

The game shows these values. The application computes the same ones at the same levels.

| Character, weapon set | Active skill | Value | Without it | With it |
|---|---|---|---|---|
| Picsou, I | Battle Orders: 125 % | life, mana, stamina | 1707, 181, 1135 | 3750, 368, 1770 |
| Picsou, I | the same, and Shout: 210 % | defense | 374 | 197 × (100 + 90 + 210) % = 788 |
| Picsou, I | Battle Command first, then Battle Orders: 128 % | life, mana, stamina | 1707, 181, 1135 | 3799, 372, 1862 |
| Picsou, I | the same, and Shout: 220 % | defense | 374 | 197 × (100 + 100 + 220) % = 827 |
| Eikrud, II | Battle Command, then Battle Orders of Call to Arms | life, mana, stamina | not read | 3254, 625, 1119 |
| Vara, I | Venom | damage of the normal attack | 41–73 | 343–395 |
| Eikrop, I | Venom 3, from charges | damage of the normal attack | 285–367 | 425–538 |
| Eikrop, I | Hex Bane: 254 % | attack rating | 882 | 374 × (236 + 254) % = 1832 |
| Eikrop, I | Consume | life | 1504 | 1804 |
| Azula, I | Frozen Armor 7: 60 % | defense | 1429 | 2286 |
| Azula, I | Shiver Armor 7: 81 % | defense | 1429 | 2586 |
| Azula, I | Chilling Armor 7: 114 % | defense | 1429 | 3058 |
| Zanya, I | Frozen Armor: 100 % | defense | 1568 | 3136 |
| Zanya, I | Chilling Armor: 195 % | defense | 1568 | 4625 |
| Anjali, II | Cloak of Shadows 8: 31 % | defense | 308 | 403 |

- **Picsou.** The 90 % and the 100 % of the defense come from Iron Skin. Battle Command raises this passive skill and Increased Stamina too.
- **Eikrud.** Battle Orders without Battle Command was not read. So this capture alone does not show what Battle Command adds to a skill of an item.
- **Vara.** A charm gives a poison. Venom replaces its length by its own. This poison then leaves about 2 points.
- **Eikrop.** The 236 % are the 100 % of the base, the 51 % of the items and the 85 % of Levitation Mastery. So the percent of a hex is added to the percent of the items and to the percent of a mastery.

#### Speeds of the skills

The speeds that the skills give have two lines, after the other [advanced statistics](#advanced-statistics):

| Statistic | Text of the game | Passive skill | Auras | Skills with a duration |
|---|---|---|---|---|
| `attackrate` (attack speed) | "Attack Speed: +x%" (`StrSkill106`) | none | Fanaticism | Frenzy, Burst of Speed, Werewolf, Maul, Hex Purge, Mark of the Bear, Delirium |
| `velocitypercent` (speed of movement) | "Run/Walk Speed: +x%" (`StrSkill89`) | Increased Speed | Vigor | Frenzy, Burst of Speed, Blaze, Feral Rage, Consume, Delirium |

- A line is there only when a skill or an aura gives it. Its detail names each one, with its level and its value.
- Increased Speed counts as soon as the character has it. An aura or a skill with a duration counts when it is active.
- The formula of Vigor goes from 7 towards 50 (`dm56`). It gives 43 % at level 20. The formula of Fanaticism goes from 10 towards 40 (`dm34`). It gives 14 % at level 1.
- **Mercenary.** The auras that act on it give it the same two lines. The [skills that its items cast](#skills-that-the-items-of-the-mercenary-cast) can give them too, such as Burst of Speed. The skills of the character that reach it give no speed.
- **Enemies.** Holy Freeze lowers these two statistics on the enemies. It gives no line.
- These two statistics are not the speeds of the items. The items give `item_fasterattackrate` (increased attack speed) and `item_fastermovevelocity` (faster run/walk). The two lines do not count them.
- **In the game**, these speeds have no line on the Advanced Stats screen. The lines of speed of the items do not change either. Anjali shows it with Burst of Speed: the application gives 41 % and 47 % apart. Baltazar shows it with Vigor: the application gives 43 % apart. So the two lines are an addition of the application.
- The application adds the values of several sources. No table gives this rule. No line of the game shows the sum.

Examples of Increased Speed, on a reference save. Their values come from the table:

| Character | Level of Increased Speed | Speed of movement |
|---|---|---|
| Picsou, weapon set I | 6 | 30 % |
| Picsou, weapon set II | 8 | 33 % |

#### Active skill and selected skill

An active skill also counts for the [selected skill](#values-of-a-selected-skill). No bonus counts twice:

- **Shape.** A skill that asks for a shape already has the bonus of this shape. So the bonus of the active shape counts once, at the level of the active skill. An active skill of the other shape gives nothing to the selected skill. Example: Fury ignores Werebear and Maul.
- **Two shapes.** Fire Claws works in both shapes. It takes the active shape. Without an active shape, it takes [the default one](#skills-of-a-shape).
- **Holy Shield.** An active Holy Shield adds its [damage to Smite](#smite-and-the-kicks). It is added once, at the level of the active skill.
- **Concentrate and Berserk.** Their own percents of damage and of attack rating belong to their hit. The active skill only changes the defense.
- **Maul.** The hit of Maul has no charge. An active Maul adds the damage of its charges to it.

#### Skills with a duration without a value

These skills have a duration too. The sheet has no value for what they give. So they are not in the list. The application invents no value for them.

| Skill | What it gives | Text of the game |
|---|---|---|
| Bone Armor, Cyclone Armor, Psychic Ward | the damage absorbed | "Absorbs x damage", or in percent |
| the charges of the Assassin | the finishing move releases them | none on the sheet |
| Engorge | it acts on the demon of the Warlock | none on the sheet |

Some skills of the list also give a statistic without a value:

| Skill | Statistic left out | Text of the game |
|---|---|---|
| Holy Shield | the chance to block (`toblock`) | "Successful Blocking: +x%" |
| Fade | the length of the curses (`curse_resistance`) | "Reduces curse duration by x%" |
| Maul | the length of the stun (`stunlength`) | "Stun Length: x seconds" |
| Werebear | the chance of an attack that cannot be interrupted (`skill_concentration`) | none |
| Hex Bane | magic damage (`magicmindam`, `magicmaxdam`) | left out like the [magic damage of the items](#magic-damage-of-the-items) |

#### Examples of skills with a duration

The values follow from the tables, on the reference saves. The second weapon set of Picsou gives two levels more than the first one. So the second set gives the level of his skills.

Captures of the game confirm these lines:

- the defense of Valhara;
- the defense of Qarom with a Tower Shield;
- the defense of Anjali with Cloak of Shadows.

The [captures of the active skills](#captures-of-the-active-skills) confirm the same rules with other items. The other lines are to check in the game.

| Character | Active skill and level | Value without it | Value with it |
|---|---|---|---|
| Picsou, weapon set I | Shout 13: 220 % | defense 354: 197 and 80 % of Iron Skin | 197 × (100 + 80 + 220) % = 788 |
| Picsou, weapon set I | Battle Orders 32: 128 % | life 1667 | 1667 + (1471 + 124) × 128 % = 3708 |
| Picsou, weapon set I | Battle Orders 32 | mana 142 | 142 + (84 + 40) × 128 % = 300 |
| Picsou, weapon set I | Battle Orders 32 | stamina 1059 | 1709 |
| Picsou, weapon set I | Battle Orders 32 and Battle Command 13 | life 1667 | Battle Orders 33: 131 %, life 3756 |
| Picsou, weapon set I | Berserk 27 | defense 354 | 0 |
| the mercenary of Picsou | Battle Orders 32 | life 1480 | 3374 |
| the mercenary of Picsou | Shout 13: 220 % | defense 1521 | 1521 × 320 % = 4867 |
| Anjali, weapon set II | Fade 24: 67 | resistances in Hell −17, −47, −26 and 10 | 50, 20, 41 and 75, the maximum |
| Anjali, weapon set II | Cloak of Shadows 8: 31 % | defense 308 | 403 |
| Anjali, weapon set II | Burst of Speed 7 | no line of speed | attack speed 41 %, speed of movement 47 % |
| Ilda, weapon set I | Frozen Armor 9: 70 % | defense 1647 | 2799 |
| Eikar, weapon set I | Consume 7: 11 % | life 1897 | 1897 + (1662 + 18) × 11 % = 2081 |
| Eikar, weapon set I | Consume 7 | no line of speed | speed of movement 31 % |
| Valhara, weapon set I | Chilling Armor 15 of Fortitude: 186 % | defense 2132 | 2132 × 286 % = 6097 |
| Qarom, weapon set I, with a Tower Shield | Holy Shield 9: 145 % | defense 471 | 471 × 245 % = 1153 |
| Qarom, weapon set II | Holy Shield 11: 175 % | defense 604 | 604 × 275 % = 1661 |

Source: `skills.txt`, `states.txt` and `skilldesc.txt`.

## Collection

For each game mode, the collection tracks which items of the game have been found at least once (Backlog task TASK-25). Its catalogue is the list of everything there is to find, taken from the game tables.

### What the collection counts

| Category | What it holds | Source |
|---|---|---|
| uniques | each row with an identifier (`*ID`) and a known base item (`code`) | `uniqueitems.txt` |
| set items | each row with an identifier (`*ID`) and a known base item (`item`) | `setitems.txt` |
| runes | each base item whose type descends from `rune` (rune): El to Zod | `misc.txt`, `itemtypes.txt` |
| runewords | each runeword the game makes: column `complete` (the runeword can be made) set to 1 | `runes.txt` |

A runeword is counted once, whatever the base it is made in.

### Rows left out of the collection

| Case | What happens | Source |
|---|---|---|
| the game leaves the row out of its Chronicle: column `disableChronicle` set to 1 | left out, unless its base is a charm | `uniqueitems.txt`, `setitems.txt` |
| the base is a charm: its type descends from `char` (charm) | kept, even when `disableChronicle` is 1 | `itemtypes.txt`; a choice of the application, not a rule of the game |
| the row has no base item, or a base no item table knows | left out: no such item can exist in a save | `uniqueitems.txt`, `setitems.txt` |
| the base is a quest item: column `quest` (the quest the item belongs to) not 0 | left out, whatever `disableChronicle` says | `weapons.txt`, `armor.txt`, `misc.txt`; a choice of the application, not a rule of the game |
| the runeword is not made by the game (`complete` empty) | left out | `runes.txt` |

The rows the Chronicle leaves out, and what the collection does with them:

| Rows | Base | Collection |
|---|---|---|
| Azurewrath | Crystal Sword (`crs`) | left out |
| Constricting Ring | Ring (`rin`) | left out |
| Darkfear | Armet (`ulm`) | left out |
| Gore Ripper, Zakarum's Salvation, Odium, Larzuk's Champion, Giantmaimer, Nethercrow, Warriv's Warder, Merman's Speed, Sigurd's Staunch | none | left out |
| the five items of the set Warlord's Glory | Gauntlets, Great Helm…: no charm | left out |
| Cold Rupture, Flame Rift, Crack of the Heavens, Rotting Fissure, Bone Break, Black Cleft | Grand Charm (`cm3`, type `lcha`, Large Charm) | counted in the Expansion only (see [One catalogue per kind of game](#one-catalogue-per-kind-of-game)) |
| their six "Crafted" versions, shown as Renewed Cold Rupture… | Crafted Sunder Charm (`cs2`, type `csch`) | counted in Reign of the Warlock only |

The uniques whose base is a quest item, left out of the catalogue of every kind of game (no set item has such a base):

| Unique | Identifier (`*ID`) | Base | `quest` of the base |
|---|---|---|---|
| Amulet of the Viper | 123 | Amulet of the Viper (`vip`, `misc.txt`) | 10 |
| Staff of Kings | 124 | Staff of Kings (`msf`, `weapons.txt`) | 10 |
| Horadric Staff | 125 | Horadric Staff (`hst`, `weapons.txt`) | 10 |
| Hell Forge Hammer | 126 | Hellforge Hammer (`hfh`, `weapons.txt`) | 25 |
| Khalim's Flail | 127 | Khalim's Flail (`qf1`, `weapons.txt`) | 17 |
| Khalim's Will | 128 | Khalim's Will (`qf2`, `weapons.txt`) | 17 |

### Size of the catalogue

Each kind of game has its own catalogue (see [One catalogue per kind of game](#one-catalogue-per-kind-of-game)):

| Category | Reign of the Warlock | Expansion |
|---|---|---|
| uniques | 409 | 385 |
| set items | 135 | 127 |
| runes | 33 | 33 |
| runewords | 99 | 94 |

### Groups of the catalogue

| Category | Sub-groups | Order |
|---|---|---|
| uniques | the family of the base, then its type, then the tier of the base (see [The wall of the collection](#the-wall-of-the-collection)) | by identifier (`*ID`) |
| set items | one sub-group per set (column `set`) | by identifier, which follows the sets in the order of the table |
| runes | none | by code, from El (`r01`) to Zod (`r33`) |
| runewords | none | the order of `runes.txt` |

The picture of an entry:

| Category | Picture | Source |
|---|---|---|
| uniques, set items, runes | the base item (`code` of `uniqueitems.txt`, `item` of `setitems.txt`, the code of the rune) | the tables |
| runewords | its runes side by side, in the order they go into the item: a runeword has no base of its own | columns `Rune1` to `Rune6` of `runes.txt` |

The family of a unique comes from the category of its base (see [Item types](#item-types)):

| Family | Categories of the base |
|---|---|
| weapons | weapon |
| armour | helm, body armour, shield, gloves, boots, belt |
| jewellery and charms | ring, amulet, jewel, charm |

Every unique of the game has a base of one of these categories. A base of another category would go to the weapons: a choice of the application.

### One catalogue per kind of game

The tables do not tell which items only exist in one kind of game. So two lists kept by hand name them, embedded with the game tables:

| List | File | What it names |
|---|---|---|
| what only exists in Reign of the Warlock | `reign-of-the-warlock-only.txt` | what the collections of the Expansion do not count |
| what only exists in the Expansion | `expansion-only.txt` | what the collections of Reign of the Warlock do not count |

| Kind of game | Its catalogue |
|---|---|
| Reign of the Warlock | everything the rules above count, without the entries of the list of the Expansion |
| Expansion | everything the rules above count, without the entries of the list of Reign of the Warlock |

What the list of Reign of the Warlock holds, and why:

| Entries | Identifiers | Why they only exist in Reign of the Warlock |
|---|---|---|
| the twelve uniques of the group `Warlock Class Pack`: Ars Al'Diabolos, Ars Tor'Baalos, Ars Dul'Mephistos, Measured Wrath, Dreadfang, Wraithstep, Bloodpact Shard, Sling, Opalvein, Entropy Locket, Gheed's Wager, Hellwarden's Will | `uniqueitems.txt` 408 to 419 | the group of the Warlock, the class of Reign of the Warlock; the first four are on grimoires and burnt texts, bases of the Warlock |
| the six uniques on a Colossal Jewel (`cjw`): Defender's Bile, Guardian's Thunder, Protector's Frost, Defender's Fire, Protector's Stone, Guardian's Light | `uniqueitems.txt` 420 to 425 | the Colossal Jewel only exists in Reign of the Warlock |
| the six latent sunder charms (rows `PreCrafted …` of the table, shown as Latent Cold Rupture…) and the six renewed ones (rows `Crafted …`, shown as Renewed Cold Rupture…) | `uniqueitems.txt` 426 to 437 | the sunder charms added with Reign of the Warlock, which replace the original ones there |
| the three items of the set Bane's Garments | `setitems.txt` 132 to 134 | a set added with the Warlock: its names come after his in the strings |
| the five items of the set Horazon's Splendor | `setitems.txt` 135 to 139 | the same; Horazon's Secrets is on an Occult Codex, a base of the Warlock |
| the runewords Authority, Void, Coven, Vigilance and Ritual | `runes.txt` | they give Warlock skills (Psychic Ward, Miasma Chains, Abyss, Sigil Lethargy, Sigil Death), or go into a grimoire (Vigilance) |

What the list of the Expansion holds, and why:

| Entries | Identifiers | Why they only exist in the Expansion |
|---|---|---|
| the six original sunder charms: Cold Rupture, Flame Rift, Crack of the Heavens, Rotting Fissure, Bone Break, Black Cleft | `uniqueitems.txt` 401 to 406 | the sunder charms of the Expansion, replaced in Reign of the Warlock by the latent and renewed ones |

The runes exist in both kinds of game: the lists name none.

Both catalogues are built from the tables of Reign of the Warlock. Only these tables have the column `disableChronicle`. So the catalogue of the Expansion leaves out the same rows the Chronicle leaves out: Azurewrath, Constricting Ring, Darkfear… and the five items of Warlord's Glory. The game does not drop them. Source: a choice of the application.

Each list is checked against the catalogue of everything the rules above count. Each line gives the key of an entry and its English name. These are refused:

- a key that catalogue does not hold;
- a name that is not the name of that entry;
- a key listed twice.

After a game patch, the lists are kept by hand: see [Keeping the lists of what only exists in one kind of game](../procedures/collection-kind-only-lists.md).

A find may be recorded under a key that the catalogue of its game mode no longer holds. Example: an original sunder charm in a collection of Reign of the Warlock. Such a find stays in the collection file and is not counted. A find of the Chronicle on such a row is ignored.

What the tables hold, and why they cannot tell the kind of game:

| Column or row | Table | Values |
|---|---|---|
| `version` | `uniqueitems.txt`, `sets.txt`, the item tables | 0 (Classic) or 100 (Expansion); the rows of Reign of the Warlock also have 100 |
| `firstLadderSeason`, `lastLadderSeason` | `uniqueitems.txt` | filled only for the six sunder charms (season 2) |
| `firstLadderSeason`, `lastLadderSeason` | `setitems.txt` | always empty |
| `firstLadderSeason`, `lastLadderSeason` | `runes.txt` | ladder seasons 1 to 3 and 12, not the kind of game |
| separator row `Warlock Class Pack` | `uniqueitems.txt` | a row without identifier before the uniques 408 to 437; nothing marks the rows themselves, and `setitems.txt` has no such row |
| `*Patch Release` | `runes.txt` | a comment of the game designers (`109`, `D2R Ladder 3`…), empty for many rows |

### An item and its entry

| Item | Its entry | Source |
|---|---|---|
| a unique | its row of `uniqueitems.txt` | save format |
| a set item | its row of `setitems.txt` | save format |
| a rune | its base | save format |
| a runeword | its name: the save holds the identifier of the name of the runeword in the strings | save format |

### One global collection per game mode

Each game mode has one global collection. A game mode is the kind of game (Expansion or Reign of the Warlock) crossed with softcore or hardcore: four collections in all. The global collection is permanent. A choice of the user.

| State | What it means | Source |
|---|---|---|
| not started | no scan has found a save of this mode yet: nothing is counted | a choice of the user |
| started | the collection counts the finds from its start date, even when nothing is found yet | a choice of the application |
| unreadable | the collection is kept in the data folder but cannot be read: it is neither rewritten nor deleted, so that it can be repaired by hand | a choice of the application |

The start date is kept with the collection, in the data folder (see [storage.md](../technical/storage.md#collections)).

### A find

A find is an entry of the catalogue seen for the first time in a game mode. It keeps:

- the entry;
- the date of the first time;
- its origin (below);
- for a find of the Chronicle, the source the Chronicle gives: the monster or chest that dropped the item, none when the Chronicle gives 0.

A find never keeps who carries the item: neither a character nor a stash. A choice of the application.

### Origins of a find

| Origin | When | Date | Source |
|---|---|---|---|
| Chronicle | the Chronicle of a shared stash of Reign of the Warlock holds the entry | the date the Chronicle gives | save format |
| scan | a scan after the start sees an item of the entry in a save | the scan that saw it | a choice of the application |
| found before | the take-over of what exists, when the collection starts, sees an item of the entry | the take-over | a choice of the application |

The Chronicle gives a date in minutes since 1970-01-01 00:00 UTC (save format).

### The Chronicle is the reference

The Chronicle is the reference for what it holds. A choice of the application.

| The find kept | Seen again by | What happens |
|---|---|---|
| none | any origin | the entry becomes a find |
| scan or found before | the Chronicle | the find takes the date, the source and the origin of the Chronicle |
| scan or found before | a scan or the take-over | nothing changes: the first time stays |
| Chronicle | any origin | nothing changes: a find of the Chronicle is never replaced |

### A find is never removed

An item no longer in the saves stays counted. A choice of the application.

The catalogue of the mode may no longer hold the entry of a find. Such a find stays in the collection file too, but nothing counts it (see [Percentages of the collection](#percentages-of-the-collection)).

### Novelties

A choice of the application.

- Each find recorded after the start is a novelty until the user looks at the collection.
- The finds of the take-over are never novelties.
- A find that takes the date of the Chronicle keeps its state: it does not become a novelty again.
- Looking at the collection clears the novelties. The finds stay.
- Only the finds of entries of the catalogue of the mode are counted as novelties.

### The global collection starts by itself

The user never starts the global collection. A scan starts it. A choice of the user.

```mermaid
flowchart TD
    A[A scan ends] --> B{For each game mode:<br/>its collection}
    B -- started --> R[Records the finds of the scan]
    B -- unreadable --> U[Nothing: left as it is]
    B -- not started --> S{The scan found<br/>saves of the mode?}
    S -- no --> N[Nothing: still not started]
    S -- yes --> T[Started by the take-over<br/>of what exists]
```

| The collection of the mode | The scan found saves of the mode | What happens |
|---|---|---|
| not started | yes | it starts by the take-over of what exists (below), dated the moment of the take-over |
| not started | no | nothing: it stays not started |
| started | yes or no | it records the finds of the scan (see [Finds after a scan](#finds-after-a-scan)) |
| kept but unreadable | yes or no | nothing: the kept collection is never overwritten |

- The first scan of the application starts the collection of every mode whose saves it finds, shown or not.
- A mode whose saves appear later gets its collection at the first scan that finds them.
- A scan never starts a collection again once it is started. The collection keeps its finds and their dates.
- Starting the collection of a mode never touches the collections of the other modes.
- The take-over records no novelty (see [Novelties](#novelties)).
- When every save of the mode was read, the collection keeps the number of each rune from its start (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)).
- When the collection cannot be written, it stays started in memory. The next scan writes it again. Nothing is lost.

### Taking over what exists

The take-over records, in this order:

1. **The Chronicle** of the shared stash of the mode. Only the shared stashes of Reign of the Warlock have one, and softcore and hardcore each have their own file. Each find of the Chronicle keeps its date and its source (origin Chronicle).
2. **What the saves of the mode hold**: an item of the mode stands for an entry of the catalogue. Each such entry that the Chronicle did not give is found before (origin found before). It is dated the take-over, without a carrier.

What counts in step 2:

| Where | Counted |
|---|---|
| the active characters and the characters of the archive folders | yes: equipped, inventory, personal stash, cube, belt and mercenary |
| the shared stash of the mode | yes: its normal tabs and its materials tab (runes in stacks) |
| an item in a socket of another item (a rune, a unique jewel) | yes, like the item that holds it |
| a mule, a dead hardcore character | yes, like any character |
| the saves of the other modes, the shared stashes of the archive folders, the dated backups | no |
| an item whose entry the catalogue of the kind of game does not hold | no (see [One catalogue per kind of game](#one-catalogue-per-kind-of-game)) |

- A find of the Chronicle whose identifier is in no entry of the catalogue (a row the collection leaves out) is ignored.
- A Chronicle that cannot be read is skipped: the take-over goes on with the saves alone.
- The setting that shows the miscellaneous items changes nothing: the catalogue holds none of them.
- No find of the take-over is a novelty (see [Novelties](#novelties)).

Sources:

- the Chronicle and the items read from the saves: save format;
- the order and what counts: choices of the application.

### Finds after a scan

After each scan, the collection of each game mode, shown or not, records what the scan saw of that mode for the first time. A choice of the application.

| The collection of the mode | What a scan does |
|---|---|
| not started | starts it by the take-over when the scan found saves of the mode, otherwise nothing (see [The global collection starts by itself](#the-global-collection-starts-by-itself)) |
| started | records, in this order, the finds of the Chronicle, then the entries the saves of the mode hold |
| unreadable | nothing: it is neither read again nor rewritten until the application restarts |

What a started collection records, in this order:

1. **The Chronicle** of the shared stash of the mode (Reign of the Warlock only), at every scan:
   - an entry not found yet becomes a find with the date and the source of the Chronicle (origin Chronicle);
   - a find first recorded by a scan or by the take-over takes the date, the source and the origin of the Chronicle (see [The Chronicle is the reference](#the-chronicle-is-the-reference)).
2. **What the saves of the mode hold**: each entry of the catalogue that an item stands for and that is not found yet becomes a find. It is dated the end of the scan, without a carrier (origin scan). This covers the Expansion, the runes and what the Chronicle leaves out. A rune made in the Horadric Cube is the exception: it is not recorded (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)).

What counts in step 2 is what counts for the take-over (see [Taking over what exists](#taking-over-what-exists)).

| Case | What happens |
|---|---|
| an item appears between two scans | its entry becomes a find, dated the scan that saw it |
| a rune appears between two scans, made in the Horadric Cube | nothing is recorded (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)) |
| an item disappears from the saves | its find stays (see [A find is never removed](#a-find-is-never-removed)) |
| nothing new, and the same number of each rune | nothing is written |
| the collection cannot be written | its new finds are kept in memory and written at the next scan. Nothing is lost |
| a Chronicle cannot be read | the scan records the items of the saves alone |

- Each new find is a novelty (see [Novelties](#novelties)).
- The collections of every mode are recorded at each scan, not only the one of the mode shown. A scan reads the saves of every mode. A find of a mode not shown follows the same rules, in the same order, as a find of the mode shown:
  - it is dated the end of the scan that saw it, or takes the date of the Chronicle;
  - it is a novelty until the user consults the collection of its mode, once that mode is shown.

Sources:

- the Chronicle and the items read from the saves: save format;
- the order, the dates and the modes recorded: choices of the application.

### A rune made in the Horadric Cube is not a find

A rune counts only when it is picked up. A rune made in the Horadric Cube, from runes of the rank just below, is not a find. A choice of the user.

A save holds neither an identifier nor an origin for a rune: a rune is a compact item, written as its code alone. So the two are told apart by deduction, between two scans.

**The cube recipe.** The Horadric Cube turns runes of one rank into one rune of the rank just above. Deduced from the game: the recipes are in `cubemain.txt` (the cube recipes of the game), a table the application does not embed.

| Runes put in the cube | Number taken | The rune made |
|---|---|---|
| El (`r01`) to Pul (`r21`) | 3 | the rune just above: Eld (`r02`) to Um (`r22`) |
| Um (`r22`) to Cham (`r32`) | 2 | the rune just above: Mal (`r23`) to Zod (`r33`) |

- El, the lowest rune, is never made in the cube.
- Most of these recipes also take a gem. The collection does not follow gems: only the runes count in the deduction.

**The numbers of runes.** With its finds, the collection of a mode keeps the number of each rune that the last recorded scan saw in the saves of the mode. The runes are counted where the take-over counts (see [Taking over what exists](#taking-over-what-exists)), every rune included:

- a rune in a socket counts one;
- a stack of runes in the materials tab of a shared stash of Reign of the Warlock counts its quantity;
- any other rune counts one.

**The deduction.** At each scan of a started collection that read every save of the mode:

1. Without numbers kept, there is nothing to compare: every rune held is recorded as before. This happens to a collection kept before the numbers were, or taken over while a save could not be read.
2. Otherwise, for each rune whose number rose since the numbers kept (`gained` = now − before):
   1. The runes of the rank just below that are gone (`lost` = before − now, 0 when it rose) are those the cube can have used.
   2. The cube can have made `lost` ÷ the number one upgrade takes, rounded down. Runes upgraded in a row between two scans count too: the runes the cube made just below are added to those lost there (9 El make 3 Eld, which make a Tir, the Eld never being seen).
   3. When `gained` is more than what the cube can have made, at least one rune was picked up: the rune becomes a find, as any item seen by a scan. Otherwise it is taken as made in the cube and is not recorded.
3. The numbers of this scan replace those kept.

| Case | Before | After | What is recorded |
|---|---|---|---|
| 2 Ist upgraded into a Gul | 2 Ist | 1 Gul | nothing: the Gul was made in the cube |
| a Gul picked up | 2 Ist | 2 Ist, 1 Gul | the Gul |
| 3 Ist lost and 2 Gul gained | 3 Ist | 2 Gul | the Gul: 3 Ist make one Gul only, so the other was picked up |
| 2 El lost and an Eld gained | 2 El | 1 Eld | the Eld: an Eld takes 3 El |
| 3 Mal lost and a Gul gained | 3 Mal | 1 Gul | the Gul: 3 Mal make one Ist, one short of a Gul |
| 9 El lost and a Tir gained | 9 El | 1 Tir | nothing: 9 El make 3 Eld, which make a Tir |
| a Gul made in the cube, then nothing more | 1 Gul | 1 Gul | nothing: the number did not rise |
| a Gul made in the cube, then a second one picked up | 1 Gul | 2 Gul | the Gul |
| a Gul already found, a second one made in the cube | 1 Gul, 2 Ist | 2 Gul | nothing new: the Gul stays found |

- A rune found stays found: a find is never removed (see [A find is never removed](#a-find-is-never-removed)).
- The take-over does not change: the runes present at the take-over are found before, in both kinds of game, since the Chronicle holds no rune (see [Taking over what exists](#taking-over-what-exists)). The deduction only applies to the runes that appear afterwards.
- A rune made in the cube stays missing on the wall, even though the saves hold it (see [States of an entry](#states-of-an-entry)).

**A scan that missed a save.** A scan can miss a save in two cases:

- a save cannot be read: a character or a shared stash, whole or one of its items;
- the saves folder is missing.

Its runes are then missing from the scan. They would come back at the next scan as a false rise. A false find is worse than a late one, so:

| The collection keeps numbers | What a scan that missed a save does with the runes |
|---|---|
| no | records every rune held, as before. Keeps no numbers |
| yes | records no rune, and keeps the numbers of the last scan that read every save |

The next scan that reads every save compares its numbers with those kept: a rune picked up meanwhile is recorded then, a rune made in the cube meanwhile is not.

| The save that cannot be read | The modes whose scan missed a save |
|---|---|
| a shared stash, or a character whose mode is known (one of its items cannot be read) | its mode |
| a character whose file cannot be read: its mode is unknown | every mode |

Sources:

- the rune upgrade recipes: deduced from the game (`cubemain.txt`);
- the rule that a rune made in the cube is not a find, and the deduction between two scans: choices of the user;
- what a scan that missed a save does: a choice of the application.

### Novelties consulted

A choice of the application.

| Action | What happens |
|---|---|
| the number of novelties is asked | the number of finds of entries of the catalogue that are novelties; 0 when the collection is not started or cannot be read |
| the user consults the collection | every novelty is cleared; the finds stay |
| the user consults a collection without novelty | nothing changes, nothing is written |
| the clearing cannot be written | the novelties stay |

### The wall of the collection

The Collection tab shows the collection of the game mode shown. A choice of the application.

| The collection of the mode | What the tab shows |
|---|---|
| not started | what there is to find: the number of entries of each category |
| started | the wall of every entry of the catalogue, its percentages and its statistics |
| unreadable | that it cannot be read, nothing else |

The wall follows the groups of the catalogue (see [Groups of the catalogue](#groups-of-the-catalogue)):

| Level | Uniques | Set items | Runes | Runewords |
|---|---|---|---|---|
| category | uniques | set items | runes | runewords |
| sub-group | the family: weapons, armour, jewellery and charms | the set | none | none |
| second sub-group | the type of the base (see the table below) | none | none | none |
| third sub-group | weapons and armour: the tier of the base (normal, exceptional, elite); jewellery and charms: none | none | none | none |

The family and the type of a unique, from its base:

| Family | Label (en / fr) | Bases | Type | Source of the type |
|---|---|---|---|---|
| weapons | Weapons / Armes | the category weapon | the category of the type of the base in the interface of the game: axes, wands, maces, scepters, swords, daggers, spears, polearms, staves, bows, crossbows, Amazon, Sorceress, Assassin, throwing, javelins | `itemtypes.txt`, column `UICategory` of the `type` of the base; its label in the game strings (see [Item types](#item-types)) |
| armour | Armor / Armure | the categories helm, body armour, shield, gloves, boots, belt | the category of the type of the base in the interface of the game: helms, body armour, shields, gloves, boots, belts, then the class items in their own types: Barbarian, Necromancer, Paladin, Druid, circlets, Warlock | `itemtypes.txt`, column `UICategory` of the `type` of the base; its label in the game strings, except body armour (see [Item types](#item-types)) |
| jewellery and charms | Jewelry and charms / Bijoux et charmes | the categories amulet, ring, charm, jewel | the category of the base: amulets, rings, charms, jewels | the category of the base (see [Item types](#item-types)) |

The tier of a base (see [Item bases](#item-bases)):

| Tier | When | Source |
|---|---|---|
| normal | the base has a `normcode` and its code is neither the `ubercode` nor the `ultracode` of its row | `weapons.txt` and `armor.txt`, columns `normcode`, `ubercode`, `ultracode` |
| exceptional | its code is the `ubercode` of its row | the same |
| elite | its code is the `ultracode` of its row | the same |
| none | the base has no `normcode`: rings, amulets, charms, jewels | the same |

- Categories come in this order: uniques, set items, runes, runewords.
- The families and the types come in the order of their first entry in the catalogue.
- The body armour type takes the label of the body armour category of the application: "Body armor" / "Armures de corps". The game names its `UICategory` "Armor" / "Armures", like the family that holds it.
- The type of a weapon or armour base might have an empty `UICategory`. Then the unique is grouped by the category of its base instead: helms, shields… for an armour, weapons for a weapon. That group takes the label the application gives to the category (see [Item types](#item-types)).
- No base of the game is in that case: a test fails when a patch breaks it.
- The tiers come in the order normal, exceptional, elite. A tier without entry has no group.
- An entry whose base has no tier lies in its type directly, outside any tier: all the jewellery and charms. Every weapon and armour base of a unique has a tier.
- The entries come in the order of the catalogue, in each group.
- The label of a category, a family, a type or a tier is in the interface language.
- The name of a set or of an entry is in the item language.

The unique weapons and armour, by type and tier (normal / exceptional / elite):

| Family | Type | Reign of the Warlock | Expansion |
|---|---|---|---|
| weapons | axes | 10 / 10 / 8 | 10 / 10 / 8 |
| weapons | wands | 4 / 4 / 2 | 4 / 4 / 2 |
| weapons | maces | 8 / 8 / 10 | 8 / 8 / 10 |
| weapons | scepters | 3 / 3 / 3 | 3 / 3 / 3 |
| weapons | swords | 13 / 14 / 9 | 13 / 14 / 8 |
| weapons | daggers | 4 / 4 / 4 | 4 / 4 / 3 |
| weapons | spears | 5 / 5 / 3 | 5 / 5 / 3 |
| weapons | polearms | 6 / 6 / 4 | 6 / 6 / 4 |
| weapons | staves | 5 / 5 / 2 | 5 / 5 / 2 |
| weapons | bows | 8 / 8 / 3 | 8 / 8 / 3 |
| weapons | crossbows | 4 / 4 / 2 | 4 / 4 / 2 |
| weapons | Amazon | 0 / 3 / 3 | 0 / 3 / 3 |
| weapons | Sorceress | 0 / 1 / 2 | 0 / 1 / 2 |
| weapons | Assassin | 0 / 1 / 3 | 0 / 1 / 3 |
| weapons | throwing | 0 / 2 / 3 | 0 / 2 / 3 |
| weapons | javelins | 0 / 0 / 3 | 0 / 0 / 3 |
| armour | helms | 8 / 9 / 7 | 8 / 8 / 7 |
| armour | body armour | 15 / 15 / 7 | 15 / 15 / 7 |
| armour | shields | 8 / 8 / 6 | 8 / 8 / 6 |
| armour | gloves | 5 / 5 / 3 | 5 / 5 / 3 |
| armour | boots | 5 / 5 / 4 | 5 / 5 / 3 |
| armour | belts | 5 / 5 / 4 | 5 / 5 / 3 |
| armour | Barbarian | 0 / 1 / 3 | 0 / 1 / 3 |
| armour | Necromancer | 0 / 1 / 2 | 0 / 1 / 2 |
| armour | Paladin | 0 / 1 / 2 | 0 / 1 / 2 |
| armour | Druid | 0 / 1 / 3 | 0 / 1 / 3 |
| armour | circlets | 0 / 1 / 1 | 0 / 1 / 1 |
| armour | Warlock | 0 / 1 / 3 | none: the Expansion has no grimoire |

### States of an entry

A choice of the application.

| State | When | What the wall shows |
|---|---|---|
| missing | never found | its picture, greyed, and its name |
| owned | found, and the last scan sees at least one copy | its picture, its find and where each copy lies |
| no longer owned | found, but the last scan sees no copy | its picture with a discreet mark, and its find |

- An item the last scan holds but that the collection has not recorded yet stays missing: the scan that follows records it (see [Finds after a scan](#finds-after-a-scan)).
- A rune made in the Horadric Cube stays missing while the saves hold it, without its copies: it is not a find (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)).
- A copy counts wherever the scan sees it, as for the take-over (see [Taking over what exists](#taking-over-what-exists)). A copy in a socket lies where the item that holds it lies.
- The find of an entry gives its date, its origin and, for a find of the Chronicle, the name of what dropped it in the item language, when the game knows that source.

### Percentages of the collection

A choice of the application.

- The percentage of a group is its entries found divided by its entries, its sub-groups included.
- It is given for the whole collection, for each category and for each sub-group.
- A find whose entry is no longer in the catalogue of the mode is not counted: neither found, nor in the last finds, nor in the progress, nor in the novelties. It happens for a row a game patch removed, a row the collection now leaves out (a unique on a quest item, see [Rows left out of the collection](#rows-left-out-of-the-collection)), or a file changed by hand.

### Last finds

The 20 most recent finds, most recent first. Two finds of the same date come by their key. Each gives its name, its date, its origin and its source. A choice of the application.

- Only the finds of the Chronicle and those seen by a scan are listed.
- The finds found before the start are left out: they all carry the date of the take-over, so they would hide the real last finds of the Chronicle.
- Right after a take-over without any find of the Chronicle nor of a scan, the list is empty.
- The counts, the wall, the progress and the novelties still hold the finds found before.

### Progress of the collection

The number of entries found by the end of each day, from the first day of a find to the last. A choice of the application.

- A day is the local day of the machine.
- Only the days holding at least one find have a point.
- The finds found before the start count on the day of the take-over: their date is the take-over.
- The finds of the Chronicle count on the day the Chronicle gives.

### Dated collections

A dated collection counts only what is found after its start date (Backlog task TASK-86). A choice of the user.

| | Global collection | Dated collection |
|---|---|---|
| Content | everything the saves and the Chronicle ever held | only what is found after its start |
| Start | by itself, at the first scan that finds saves of the mode | on request of the user |
| Number per game mode | one, permanent | at most one in progress |
| End | never | complete at 100 %: it becomes a trophy. Or deleted by the user |

Each game mode has its own dated collection and its own trophies. Nothing of a mode touches another mode.

```mermaid
stateDiagram-v2
    [*] --> InProgress: the user starts it
    InProgress --> InProgress: each scan records its new finds
    InProgress --> Paused: a scan with the setting off
    Paused --> Paused: the setting still off, or a save cannot be read
    Paused --> InProgress: the first scan with the setting on that reads every save
    Paused --> [*]: the user deletes it, the setting on
    InProgress --> Trophy: a scan finds the last entry of the catalogue
    InProgress --> [*]: the user deletes it
    note right of Trophy : final state. Kept for good, read-only, never deleted
```

- A new dated collection starts only when none is in progress. The previous one must be complete, or deleted.
- A dated collection kept but unreadable counts as in progress: it blocks a new start until it is deleted.

Sources: choices of the user.

### Start of a dated collection

The user starts the dated collection of the game mode shown ([`EF-COL-12`](functional-specification.md#ef-col-12)). A choice of the user.

| Case | What happens |
|---|---|
| the setting of the dated collections is off | refused |
| a backup of the saves, a deletion of a backup, a restore of a backup of the collection or an import of the data runs | refused. The message names what runs |
| a dated collection of the mode is in progress, readable or not | refused |
| the dated collection of the mode is complete, but not a trophy yet | refused. The next scan made with the setting on keeps it as a trophy |
| a save of the mode cannot be read: a character or a shared stash, whole or one of its items | refused. The refusal names the first such save |
| the scan found no save of the mode | refused |
| the dated collection cannot be written | refused: nothing is started |
| otherwise | started now, with the start snapshot below. Nothing is found yet |

- The start is refused while a save cannot be read. The items of that save would be missing from the snapshot. They would count later as new.
- The start date is the time of the request.

Sources: the start on request and the refusal while a save cannot be read are choices of the user. The other cases are choices of the application.

### The start snapshot

The start snapshot keeps what the saves of the mode held at the start. Nothing it holds ever counts in the dated collection. A choice of the user.

| Kept | What it is |
|---|---|
| the identity of every complete item of the mode | its game identifier. When the identifier is 0, the content of the item instead (below) |
| the number of each rune | as the global collection counts them (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)) |

Which items the snapshot holds:

- every item of the characters and of the shared stash of the mode, wherever it lies, as for the take-over (see [Taking over what exists](#taking-over-what-exists));
- an item in a socket of another item, at every depth;
- an item that is no entry of the catalogue, such as a base;
- a miscellaneous item, whatever the setting that shows them;
- an item the scan ignores because its base is unknown to the kind of game.

The move buffer only keeps references. Its items stay in their saves, so the snapshot already holds them.

**The identity of an item.** The game gives each complete item an identifier. An identifier is not always unique: copied items share one, and some items carry the identifier 0. So:

| Identifier of the item | Its identity |
|---|---|
| not 0 | the identifier |
| 0 | the content of the item: its bytes, socketed items included, its place left out |

An item of identifier 0 is in the snapshot only when the snapshot holds an item of identifier 0 with the same content.

A rune is a compact item: it has no identifier. The snapshot keeps the number of each rune instead.

Sources: the identifier of an item comes from the save format. What the snapshot holds is a choice of the user and of the application.

### What a dated collection counts

A scan records in a dated collection, in this order:

1. **The Chronicle** of the shared stash of the mode (Reign of the Warlock only): each find dated from the start and out of every pause (see [The pause of a dated collection](#the-pause-of-a-dated-collection)).
2. **The items** of the mode that are not in the start snapshot: each entry they hold.
3. **The runes** whose number rose because one was picked up (see [Runes of a dated collection](#runes-of-a-dated-collection)).

```mermaid
flowchart TD
    A[An entry seen by a scan] --> C{Seen by the Chronicle?}
    C -- yes --> D{Found from the start date,<br/>out of every pause?}
    D -- yes --> Y[Counts, dated by the Chronicle]
    D -- no --> N[Does not count]
    C -- no --> R{A rune?}
    R -- yes --> P{Its number rose,<br/>and not by the Horadric Cube?}
    P -- yes --> Y2[Counts, dated by the scan]
    P -- no --> N
    R -- no --> I{The identity of its item<br/>is in the start snapshot?}
    I -- yes --> N
    I -- no --> Y2
```

| Case | Counts |
|---|---|
| an item dropped after the start | yes |
| an old item moved to another character or to the shared stash | no: same identity |
| a runeword made after the start in a new base | yes: a new item |
| a runeword made after the start in a base held at the start | no: the base keeps its identity. It enters only through the Chronicle, when the Chronicle dates its first find after the start |
| a find of the Chronicle dated from the start, even when the item is no longer in the saves | yes |
| a find of the Chronicle dated before the start | never |
| a find of the Chronicle dated in a pause | never |
| an entry found again | no: the first find stays |

- A find of a dated collection follows the rules of a find of the global collection: its origin, its date, the Chronicle as the reference (see [The Chronicle is the reference](#the-chronicle-is-the-reference)). It is never removed.
- A dated collection is never taken over: none of its finds is "found before".
- A Chronicle that cannot be read is skipped. The scan records the items alone.

Sources: the items and the Chronicle read from the saves: save format; what counts: choices of the user.

### Runes of a dated collection

A rune counts in a dated collection when one was picked up: its number rises above the number of the last recorded scan. A choice of the user.

- Before the first scan, the numbers of the start snapshot are the reference. So the runes held at the start never count.
- A rune made in the Horadric Cube does not count. The deduction is the one of the global collection (see [A rune made in the Horadric Cube is not a find](#a-rune-made-in-the-horadric-cube-is-not-a-find)).
- A rune spent, then found again, counts only when its number goes above the number of the last recorded scan.
- A scan that missed a save records no rune. It keeps the numbers of the last scan that read every save.

Sources: choices of the user.

### Finds of a dated collection after a scan

After each scan, the dated collection of each game mode, shown or not, records what the scan saw of that mode ([`EF-COL-13`](functional-specification.md#ef-col-13)). It records after the global collection of the mode. A choice of the application.

| The dated collection of the mode | What a scan does |
|---|---|
| none | nothing |
| kept but unreadable | nothing: it is neither read again nor rewritten |
| in progress, the setting of the dated collections on | records its finds, as [What a dated collection counts](#what-a-dated-collection-counts) says |
| in progress, the setting off | nothing |

| Case | What happens |
|---|---|
| new finds, or new numbers of runes | the dated collection is written |
| nothing new | nothing is written |
| the dated collection cannot be written | its changes stay in memory. The next scan writes it again. Nothing is lost |

- Each new find is a novelty (see [Novelties of a dated collection](#novelties-of-a-dated-collection)).
- The log records the new finds. It also records each rune taken as made in the Horadric Cube.

Sources: choices of the application.

### End of a dated collection: the trophy

A dated collection complete at 100 % becomes a trophy ([`EF-COL-14`](functional-specification.md#ef-col-14)). A choice of the user.

- The end date is the date of the scan that finds the last entry of the catalogue.
- A trophy keeps its start date, its end date and its finds. It does not keep the start snapshot, the numbers of runes nor the pauses.
- A trophy is read-only. It is never deleted.
- Once the trophy is kept, the mode has no dated collection in progress. A new one can start.
- The trophies of a mode are sorted by start date. Two trophies never have the same start date.

| Case | What happens |
|---|---|
| a scan finds the last entry | the complete collection is written, then kept as a trophy, then deleted |
| the trophies cannot be read, or a write fails | the complete collection stays as it is. Nothing is lost. The next scan tries again, and keeps it as a trophy once the trophies can be read |
| the setting of the dated collections is off | the complete collection stays as it is. It becomes a trophy at the first scan made with the setting on |
| a complete collection kept but not yet a trophy (a stop between two writes) | the next scan keeps it as a trophy |

The order of the writes is in [storage.md](../technical/storage.md#dated-collections-and-trophies).

Sources: the trophy, read-only and never deleted, is a choice of the user. The end date is a choice of the application.

### Novelties of a dated collection

A choice of the user.

| Setting of the dated collections | A dated collection in progress, readable | Novelties counted |
|---|---|---|
| on | yes | those of the dated collection |
| on | no | those of the global collection |
| off | yes or no | those of the global collection |

- When the user consults the collection, the novelties of the global collection are cleared. While the setting is on, those of the dated collection are cleared too.
- A collection without novelty is not written.
- When a clearing cannot be written, the novelties of that collection stay.

Sources: the badge of the dated collection is a choice of the user. The rest are choices of the application.

### Deletion of a dated collection

The user can delete the dated collection of the game mode shown, readable or not ([`EF-COL-15`](functional-specification.md#ef-col-15)). A choice of the user.

| Case | What happens |
|---|---|
| the setting of the dated collections is off, and the dated collection can be read | refused: the interface shows nothing about them |
| the setting of the dated collections is off, and the mode has none | refused |
| the setting of the dated collections is off, and the dated collection cannot be read | deleted as below. The interface does not offer it: only the API does |
| a backup of the saves, a deletion of a backup, a restore of a backup of the collection or an import of the data runs | refused. The message names what runs |
| the mode has no dated collection | refused |
| the dated collection cannot be set aside | refused: nothing changes |
| the dated collection cannot be deleted | refused: it stays |
| otherwise | its file is set aside in the data folder, as it is, then deleted. Its finds and their dates are lost |

- The global collection, the trophies and the dated collections of the other modes do not change.
- A new dated collection can then start.
- The application never reads back the file set aside.
- A backup, a restore or an import may copy or write the dated collection. So the start and the deletion never wait for them: they are refused while one of them runs.

Sources:

- choices of the user: the deletion and its confirmation, the deletion of an unreadable dated collection while the setting is off;
- choices of the application: setting the file aside first, the refusal while another action runs.

### Name of a collection set aside

Three actions set a file of a collection aside in the data folder:

- the restore of a backup of the collection ([`EF-COL-11`](functional-specification.md#ef-col-11));
- the import of the data ([`EF-DON-02`](functional-specification.md#ef-don-02));
- the deletion of a dated collection ([`EF-COL-15`](functional-specification.md#ef-col-15)).

The file goes to `set-aside\YYYYMMDD\`. Its name comes from the local time of the action. A choice of the user.

| Case | Name of the file |
|---|---|
| no file of that name yet | `<name>-HHMMSS.json` |
| the name is already taken, by an action in the same second | `<name>-HHMMSS-2.json`, then `-3`, and so on, up to `-100` |
| the names up to `-100` are all taken | the action is refused, and nothing changes |

- `<name>` is `collection-<suffix>` or `dated-collection-<suffix>`. The suffix is the one of the dated folders of the mode.
- A file set aside is never overwritten.
- A name already taken does not refuse the action, as long as fewer than 100 names are taken in the same second.
- The result and the log give the name really written.
- The restore of a backup of the saves sets the folder of a character aside. This folder takes no number. When it already exists, the restore is refused (see [The current character is set aside](#the-current-character-is-set-aside)).

Sources:

- choice of the user: the number added to a name already taken.

### The setting of the dated collections

A setting turns the dated collections off ([`EF-COL-16`](functional-specification.md#ef-col-16)). It is on by default. A choice of the user.

| The setting | What happens |
|---|---|
| on | the dated collections work as the sections above say |
| turned off | a scan runs at once. It pauses the dated collection in progress of each mode |
| off | the dated collections stop (below) |
| turned on again | a scan runs at once. It resumes the paused dated collections (see [The pause of a dated collection](#the-pause-of-a-dated-collection)) |

While the setting is off:

- the interface shows nothing about the dated collections;
- the dated collection in progress and the trophies are kept as they are. Nothing is deleted;
- the scans record nothing in the dated collection: no find, no number of runes, no trophy;
- starting a dated collection is refused;
- deleting one is refused too, unless it cannot be read (see [Deletion of a dated collection](#deletion-of-a-dated-collection)).

Also:

- The global collection does not depend on this setting.
- The application warns the user who turns the setting off. Nothing counts until the setting is on again. What is found meanwhile never counts.
- Turning the setting off or on is logged.

Sources: the setting and what it keeps: choices of the user.

### The pause of a dated collection

While the setting is off, the dated collection in progress of each mode is paused. What is found during a pause never counts ([`EF-COL-16`](functional-specification.md#ef-col-16)). A choice of the user.

1. **The pause starts** at the first scan made with the setting off. Turning the setting off runs that scan at once. The start of the pause is kept in the file of the dated collection, so it survives a restart of the application.
2. **During the pause**, the scans record nothing in the dated collection.
3. **The resume** comes at the first scan made with the setting on that reads every save of the mode:
   - every item the saves hold then joins the start snapshot;
   - the number of each rune held becomes the number kept;
   - the pause ends at the date of that scan. Its start and its end are kept with the dated collection;
   - that scan records no find.
4. **A save that cannot be read** at the resume: the dated collection stays paused. The resume waits for a scan that reads every save. Otherwise the items of the unread save would be missing from the snapshot, as at the start.

```mermaid
flowchart TD
    A[A scan, the dated collection paused] --> S{The setting is on?}
    S -- no --> P[Stays paused, records nothing]
    S -- yes --> R{Every save of the mode read?}
    R -- no --> P2[Stays paused, the resume waits]
    R -- yes --> U[Resumed: the items held join the snapshot,<br/>the runes held are the numbers kept,<br/>no find recorded]
```

| Found during a pause | Counts |
|---|---|
| an item still in the saves at the resume | never: it joins the start snapshot |
| an item no longer in the saves at the resume (dropped, used) | never: the scans of the pause recorded nothing |
| a rune picked up | never: the numbers of the resume become the numbers kept |
| a find of the Chronicle dated in the pause, from its start to its end | never, at the resume or later. The Chronicle is read again at each scan, so the pauses stay with the dated collection |
| anything, while a save cannot be read at the resume | never: the pause goes on until a scan reads every save |

- A complete dated collection is not paused. It becomes a trophy at the first scan made with the setting on.
- A trophy does not keep the pauses of its dated collection.

Sources: the pause and what it loses are choices of the user. The resume waits for every save for the same reason as the refusal of the start.

### Backups of a collection

Each backup of the saves, whatever triggers it, also copies the collection of each game mode into the dated folder of that mode in the backup folder ([`EF-COL-10`](functional-specification.md#ef-col-10)). A choice of the application.

```mermaid
flowchart TD
    A[Backup of the saves] --> B{Collection, dated collection<br/>or trophies of the mode}
    B -- not started, or none --> N[Nothing]
    B -- unreadable --> W[Not copied, a warning in the log]
    B -- some trophies --> C{Backup of the day<br/>holds the same?}
    B -- a collection or<br/>a dated collection --> E{Empty, and the mode<br/>has no character?}
    E -- yes --> L[Not copied: a backup<br/>made earlier in the day stays]
    E -- no --> C
    C -- yes --> U[Left as it is: counted unchanged]
    C -- no --> D[its file written<br/>in the dated folder of the mode]
    D -- written --> K[Counted copied]
    D -- refused --> F[Counted failed:<br/>the backup ends with an error]
```

| Case | What the backup does |
|---|---|
| the collection of the mode is not started | nothing, no log |
| the collection is empty and the mode has no character | it is not copied. A `collection.json` already in the backup of the day stays as it is |
| the collection is started, and it holds at least one find or the mode has a character | it is written as `collection.json` at the top of the dated folder of the day of its mode |
| the backup of the day already holds the same collection | it is left as it is |
| the collection cannot be read | it is not copied. The good collection of the backup of the day stays. The log says so |
| the mode has no character nor shared stash, but it has trophies or a collection, dated or not, with at least one find | its dated folder is created. It holds only the files of the collections and of the trophies copied |
| the mode has a shared stash but no character, and its collection is empty | its dated folder is created with the shared stash. No `collection.json` is written. One already written that day stays as it is |

The backup also copies the dated collection and the trophies of each mode, next to the collection:

| Case | What the backup does |
|---|---|
| the dated collection is empty and the mode has no character | it is not copied. A `collection-dated.json` already in the backup of the day stays as it is |
| the mode has a dated collection, and it holds at least one find or the mode has a character | it is written as `collection-dated.json`, unless the backup of the day already holds the same one |
| the mode has at least one trophy, with or without a character | the trophies are written as `collection-trophies.json`, unless the backup of the day already holds the same ones |
| the mode has no dated collection, or no trophy | no such file |
| the dated collection or the trophies cannot be read | not copied. The file of the backup of the day stays. The log says so once |

What "empty" and "character" mean here:

- A collection, dated or not, is empty when it is started but holds no find. A find whose entry is no longer in the catalogue still counts.
- A mode has a character when the backup takes at least one, in the saves folder or in an archive folder. The characters of the table below do not count, and their files are not copied.
- When a mode has only such characters, it is treated as a mode without a character.
- The shared stash is not a character. It is copied as it is, whatever it holds.

| Character that does not count | What the backup does |
|---|---|
| its save cannot be opened, or the date of its save cannot be read | it counts a failure: the backup ends with an error |
| its save opens, but its content cannot be read | the same |
| a Classic character | it ignores the character, without an error nor a line in the log |
| a character of an unknown game version | the same |

When a mode has nothing to copy:

- It gets no dated folder.
- If an empty collection was left out, the log names the mode. It names it again at each backup.
- The backup adds nothing to its dated folders already written. It does not delete them for that reason either. They still count among the [backups kept](#backups-kept).
- The history of that backup does not name a dated folder of the mode, even when one was written earlier in the day.

When a mode has something to copy, it gets its dated folder. A dated folder already written that day is completed as usual. The log does not name the mode as left out.

Other rules:

- The collection copied is the one the application holds: the file of the data folder with what was recorded since.
- A mode has one backup of its collection per day. It is deleted with its dated folder when the oldest backups are removed ([Backups kept](#backups-kept)).
- In the history of the backups, the collection counts like a file: copied, unchanged or failed.
- A collection that fails to be copied makes the backup fail, like a file that cannot be copied. That backup then removes no older backup.
- Nothing is written in the saves folder: the backup folder is never inside it ([`RG-COP-04`](functional-specification.md#rg-cop-04)).
- A backup that cannot copy the saves (saves folder missing, backup folder inside the saves folder) copies no collection either.
- `collection.json`, `collection-dated.json` and `collection-trophies.json` are never taken for a character, a shared stash nor an archive folder.

#### Restore of a backup

The user can restore the collection of the mode shown from a backup ([`EF-COL-11`](functional-specification.md#ef-col-11)). A choice of the application.

```mermaid
flowchart TD
    A[Restore of the collection of a dated backup] --> R{A backup of the saves, a deletion of a backup,<br/>an import of the data or another restore runs?}
    R -- yes --> X1[Refused: wait for its end,<br/>the message naming what runs]
    R -- no --> B{collection.json in the dated folder<br/>of the mode shown?}
    B -- no --> X2[Refused: no backup of the collection]
    B -- yes --> C{The backup of the collection<br/>can be read?}
    C -- no --> X3[Refused: never restored]
    C -- yes --> DT{The dated collection and the trophies<br/>allow it? See below}
    DT -- no --> X6[Refused: nothing changed]
    DT -- yes --> S{The mode has a collection file?}
    S -- no --> W[The backup of the collection<br/>written as the collection]
    S -- yes --> T[The file copied as it is<br/>to the versions set aside]
    T -- refused --> X4[Refused: nothing changed]
    T -- copied --> W
    W -- written --> D[Shown at once;<br/>the next scans record into it]
    W -- refused --> X5[Failed: the error is shown]
```

| Case | What the restore does |
|---|---|
| a backup of the saves is running | refused, as the deletion of a backup |
| a backup is being deleted | refused |
| an import of the data is writing | refused, as the deletion of a backup |
| another backup of the collection is being restored | refused |
| the dated folder of the mode shown holds no `collection.json`, or does not exist | refused |
| the backup of the collection cannot be read | refused: it is never restored |
| the current collection is readable or not | it is set aside first, as it is, with the date and time of the restore |
| the mode has no collection file | nothing is set aside |
| the current collection cannot be set aside | refused, nothing changed |
| the backup holds another dated collection than the one in progress, and the user made no choice | refused, nothing changed: the user must choose (below) |
| the backup brings trophies or a dated collection, and the trophies of the mode cannot be read | refused, nothing changed |

- The restore replaces the whole collection with the one of the backup: its start date, its finds, their dates and sources, and the numbers of runes.
- The finds recorded since the backup are lost from the collection. The version set aside keeps them.
- The novelties are those of the backup: the finds not yet seen when the backup copied the collection.
- The next scan records as novelties, as usual, what the saves hold and the backup does not ([`EF-COL-03`](functional-specification.md#ef-col-03)).
- The restore only takes the backup of the mode shown. It never reads the dated folders of the other modes.

#### Dated collection and trophies of a backup

A backup of the collection also holds the dated collection and the trophies of its mode, when the mode had some. A restore brings them back with the collection ([`EF-COL-11`](functional-specification.md#ef-col-11)). An import of the data follows the same rules for each dated collection and each list of trophies of its zip ([`EF-DON-02`](functional-specification.md#ef-don-02)). A choice of the user.

**The trophies** of the backup are added to those of the mode:

- a trophy is added only when the mode has no trophy of the same start date;
- no trophy of the mode is ever lost nor replaced;
- trophies of the backup that cannot be read add nothing. The rest is restored, and the log says so.

**The dated collection in progress** can already be won. This happens when a trophy of the backup has the start date of the dated collection in progress. That trophy is an older copy of the same dated collection, completed elsewhere. Then:

- the trophy is added, like the others;
- the dated collection in progress is set aside in the data folder, as it is, then removed. So a new one can start;
- no question is asked about the dated collection, even when the backup also holds one;
- when the set-aside fails, nothing changes;
- a dated collection in progress that cannot be read has no start date. It is never ended this way.

Only a trophy brought by the backup ends it. A trophy already kept by the mode does not.

**The dated collection** of the backup:

| Case | What happens |
|---|---|
| the backup holds no dated collection | the dated collection of the mode is kept, unless a trophy of the backup ended it |
| the dated collection of the backup cannot be read | not put back. The rest is restored, and the log says so. The one in progress is kept, unless a trophy of the backup ended it |
| a trophy of the mode, or of the backup, has its start date | not put back: it is already complete |
| the mode has no dated collection in progress | put back |
| a trophy of the backup ended the one in progress | put back, without a question, once the one in progress is set aside |
| the dated collection in progress has the same start date | it is replaced by the one of the backup, without a question |
| another dated collection is in progress, readable or not | the user chooses which one to keep. Without a choice, the restore is refused and nothing changes |
| the user keeps the one in progress | the one of the backup is not put back |
| the user takes the one of the backup | it replaces the one in progress |

The rows are read in this order: the first one that matches applies.

- A dated collection in progress that is replaced or ended is first set aside in the data folder, as it is. When that fails, nothing changes.
- A dated collection in progress that is ended is removed after the trophies are written.
- Everything is decided before the first write. So a refusal never leaves half a restore.
- The dated collection put back is the one shown at once. The next scans record their finds into it.
- An import asks one choice for the whole zip. It applies to every mode of the zip in conflict.

```mermaid
flowchart TD
    W{A trophy of the backup has the start date<br/>of the dated collection in progress?} -- yes --> E[The one in progress is set aside.<br/>It is removed, unless the one of the backup takes its place]
    W -- no --> A
    E --> A
    A[Dated collection of the backup] --> N{The backup holds one?}
    N -- no --> K0[Nothing put back]
    N -- unreadable --> K1[Not put back, a warning in the log]
    N -- yes --> T{A trophy has its start date?}
    T -- yes --> K2[Not put back]
    T -- no --> P{A dated collection in progress?}
    P -- "no, or ended by a trophy" --> R1[Put back]
    P -- same start date --> R2[Set aside, then replaced]
    P -- another one, or unreadable --> C{The choice of the user?}
    C -- none --> X[Refused: nothing changed]
    C -- keep --> K3[The one in progress is kept]
    C -- replace --> R2
```

Sources:

- choices of the user: bringing back the dated collection and the trophies, the choice of the user, ending the dated collection in progress when a trophy of the backup already won it, restoring the rest when the dated collection of the backup cannot be read;
- choices of the application: the replacement without a question on the same start date, the unreadable copies, the set-aside.
