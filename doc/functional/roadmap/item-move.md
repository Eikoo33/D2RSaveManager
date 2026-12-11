# Moving items between save files

> Working file of the feature (branch `feature/item-move`, created from `main` on 2026-12-11). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to [archive/](archive/). The user-facing description is in the [roadmap](../roadmap.md).

**State (2026-12-11): development started on the branch, with increment 1; the main decisions are taken (see [Decisions taken](#decisions-taken)).** The feature was first described as a copy; it is a **move** (user decision, 2026-12-11). The plan below is a proposal of the orchestrator; the decisions are the user's.

## Goal

One or more items are moved from a character or a shared stash to another one: the item leaves its source and appears in its destination, it never exists twice. It is the first feature that modifies the content of a save, whereas archiving only moves files.

What the roadmap already states:

- the moved item is never modified, unique identifier included: only its position changes;
- the free space is checked by the backend;
- each modified file is written through a temporary file then renamed, after a safety copy, with rollback on error. A move between two files rewrites both: either both are written or neither is, so that an item is neither lost nor doubled;
- the action is refused while D2R is running, and cannot be forced (unlike archiving): the interface shows a warning popup that says so (user decisions, 2026-12-11);
- a preview is shown before anything is written.

## Approach: graft the bytes, do not rewrite the file

Chosen by the user on 2026-12-11. The roadmap planned a full binary writer (read, write, identical re-read). The rule "the moved item is never modified" allows something narrower:

1. the reader records, for each item, the range of bytes it occupies in its file, its socketed items included;
2. moving inserts this range as it is into the destination file, and only changes the bits of the position (mode, page, column, row, body location for an equipped item);
3. the same range is cut out of the source file (inside one file, a move between the inventory, the stash and the cube only changes the bits of the position);
4. what depends on it is corrected in both files: the item count of the list, the size and the checksum of the `.d2s`, the size of the tab of the `.d2i`.

Nothing has to re-encode an item (Huffman codes, properties). The risk is limited to a few fields, each checked by reading the result again.

Two facts this approach relies on:

- every item starts and ends on a byte boundary: **established** by increment 1a on the reference saves (`.d2s` v97, v98, v99 and v105, `.d2i` v105, materials tab included): the bytes of an item read alone give the same item, and the items of a list are contiguous. No reference save is in v100 to v104 nor has an item on a corpse, a mercenary or a golem: these cases are only covered by synthetic tests;
- where the bits of the position are, in each version: **established** by increment 2a: in every version (v97 to v105) and every item format (compact, complete, ear), the mode and the position are bits 35 to 52 of the item (bytes 4 to 6): mode (3 bits), body location (4), column (4), row (4), page + 1 (3). Only an item on the ground has a longer position (16-bit column and row): it is refused. The game writes an equipped item with its column equal to its slot, row 0 and no page; a stored item with body location 0.
- the size and the checksum of a `.d2s`: **established** by increment 2b: the size of the file is a `u32` little-endian at offset 8, the checksum a `u32` little-endian at offset 12; the checksum is computed over the whole file, its own four bytes counted as zero, by rotating the sum one bit to the left then adding the byte (verified on the 7 reference characters). An item inserted goes at the end of its list.

Also established by increment 1b on the reference saves: the count of each list (after `JM`) is its number of top-level items, the mercenary list exists exactly for an expansion character with a mercenary, and the tabs of the `.d2i` are contiguous, each one as long as the size of its header. Choices of the orchestrator for the graft: a tab that declares a size larger than the file has its range cut at the end of the file, and the graft into a `.d2i` (increment 3) refuses a tab whose declared size differs from its range, and checks that the size still fits in its 16 bits; a list read only in part has no range (`None`), and the move refuses any source or destination file with a reading error (increment 6); the corpse and golem lists have no range (neither a source nor a destination).

## Increments (proposal)

| # | Content | Where | State |
|---|---|---|---|
| 1a | The reader exposes the byte range of each item (`Item.byte_range`, absolute, socketed items included) | `d2r-save` | **done** (2026-12-11) |
| 1b | The reader exposes where each item list lies (`ItemListSpan`: offset of the count, range of the items) for the character and its mercenary, and for each stash tab its range, its version and its list (`TAB_SIZE_OFFSET`: size of the tab, 16 bits) | `d2r-save` | **done** (2026-12-11) |
| 2a | Position of an item rewritten in its bytes (`d2r_save::item_position::place_item`: stored in the inventory, the cube or the stash, or equipped in slot 1 to 12; only bits 35 to 52 change; refused: out of range, unreadable, extra bytes, on the ground) | `d2r-save` | **done** (2026-12-11) |
| 2b | Graft into a `.d2s` and removal from it (`d2r_save::graft`: `remove_item`, `insert_item`, `move_item` in place, `d2s_checksum`): insertion or cut, count, size, checksum; reading the result gives the original model plus, or minus, the item; refused: other version, not exactly one item, full list, unreadable file or list | `d2r-save` | **done** (2026-12-11) |
| 3 | The same for a tab of a `.d2i` (`d2r_save::stash_graft`: `remove_item`, `insert_item`, `move_item` inside a tab or between two tabs of the file; item count and 16-bit size of the tab rewritten; refused: no such tab, not a normal tab, no list, declared size other than the range, list overflowing the tab, not an item, tab too large, other version, position out of range, not one item). A `.d2i` has no global size nor checksum | `d2r-save` | **done** (2026-12-11) |
| 4a | Free space in a grid: chosen cell (outside the grid, occupied), first free cell column by column, several items all or nothing (`d2r_core::placement`) | `d2r-core` | **done** (2026-12-11) |
| 4b | Cells taken in a real grid (`d2r_core::placement::occupancy`): grid chosen by location, potions and items on the ground included, an occupant of unknown or zero size on one cell, an item to move of unknown size refused | `d2r-core` | **done** (2026-12-11) |
| 4c | Equipment of the character (`d2r_core::placement::equipment::check_equip`): slot from the body locations of the item types, free slot, rules of the hands, class restriction as a warning (`EquipWarning::Class`); the mercenary is refused until 4d | `d2r-core` | **done** (2026-12-11) |
| 4d | Equipment of the mercenary: type of the mercenary kept by the reader (`Character.mercenary_type`, `None` without a mercenary), `hireling.txt` embedded, what each mercenary accepts | `d2r-save`, `d2r-core` | type read and `hireling.txt` embedded (`d2r_core::mercenaries`: `MercenaryKind`, equivalent class) **done** (2026-12-11); rule of the equipment of the mercenary done in 4g |
| 4g | Equipment of the mercenary (`check_equip` with `Wearer::Mercenary`): the rule validated by the user per kind of mercenary, class items refused through its equivalent class, refusals `NoMercenary`, `UnknownMercenary`, `NotAMercenarySlot`, `MercenaryCannotUse`, `ClassRestricted`; in its own file, an item worn by the mercenary leaves its own slot too | `d2r-core`, `d2r-app` | **done** (2026-12-11) |
| 4e | Strength and dexterity of the character (base values) read, warnings against the requirements | `d2r-save`, `d2r-core` | **done** (2026-12-11): `Character.strength`, `dexterity` (stats 0 and 2), then `EquipWarning::Strength` / `Dexterity` against `reqstr` / `reqdex` of the base |
| 4f | Level warning, once the required level counts affixes, runewords and socketed items (roadmap item "Required level") | `d2r-core` | to do |
| 5a | Rewrite of one or more saves, all or nothing: port `SaveRewriter`, use case `rewrite_saves` (`<file>.bak`, `<file>.tmp`, put back from the `.bak` if a rename fails) | `d2r-app` | **done** (2026-12-11) |
| 5b | Adapter of `SaveRewriter` on the disk (`FsSaveStore`: replace in one step, copy and write overwrite then `sync_all`; a read-only save is refused) | `d2r-infra` | **done** (2026-12-11) |
| 5c | `*.bak` and `*.tmp` left out of the scheduled backup and of the git commit of the saves (`backup::is_left_out`, exclude pathspecs; RG-COP-05) | `d2r-app`, `d2r-infra` | **done** (2026-12-11) |
| 6a | Preview of a move between characters (`d2r_app::item_move::move_service::MoveService::preview`, `item_id::ItemId`): game running, files read again, allowed source, version, chosen or first free cell, equipment through `check_equip` with its warnings, cube refused without a cube (`ItemMoveError`) | `d2r-app` | **done** (2026-12-11) |
| 6a' | Execution of a move between characters (`MoveService::execute`): same checks, fingerprint of the item checked last (`ItemChanged`), graft (`move_item` in place inside one list, otherwise remove then insert, the mercenary list included), control reading of each rewritten file (every list holds exactly the expected bytes), `rewrite_saves`, library invalidated once the rewrite is attempted | `d2r-app` | **done** (2026-12-11) |
| 6b | Preview of a move from or to a tab of a shared stash: a stash is designated `<folder>/<file>.d2i` and its items numbered as by the scan (normal tabs and materials tab in file order, chronicle not counted); target `Target::StashTab { tab, cell }` (normal tabs counted from 1); a stack of the materials tab refused (`MaterialsTab`); `NoSuchTab`, `TargetNotInSave` (a grid or a slot for a stash, a tab for a character), `StashNotFound`; version compared tab by tab; a stash with a reading error in any tab refused whole (`Unreadable`); executing such a move is refused for now (`StashNotWritable`) | `d2r-app` | **done** (2026-12-11) |
| 6b' | Execution of a move from or to a shared stash: graft by `stash_graft`, its errors, control reading tab by tab, `StashNotWritable` removed | `d2r-app` | to do |
| 6c | One write at a time (`d2r_app::saves_write_lock::SavesWriteLock`, created once by the facade): the archiving takes it; the move takes it in `execute` once wired (6c') | `d2r-app` | **done** (2026-12-11) |
| 6c' | `MoveService` built by the facade with the shared lock, taken at the start of `execute` | `d2r-app` | to do |
| 6d | The scheduled backup and the git commit of the saves take the same lock while they read the saves, so that a backup never holds an item twice (or not at all) between the two replacements of a move | `d2r-app` | to do |
| 7a | `ItemRecord.contentHash`: fingerprint of the item (`content_hash` of its bytes, 16 hex digits), computed by the scan from the bytes kept in the parse cache; contract and golden files | `d2r-app` | **done** (2026-12-11) |
| 7b | Routes of the preview, the move and the buffer, translated messages, contract, golden files | `d2r-http` | to do |
| 8a | Buffer, references: `d2r_save::Item.identifier` (32-bit identifier of a complete item); `d2r_core::move_buffer`: `ItemReference` (file, list, range, identifier, hash, name), `resolve` over candidate files (found, modified, missing), `content_hash` (FNV-1a without the position bits), `MoveBuffer::add` refuses the same item twice | `d2r-save`, `d2r-core` | **done** (2026-12-11) |
| 8b | Buffer kept in the data folder (`move-buffer.json`, see [storage.md](../../technical/storage.md)): port `MoveBufferStore`, adapter `JsonMoveBufferStore`, `BufferService` add / list / remove / clear; candidate files: the folder of the reference, then the root, then the archive folders by name; missing or modified references removed with the name of the item, references whose file cannot be read kept as unverified | `d2r-app`, `d2r-infra` | **done** (2026-12-11) |
| 8c | Buffer wired into the facade (`inbound::BufferCommands`: add, list, remove, clear, on the saves folder and in the item language of the settings) and the server (`JsonMoveBufferStore` on the data folder) | `d2r-app`, `d2r-server` | **done** (2026-12-11) |
| 9a | Interface: selection of the items to move (a checkbox per movable item in the lists of `CharacterDetail` and `StashDetail`, picked tiles outlined in gold, `MoveSelectionBar` with the count and "Unselect all"); the selection is emptied when a picked item disappears | `frontend` | **done** (2026-12-11) |
| 9b | Interface: "Move to…", preview and warning popup; then the dual view and drag and drop | `frontend` | to do |

Increments 1 to 3 do not depend on 4 and 5: they can run in parallel. The buffer (8) and the dual view can come in a second delivery.

The manual trial first planned (does the game load two items with the same identifier?) is dropped: a move never doubles an item.

The refactoring batch E ([refactoring backlog](../../technical/refactoring-backlog.md)), which changed `d2r-save/src/item.rs`, is done (E9 included, 2026-12-11): increment 1 can start.

## Decisions taken

| Date | Decision |
|---|---|
| 2026-12-11 | While D2R is running, the interface shows a **warning popup** and the move is **blocked**: no way to force it, unlike archiving (RG-ARC-04) |
| 2026-12-11 | Items can be moved by **drag and drop**. The order of delivery is left to the orchestrator: selection, "Move to…" and preview first (the smallest interface that exercises the whole backend), then the dual view and drag and drop. The backend accepts a chosen cell from the start |
| 2026-12-11 | The feature is a **move**, not a copy: the item is removed from its source |
| 2026-12-11 | The **buffer only holds references** to the items to move: an item put in the buffer stays in its save until it is dropped. Nothing is lost if the file of the buffer is. To design in increment 8: what a reference is made of (file, list, position, and a way to recognise the item), and what happens to a reference whose item has moved or disappeared since (the game was played, the save archived) |
| 2026-12-11 | A **move inside one file** is in the scope (inventory, personal stash and cube of the same character, or two tabs of the same shared stash): only the bits of the position change, one file is rewritten |
| 2026-12-11 | **Graft of bytes**, not a full writer |
| 2026-12-11 | **Sources and destinations**: the inventory, the personal stash and the cube of a character, the normal tabs of the shared stash, and also the equipment of the character and of its mercenary, as a source and as a destination. Not kept: the materials, runes and gems tabs (stacks) and the chronicle |
| 2026-12-11 | Source and destination files of **different versions**: refused at first, with a clear message |
| 2026-12-11 | **Safety copy next to the file**: before a `.d2s` / `.d2i` is rewritten, it is copied as `<file name>.bak` in the same folder (`Name.d2s.bak`). **Only the last copy is kept**: each move overwrites the previous `.bak` of the file |
| 2026-12-11 | **Equipping** (character and mercenary): the backend refuses a taken slot and a type the slot does not accept (a helm in a hand, a type the mercenary does not take). The level, the strength, the dexterity and the class restriction do not block: they are shown as a **warning in the preview** |
| 2026-12-11 | The safety copies (`*.bak`) and the temporary files (`*.tmp`) of the saves folder are **left out of the scheduled backup and of the git repository of the saves**: neither copied nor committed. To do in its own increment (5c) |
| 2026-12-11 | Choices of the orchestrator for the free space: an item already in the grid whose size is unknown or zero takes one cell at its position; an item to move whose size is unknown or zero is refused; an item that the application shows in a grid (on the ground, modes 5 to 7) takes its cells there |
| 2026-12-11 | **Equipment, first the character**: increment 4c checks the equipment of the character only; equipping the mercenary is refused until increment 4d, which makes the reader keep the type of the mercenary and embeds the game table `hireling.txt` |
| 2026-12-11 | **Rules of the hands, those of the game, blocking**: a two-handed weapon needs the other hand empty; two weapons only for a barbarian (his one-or-two-handed swords included), two claws only for an assassin; a shield in either hand; quiver matched with its weapon (arrows with a bow, bolts with a crossbow); slots 11 and 12 only for an expansion character |
| 2026-12-11 | **Strength and dexterity warnings later**, against the **base** values (points given): a later increment of `d2r-save` reads them. Increment 4c only warns about the class |
| 2026-12-11 | **Level warning after the complete required level**: the required level known today does not count magic and rare affixes, runewords and socketed items; the level warning waits for the roadmap item "Required level" |
| 2026-12-11 | A `.bak` already tracked by the git repository of the saves is left as it is (no `git rm --cached`): its changes are no longer committed (choice of the orchestrator); the extension is compared without case |
| 2026-12-11 | **Unknown base in the other hand** (an item whose base is not in the tables): it does not block equipping (choice of the developer of 4c, accepted by the orchestrator) |
| 2026-12-11 | **`hireling.txt`**: taken from the user's D2R, which only holds it in its CASC archives. An extractor (CascLib / CascView, MIT) is downloaded into a temporary folder outside the repository; the archive files are **copied** first and only the copy is opened: **nothing is done in the game folder** (user decision). The tool and the copy are deleted afterwards |
| 2026-12-11 | **Buffer, finding the item again**: a reference is searched in its file, then in the file of the same name of the other archive folders (the character may have been archived since) |
| 2026-12-11 | **Buffer, reference not found**: it is removed from the buffer with a message naming the item |
| 2026-12-11 | **Buffer, item found by its identifier but modified** (its bytes differ): it is removed from the buffer with a message saying that the file was modified |
| 2026-12-11 | **Buffer while D2R runs**: adding to the buffer is allowed (it writes no save); dropping stays blocked |
| 2026-12-11 | Choices of the orchestrator for the buffer: each reference keeps the name of the item for the messages; a change of saves folder makes the references missing (so removed with a message); the bytes are recognised by an FNV-1a hash written by hand; the buffer is `move-buffer.json` in the data folder; identical items without identifier are interchangeable; the same item is not added twice |
| 2026-12-11 | **`hireling.txt`, what it gives**: its `Id` is the type of the mercenary read in the save (Eikar 34, Lydia 11: Act 2); only the rows `Version` 100 (expansion) count; one table for every save version; its `Class` gives the kind of mercenary (271 Rogue, 338 Desert, 359 Iron Wolf, 560 and 561 Barbarian) and `equivalentcharclass` the class whose restricted items it may take (`ama` Rogue, `bar` Barbarian). The file is embedded whole, as extracted (`d2r-core/donnees/excel/hireling.txt`, SHA-256 `5401a233…cfa8b`, D2R 3.4.95032). The game data hold no rule of the weapons each mercenary takes |
| 2026-12-11 | **Equipment of the mercenary** (validated by the user, from Maxroll, Amazon Basin and DiabloBytes; no source reports a change in Reign of the Warlock): Rogue (Act 1): bows and Amazon bows, no crossbow; Desert (Act 2): spears, polearms and javelins, no Amazon spear; Iron Wolf (Act 3): one-handed swords and a shield, the class shields (paladin, necromancer) refused; Barbarian (Act 5): one sword, one- or two-handed, or two one-handed swords, barbarian helms allowed. All: any helm and circlet, any body armour; druid pelts refused; gloves, belt, boots, rings and amulet refused |
| 2026-12-11 | **Strength and dexterity warnings**: against the requirement of the base only (`reqstr` / `reqdex`): the ethereal reduction, the "requirements -x%" affix, the requirements of uniques and set items, runewords and socketed items are not counted; the character is compared on its base values, without the bonuses of its items; warnings in the order class, strength, dexterity, none after a refusal; an empty or invalid requirement is 0 |
| 2026-12-11 | **Graft into a `.d2i`** (increment 3, choices of the orchestrator): a module of its own (`stash_graft`); only the normal tabs (the type of the tab header), materials, chronicle and unknown types refused; the refusal concerns the tab, not the rest of the file; a tab whose item list overflows its range is refused; a move takes a cell of the shared stash |
| 2026-12-11 | **Buffer, identifying the item** (increment 8a, choices of the orchestrator): the reader keeps the 32-bit identifier of a complete item (`Item.identifier`); the hash leaves out the position bits (35 to 52), so an item only moved in the game is not seen as modified; with an identifier, the item is looked for in every list of the file, the first candidate file that holds it decides (found if same hash, modified otherwise); without identifier, same hash in the same list only, its recorded place first, then the first identical item (never "modified"); socketed items are never looked for alone; a duplicate is the same identifier in a file of the same name, or without identifier the same place of the same file |
| 2026-12-11 | **Cube without cube**: the cube of a character who carries no Horadric Cube (`box`, in the inventory or the personal stash) is refused as a destination: the item would be invisible in the game (user decision) |
| 2026-12-11 | **Equipment of the mercenary, choices of the orchestrator** (increment 4g): an item reserved for another class than the equivalent class of the mercenary is **refused** (a warning for the character); the rule is built from the families of item types, the class column of `itemtypes.txt` removing the class items (Amazon spears for the Desert, class shields for the Iron Wolf, barbarian helms except for the Barbarian, druid pelts, assassin armour); a barbarian mercenary may hold a one-handed sword in the left hand alone; the quiver is refused to the Rogue; the mercenary gets no strength nor dexterity warning (not read in the save) |
| 2026-12-11 | **Move, choices of the orchestrator** (increment 6a): the source is named by its API identifier `<folder>/<name>#<n>`, resolved on the file read again at the time of the move; inside one file the moved item frees its own cells and slot first; a socketed item has no API number, so it cannot be named; checks in the order: game running, source file, item, allowed source, destination file, version, size, cell or equipment. The guard against an item that changed since the scan comes with the execution (6a') |
| 2026-12-11 | **Buffer, unreadable candidate file** (choice of the orchestrator): when a candidate file exists but cannot be read (locked while D2R writes it, reading error, or a `.d2s` read only in part), the reference is **kept as it is**, neither found nor removed: a passing lock must not lose a reference |
| 2026-12-11 | **Guard of the execution** (increment 6a', choice of the orchestrator): the preview returns the fingerprint of the item (`content_hash`, without its position bits) and the execution refuses an item whose fingerprint changed (`ItemChanged`); an item only moved in the game is still accepted. The library is invalidated as soon as the rewrite was attempted, even if it failed. The fingerprint may also be exposed in the scan for the interface (increment 7) |
| 2026-12-11 | **One write at a time** (increments 6c and 6d, choices of the orchestrator): a single in-memory lock (`SavesWriteLock`, shared by clones) is created by the facade and given to every service that writes the saves (archiving, move); a second write **waits** for the first (the writes are short), no "write in progress" refusal; a single backend process is already guaranteed (single instance), so no lock on the disk; the backup and the git commit of the saves also take it while they read the saves (6d); the scan does not, the guard of the execution covers it |
| 2026-12-11 | Up to **five agents in parallel** for the session that starts the development, each in its own worktree |

## Decisions to take

None at the moment.

## Rules for the tests

- Never the real saves: a copy of the saves, a temporary `settings.json`, a port other than 8080, `--d2r.tray=false`.
- The reference saves of `backend/testdata/saves/` are not modified: a test alters a copy in memory or in a temporary folder.
- The code that writes is covered by mutation tests, like the rest of `d2r-save`.
