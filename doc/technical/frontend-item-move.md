# Front end: item move, buffer and favourite lists

[← Index](../../llm.md)

The item move of the web application, with its buffer and the favourite lists: components, props, events and keys. It is a part of [frontend.md](frontend.md), which describes the rest of the front end. Its visual design is in [ui-design.md](ui-design.md).

## Contents

- [Selection of the items to move](#selection-of-the-items-to-move)
  - [Pick checkbox](#pick-checkbox)
  - [The selection (`selection.ts`)](#the-selection-selectionts)
  - [`MoveSelectionBar`](#moveselectionbar)
- ["Move to…" window](#move-to-window)
  - [Window](#window)
  - [Owner and place](#owner-and-place)
  - [Items of the series](#items-of-the-series)
  - [Destination and series preview](#destination-and-series-preview)
  - [Layout preview](#layout-preview)
  - [Messages](#messages)
  - [Movable items and the "Move" button](#movable-items-and-the-move-button)
  - [Running the series](#running-the-series)
  - [Placing order](#placing-order)
  - [Rearrangements](#rearrangements)
- [Transfer tab](#transfer-tab)
  - [Sub-tabs](#sub-tabs)
  - [Layout of the Move sub-tab](#layout-of-the-move-sub-tab)
  - [Owner panels (`OwnerPanel`)](#owner-panels-ownerpanel)
  - [Reading the owners](#reading-the-owners)
  - [Drag and drop](#drag-and-drop)
  - [Card column](#card-column)
- [Carry-limit warnings](#carry-limit-warnings)
- [Tooltips of the item move buttons](#tooltips-of-the-item-move-buttons)
- [Compact items and duplicated identifiers](#compact-items-and-duplicated-identifiers)
- [Move buffer](#move-buffer)
  - [State and actions (`moveBuffer.ts`)](#state-and-actions-movebufferts)
  - [Buffer button (`BufferToggle`)](#buffer-button-buffertoggle)
  - [Buffer mark (`BufferMark`)](#buffer-mark-buffermark)
  - [Reading the buffer](#reading-the-buffer)
  - [Buffer panel (`BufferPanel`)](#buffer-panel-bufferpanel)
  - [Drops on the buffer panel](#drops-on-the-buffer-panel)
- [Favourite lists](#favourite-lists)
  - [Shared module](#shared-module)
  - [Buttons of an item row](#buttons-of-an-item-row)
  - [Navigation to the favourites](#navigation-to-the-favourites)
  - [Favourites sub-tab](#favourites-sub-tab)
  - [Search of items to add](#search-of-items-to-add)
  - [Favourites panel](#favourites-panel)

## Selection of the items to move

(item move; `selection.ts`, `MoveSelectionBar`)

### Pick checkbox

In the item list of `CharacterDetail` and `StashDetail`, each row (`.row`, also `.hover-check-host`) starts with a checkbox `input.pick` (also `.hover-check`; `aria-label` and `title` `pick.toggle`).

- The checkbox is there only for an item that can be moved (`isPickable`): equipped, mercenary, inventory, personal stash, cube, normal tabs of a shared stash.
- Other rows keep an empty `span.pick`, for the alignment.
- The `.list` gets `.checking` while one of its own items is picked. An item picked on another sheet does not count.
- Ctrl+click on the item button of a pickable row toggles its pick without selecting it.
- A picked item has the class `picked`: a gold border in the list, and a gold inset outline of its tile in `ItemGrid` and `EquipmentDoll`. This is distinct from the blue outline `.sel` (`--selected`) of the selected item.

### The selection (`selection.ts`)

The selection is a `shallowReactive` `Map` of the API id to its `ItemRecord`, in the order of the picks. It is kept across sheets.

| Function | What it does |
|---|---|
| `isPicked` | tells whether an item is picked |
| `togglePick` | picks or unpicks an item |
| `clearPicks` | empties the selection |
| `pickCount` | the number of picked items |
| `pickedItems` | the picked items, in the order of the picks |
| `unpick` | removes one item |
| `prunePicks` | called when a sheet is loaded: empties the selection if a picked item of that owner has disappeared |

### `MoveSelectionBar`

It appears only with at least one picked item:

- on the character sheet, right under the tab bar, whatever the tab (character sheet in tabs);
- on the stash sheet, under the action bar.

It holds, in order:

1. the count (`pick.count` / `pick.countOne`);
2. a framed `small` button "Unselect all" (`chars.unselectAll`), which calls `clearPicks`;
3. a framed `small` button "Move to…" (`move.to`), which opens `ItemMoveDialog` with the picked items;
4. a framed `small` button "Add to a list…" (favourite lists, TASK-26, `EF-FAV-06`; `favourite.addSelection`, `title` `favourite.addSelectionHint`, `aria-haspopup="menu"`, `aria-expanded`).

"Add to a list…" opens `FavouriteListMenu` under it, without `checked`:

- one plain button per list, then "New list…";
- it uses `useDropdown`;
- it closes on Escape (which gives the focus back to the button), on a click elsewhere, on a second click, and after each choice;
- the list chosen, or created, receives the picked items through `addToFavouriteList(list, pickedItems(), create)`;
- the selection stays.

The bar calls `followFavourites()` to get the names of the lists.

## "Move to…" window

(`ItemMoveDialog`, keys `itemMove.*`)

### Window

- A `div role="dialog"` over a backdrop.
- `z-index: 90`, under `DialogHost`, so that the alert of a running game shows above it.
- A click on the backdrop closes it.

### Owner and place

Two `select` choose the destination.

The owner is a single list in three `optgroup`:

1. active characters (`activeCharacters`, names not matching `muleRegex`);
2. mules (`chars.mules`, `isMule`);
3. shared stashes (`itemMove.stashes`): those of the mode shown.

- Each group is in the order received.
- An empty group is not rendered.
- Archived ones are shown as "Bob (Mules)".

The place (`group.*` keys), without one entry per slot:

| Owner | Places offered |
|---|---|
| a character | inventory, personal stash |
| | the cube, only when it has one (`hasCube` of `CharacterSummary`) and is not a mule |
| | "Equipment", except for a mule (a name matching `muleRegex`, `isMule` of `store.ts`); its other places stay |
| | "Mercenary", only when it has one (`hasMercenary`) |
| a stash | its tabs |

Changing the owner empties the place, so a place the new owner lacks is never kept.

### Items of the series

Under the title there is always one tile per picked item, before a destination is chosen too.

- The tiles are `ul.series` / `li.member`, a CSS grid of `auto-fill` columns of 220 px at least, as the buffer.
- Each tile is a `label` that wraps a checkbox and an `ItemTile`: reduced image, name in its quality colour, owner as in the owner list (`Bob (Mules)` for an archived one), container `locationLabel`.
- Every item is **included** at opening.
- A click anywhere on the tile (or Space on its checkbox) excludes it (`li.excluded`), or includes it again.

Only the included items are sent to the series preview.

- The preview is asked again at each toggle, once a place is chosen.
- The server places the remaining items again, so an excluded item gives back the slot or the cells it took. Two rings for one free ring slot: the one kept gets it.
- The exclusions are kept when the destination changes.

An excluded item:

- is not moved;
- keeps its pick;
- loses its place chosen by dragging;
- when it already lies in the chosen place, is drawn there as an item of the place, not as arriving.

With no item included, no preview is asked, because the server refuses an empty series (`BAD_REQUEST`, the API code of an invalid request). Nothing arrives and "Move" stays unavailable.

A refused item, or one with warnings, has its tile **greyed** (`li.blocked`), with its **reason under it**:

- refused: `p.reason.refused.error-text`, the message of the server alone, since the tile names the item;
- warnings: `ul.reason.warnings`, one line per warning, in yellow.

Excluding another item may let the server accept it; its tile then becomes active again.

### Destination and series preview

The destination sent is `{ owner, place }`, never a slot nor a cell.

- The server puts each item at the first free cell.
- For the equipment and the mercenary, it puts it at the first free slot that accepts it by all the rules of the game. The slots of the previous accepted items of the series count as taken.
- It refuses the item with its message when no slot accepts it.
- The slot chosen is read from the `x` of each item's preview.

As soon as a place is chosen, two requests are made together:

- the owner is read (`api.character` / `api.stash`, both giving `items`, `hiddenCells` and `hiddenItems`: the hidden items are drawn and their cells are not hatched);
- **one series preview** (`api.previewItemMoveSeries(destination, items)`, `POST /api/items/move/preview-series`): each item is placed after the previous ones.

### Layout preview

The layout preview (`.preview-layout`, width columns × 34 px) shows only the chosen place, with `movable`:

| Place | Drawn as |
|---|---|
| inventory, personal stash, cube, a tab | an `ItemGrid` (10×4, 10×10, 3×4, a tab 10×10), with the hidden cells of the place |
| equipment, mercenary | an `EquipmentDoll` (8×7, 6×5 for the mercenary); weapon set II when an arriving item's slot is 11 or 12; slots from `dollSlots.ts` |

It draws:

1. the items already there (the picked items left out of their place);
2. then the arriving items, at their cells of arrival, outlined in cyan (`arriving` prop of `ItemGrid` / `EquipmentDoll`, `.tile.arriving`, `var(--buffer)`).

Dragging in the layout preview:

- only an arriving item can be dragged. `.preview-layout.dragging` makes the tiles transparent to the pointer, and `dragend` cancels;
- dropped on a cell or slot, its `cell` / `slot` is kept and the series preview is asked again;
- dropped on the cell or slot it already has in the preview, nothing is asked again (`isOwnSpot` against its `MovePreview`);
- the chosen places are forgotten when the owner or the place changes.

### Messages

- Text is shown only for an item refused or warned, under its tile. There is no separate list of messages.
- A failure of the whole preview other than `GAME_RUNNING` (refusal because D2R is running) refuses each included item with that message.
- An unreadable owner gives `.layout-error.error-text`.
- A `GAME_RUNNING` answer opens an alert (`alertDialog`, `role="alertdialog"`, a single OK button). The move cannot be forced.
- A failure to read the owners (`api.characters` / `api.stashes`) is shown as a lasting `.load-error.error-text`, with the text of the error, and no destination is offered.

### Movable items and the "Move" button

An **included** item is **movable** when its preview is accepted **without warning**. A refused item, or one with warnings (which still block its own move), is not moved.

| Case | "Move" button (`primary`, `type="button"`) |
|---|---|
| **at least one** included item is movable, and no series is running or stopped | available |
| no movable item | unavailable |
| after a `GAME_RUNNING` during the series | available again, to retry once the game is closed |

While only part of the **included** items is movable, a warning `.partial` sits under the layout preview (yellow `#ffcc66` text, 3 px yellow bar on the left):

1. `itemMove.partialMoved`: "To be moved ({n} of {total}): {names}" / "À déplacer ({n} sur {total}) : {names}". The names are the movable items, in the order of the picks; `total` counts the included items only;
2. `itemMove.partialNotMoved`: "Not moved (left in place, still selected): the greyed tiles, reason underneath." / "Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous."

The reasons are written once, under the greyed tiles.

### Running the series

1. The series moves the **movable** items only, one by one, in the order of the picks. The others stay picked.
2. Each move is `api.moveItem`, with the `contentHash` of the item and the **cell or slot of its preview**, so that each item lands where shown.
3. Before each item after the first, the source sheet is read again and the item is found by its `contentHash`, skipping those the series just put at the destination. An item no longer there gives `itemMove.notFound`.
4. A moved item leaves the selection.
5. The first refusal stops the series with `itemMove.stopped` (`.error-text`).
6. If at least one item moved, the views are refreshed (`changed()`).
7. When all the movable items moved, a toast shows and the window closes.

| Toast | When |
|---|---|
| `itemMove.doneOne` | one item moved; named after the item moved |
| `itemMove.done` | every included item moved |
| `itemMove.donePartial` | otherwise: "{n} of {total} items moved to {owner}" / "Objets déplacés vers {owner} : {n} sur {total}", `total` counting the included items |

Only the arriving items leave the selection and count in the toast.

### Placing order

`inPlacingOrder` sorts a copy of the series, with the key `placingKey`:

1. chosen place first;
2. then height, descending;
3. then area, descending;
4. then the order of the series;
5. an item without a size last.

- The sort is stable.
- It is used for the request of `previewSeries` (whose answers are mapped back in the order sent) and for the moves of `move()`.
- The tiles keep the order of the series, and so do the names of the partial-move warning.

### Rearrangements

Every item drawn in the preview is draggable: arriving or already at the place, hidden items included. The hidden cells left hatched are not.

- An item already at the place dropped elsewhere becomes a rearrangement: a map item → cell/slot, in the order of the drops. An item dropped again goes last.
- Rearrangements are sent before the series in `previewSeries`, and moved first by `move()`.
- The answers are mapped back in the order sent: rearrangements, then the series.
- A refused or warned rearrangement is removed, and the preview is asked again until none is refused. Its message (`itemMove.refused`) shows in `p.rearrange-error.error-text`, above the preview.
- While a rearrangement exists, the note `itemMove.rearrangeNote` (`p.rearrange-note.muted`) shows under the preview.
- If the whole preview request fails, the rearrangements are kept but drawn at their original places.

## Transfer tab

(item move; `MoveView`, `OwnerPanel`, `itemDrag.ts`, keys `tab.transfer`, `moveView.*`)

### Sub-tabs

The tab "Transfer" / "Transfert" (id `transfer`, kept like the others) comes after Items.

The tab is `TransferView` (TASK-26), with two sub-tabs (`EF-FAV-01`):

| Sub-tab | Component | i18n key |
|---|---|---|
| **Move** / « Déplacer » | `MoveView`, described here | `transfer.tab.move` |
| **Favourites** / « Favoris » | `FavouritesView`, see [Favourite lists](#favourite-lists) | `transfer.tab.favourites` |

- The bar is a `div.tabs` (`role="tablist"`, buttons `role="tab"` with `aria-selected`, the shown one `on`), in the style of the sub-tabs of the Backups tab.
- The bar is always centred with the global class `.centred-page` of `style.css`, on both sub-tabs (TASK-26). It lines up with the content of Favourites; Move keeps the whole width.
- Then comes `div.tab-panel` (`role="tabpanel"`), holding both views in a `KeepAlive`: the owners chosen and the hovered card of Move survive a trip through Favourites.
- The last sub-tab chosen is kept in `localStorage`, key `transferTab`: `move` or `favourites`. Any other value falls back on Move.
- A request of `openFavourites` (`store.ts`) switches to Favourites, even made before the tab was mounted (`immediate` watch).

### Layout of the Move sub-tab

`MoveView` has two columns.

The left column holds, in order:

1. a help line (`moveView.help`);
   - under it, when the mode shown has no save at all, a muted line `p.no-save` with `noSaveInMode` of `gameMode.ts` ("No save in Reign of the Warlock, Hardcore."): the owner panels have nothing to offer (see [frontend.md, Mode shown without any save](frontend.md#mode-shown-without-any-save));
2. the `MoveSelectionBar`, with "Move to…" and "Add to a list…";
3. the buffer panel;
4. the favourites panel (`FavouritesPanel`, see [Favourite lists](#favourite-lists));
5. two `OwnerPanel` side by side, separated by a vertical rule: a `--border-strong` border on the left of the right panel, which stretches to the height of the row, 24 px on each side.

The right column is the card column (see [Card column](#card-column)).

### Owner panels (`OwnerPanel`)

Each panel is empty at opening (not remembered). Its owners stand side by side on one row:

1. a `select` of the active characters (non-mules);
2. a `select` of the mules (`isMule`);
3. one framed text button per shared stash returned by `api.stashes()` (`button.stash-owner`), named by `StashInfo.name`: one in practice. The button of the stash shown carries the class `on` and `aria-pressed="true"`; pressing it again does not unselect the stash.

- Each list has its own muted prompt option: `itemMove.chooseActive` / `chooseMule`, "Active character…", "Mule…".
- The characters are in their order, archived ones as in `ItemMoveDialog`.
- An empty list is not rendered.
- All lists drive the same `owner`: the list holding the chosen owner shows it, the others stay on their prompt (`.owner.unset`).

What a panel draws:

| Owner | Content |
|---|---|
| a character | `CharacterLayout` with `movable`: equipment with the mercenary below it, inventory with the cube below it, personal stash |
| a mule (`isMule` of the `name` prop) | no equipment panel nor cube; the mercenary alone in its column when it has one. Neither is a drop target, as in "Move to…" |
| a stash | one 10×10 grid per normal tab, empty ones included ("Tab N") |

The Overview of the character sheet, without `movable`, shows no doll at all for a mule.

### Reading the owners

- A panel reads its owner again when `store.revision` changes, and calls `prunePicks`.
- A read failure is a lasting `.load-error.error-text`, the grids hidden behind it.
- Both owners are read the same way: `items`, `hiddenCells`, `hiddenItems` of `api.character` or `api.stash`.
  - The hidden items of a character (`CharacterLayout` `hidden-items`) and of the normal tabs of a shared stash are drawn in their grid or doll, and never counted.
  - The hidden cells without a served item stay hatched and taken (red footprint).
  - `items(list)` includes the hidden items.

**No blink**:

- a reread of the same owner (after a move, `changed()`) keeps the items and hidden cells shown until the answer, then replaces them. The read error too stays until the answer;
- choosing another owner (or none) empties the grids and the error at once;
- only the last read started counts (`lastRead` counter). A late answer of an older read (owner changed meanwhile, or a newer reread) is ignored, without `prunePicks` nor `items`.

Nothing else re-mounts the grids:

- `MoveView` replaces its `characters` / `stashes` arrays on each `loadOwners`, but `OwnerPanel` finds its owner by id;
- `CharacterLayout` has no `key` and stays shown (`v-else-if`);
- the panels, columns, stash tabs and tiles are keyed by stable keys (place, `stash-tab-N`, item id), so they are patched in place.

A click on a tile picks or unpicks the item (`togglePick`). Its name is in the `title`.

### Drag and drop

Native HTML5 drag and drop. With `movable`:

| Component | Role |
|---|---|
| `ItemGrid` / `EquipmentDoll` | their tiles are `draggable` (`startItemDrag`: the id as `text/plain`, effect `move`) and emit `drag` |
| `ItemGrid` | lays one invisible `.drop-cell` per cell under the tiles, emitting `drop({ x, y })`: the top left cell of the item |
| `EquipmentDoll` | emits `drop(slot)`: the slot of the weapon set shown (II gives 11 / 12) |
| `CharacterLayout` | relays `drop({ place, slot \| cell })` |
| `OwnerPanel` | adds the `owner` |

#### Footprint

`itemDrag.ts` keeps a shared drag state:

| Part of the state | What it is |
|---|---|
| the dragged item | `{ id, width, height, equipSlots }`, given by `startItemDrag(e, id, width, height, equipSlots)`: the inventory size of the tile, or `invWidth` / `invHeight` of a buffer entry. An unknown size counts as one cell |
| the hovered zone | one `Symbol` per grid or doll, so only one footprint shows at a time |
| an enter / leave counter | a `dragleave` of the old cell after the `dragenter` of the new one does not clear it |

`endItemDrag` clears it on `dragend` of the source (tile or buffer row) and on drop.

`ItemGrid` draws a `div.footprint` over the cells the item would occupy:

- the hovered cell is its top left cell;
- it is cut to the grid;
- `.footprint.bad` (red, `var(--red)`) when it would go out of the grid, or cover another item or a hidden cell. The dragged item leaves its own cells;
- otherwise white (`var(--footprint)`, `#f4f1ea`, `style.css`);
- `pointer-events: none`, so that the drop reaches the cells.

`EquipmentDoll` outlines the hovered slot (`.slot.footprint`). It is red (`.bad`) when:

- another item occupies it in the weapon set shown;
- or the slot does not accept the item: its number (11 / 12 for weapon set II) is not in the `equipSlots` of the dragged item, carried by the drag state.

The same check runs on the mercenary doll; the mercenary's own weapon rules stay with the server.

This is a local check only: the server preview stays the reference at the drop. It works in every `ItemGrid` / `EquipmentDoll` with `movable` (Transfer tab and the preview of "Move to…").

While dragging, `.move-view.dragging` makes the tiles transparent to the pointer, so that the drop reaches the cells. Checked under Edge on a copy of the saves: during a drag, the point under a tile is its `.drop-cell` or its `.slot`.

#### Widths with `movable`

The panels of `CharacterLayout` have fixed widths with 34 px cells, and wrap instead of shrinking. The character sheet keeps its flexible panels.

| Panel | Content width |
|---|---|
| equipment | 272 px |
| mercenary | 204 px |
| inventory | 340 px |
| personal stash | 340 px |
| cube | 102 px |

- The panel frame `--panel-frame` is added to these widths.
- The stash tabs are framed panels whose grid is 340 px wide, and wrap.
- An owner panel keeps its content in its half (`overflow-x: auto`) and centres it, wrapped rows included: `justify-content: safe center` on `.tabs` and, through `:deep`, on the `.layout-panels` of its `CharacterLayout`. The owner lists stay above, across the width. The character sheet does not centre its panels this way.
- An empty buffer keeps the size of three rows of tiles (see [Move buffer](#move-buffer)).

#### What a drop does

Each drop is checked by `api.previewItemMove`.

| Answer of the preview | What happens |
|---|---|
| accepted without warning | `api.moveItem` with the `contentHash`, then the toast `itemMove.doneOne`, `unpick`, `changed()`, and both panels are read again |
| warnings | nothing moves; `.drop-result` says "{name} not moved:" / "Objet non déplacé : {name}" (`moveView.notMoved`), followed by the warnings |
| refusal | `itemMove.refused` (`.refused.error-text`) |
| `GAME_RUNNING` | the alert opens; no way to force |

- A drop without a dragged item, or after `dragend`, is ignored.

**A drop on its own place does nothing**:

- it is a drop where the destination has the owner (`ownerId`), the place (`location`) and the cell (`x`, `y`) or the slot (`x` of an equipped item) of the dragged item. The dragged item is a layout tile, or a buffer entry whose place is kept at `dragstart`;
- no route is called: no preview, no move, no `changed()`, no toast, no message;
- the selection is unchanged, and a buffer entry stays in the buffer;
- the message of the previous drop stays shown, as after an ignored drop: only a drop that reaches the server clears it;
- a drop on another cell, even overlapping its current place, stays a real move checked by the server;
- the check is `isOwnSpot(target, at)` (`itemDrag.ts`): `slot === x`, or `cell` equal to `(x, y)`.

### Card column

The card column is the only frame of the tab that shows an item card.

- `MoveView` is a CSS grid of two columns: `.main` (everything else) and, on the right, a framed column of 360 px plus the frame (`aside.item-card.panel`, `calc(360px + var(--panel-frame))`).
- The column ends with its content and sticks to the top (`align-self: start`, `position: sticky; top: 0`).
- The scroll container of the tab is `.move-view` itself (`height: 100%`, `overflow: auto`, inside the `.content` of `App`; padding 14 × 18, the whole width).
- So the column stays in view while the tab scrolls.

What it shows:

- the card (`ItemTooltip`) of the last hovered tile: of the buffer panel, of the favourites panel (a found item only: the card of its first copy), or of the two owner panels;
- while none was hovered, a muted invitation `moveView.hoverHint` ("Hover an item to see its card" / "Survolez un objet pour voir sa fiche").

Hover events:

| Component | Event |
|---|---|
| `ItemGrid`, `EquipmentDoll` | `hover(item)` on `mouseenter` of a tile, in every mode (no listener outside the Transfer tab); relayed by `CharacterLayout` and `OwnerPanel` |
| `BufferPanel` | `hover(entry)` on `mouseenter` of a tile |
| `FavouritesPanel` | `hover(entry)` |

- `MoveView` ignores them during a drag (`itemDrag.item`).
- Leaving the tile keeps the card.
- The click still picks a layout tile, and does nothing special on a buffer tile.

How the card follows the item:

1. `OwnerPanel` emits `items(list)` at the end of each read (none without an owner, or when the read fails).
2. `MoveView` keeps the key of the hovered item:
   - `{ id }` of a layout item;
   - `{ reference }` of a buffer entry;
   - `{ favourite }`: the game identifier of an entry of the favourites panel, looked up in every list of `favourites.ts`.
3. It shows the item of that key among the items last read by the two panels, or among the buffer entries. The card follows the new description after a reread.
4. When the key is no longer there (moved, owner changed, item gone, entry out of the buffer, favourite with no copy left or removed), the card is forgotten, and does not come back if the item returns.

## Carry-limit warnings

(item move; `RG-DEP-02`; `CarryConflicts`, key `itemMove.carryConflict`)

`api.character` returns `inventoryCarryConflicts`, always present:

- it is an array of `CarryConflict { itemIds }`;
- one entry per game "carry1" group held 2 or more times in the character's own inventory. `carry1` is a column of `uniqueitems.txt`: a group of uniques of which an inventory holds one at most.

`CarryConflicts` (props `conflicts`, `items`) renders one `p.carry-conflict` per entry:

- "Inventory: the game allows only one of these, this character holds several: {names}." / "Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : {names}.";
- `names` is the `item.name` of the items of the answer whose `id` is listed (item language, as in the lists), joined by ", ";
- nothing when the array is empty.

Where it is shown:

| View | Place |
|---|---|
| `CharacterDetail` | right after the partial-read line |
| `OwnerPanel`, for a character | under the owner lists and above the grids; emptied with the grids when the owner changes |
| `OwnerPanel`, for a shared stash, no owner or a read failure | none |

It is text only: no outline of the tiles (style: [ui-design.md, Carry-limit warnings](ui-design-character-sheet.md#carry-limit-warnings)).

## Tooltips of the item move buttons

(rule in [ui-design.md, Rules](ui-design.md#rules))

Every button of `MoveSelectionBar`, `BufferPanel` and `ItemMoveDialog` has a `title`.

Keys:

| Key | Button | English | French |
|---|---|---|---|
| `pick.clearHint` | "Unselect all" | "Untick every selected item" | "Décoche tous les objets sélectionnés" |
| `pick.moveHint` | "Move to…" | "Choose where to move the selected items" | "Choisir où déplacer les objets sélectionnés" |
| `buffer.clearHint` | "Empty the buffer" | "Remove every item from the buffer; the items stay in their saves" | "Retire tous les objets du tampon ; ils restent dans leurs sauvegardes" |
| `buffer.removeUnverifiedHint` | framed "Remove from the buffer" of an unverified reference's notice | "Remove this unchecked item from the buffer; it stays in its save" | "Retire du tampon cet objet non vérifié ; il reste dans sa sauvegarde" |
| `itemMove.cancelHint` | "Cancel" | "Close this window without moving the items" | "Ferme cette fenêtre sans déplacer les objets" |

The `title` of "Move" (`moveHint`, computed in `ItemMoveDialog`) follows its state. The first case that applies wins:

| State | Key | English | French |
|---|---|---|---|
| series running | `itemMove.submitRunning` | "Move in progress…" | "Déplacement en cours…" |
| series stopped | `itemMove.submitStopped` | "The move stopped: see the reason above" | "Le déplacement s'est arrêté : voir la raison au-dessus" |
| no movable included item (no destination yet, or every included item refused or warned) | `itemMove.submitNoRoom` | "Choose a destination where at least one included item fits" | "Choisissez une destination où au moins un objet inclus a sa place" |
| otherwise | `itemMove.submitHint` | "Move the included items to the chosen destination" | "Déplace les objets inclus vers la destination choisie" |

Other buttons with a `title`:

| Button | `title` |
|---|---|
| ✕ of a notice | `close` |
| ✕ of a buffer entry | `buffer.remove` |
| `BufferToggle` | `buffer.put` / `buffer.remove` |
| I / II of the weapon sets | `layout.weaponSet` |
| item tiles | the item name |

`MoveView` and `OwnerPanel` have no button of their own: their lists are `select`.

## Compact items and duplicated identifiers

(Backlog task TASK-49, `RG-DEP-19`)

The fields are `ItemRecord.compact`, `ItemRecord.duplicateId` and `BufferedItem.duplicateId`. The item id stays an opaque string.

A compact item:

- has no buffer button (`BufferToggle`: `isPickable(item) && !item.compact`);
- keeps its pick checkbox;
- is not offered the drop on the buffer panel: no white outline, `dragover` not accepted, no server call;
- turns the footprint red on a grid or doll of another owner:
  - `itemDrag.item.stayIn` keeps the owner of a dragged compact item (`null` otherwise);
  - `outOfFile(owner)` compares it with the prop `owner` of `ItemGrid` and `EquipmentDoll`, given by `CharacterLayout` and `OwnerPanel`. An absent `owner` counts as another owner.

A duplicated identifier is shown by `DuplicateMark` (orange ⧉, key `badge.duplicateId`):

- after the name of a row (`ItemsView`, `StashDetail`, `CharacterDetail`);
- on the banner of a group of copies, when one copy has `duplicateId`;
- in the top left corner of layout tiles and of buffer tiles (`ItemTile` prop `duplicateId`).

## Move buffer

(item move; `moveBuffer.ts`, `BufferPanel`, keys `buffer.*`)

### State and actions (`moveBuffer.ts`)

`moveBuffer.ts` is shared like `selection.ts`. It holds the state of the buffer and its actions.

| State | What it is |
|---|---|
| `entries` | the items in the buffer |
| `unverified` | the unverified references |
| `notices` | the open messages |
| `loadError` | the error of the last read |

| Action | What it does |
|---|---|
| `readBuffer` | reads the buffer |
| `putInBuffer(item)` | adds one item; returns the refusal (item named) or null; never changes the selection |
| `takeOutOfBuffer` | removes an entry by its reference |
| `emptyBuffer` | empties the buffer |
| `closeNotice` | closes a message |
| `toggleBuffer` | adds the item, or removes it when it is in the buffer |
| `bufferEntryOf` | the buffer entry of an item, if any |
| `followBuffer` | reads the buffer when a view opens, and counts the open views |

Every route answers the whole view, applied as received:

- the entries and the unverified references are replaced;
- the messages of removed and unverified references are **added** to those still open, without duplicates. The keys are `removed|<name>|<reason>` and `unverified|<reference>`;
- a closed message comes back if a later read gives it again;
- each message is closed by its ✕ "Close";
- messages keep their data, not their text, so they follow a change of language.

### Buffer button (`BufferToggle`)

An icon-only button `.buffer-toggle`:

- class `small`, inbox pictogram `BUFFER_ICON`, class `on` when the item is in the buffer (colour `var(--buffer)`);
- look, and why this icon-only button is framed: [ui-design.md, Rules](ui-design.md#rules);
- `aria-pressed`, `title` / `aria-label` `buffer.put` or `buffer.remove`, `@click.stop`.

It is rendered only for a movable item (`isPickable`):

- after the item button of each row of the lists of `CharacterDetail` and `StashDetail`. In the sheets, the `.row` itself carries the frame and background (`.row:has(> .item.sel)`), and the list has a 12 px right padding;
- after each result or unfolded copy of `ItemsView`. Each is wrapped in a `div.result` that carries the bottom rule, the right padding of 16 px that keeps the button away from the scroll bar, and the background (hover, copy, selection through `.result:has(> .row.sel)`), so the highlight covers the button.

A click toggles (`toggleBuffer`):

| Case | What happens |
|---|---|
| the item is in the buffer (`bufferEntryOf`) | it is removed by its reference, without toast |
| otherwise | it is added, with the toast `buffer.putOne` |
| refusal | an error toast `itemMove.refused` (7 s) |

- The selection is never touched: a checked item stays checked.
- No `changed()`.
- No alert while D2R runs.
- The selection bar has no buffer button.

### Buffer mark (`BufferMark`)

A cyan `span.buffer-mark` (`role="img"`, `title` / `aria-label` `buffer.in` "In the buffer" / "Dans le tampon").

- On the top right corner of the tile, in `ItemGrid` and `EquipmentDoll` (class `corner`).
- Next to the item name, in the lists and the Items results.
- Given a list of ids (banner of a group of copies in the Items tab, which has no button), it shows `×N`, the number of copies in the buffer, and nothing at 0.

The colour is the CSS variable `--buffer` (`#4fc3d9`, `style.css`).

### Reading the buffer

- `followBuffer()` is called by `CharacterDetail`, `StashDetail`, `ItemsView` and `BufferPanel`. It reads the buffer when a view opens and counts the open views.
- A single module-level `watch` of `store.revision` reads it again while at least one view is open.

### Buffer panel (`BufferPanel`)

In the Transfer tab, `BufferPanel` stands above the two owner panels. Its title is "Buffer (N)" / "Tampon (N)".

The entries are **tiles** side by side:

- `ul.entries`, a CSS grid of `auto-fill` columns of 220 px at least, stretched to fill the width of the panel (`minmax(220px, 1fr)`), rows of 64 px, wrapping over the width;
- each tile is draggable;
- `BufferedItem.item` is the item described like `ItemRecord.item`.

A tile holds:

1. the reduced image (`ItemTypeIcon :item`, as in the item lists);
2. the name of the described item (`item.name`, in today's item language), in its quality colour (`qualityClass`);
3. the owner (`.owner`; the `ownerId` while the owners are not read) and, below it, the place (`.place`, `locationLabel`), on two lines;
4. its ✕ (`ghost`).

The image and three lines are the component `ItemTile`, shared with the item tiles of "Move to…" and of `FavouritesPanel`:

| Prop | What it is |
|---|---|
| `item` | a `DescribedItem` or a `FavouriteItem`; its icon goes through the same `ItemTypeIcon` `item` prop |
| `owner` | the owner line |
| `place` | the place line |
| `duplicateId` (optional) | shows the `DuplicateMark` |
| `times` (optional) | the ×N after the name |

- The grid and the frame of the tiles are the global `.tile-grid` of `style.css`, with the sizes `--tile-width`, `--tile-height`, `--tile-gap` on `:root` (TASK-26).
- The fixed height, the drag and the ✕ stay in `BufferPanel`.
- The list is 3 tile rows high (fixed height, rows plus gaps) and scrolls inside past that.
- The panel has no card of its own: hovering a tile emits `hover(entry)`, and `MoveView` shows its card in the card column of the tab.
- A click on a tile chooses nothing.

Empty buffer:

- no tiles; the head keeps its line;
- the invitation (`p.empty`, `buffer.empty`) is centred in an area of the height of the list (`--entries-height`, three tile rows plus two gaps, defined once on `.buffer-panel`);
- so the panel keeps the same size with or without items.

Other content:

- an unverified reference has its message and a framed "Remove from the buffer" button;
- "Empty the buffer" asks a confirmation (`confirmDialog`, not `danger`: the items stay in their saves). It is hidden when there is nothing to empty. It closes the messages of the unverified references only;
- the panel reads the buffer at opening and when `store.revision` changes (`followBuffer`);
- a read failure is a lasting `.load-error.error-text`;
- a failed removal or emptying is a `.refused.error-text`.

### Drops on the buffer panel

- An item dropped on the panel is put in the buffer. A refusal shows in `.drop-result .refused`.
- An entry dropped back on it is ignored.

Outline while an item of a layout is dragged over the panel:

- the panel is a drop zone of `itemDrag.ts`, with its own `Symbol`: `enterDropZone` on `dragenter`, `leaveDropZone` on `dragleave`. The enter / leave counter keeps the outline while the pointer crosses the tiles;
- it carries the class `.drop-target`, a white frame (`var(--footprint)`): border colour plus a 1 px inset `box-shadow`, so 2 px without changing the size of the panel;
- the outline goes away when the item leaves the panel, at the drop (`endItemDrag`) and at `dragend`;
- an entry dragged from the buffer itself does not outline it (a flag set at its `dragstart`, cleared at its `dragend`).

An entry dropped on a cell or slot:

1. goes through the preview and the move like a dragged item;
2. then its reference is removed (`takeOutOfBuffer`), before `changed()` and the toast;
3. if that removal fails after a successful move, the move is still refreshed and confirmed, and the failure is shown.

## Favourite lists

(Backlog task TASK-26, `EF-FAV-01` to `EF-FAV-06`, `RG-FAV-01` to `RG-FAV-07`)

| File or component | What it does |
|---|---|
| `favourites.ts` | shared module: the lists, their reading and their actions |
| `TransferView` | the Transfer tab, with its Move and Favourites sub-tabs |
| `FavouritesView` | the Favourites sub-tab: lists, items of the chosen list, card |
| `FavouritesPanel` | the favourites panel of Transfer › Move |
| `ItemFavourites` | the favourite buttons of an item row, wired to the module |
| `FavouriteButtons` | the ★ and + buttons, pure |
| `FavouriteListMenu` | the menu of the lists, pure |
| `ItemSearchPicker` | the search of items to add to a list |
| `ItemFavouriteLists` | the lists box under a card |

| Key prefix | Texts |
|---|---|
| `transfer.*` | the two sub-tabs |
| `favourites.*` | the sub-tab, the panel, and the summary of "Put in the buffer" |
| `favourite.*` | the buttons of a row, the menu of the lists, "Add to a list…" and its summary, the title of the lists box under a card |

### Shared module

(`favourites.ts`, built like `moveBuffer.ts`)

#### State and reading

- The reactive `favourites` holds `lists`: the `FavouriteList[]` of the API.
- Every route of the favourites answers the whole `FavouritesView` (the view of the API), which replaces the lists.

`followFavourites()` is called in the `setup` of each view that shows the lists: `CharacterDetail` outside the backup mode, `StashDetail`, `ItemsView`, `MoveSelectionBar`, `FavouritesView`, `FavouritesPanel`. It counts the open views:

- the first one mounted reads the lists (`api.favourites()`);
- a view opened next to another reads nothing;
- a single module-level `watch` of `store.revision` reads them again once per change of the saves while at least one view is open, since the copies of the items may have changed;
- a failed read is an error toast only (no line in the views), and the lists stay as they were.

| Read function | What it returns |
|---|---|
| `listNames()` | the names, in the order of the backend: by name regardless of case |
| `listsOf(itemId)` | the lists one of whose entries has a copy with that `ItemRecord.id` |

#### Actions

There are two families of actions, by where the refusal shows.

For the item rows and the pick bar, each refusal is an error toast (`toastError`, the message of the backend):

| Action | What it does |
|---|---|
| `toggleFavourite(list, record, on)` | adds the item by its `id`, or removes the entry that holds that copy, by its game identifier `FavouriteItem.id` |
| `createFavouriteList(name, record?)` | creates the list, then adds the item; a refused list receives nothing |
| `addToFavouriteList(list, records, create?)` | adds several items, see below |

For the favourites views, each refusal is thrown, so that the view shows it in place: `createList`, `renameList`, `deleteList`, `addToList`, `removeFromList` and `favouritesToBuffer`.

`addToFavouriteList`:

1. creates the list first, when `create`;
2. then adds the items one by one, skipping a compact item and an item already in the list. An item added earlier in the same series is skipped too (two copies of an item);
3. then one toast sums up. Each part shows only when it names items:
   - `favourite.addedTo` ("Added to {list}: {names}.");
   - `favourite.alreadyInNames`;
   - `favourite.cannotNames`;
4. the toast is a success (`ok`) when at least one item was added, an information otherwise.

A refusal of the backend is an error toast and stops the series (no summary). The lists keep what was already added.

`favouritesToBuffer(list)` (`api.favouritesToBuffer`):

1. applies the lists received;
2. shows the new buffer (`showBuffer` of `moveBuffer.ts`, which applies a `BufferView` like the routes of the buffer);
3. sums up in a toast, with the parts `favourites.added`, `favourites.alreadyInBuffer`, `favourites.notFoundNames`, `favourites.firstCopyOnly`:
   - `{names}` are joined by ", ";
   - each part shows only when it names items, and the parts are joined by a space;
   - a success when `added` is not empty, an information otherwise.

#### Lists box under a card

`ItemFavouriteLists` (TASK-26) has the prop `itemId` (`ItemRecord.id`).

It is placed right after the `ItemTooltip` of every view that shows a card of a read item:

| View | Item | Position |
|---|---|---|
| `CharacterDetail`, `StashDetail` | the selected item | after `ItemSize`, before `SetPanel` / `UniquePanel` / `RunewordPanel` (TASK-26) |
| `ItemsView` | the selected item | after the owner, location and size lines `.where`, before `SetPanel` / `UniquePanel` / `RunewordPanel` |
| Transfer › Move | the hovered item, buffer entry (`BufferedItem.itemId`) or first copy of a favourite | |
| Transfer › Favourites | the hovered entry or search result | |

Its content:

- a `section.item-favourite-lists`, framed like the card (look: [ui-design.md, `ItemFavouriteLists`](ui-design.md#itemfavouritelists));
- a `h4.panel-title.title`: a gold `span.star` ★ (`aria-hidden`), then `t('favourite.listsTitle')`, in the interface language, since the box is not part of the card;
- one `li` per list of `listsOf(itemId)`, in the order of the lists;
- nothing when the item is in no list;
- read-only.

It does not read the lists itself: the view around it calls `followFavourites()`.

### Buttons of an item row

(`EF-FAV-03`)

#### `ItemFavourites`

Prop `item: ItemRecord`. It stands right after `BufferToggle` on each row of:

- `CharacterDetail`, not in the backup mode (neither is rendered there);
- `StashDetail`;
- `ItemsView`: each result and each unfolded copy.

It gives `FavouriteButtons`:

- `listsOf(item.id)`;
- `listNames()`;
- `disabled` = `item.compact`.

It answers the events of `FavouriteButtons`:

| Event | Answer |
|---|---|
| `open` | `openFavourites(item.id)` |
| `toggle` | `toggleFavourite` |
| `create` | `createFavouriteList(name, item)` |

The view calls `followFavourites()` once for all its rows.

#### `FavouriteButtons`

Pure: props `inLists`, `lists`, `disabled`; events `open`, `toggle`, `create`.

It is a `span.favourite-buttons` whose clicks stop there (`@click.stop`): a row is never selected nor picked by them.

| Button | Look | What it does |
|---|---|---|
| ★ (`button.ghost.star`) | `★` with the class `on` when `inLists` is not empty, `☆` otherwise; `title` and `aria-label` `favourite.in` with the lists joined by ", ", or `favourite.inNone` | emits `open` |
| + (`button.ghost.add`, `favourite.add`, `aria-haspopup="menu"`, `aria-expanded`) | | opens or closes `FavouriteListMenu`, with `checked` = `inLists` |

- The menu uses `useDropdown` of `dropdown.ts`: a click outside closes it.
- Escape closes it and gives the focus back to +.
- Each `toggle` or `create` closes it.
- Disabled, both buttons stay visible, with the `title` / `aria-label` `favourite.cannot`.

#### `FavouriteListMenu`

Pure: props `lists`, `checked?`; events `toggle`, `add`, `create`, `escape`.

It is a `div.menu` (`role="menu"`), under its button and aligned on its right edge.

| Mode | One entry per list | Emits |
|---|---|---|
| with `checked` | a `label` (`role="menuitemcheckbox"`, `aria-checked`) wrapping a checkbox | `toggle(list, checked)` |
| without it (several items, the pick bar) | a `button.ghost.list` (`role="menuitem"`) | `add(list)` |

- Then comes `button.ghost.new` "New list…" (`favourite.newList`). On click, it is replaced by a form:
  - a field (`aria-label` `favourite.newList`, focused);
  - a `small` "Create" (`favourite.create`), disabled while the field is blank, which emits `create` with the trimmed name.
- At its opening, the keyboard focus goes to its first field or button.
- Escape emits `escape`.

### Navigation to the favourites

`openFavourites(itemId?)` (`store.ts`) sets `store.openFavourites` to a new object `{ itemId }` on each request. Then:

1. `App` opens the Transfer tab;
2. `TransferView` opens its Favourites sub-tab;
3. `FavouritesView` filters its lists on the item.

All three watch it with `immediate`, so a request made before a view was mounted still applies.

### Favourites sub-tab

(`FavouritesView`, `EF-FAV-02`)

The sub-tab is a CSS grid of three columns (`240px minmax(0, 1fr) calc(360px + var(--panel-frame))`, gap 16) that scrolls as a whole. With `.centred-page` (TASK-26), its content is centred, 1180 px at most.

#### Lists column

`aside.lists-column` holds, in order:

1. the title `favourites.title`;
2. the filter of an item asked by ★ (`itemFilter`: the `itemId` of the last `openFavourites` request, null without one):
   - `div.item-filter` `favourites.itemFilter`, with a `ghost small` ✕ `favourites.itemFilterClear` that clears it;
   - only the lists that hold the item are shown;
   - `favourites.itemInNoList` when none does;
3. `ul.lists`, one `li` per list shown (the chosen one `on`; a click chooses it):
   - its name;
   - its number of entries (`.count`);
   - ✎ (`ghost small rename`, `favourites.rename`), see below;
   - a bin (`ghost small delete`), see below;
4. without any list, `favourites.empty`;
5. the refusal of the last action on the lists (`.refused.error-text`);
6. the form `.new-list`:
   - a field (`type="text"`, like `.rename-input`, so that both take the field style of `style.css`; `favourites.newPlaceholder`);
   - a `small` submit `favourites.create`, disabled while blank;
   - the created list becomes the chosen one.

Renaming with ✎: the name becomes a field `.rename-input`.

| Action | Result |
|---|---|
| Enter | renames |
| Escape | cancels |
| an empty or unchanged name | cancels |
| a refusal | keeps the field open |
| a renamed chosen list | stays chosen |

Deleting with the bin:

- the bin is an inline `svg.bin`, 14 px, stroked in `currentColor` (the 🗑 emoji would keep its own colours);
- its hint is `favourites.deleteHint`;
- it asks a `confirmDialog`: `favourites.deleteTitle` / `favourites.deleteText` / `favourites.delete`, `danger`.

The chosen list (`chosenName`) is kept while the sub-tab stays mounted, not in `localStorage`. When it is not (or no longer) shown, the chosen list is the first shown.

#### Items column

`section.entries-column` is shown only with a chosen list. It holds:

1. the name (`h3`) and the `small` "Put in the buffer" (`buffer.put`, `title` `favourites.toBufferHint`), disabled when no entry has a copy;
2. the refusal of the last action on the items, cleared when another list is chosen;
3. `ul.entries`, one `li.entry` per entry, in the order of the API, or `favourites.listEmpty` without entries;
4. under them, the `h4` `favourites.addItems` and `ItemSearchPicker`.

An entry (`li.entry`) holds:

- `ItemTypeIcon`, from the snapshot of the entry (`code`, `category`, `quality`, the entry as hints), with `DuplicateMark` in its top left corner when it has several copies;
- the name in its quality colour, with the global class `.item-name` (Georgia, weight 600, `style.css`);
- `×N` (`.times`, `--duplicate`) when it has several copies;
- one line per copy (`recordPlace(copy)`);
- without a copy, `notFoundText(entry)` (TASK-26: `favourites.notFoundLastSeen` with the last place, `favourites.notFound` without one) and the class `missing`;
- the class `target` when it holds the filtered item;
- a `ghost` ✕ (`favourites.remove`).

`ItemSearchPicker` in this column (TASK-26):

- its default `exclude`: only a compact item is refused (`favourite.cannot`);
- `marked` gives `favourites.alreadyInList` when one of the entries of the shown list has this copy (`ItemRecord.id`) among its copies;
- `pick` adds the result to the shown list with `toggleFavourite(list, record, true)`. Its refusal is an error toast (the module's; no line in the column);
- an item in other lists only is neither marked nor refused, since an entry is only a reference that may be in any number of lists.

#### Card column of the sub-tab

`aside.item-card.panel`, itself `position: sticky; top: 0` and `align-self: start`. It shows the `ItemTooltip` and `ItemFavouriteLists` of, by priority:

1. the search result hovered or focused (`hover` of the picker);
2. otherwise, the first copy of the last hovered entry of the chosen list that has a copy;
3. otherwise, `moveView.hoverHint`.

Leaving the result gives back what was shown before.

### Search of items to add

(`ItemSearchPicker`)

| Prop or event | What it is | Default |
|---|---|---|
| `placeholder?` | the text of the empty field | `items.search` |
| `exclude?` | the reason to refuse an item | a compact item, `favourite.cannot` |
| `marked?` | the reason to mark an item | none |
| event `pick(record)` | a result was chosen | |
| event `hover(record \| null)` | a result is hovered or focused, or none | |

#### Searching

- A `type="search"` field (`aria-label` `items.searchLabel`).
- The search runs 220 ms after the last keystroke, with `api.items({ q, page: 0, size: 20 })`.
- Only the last request counts.
- A blank field searches nothing.
- The items of every group of the page are flattened: one copy per row `li.result`.
- `items.none` after a search without result; in a mode shown without any save, `noSaveInMode` of `gameMode.ts` instead.
- The error of the search shows in `.error-text`.
- It keeps nothing.

#### A result row

The whole row is a `button.pick` (`type="button"`, so Enter and Space work). It holds:

1. `ItemTypeIcon` `small`;
2. the name in its quality colour (`.item-name`);
3. `recordPlace(record)` in `.place`;
4. for a marked row, `span.mark`: an `aria-hidden` ✓, a space, the reason.

| Row | `title` | Click |
|---|---|---|
| excluded | the reason of `exclude` | disabled |
| marked | the reason of `marked` | not disabled (it keeps its look, its focus and its card), but `aria-disabled="true"` and its click emits nothing |
| other | `favourite.add` | emits `pick(record)` |

`hover` emits the record on `mouseenter` / `focusin` of its row, and `null` on `mouseleave` / `focusout` and at each new search (the hovered row may disappear).

### Favourites panel

(`FavouritesPanel`, `EF-FAV-04`)

#### Head and state

- A `section.panel` under `BufferPanel` in `MoveView`.
- Head: a `ghost` ▸ / ▾ (not `small`; `favourites.panelShow` / `favourites.panelHide`, `aria-expanded`), then the `panel-title` `favourites.panelTitle`.
- Its state is in `localStorage`, key `favouritesPanel`: `open`, anything else collapsed. So it is collapsed by default.

#### Open panel

| Case | Content |
|---|---|
| no list at all | `favourites.empty` |
| a list without entries | the list selector and "Put in the buffer", then `favourites.listEmpty` |
| otherwise | the list selector, "Put in the buffer", then the entries as tiles |

- The list selector is a `select` of the lists (`title` `favourites.panelList`). The choice is kept in `localStorage`, key `favouritesPanelList`. The first list is taken when it no longer exists.
- The `small` "Put in the buffer" (`buffer.put`, `favourites.toBufferHint`) is disabled when no entry has a copy. Its refusal (`.refused.error-text`) stays until another list is chosen or the next put.

The entries are tiles laid out like those of the buffer (TASK-26):

- `ul.entries.tile-grid`, each `li.entry` holding an `ItemTile` with the favourite snapshot as `item`, no ✕;
- the name in its quality colour (UI font, no `.item-name`), followed by `×N` (`times`, from two copies on);
- then `.owner` (`recordOwner` of the first copy) and `.place` (`locationLabel` of its location), on their own lines.

Without a copy:

- the tile is `missing`;
- `.owner` is `favourites.notFound`, or `favourites.notFoundLastSeen` with the owner of `lastSeen`;
- the place of `lastSeen` is on the `.place` line, empty without `lastSeen`.

Hovering a found entry emits `hover(entry)`, for the card column of `MoveView`.

#### Favourite mark (`FavouriteMark`)

(TASK-26)

Prop `itemId: string | string[]`. Built like `BufferMark`:

- a gold `span.favourite-mark` (`role="img"`, `title` / `aria-label` `favourite.in` with the lists joined by ", ");
- the ★ in `span.glyph`, 13 px;
- nothing when the item is in no list (`listsOf(id)`);
- given a list of ids (banner of a group of copies in the Items tab), it shows `×N`, the number of copies in a list, and names each list once.

It is shown wherever `BufferMark` is, right after it:

- the tiles of `ItemGrid` and `EquipmentDoll`, with the classes `corner corner-bottom`: bottom right corner. The buffer mark is top right, `DuplicateMark` top left;
- the rows of `CharacterDetail` (not in the backup mode), `StashDetail` and `ItemsView` (results and group banners).

- `ItemGrid`, `EquipmentDoll` and `CharacterLayout` take the optional `readOnly` (a backup sheet): neither mark is rendered on their tiles.
- It does not read the lists itself: the views around it call `followFavourites()`. In Transfer › Move, `FavouritesPanel`, always mounted under the buffer, does it for the tiles of `OwnerPanel`.
