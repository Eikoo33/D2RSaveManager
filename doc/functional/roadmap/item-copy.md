# Copying items between save files

> Working file of the feature (branch `feature/item-copy`, not created yet). It holds the decisions, the increments and their state, and is updated after each validated increment. When the feature is merged into `main`, its rules move to the documents of their category and this file moves to [archive/](archive/). The user-facing description is in the [roadmap](../roadmap.md).

**State (2026-12-11): plan under discussion, two decisions taken (see [Decisions taken](#decisions-taken)), no code written.** The plan below is a proposal of the orchestrator; every point of [Decisions to take](#decisions-to-take) is the user's.

## Goal

One or more items are copied from a character or a shared stash to another one. It is the first feature that modifies the content of a save, whereas archiving only moves files.

What the roadmap already states:

- the copied item is never modified, unique identifier included: only its position changes;
- the free space is checked by the backend;
- the modified file is written through a temporary file then renamed, after a safety copy, with rollback on error;
- the action is refused while D2R is running, with the same option to force as archiving; the interface then shows a warning popup (user decision, 2026-12-11);
- a preview is shown before anything is written.

## Proposed approach: graft the bytes, do not rewrite the file

The roadmap planned a full binary writer (read, write, identical re-read). The rule "the copied item is never modified" allows something narrower:

1. the reader records, for each item, the range of bytes it occupies in its file, its socketed items included;
2. copying inserts this range as it is into the destination file, and only changes the bits of the position (mode, page, column, row);
3. what depends on it is corrected: the item count of the list, the size and the checksum of the `.d2s`, the size of the tab of the `.d2i`.

Nothing has to re-encode an item (Huffman codes, properties). The risk is limited to a few fields, each checked by reading the result again.

Two facts this approach relies on are **not verified yet**; increment 1 establishes them on the reference saves:

- every item ends on a byte boundary, in every version read (v97 to v105);
- where the bits of the position are, in each version.

## Increments (proposal)

| # | Content | Where | State |
|---|---|---|---|
| 0 | Manual trial on a copy of the saves, with the user: does the game load two items with the same identifier? Blocking | — | to do |
| 1 | The reader exposes the byte range of each item and of each item list | `d2r-save` | to do |
| 2 | Graft into a `.d2s`: insertion, position, count, size, checksum; reading the result gives the original model plus the item | `d2r-save` | to do |
| 3 | The same for a tab of a `.d2i` | `d2r-save` | to do |
| 4 | Free space: occupied cells (potions included), automatic placement | `d2r-core`, `d2r-app` | to do |
| 5 | Writing port: safety copy, temporary file, rename, rollback | `d2r-app`, `d2r-infra` | to do |
| 6 | Use case "copy": refused while the game runs, preview, rescan after the write | `d2r-app` | to do |
| 7 | Routes, contract, golden files | `d2r-http` | to do |
| 8 | Buffer kept in the data folder | `d2r-app`, `d2r-infra` | to do |
| 9 | Interface: selection, "Copy to…", preview; then the dual view and drag and drop | `frontend` | to do |

Increments 1 to 3 do not depend on 4 and 5: they can run in parallel. The buffer (8) and the dual view can come in a second delivery.

The refactoring batch E ([refactoring backlog](../../technical/refactoring-backlog.md)) changes `d2r-save/src/item.rs`: increment 1 starts after it.

## Decisions taken

| Date | Decision |
|---|---|
| 2026-12-11 | While D2R is running, the interface shows a **warning popup**. Reading of the orchestrator, to confirm: the backend still refuses the action (as archiving does, RG-ARC-04), and the popup is where the user is warned and may force it |
| 2026-12-11 | Items can be copied by **drag and drop**. Whether it belongs to the first scope of the interface is still question 5 below |

## Decisions to take

| # | Question | Proposal of the orchestrator |
|---|---|---|
| 1 | Graft of bytes, or a full writer? | The graft |
| 2 | Copy or move? The roadmap says "copy": the item then exists twice. A move also removes it from the source | To decide |
| 3 | Destinations allowed | Inventory, personal stash, cube, normal tabs of the shared stash; not the equipment, not the materials tab (stacks), not the chronicle |
| 4 | Source and destination files of different versions (v97 to v105): the encoding of an item may differ | Refused at first |
| 5 | First scope of the interface | Selection, "Copy to…" and preview, before the dual view and the buffer |
| 6 | If the game refuses two items with the same identifier (increment 0) | The user is consulted before anything else, as the roadmap says |

## Rules for the tests

- Never the real saves: a copy of the saves, a temporary `settings.json`, a port other than 8080, `--d2r.tray=false`.
- The reference saves of `backend/testdata/saves/` are not modified: a test alters a copy in memory or in a temporary folder.
- The code that writes is covered by mutation tests, like the rest of `d2r-save`.
