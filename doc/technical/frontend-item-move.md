# Front end: item move, buffer and favourite lists

[← Index](../../llm.md)

The item move of the web application, with its buffer, the favourite lists and the spare copies: components, props, events and keys. It is a part of [frontend.md](frontend.md), which describes the rest of the front end. Its visual design is in [ui-design.md](ui-design.md).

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
  - [Tabs of a shared stash (`StashTabs`)](#tabs-of-a-shared-stash-stashtabs)
  - [Grids of a shared stash (`StashGrids`)](#grids-of-a-shared-stash-stashgrids)
  - [Owners remembered (`shownOwners.ts`)](#owners-remembered-shownownersts)
  - [Reading the owners](#reading-the-owners)
  - [Drag and drop](#drag-and-drop)
  - [Undo of a drop](#undo-of-a-drop)
  - [Floating cards of the Move sub-tab](#floating-cards-of-the-move-sub-tab)
- [Carry-limit warnings](#carry-limit-warnings)
- [Tooltips of the item move buttons](#tooltips-of-the-item-move-buttons)
- [Compact items and duplicated identifiers](#compact-items-and-duplicated-identifiers)
- [Move buffer](#move-buffer)
  - [State and actions (`moveBuffer.ts`)](#state-and-actions-movebufferts)
  - [Buffer button (`BufferToggle`)](#buffer-button-buffertoggle)
  - [Buffer mark (`BufferMark`)](#buffer-mark-buffermark)
  - [Reading the buffer](#reading-the-buffer)
  - [Place of a buffer entry (`bufferPlace.ts`)](#place-of-a-buffer-entry-bufferplacets)
  - [Buffer panel (`BufferPanel`)](#buffer-panel-bufferpanel)
  - [Drops on the buffer panel](#drops-on-the-buffer-panel)
- [Favourite lists](#favourite-lists)
  - [Shared module](#shared-module)
  - [Star of an item row](#star-of-an-item-row)
  - [Navigation to the favourites](#navigation-to-the-favourites)
  - [Favourites sub-tab](#favourites-sub-tab)
  - [Search of items to add](#search-of-items-to-add)
  - [Favourites panel](#favourites-panel)
- [Spare copies](#spare-copies)
  - [Reading the spare copies](#reading-the-spare-copies)
  - [Comparison of two copies (`SpareValues`)](#comparison-of-two-copies-sparevalues)
  - [Rows drawn little by little (`GrowingRows`)](#rows-drawn-little-by-little-growingrows)
  - [Putting them all in the buffer](#putting-them-all-in-the-buffer)
  - [Sort out sub-tab](#sort-out-sub-tab)

## Selection of the items to move

(item move; `selection.ts`, `MoveSelectionBar`)

### Pick checkbox

In a sheet, each row of the item list starts with a checkbox `input.pick`. `SheetItems` draws this list, for a character and for a shared stash.

- The row has the classes `.row` and `.hover-check-host`.
- The checkbox also has the class `.hover-check`. Its `aria-label` and its `title` are `pick.toggle`.
- The checkbox is there only for an item that can be moved (`isPickable`): equipped, mercenary, inventory, personal stash, cube, normal tabs of a shared stash.
- Other rows keep an empty `span.pick`, for the alignment.
- The `.list` gets `.checking` while one of its own items is picked. An item picked on another sheet does not count.
- Ctrl+click on the item button of a pickable row toggles its pick without selecting it.
- In the list, the ticked checkbox shows that an item is picked. Its row carries no class for the pick.
- In `ItemGrid` and `EquipmentDoll`, the tile of a picked item has the class `picked` and `aria-pressed="true"`. It also carries the tick `PickMark` in its bottom left corner.
- The tile of the item shown (`.sel`) and the tile of a picked item have the same gold mark. Only a picked item has the tick. See [frontend.md, Marks of the item shown and of the picked items](frontend.md#marks-of-the-item-shown-and-of-the-picked-items) and [Pick mark](frontend.md#pick-mark-pickmark).
- A read-only sheet of a backup shows no pick on its tiles.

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

Its place depends on the view:

| View | Place of the bar | Without a picked item |
|---|---|---|
| character sheet | above the tab shown, at its width | not rendered |
| stash sheet | under the action bar | not rendered |
| Transfer › Move | in the strip of the tab, after the help line (see [Strip of the tab](#strip-of-the-tab)) | in place, its buttons disabled |

| Prop | What it is |
|---|---|
| `always` | keeps the bar in place without a picked item. The Transfer tab sets it |
| `owners` | the owners shown side by side, as `OwnerChoice[]`: an API id and a name. The Transfer tab gives them |

On the character sheet:

- the bar shows whatever the tab;
- the tab bar is above it, across the whole sheet;
- a read-only sheet of a backup never shows it.

The bar holds, in order:

1. the count, `pick.count` or `pick.countOne`. `tCount` of `i18n.ts` chooses between them;
2. the button "Unselect all" (`SelectAllButton`, see [frontend.md](frontend.md#selectallbutton)), which calls `clearPicks`. Its `title` is `pick.clearHint`;
3. a framed `small` button "Move to…" (`move.to`), which opens `ItemMoveDialog` with the picked items;
4. a framed `small` button "Move to {owner}" (`pick.moveToOwner`), in the case below. It opens `ItemMoveDialog` with the picked items and this owner already chosen;
5. a framed `small` button "Add to a list…" (`favourite.addSelection`), for the favourite lists (TASK-26, [`EF-FAV-06`](../functional/functional-specification.md#ef-fav-06)). Its `title` is `favourite.addSelectionHint`. It has `aria-haspopup="menu"` and `aria-expanded`.

"Move to {owner}" needs both conditions:

- at least one item is picked;
- exactly one owner of `owners` holds no picked item. The button names this owner.

Otherwise the button is not rendered.

"Add to a list…" opens `FavouriteListMenu` under it, without `checked`:

- it shows one plain button per list, with the number of items of the list;
- the field of a new list comes after these buttons;
- it uses `useDropdown`;
- it closes on Escape, on a click elsewhere, on a second click, and after each choice. Escape gives the focus back to the button;
- it also closes when the selection becomes empty;
- the list chosen, or created, receives the picked items through `addToFavouriteList(list, pickedItems(), create)`;
- the selection stays.

The bar calls `followFavourites()` to get the names of the lists.

Layout of the bar:

- The other buttons have the padding of `SelectAllButton`, so every button has the same height.
- The bar wraps (`flex-wrap`) when it has no room for one line.
- `.add-to-list-place` holds "Add to a list…" and its menu. It takes the rest of the line.
- The menu is 264 px wide. It starts at the left edge of this place. When the place is narrower than the menu, the menu ends at the right edge of the place. So the menu stays inside the bar, even when the button wraps.

## "Move to…" window

(`ItemMoveDialog`, keys `itemMove.*`)

### Window

- The window is a `PopWindow`, 560 px wide (see [frontend.md, Window over the page](frontend.md#window-over-the-page-popwindow)).
- It is a `role="dialog"`, named by its title: `itemMove.titleOne` for one item, `itemMove.title` otherwise.
- It takes the focus when it opens. So Escape closes it at once, and Tab stays inside it.
- The window of a question (`DialogHost`) opens above it. So the alert of a running game shows above it.
- Escape and a press on the veil close it.
- Its content scrolls inside the window. "Cancel" and "Move" are in the foot, which stays visible.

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
| | "Equipment", except for a mule (`isMule` of `store.ts`: a name matching `muleRegex`). A mule keeps its other places |
| | "Mercenary", only when it has one (`hasMercenary`) |
| a stash | its tabs |

Changing the owner empties the place, so a place the new owner lacks is never kept.

The optional prop `owner` gives the owner chosen at the opening, by its API id. "Move to {owner}" of the bar uses it. The place is still to choose.

### Items of the series

Under the title, the window always shows one tile per picked item. The tiles show even before a destination is chosen.

- The tiles are `ul.series` / `li.member`. They form a CSS grid of `auto-fill` columns of 220 px at least (`--tile-width`), as in the buffer.
- `ul.series` is not a `.tile-grid`. The rows of a `.tile-grid` have a fixed height. A reason under a tile would not fit in them.
- Each tile is a `label.item-frame`. It wraps a checkbox and an `ItemTile`.
- The class `.item-frame` of `style.css` gives the tile the frame, the stone and the image of a tile of the buffer. The component adds:
  - the minimum height of the tile (`--tile-height`) and the pointer cursor;
  - the dashed border of an excluded tile. An included tile keeps the frame of any tile;
  - the opacity of an excluded tile (0.45);
  - the greyed content of a refused or warned tile.
- The `ItemTile` shows the reduced image, the name in its quality colour, the owner as in the owner list (`Bob (Mules)` for an archived one) and the container (`locationLabel`).
- Every item is **included** at opening.
- A click anywhere on the tile (or Space on its checkbox) excludes it (`li.excluded`), or includes it again.

Only the included items are sent to the series preview.

- The preview is asked again at each toggle, once a place is chosen.
- The server places the remaining items again, so an excluded item gives back the slot or the cells it took. Example: with two rings and one free ring slot, the ring kept gets the slot.
- The exclusions are kept when the destination changes.

An excluded item:

- is not moved;
- keeps its pick;
- loses its place chosen by dragging;
- when it already lies in the chosen place, is drawn there as an item of the place, not as arriving.

With no item included, the window asks no preview. The server refuses an empty series with [`BAD_REQUEST`](api.md#bad-request), the API code of an invalid request. Nothing arrives and "Move" stays unavailable.

A refused item, or one with warnings, has its tile **greyed** (`li.blocked`), with its **reason under it**:

- refused: `p.reason.refused.error-text`, the message of the server alone, since the tile names the item;
- warnings: `ul.reason.warnings`, one line per warning, in yellow.

Excluding another item may let the server accept it. Its tile then becomes active again.

### Destination and series preview

The destination sent is `{ owner, place }`, never a slot nor a cell.

- The server puts each item at the first free cell.
- For the equipment and the mercenary, it puts it at the first free slot that accepts it by all the rules of the game. The slots of the previous accepted items of the series count as taken.
- It refuses the item with its message when no slot accepts it.
- The slot chosen is read from the `x` of each item's preview.

As soon as a place is chosen, two requests are made together:

- the owner is read with `api.character` / `api.stash`. Both give `items`, `hiddenCells` and `hiddenItems`. The hidden items are drawn, and their cells are not hatched;
- **one series preview** (`api.previewItemMoveSeries(destination, items)`, `POST /api/items/move/preview-series`): each item is placed after the previous ones.

### Layout preview

The layout preview (`.preview-layout`) is as wide as the columns of the place × 34 px. It shows only the chosen place, with `movable`:

| Place | Drawn as |
|---|---|
| inventory, personal stash, cube, a tab | an `ItemGrid` (10×4, 10×10, 3×4, a tab 10×10), with the hidden cells of the place |
| equipment, mercenary | an `EquipmentDoll` (8×7, 6×5 for the mercenary). It shows one weapon set, chosen as below. Its slots come from `dollSlots.ts` |

The window has no I / II choice. `weaponSet` of `ItemMoveDialog` chooses the set shown. The first line that applies wins:

| Case | Set shown |
|---|---|
| an item arrives in the slot 11 or 12 | II |
| an item arrives in the slot 4 or 5 | I |
| any other case | the set in hand at the last save (`weaponSetInHand`) |

It draws:

1. the items already there (the picked items left out of their place);
2. then the arriving items, at their cells of arrival, outlined in cyan (`arriving` prop of `ItemGrid` / `EquipmentDoll`, `.tile.arriving`, `var(--buffer)`).

Dragging in the layout preview:

- every item drawn can be dragged: an arriving item, or an item already at the place (see "Rearrangements");
- while an item is dragged, `.preview-layout.dragging` makes the tiles transparent to the pointer. `dragend` cancels the drag;
- when an arriving item is dropped on a cell or slot, the window keeps its `cell` / `slot` and asks the series preview again;
- when the item is dropped on the cell or slot it already has in the preview, nothing is asked again (`isOwnSpot` against its `MovePreview`);
- the chosen places are forgotten when the owner or the place changes.

### Messages

- Text is shown only for an item refused or warned, under its tile. There is no separate list of messages.
- [`GAME_RUNNING`](api.md#game-running) is the refusal because D2R is running. Any other failure of the whole preview refuses each included item with its message.
- An unreadable owner gives `.layout-error.error-text`.
- A [`GAME_RUNNING`](api.md#game-running) answer opens an alert (`alertDialog`, `role="alertdialog"`, a single OK button). The move cannot be forced.
- A failure to read the owners (`api.characters` / `api.stashes`) is shown as a lasting `.load-error.error-text`, with the text of the error. No destination is offered then.

### Movable items and the "Move" button

An **included** item is **movable** when its preview is accepted **without warning**. A refused item is not moved. An item with warnings is not moved either: its warnings block its own move.

| Case | "Move" button (`primary`, `type="button"`) |
|---|---|
| **at least one** included item is movable, and no series is running or stopped | available |
| no movable item | unavailable |
| after a [`GAME_RUNNING`](api.md#game-running) during the series | available again, to retry once the game is closed |

While only part of the **included** items is movable, a warning `.partial` sits under the layout preview. Its text is yellow (`#ffcc66`), with a 3 px yellow bar on the left. It holds two lines:

1. `itemMove.partialMoved`: "To be moved ({n} of {total}): {names}" / "À déplacer ({n} sur {total}) : {names}". The names are the movable items, in the order of the picks; `total` counts the included items only;
2. `itemMove.partialNotMoved`: "Not moved (left in place, still selected): the greyed tiles, reason underneath." / "Non déplacés (laissés en place, toujours sélectionnés) : les tuiles grisées, raison dessous."

The reasons are written once, under the greyed tiles.

### Running the series

1. The series moves the **movable** items only, one by one, in the order of the picks. The others stay picked.
2. Each move is `api.moveItem`, with the `contentHash` of the item and the **cell or slot of its preview**. So each item lands where shown.
3. Before each item after the first, the series reads the source sheet again. It finds the item by its `contentHash`, and skips the items it just put at the destination. An item no longer there gives `itemMove.notFound`.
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
- It orders the request of `previewSeries` and the moves of `move()`.
- The answers of `previewSeries` are mapped back in the order sent.
- The tiles keep the order of the series, and so do the names of the partial-move warning.

### Rearrangements

Every item drawn in the preview is draggable: arriving or already at the place, hidden items included. The hidden cells left hatched are not.

- When an item already at the place is dropped elsewhere, it becomes a rearrangement. The rearrangements are a map item → cell/slot, in the order of the drops. An item dropped again goes last.
- When an item is dropped back on its original place, its rearrangement is cancelled.
- Rearrangements are sent before the series in `previewSeries`, and moved first by `move()`.
- The answers are mapped back in the order sent: rearrangements, then the series.
- A refused or warned rearrangement is removed. The preview is asked again until none is refused. Its message (`itemMove.refused`) shows in `p.rearrange-error.error-text`, above the preview.
- While a rearrangement exists, the note `itemMove.rearrangeNote` (`p.rearrange-note.muted`) shows under the preview.
- If the whole preview request fails, the rearrangements are kept but drawn at their original places.

## Transfer tab

(item move; keys `tab.transfer`, `moveView.*`)

| File or component | What it does |
|---|---|
| `TransferView` | the Transfer tab: its strip and its three sub-tabs |
| `MoveView` | the Move sub-tab: the windows, the drops, the floating cards |
| `OwnerPanel` | the window of an owner: its choice, its title, its messages, its grids |
| `OwnerPicker` | the choice of the owner, at the top of this window |
| `OwnerTitle` | the title strip that names the owner |
| `StashTabs` | the tabs of a shared stash |
| `StashGrids` | the grids of these tabs: all of them together, or one alone |
| `RefusedDrop` | the message of the last drop that moved nothing |
| `RefusedHere` | the words "refused here", next to the title of a grid |
| `shownOwners.ts` | the owners remembered in the browser, per game mode and per side |
| `itemDrag.ts` | the state of the drag under way |

### Sub-tabs

The tab "Transfer" / "Transfert" (id `transfer`, kept like the others) comes after Items.

The tab is `TransferView` (TASK-26), with three sub-tabs ([`EF-FAV-01`](../functional/functional-specification.md#ef-fav-01)):

| Sub-tab | Component | i18n key |
|---|---|---|
| **Move** / « Déplacer » | `MoveView`, described here | `transfer.tab.move` |
| **Favourites** / « Favoris » | `FavouritesView`, see [Favourite lists](#favourite-lists) | `transfer.tab.favourites` |
| **Sort out** / « Faire le tri » | `SpareView`, see [Sort out sub-tab](#sort-out-sub-tab) | `transfer.tab.spare` |

- The bar of the sub-tabs is a `div.subtabs` (`role="tablist"`). Its buttons have `role="tab"` and `aria-selected`. The shared rules of `style.css` give the look of the open one (see [frontend.md, Tabs and sub-tabs](frontend.md#tabs-and-sub-tabs)).
- Under the strip comes `div.tab-panel` (`role="tabpanel"`). It holds the views in a `KeepAlive`. So the owners chosen and the open cards of Move survive a trip through another sub-tab.
- The last sub-tab chosen is kept in `localStorage`, key `transferTab`: `move`, `favourites` or `spare`. Any other value falls back on Move.
- A request of `openFavourites` (`store.ts`) switches to Favourites. This works even for a request made before the tab was mounted (`immediate` watch).

### Layout of the Move sub-tab

#### Strip of the tab

`TransferView` holds a `div.strip` under the header of the application. It wraps in a narrow window. It holds, in order:

1. the bar of the sub-tabs, on every sub-tab;
2. the help line (`p.help`): `moveView.help` on Move, `favourites.help` on Favourites, `spare.help` on Sort out;
3. on Move only, the [`MoveSelectionBar`](#moveselectionbar), with `always`.

`MoveView` emits `owners` at first, then at each change. This event holds the owners shown, each one once. `TransferView` gives them to the bar.

#### Windows of the sub-tab

`MoveView` fills the height left under the strip. Each window scrolls its own content. The sub-tab never scrolls as a whole. The cards lie over the windows, not inside them. A tall card [scrolls inside itself](frontend.md#card-kept-inside-its-page-in-view) ([`EF-OBJ-07`](../functional/functional-specification.md#ef-obj-07)).

From top to bottom, `MoveView` holds:

1. the error of the read of the owners (`.load-error.error-text`), when it failed;
2. a muted line `p.no-save` when the mode shown has no save at all. It shows `noSaveInMode` of `gameMode.ts` ("No save in Reign of the Warlock, Hardcore."). The owner panels then have nothing to offer (see [frontend.md, Mode shown without any save](frontend.md#mode-shown-without-any-save));
3. the message of the last drop that the buffer refused (`RefusedDrop`, see [What a drop does](#what-a-drop-does));
4. the grid `.transfer`: the left owner, the buffer, the right owner. It takes the height left;
5. the favourites panel (`FavouritesPanel`, see [Favourites panel](#favourites-panel)), over the whole width;
6. the box of the floating cards (`.item-cards`, see [Floating cards of the Move sub-tab](#floating-cards-of-the-move-sub-tab)).

The columns of `.transfer`:

| Width of the sub-tab | Buffer | Each owner |
|---|---|---|
| more than 1300 px | 16 % of the grid, from 232 to 300 px | half of the rest |
| 1300 px or less | 212 px | half of the rest |

A container query (`move-view`) reads this width.

The buffer, the favourites panel and each owner panel are windows of the page. Each has the class `window` and its gold frame (see [frontend.md, Windows of a page](frontend.md#windows-of-a-page)). The gap between two windows is `--window-gap`.

### Owner panels (`OwnerPanel`)

The window of an owner holds, in order:

1. the choice of the owner (`OwnerPicker`);
2. the title strip (`OwnerTitle`), when an owner is shown;
3. the body (`.window-body`), which scrolls:
   1. the message of a drop refused by this owner (`RefusedDrop`);
   2. for a character, its carry-limit warnings (`CarryConflicts`);
   3. the read error (`.load-error.error-text`);
   4. for a character once it is read, its free room (`FreeSpacePanel`);
   5. the grids of the owner.

#### Weapon set shown

`OwnerPanel` holds the weapon set of the character shown. It binds this set to `CharacterLayout` (`v-model:weapon-set`). The sets I and II are the two weapon tabs of the game.

| Case | Set shown |
|---|---|
| first reading of the character, or first one after a failed reading | the set in hand at the last save (`weaponSetInHand`) |
| any other new reading of the same character | the set shown before |

- The title of the equipment offers the choice I / II, even when the set II is empty. So the user can drop a first weapon in the hands of this set (slots 11 and 12).
- `offersWeaponSets` hides the choice (`hideWeaponSets`) in two cases:
  - the character is not read yet, so the set in hand is not known;
  - the save could not be read (`classId` -1).
- The panel shows no equipment for a mule, so it offers no choice. A mercenary has a single set.

#### Choice of the owner (`OwnerPicker`)

The controls stand side by side on a row that wraps:

1. a `select` of the active characters (non-mules);
2. a `select` of the mules (`isMule`);
3. one framed text button (`button.stash-owner`) per shared stash returned by `api.stashes()`, named by `StashInfo.name`. In practice there is one. The button of the stash shown carries the class `on` and `aria-pressed="true"`. Pressing it again does not unselect the stash.

- Each list has its own prompt option: `itemMove.chooseActive` / `chooseMule`, "Active character…", "Mule…".
- The characters are in their order, archived ones as in `ItemMoveDialog`.
- An empty list is not rendered.
- All the controls drive the same `owner`. The list holding the chosen owner shows it. The other one stays on its prompt (`.owner.unset`).

#### Title of the owner (`OwnerTitle`)

The title is an `h2.window-title`. Its content depends on the owner:

| Owner | Title |
|---|---|
| a character | its portrait, its name in the colour of its class, its class and level (`detail.levelLine`), and the badge `mule.badge` of a mule |
| an archived character | the same, with its folder after its name (`ownerLabel`) |
| a shared stash | its name alone |

#### Free room of a character

`FreeSpacePanel` stands above the grids of a character, mule or not. It is the strip of the sheet of a mule (see [Free-space strip](frontend-character-sheet.md#free-space-strip)), with two props of its own:

- `plain` removes its frame and tightens its lines;
- `help` shows its help line. `MoveView` gives it to one side only (`helpSide`, then `space-help` of `OwnerPanel`): the right one, or the left one when the right shows no character.

What it does:

- It counts the inventory and the personal stash. The hidden cells count as taken.
- Hovering or focusing a size sends its spots to `CharacterLayout` through `highlight`. The layout draws them in green. They go away when the mouse leaves the size, or when the size loses the focus.
- A change of owner clears these spots.

#### Grids of the owner

| Owner | Content |
|---|---|
| a character | `CharacterLayout` with `movable`, in the two columns below |
| a mule (`isMule` of the `name` prop) | no equipment panel nor cube. Neither is a drop target, as in "Move to…". The mercenary stands alone in its column when it has one |
| a stash | `StashTabs` with the 10×10 grids of its normal tabs, all together or one at a time |

The two columns of a character, from top to bottom:

- the first one holds the equipment, then the mercenary. The mercenary is drawn only when the character has one, or has items on it (`showMerc`);
- the second one holds the inventory, the personal stash, then the cube. The cube is drawn only when the character owns one (`showCube`).

The Overview of the character sheet does not set `movable`. It has three columns. For a mule, it has two columns and no doll at all.

### Tabs of a shared stash (`StashTabs`)

`StashTabs` shows a bar `.subtabs` (`role="tablist"`) over the grids of the stash (`StashGrids`, next section).

| Tab | Text | `title` | What it shows |
|---|---|---|---|
| the first one | "Overview" (`stash.overview`), without a number | the free cells of all the tabs (`mule.free`) | every grid together |
| one per normal tab, empty ones included | "Tab N" (`stash.tabN`), then its number of free cells | its free cells (`mule.free`) | its grid alone |

- The overview is open at first.
- `OwnerPanel` gives `StashTabs` the owner as its key. So another stash opens on its overview. A successful read of the same stash keeps the open tab.
- When a read fails, `OwnerPanel` removes `StashTabs` and shows the error. The next successful read mounts it again, on its overview.
- The `title` of a tab exists only once the stash is read.
- The browser does not remember the open tab.
- A click opens a tab.
- An item dragged over a tab opens it too (`dragenter`). So the item can be dropped in the grid of this tab.
- When another tab opens, `StashTabs` emits `moved` once the grids of this tab are drawn.

The free cells come from `stashSpace` of `freeSpace.ts`. This function counts each normal tab, then all of them together. It counts one tab with `gridSpace`. `freeCellsText` writes the sentence. The free cells show once the stash is read.

### Grids of a shared stash (`StashGrids`)

`StashGrids` draws the grids of the normal tabs of a stash. It knows neither the Transfer tab nor the bar of tabs. It does not show the tabs of the gems, of the runes and of the materials.

| Prop | What it is |
|---|---|
| `stash` | the `StashInfo`. It gives the number of normal tabs, and the id of the stash as the owner of the cells |
| `items` | the items of the stash |
| `hiddenItems` | its hidden items. They are drawn, never counted |
| `hidden` | the cells taken by the hidden items |
| `read` | the stash has been read. The free cells show only then |
| `alone` | the key of the only tab shown (`stash-tab-N`). Without it, or empty, the overview is shown |
| `refusedAt` | the tab that refused the last drop |
| `selectedId` | the item of the front card. None without an open card |
| `dimmed` | the ids of the items that a filter leaves out. Their tiles are dimmed |
| `movable` | the items can be dragged and dropped. `StashTabs` sets it. The shared stash sheet does not |

| Event | When |
|---|---|
| `select(item)` | a click on a tile |
| `hover(item)` | the pointer enters a tile |
| `drag(item)` | a drag starts |
| `drop({ place, cell })` | an item is dropped on a cell. The place is the tab |

From top to bottom:

1. the sentence of the free cells (`p.free-line`, `mule.free`);
2. the grids, each under its title.

| Part | In the overview | For a tab alone |
|---|---|---|
| sentence of the free cells | counts all the tabs | counts this tab |
| title of a grid | its name, its number of items ("Tab 1 (12)") and its free cells (`stash.freeCells`, "33 free"). The `title` of these free cells is the whole sentence (`mule.free`) | its name and its number of items |

Each tab has one grid only, for both views. `v-show` hides a grid that is not shown, but the grid stays in the page. Removing the dragged tile would lose its `dragend`.

**Sizes of the overview.** The rules follow the nearest query container (`container-type: inline-size`) around the component. In the Transfer tab, it is the `.window-body` of `OwnerPanel`.

| Width of the container | Grids per row (`--columns`) |
|---|---|
| 524 px or more | 3 |
| from 348 to 523 px | 2 |
| less | 1 |

- In the overview, `StashGrids` sets its own `--cell`: `clamp(16px, calc((100cqi - 12px - (var(--columns) - 1) * 16px) / (10 * var(--columns))), 34px)`.
- In the `calc`, the 12 px are 10 px for the scroll bar and 2 px for the rounding. The 16 px are the gap between two grids.
- A tab alone keeps the `--cell` of its parent.
- Each grid is itself a query container, `stash-grid`. Under 240 px, its cells are under 24 px. Its tiles then lose their padding, and the marks of their corners are drawn at 60 %.
- In the overview, a tile has a single cell of its own size (`grid-template: 100% / 100%`). So a tall image fits its tile instead of being cut.

### Owners remembered (`shownOwners.ts`)

The browser remembers the owner chosen on each side, per game mode.

| Function | What it does |
|---|---|
| `shownOwner(mode, side)` | gives the API id of the remembered owner, `''` for none |
| `rememberOwner(mode, side, owner)` | remembers the owner chosen |

- `side` is `left` or `right`.
- The key in `localStorage` is `d2r.shownOwner.<gameKind>.<softcore or hardcore>.<side>`.

`MoveView` reads the lists of the owners:

- when it is mounted;
- at each change of the saves;
- at each change of the mode shown.

Then it gives each side the first of these owners that exists:

1. the owner the side shows;
2. the owner remembered for this side and this mode;
3. none.

- A change of mode empties both sides at once.
- When the owner of a side is gone, the side becomes empty. The browser still remembers this owner. So it comes back when it exists again.

### Reading the owners

- A panel reads its owner again when `store.revision` changes, and calls `prunePicks`.
- A read failure shows a lasting `.load-error.error-text`. The grids are hidden behind it.
- Both owners are read the same way: `items`, `hiddenCells`, `hiddenItems` of `api.character` or `api.stash`.
  - The hidden items of a character (`CharacterLayout` `hidden-items`) and of the normal tabs of a shared stash are drawn in their grid or doll, and never counted.
  - The hidden cells without a served item stay hatched and taken (red footprint).
  - `items(list)` includes the hidden items.

**No blink**:

- a reread of the same owner (after a move, `changed()`) keeps the items and hidden cells shown until the answer, then replaces them. The read error too stays until the answer;
- choosing another owner (or none) empties the grids and the error at once;
- only the last read started counts (`lastRead` counter). A late answer of an older read is ignored: no `prunePicks` and no `items`. A read is older when the owner changed meanwhile, or when a newer reread started.

Nothing else re-mounts the grids:

- `MoveView` replaces its `characters` / `stashes` arrays on each `loadOwners`, but `OwnerPanel` finds its owner by id;
- `CharacterLayout` has no `key` and stays shown (`v-else-if`);
- `StashTabs` is keyed by its owner. So only another stash, or a failed read, replaces it;
- the columns, stash tabs and tiles are keyed by stable keys (place, `stash-tab-N`, item id), so they are patched in place.

A click on a tile picks or unpicks the item (`togglePick`). Its name is in the `title`.

### Drag and drop

Native HTML5 drag and drop. With `movable`:

| Component | Role |
|---|---|
| `ItemGrid` / `EquipmentDoll` | their tiles are `draggable` (`startItemDrag`: the id as `text/plain`, effect `move`) and emit `drag` |
| `ItemGrid` | lays one invisible `.drop-cell` per cell under the tiles, emitting `drop({ x, y })`: the top left cell of the item |
| `EquipmentDoll` | emits `drop(slot)`: the slot of the weapon set shown (II gives 11 / 12) |
| `CharacterLayout` | relays `drop({ place, slot \| cell })` |
| `StashGrids` | emits `drop({ place, cell })`. The place is the tab. `StashTabs` relays it |
| `OwnerPanel` | adds the `owner` |

#### Footprint

`itemDrag.ts` keeps a shared drag state:

| Part of the state | What it is |
|---|---|
| the dragged item | `{ id, width, height, equipSlots }`, given by `startItemDrag(e, id, width, height, equipSlots)`. The size is the inventory size of the tile, or `invWidth` / `invHeight` of a buffer entry. An unknown size counts as one cell |
| the hovered zone | one `Symbol` per grid or doll, so only one footprint shows at a time |
| an enter / leave counter | a `dragleave` of the old cell after the `dragenter` of the new one does not clear it |

`endItemDrag` clears it on `dragend` of the source (tile or buffer row) and on drop.

`ItemGrid` draws a `div.footprint` over the cells the item would occupy:

- the hovered cell is its top left cell;
- it is cut to the grid;
- `.footprint.bad` (red, `var(--red)`) when it would go out of the grid, or cover another item or a hidden cell. The cells of the dragged item itself do not count as taken;
- otherwise white (`var(--footprint)`, `#f4f1ea`, `style.css`);
- `pointer-events: none`, so that the drop reaches the cells.

`EquipmentDoll` outlines the hovered slot (`.slot.footprint`). It is red (`.bad`) when:

- another item occupies it in the weapon set shown;
- or the slot does not accept the item: its number (11 / 12 for weapon set II) is not in the `equipSlots` of the dragged item, carried by the drag state.

The same check runs on the mercenary doll. The mercenary's own weapon rules stay with the server.

This is a local check only: the server preview stays the reference at the drop. It works in every `ItemGrid` / `EquipmentDoll` with `movable` (Transfer tab and the preview of "Move to…").

While dragging, `.move-view.dragging` makes the tiles transparent to the pointer, so that the drop reaches the cells. Checked under Edge on a copy of the saves: during a drag, the point under a tile is its `.drop-cell` or its `.slot`.

#### Widths with `movable`

The panels of `CharacterLayout` have fixed widths, and wrap instead of shrinking. The character sheet keeps its flexible panels.

The size of a cell is `--cell`. `OwnerPanel` sets it on its `.window-body`, from the width of this window:

- it is `clamp(24px, calc((100cqi - 28px) / 18), 34px)`;
- the 28 px are 16 px between the columns, 10 px for the scroll bar and 2 px for the rounding. `100cqi` counts the scroll bar;
- the 8 cells of the equipment and the 10 cells of the inventory stay side by side, down to cells of 24 px;
- in a narrower window, the columns wrap.

| Panel | Width |
|---|---|
| equipment | 8 cells |
| mercenary | 6 cells, or 8 with the full doll |
| inventory | 10 cells |
| personal stash | 10 cells |
| cube | 3 cells |
| tab of a shared stash, alone | 10 cells |

- A grid has no border of its own, only its title (`.panel-title`) above it.
- An owner panel keeps its content in its window. When the window is narrower than a grid, the content scrolls inside it (`.window-body`).
- An owner panel centres the columns of a character with `justify-content: safe center`, wrapped rows included. This rule reaches the `.layout-panels` of its `CharacterLayout` through `:deep`. The character sheet does not centre its panels this way.
- `StashGrids` centres its grids with `justify-content: safe center`.
- The overview of a shared stash has smaller cells ([Grids of a shared stash](#grids-of-a-shared-stash-stashgrids)).

#### What a drop does

Each drop is checked by `api.previewItemMove`.

| Answer of the preview | What happens |
|---|---|
| accepted without warning | `api.moveItem` with the `contentHash`, then `unpick`, `changed()` and the toast `itemMove.doneOne`. Both panels are read again. The toast offers the [undo](#undo-of-a-drop), except for a hidden item taken out of a shared stash |
| warnings | nothing moves. The message says "{name} not moved:" / "Objet non déplacé : {name}" (`moveView.notMoved`), followed by the warnings |
| refusal | nothing moves. The message is `itemMove.refused` (`.refused.error-text`) |
| [`GAME_RUNNING`](api.md#game-running) | the alert opens. The move cannot be forced |

- A drop without a dragged item, or after `dragend`, is ignored.

**The message of a drop that moved nothing** is a `RefusedDrop` (`.drop-result`), with a ✕ (`toast.close`).

- The frame is a flex row. It holds the text (`.message`), then the ✕ (`.close`). So the ✕ counts in the height of the frame. The text never goes under it.
- The sign ✕ is in a `span.error-text`. The class is not on the button, because the colour of `button.ghost` would win over it.

The place of the message depends on what refused:

| What refused | Place of the message |
|---|---|
| an owner | at the top of the body of its window |
| the buffer | above the windows, over the whole width |
| an [undo](#undo-of-a-drop), when no side shows the owner of origin | above the windows, over the whole width |
| the removal from the buffer, after a move that succeeded | above the windows, over the whole width |

When an owner refuses, `RefusedHere` ("refused here" / « refusé ici ») also stands next to the title of the grid, of the doll or of the tab.

The message goes away:

- with its ✕;
- at the next drop on an owner. Two drops keep it: an item on its own place, and a drop without a dragged item (a file, a text);
- at a drop on the buffer panel, even one that puts nothing in the buffer. The panel does not accept the drop of a compact item, so the message stays;
- at a click on "Undo" ([Undo of a drop](#undo-of-a-drop)), before the item moves back;
- when the side that refused shows another owner. This holds for the message of an owner only.

**A drop on its own place does nothing**:

- it is a drop whose destination matches the dragged item on:
  - the owner (`ownerId`);
  - the place (`location`);
  - the cell (`x`, `y`), or the slot (`x` of an equipped item);
- the dragged item is a layout tile, or a buffer entry. The place of a buffer entry is kept at `dragstart`;
- no route is called: no preview, no move, no `changed()`, no toast, no message;
- the selection is unchanged, and a buffer entry stays in the buffer;
- the message of the previous drop stays shown, as after an ignored drop. Only a drop that reaches the server clears it;
- a drop on another cell, even overlapping its current place, stays a real move checked by the server;
- the check is `isOwnSpot(target, at)` (`itemDrag.ts`): `slot === x`, or `cell` equal to `(x, y)`.

### Undo of a drop

([`EF-DEP-07`](../functional/functional-specification.md#ef-dep-07), [business rule](../functional/business-rules.md#undo-of-a-drop))

The toast of a drop that moved its item depends on the item:

| Item | Button | The toast stays |
|---|---|---|
| a hidden item taken out of a shared stash | none | 4.5 s, as any toast |
| any other item | "Undo" / « Annuler » (`itemMove.undo`) | 10 s |

#### The offer (`moveUndo.ts`)

| Function | What it does |
|---|---|
| `offerUndo(text, undo)` | shows the toast with its button. `undo` runs at the click, once |
| `withdrawUndo()` | takes the toast away. Its button then does nothing |

The module keeps the id of the toast that offers the last undo. The button compares it with the id of its own toast. A toast that fades away can still be clicked, so this check is needed.

What withdraws the offer:

| Event | Where |
|---|---|
| the end of the 10 s | a timer of `offerUndo` |
| a newer toast | a `watch` of `moveUndo.ts` on `store.toasts` |
| another drop, before its preview | `drop` of `MoveView` |
| the start of a "Move to…" | `move` of `ItemMoveDialog` |
| another game mode shown | `MoveView` |

- A drop of an item on its own place keeps the offer.
- A drop on the buffer panel keeps it too, because no item moves.

**Hidden item of a shared stash**: the toast has no button. The item could not go back ([`RG-DEP-18`](../functional/functional-specification.md#rg-dep-18)).

- `isHiddenInStash` reads the stash that the item leaves, at the same time as the preview. It looks for the item in `hiddenItems`.
- An entry of the buffer does not say whether its item is hidden. This read covers it too.
- When this read fails, the drop is refused. The message gives the reason of the failure.

#### The click

`undo(r, at)` of `MoveView` moves the item back. `r` is the dragged item, with its place of origin. `at` is the place that `api.moveItem` answered.

```mermaid
flowchart TD
  click["click on Undo"] --> last{"is it still the last offer?"}
  last -- no --> nothing["nothing"]
  last -- yes --> id{"does the id hold a #35;?"}
  id -- no --> move["api.moveItem to the place of origin,<br/>with the contentHash of the arrival"]
  id -- yes --> read["the save where the item arrived is read"]
  read -- the reading fails --> reason
  read -- the save is read --> found{"is the item at its place of arrival?"}
  found -- yes, with its present id --> move
  found -- no --> refusal["refusal: itemMove.notFound"]
  move --> answer{"what does the server answer?"}
  answer -- moved --> done["justMoved, unpick, changed()<br/>toast itemMove.undone"]
  answer -- GAME_RUNNING --> alert["alert, as for a drop"]
  answer -- place of origin taken --> taken["refusal: itemMove.originTaken"]
  answer -- another refusal --> reason["refusal: the message of the server"]
```

- The button is shown at once. `currentId` finds the present id of the item at the click. The panels can then show any owner.
- The destination has a `slot` for `equipped` and `mercenary`, and a `cell` elsewhere.
- The undo asks for no preview, so no warning stops it.
- An item that came from the buffer does not go back into it.

`originTaken` recognises a place taken:

| Answer | Taken when |
|---|---|
| [`CELL_REFUSED`](api.md#cell-refused) | always, because the cell of origin is inside its grid |
| [`EQUIP_REFUSED`](api.md#equip-refused) | the panels have read another item on the slot |

Otherwise, the refusal shows the message of the server.

A refusal has the text `itemMove.refused`, which names the item. `showUndoRefusal` chooses its place:

| Case | Place |
|---|---|
| the sub-tab is not shown, whatever the owners of its sides | an error toast (7 s) |
| the sub-tab is shown, but no side shows the owner of origin | `RefusedDrop` above the windows |
| the sub-tab is shown, and a side shows this owner | `RefusedDrop` in its window, with `RefusedHere` on the place of origin |

[`GAME_RUNNING`](api.md#game-running) is not in this table: it always opens the alert.

### Floating cards of the Move sub-tab

Hovering an item opens its card over the windows. No column is kept for the cards.

Each card is an `ItemCardColumn` with `floating` and without the tabs "Copies" and "Set" (`copies` false). See [frontend.md, Item card](frontend.md#item-card-itemcardcolumn). It has the description, the favourite lists that hold the item (`ItemFavouriteLists`), then the [rolls](frontend.md#rolls-of-an-item-rollslist) of the item (`RollsPanel`). These cards have one tab at most, so they have no tab bar.

`useHoverCards` of `hoverCards.ts` holds the cards. This section gives what `MoveView` adds. Two sections of `frontend.md` describe the rest:

- [Cards of the hovered items](frontend.md#cards-of-the-hovered-items-usehovercards): the hover;
- [Several floating cards](frontend.md#several-floating-cards-usefloatingcards): the pin, the fold, the limit, the closing and the front card.

What the second section describes works as on the character sheet, with two differences:

- Escape closes the front card only, not every card;
- a card also [closes by itself](frontend.md#card-that-closes-by-itself-usecardautoclose) once it is left.

#### Hover of an item

| Component | Event |
|---|---|
| `ItemGrid`, `EquipmentDoll` | `hover(item)` on `mouseenter` of a tile |
| `BufferPanel` | `hover(entry)` on `mouseenter` of a tile |
| `FavouritesPanel` | `hover(entry)`, for an entry that has a copy |

- `ItemGrid` and `EquipmentDoll` emit `hover` in every mode. Only the Transfer tab listens to it.
- `CharacterLayout`, `StashGrids`, `StashTabs` and `OwnerPanel` relay it.

What a hover does (`hover` of `useHoverCards`):

| Case | What happens |
|---|---|
| an item is being dragged (`itemDrag.item`) | nothing |
| `describe` gives no item for the source | no card opens. The cards without a pin close |
| the item has just been moved, and is [not forgotten yet](frontend.md#items-just-moved-justmoved) | nothing |
| the card of the item is open | this card comes to the front. It does not take the focus |
| otherwise | the card opens. It replaces the last one without a pin |

- `drop` and `putDragged` name the item just moved with `justMoved` ([frontend.md, Items just moved](frontend.md#items-just-moved-justmoved)). `ItemMoveDialog` does it for "Move to…".
- Leaving the tile and its card closes the card after 0.5 second. A pinned card stays open. So does a card while the keyboard focus is on its tile or inside it ([frontend.md, Card that closes by itself](frontend.md#card-that-closes-by-itself-usecardautoclose)).
- The click still picks a layout tile, and does nothing special on a tile of the buffer or of the favourites.
- `startDrag` closes the card without a pin. This card does not come back after the drag. The pinned cards stay.

#### Place and size of a card

| Item hovered | Where the card opens |
|---|---|
| a tile of an owner | beside its grid or its doll |
| a tile of the buffer | beside this tile |
| a tile of the Favourites panel | above the panel (`.favourites-panel`), level with the left side of this tile |

- The width of a card is 300 px, or 268 px when the sub-tab is 1300 px wide or less.
- `.item-cards` has `z-index: 5`. So the cards are drawn above the frames of the windows.
- The cards never pass the top of the sub-tab, nor the bottom of the window.
- A card is never higher than the sub-tab: see [Card kept inside its page](frontend.md#card-kept-inside-its-page-in-view).

**The card of a favourite does not cover the panel**, unless the user moves it. So its tiles and the buttons of its strip can still be clicked. `MoveView` gives the panel in the field `above` of `useHoverCards`.

- The bottom of the card is 10 px above the panel. The box of the favourite lists is part of the card.
- The card stays inside the window on the left and on the right.
- When the card grows, it goes up.
- The card may be taller than the space above the panel. It then takes this whole space, and its blocks shrink and scroll. With very little space, its band loses the portrait and the lines: see [Short band](frontend.md#short-band-short).

**What opens a card can move.** `MoveView` then calls `follow` ([frontend.md, Several floating cards](frontend.md#several-floating-cards-usefloatingcards)). Each card stays beside its grid, its doll or its tile. It goes up when it would pass the bottom of the window. The card of a favourite stays above the panel.

| What moves it | How `MoveView` knows |
|---|---|
| the windows change their size | a `ResizeObserver` on `.transfer` |
| an item or a message enters or leaves the buffer | the number of entries and of notices of `moveBuffer` |
| a refused drop, a carry-limit warning or the help line comes or goes above the grids | the event `moved` of `OwnerPanel` |
| another tab of a shared stash opens | the event `moved` of `StashTabs`, relayed by `OwnerPanel` |

- A card that the user has moved keeps its place.
- The card of an item in a closed tab of the stash stays where it is. The card goes up only when the window becomes too low for it. Its tile is not visible, so `tilesOf` leaves it out. The card goes back beside the grid when the tab opens again.
- Scrolling a window does not move the cards.

#### Band of a card

The top band shows the same lines for every item:

| Hovered item | Owner and place shown |
|---|---|
| a tile of an owner panel | those of the item |
| an entry of the buffer | those that `bufferPlace` gives: [Place of a buffer entry](#place-of-a-buffer-entry-bufferplacets) |
| an entry of the favourites panel | those of its first copy |

The band holds the portrait of the owner (`OwnerPortrait`) on the left. On its right, in order:

1. the name of the item;
2. the owner, a link to its sheet (`OwnerLink`), with its class in parentheses for a character;
3. the place (`locationLabel`);
4. the inventory size of the item (`ItemSize`), when it has one;
5. a `FolderBadge` with the name of the folder, for an archived owner.

Its corner holds the fold button, the pin and the ✕ (`CardTools`). A folded card keeps the band without its portrait nor its lines (see [frontend.md, Folded card](frontend.md#folded-card)). So does a card with very little height ([Short band](frontend.md#short-band-short)). The band is the grip that moves the card (see [frontend.md, Floating card moved by its band](frontend.md#floating-card-moved-by-its-band-usedraggablecard)).

#### Mark of the item shown

The item of the front card has the gold mark wherever the sub-tab draws it. The mark goes away with the card. When another card is still open, the item of that card gets the mark. `useHoverCards` gives the API id of this item (`shownId`). `MoveView` passes it to the panels.

| Panel | What is marked |
|---|---|
| an owner | the tile `.sel` |
| the buffer | the entry `li.shown`, with `aria-current` |
| the favourites | the entry `li.shown`, with `aria-current`, when one of its copies is the item |

#### Item followed after a read

A card keeps its **source**: where its item was hovered.

| Source | How the item is found again |
|---|---|
| the side of an owner and its `ItemRecord` | `rereadItem`, among the items of this side |
| the reference of a buffer entry | among the entries of the buffer |
| the game identifier of a favourite | in every list of `favourites.ts`. The card shows its first copy |

1. `OwnerPanel` emits `items(list)` at the end of each read, hidden items included. The list is empty without an owner, or when the read fails.
2. `MoveView` watches these items, the buffer, the favourite lists and the lists of the owners. At each change, it calls `refresh`.
3. When the item of a card is found, the card shows it as it is now. The card stays at the same place.
4. When the item of a card is gone, the card closes. It does not come back if the item returns.

Each card has a number of its own. `MoveView` uses it as the key of the card, not the id of the item. A read can give the id of a closed card to another item.

#### Visit to another tab

`MoveView` stops drawing its cards while another tab or sub-tab is shown. Neither Escape nor a click closes them meanwhile. The count of a card left does not run either. The cards come back open, with their pins. The count then starts again.

## Carry-limit warnings

(item move; [`RG-DEP-02`](../functional/functional-specification.md#rg-dep-02); `CarryConflicts`, key `itemMove.carryConflict`)

`api.character` returns `inventoryCarryConflicts`, always present:

- it is an array of `CarryConflict { itemIds }`;
- one entry per game "carry1" group that the character's own inventory holds 2 or more times. `carry1` is a column of `uniqueitems.txt`. It defines a group of uniques, and an inventory holds one of them at most.

`CarryConflicts` (props `conflicts`, `items`) renders one `p.carry-conflict` per entry:

- "Inventory: the game allows only one of these, this character holds several: {names}." / "Inventaire : un seul de ce type est permis par le jeu, ce personnage en a plusieurs : {names}.";
- `names` holds the `item.name` of the listed items, found by `id` in the answer, joined by ", ". The names are in the item language, as in the lists;
- nothing when the array is empty.

Where it is shown:

| View | Place |
|---|---|
| `CharacterDetail` | right after the partial-read line |
| `OwnerPanel`, for a character | at the top of the body of its window, above the free room and the grids. Emptied with the grids when the owner changes |
| `OwnerPanel`, for a shared stash, no owner or a read failure | none |

It is text only: no outline of the tiles (style: [ui-design-character-sheet.md, Carry-limit warnings](ui-design-character-sheet.md#carry-limit-warnings)).

## Tooltips of the item move buttons

(rule in [ui-design.md, Rules](ui-design.md#rules))

Every button of `MoveSelectionBar`, `BufferPanel` and `ItemMoveDialog` has a `title`.

Keys:

| Key | Button | English | French |
|---|---|---|---|
| `pick.clearHint` | "Unselect all" | "Untick every selected item" | "Décoche tous les objets sélectionnés" |
| `pick.moveHint` | "Move to…" | "Choose where to move the selected items" | "Choisir où déplacer les objets sélectionnés" |
| `pick.moveToOwnerHint` | "Move to {owner}" | "Open “Move to…” on {owner}" | "Ouvrir « Déplacer vers… » sur {owner}" |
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
| ✕ of a refused drop | `toast.close` |
| tab of a shared stash (`StashTabs`) | its free cells, `mule.free`. For the overview, those of all the tabs. None until the stash is read |
| I / II of the weapon sets | `layout.weaponSet` |
| item tiles | the item name |

The button of a shared stash (`OwnerPicker`) has no `title`: its text is the name of the stash.

## Compact items and duplicated identifiers

(Backlog task TASK-49, [`RG-DEP-19`](../functional/functional-specification.md#rg-dep-19))

The fields are `ItemRecord.compact`, `ItemRecord.duplicateId` and `BufferedItem.duplicateId`. The item id stays an opaque string.

A compact item:

- has no buffer button (`BufferToggle`: `isPickable(item) && !item.compact`);
- keeps its pick checkbox;
- cannot be dropped on the buffer panel: no white outline, `dragover` not accepted, no server call;
- turns the footprint red on a grid or doll of another owner:
  - `itemDrag.item.stayIn` keeps the owner of a dragged compact item (`null` otherwise);
  - `outOfFile(owner)` compares it with the prop `owner` of `ItemGrid` and `EquipmentDoll`, given by `CharacterLayout` and `OwnerPanel`. An absent `owner` counts as another owner.

A duplicated identifier is shown by `DuplicateMark` (orange ⧉, key `badge.duplicateId`):

- after the name of a row (`ItemResultRow`, `SheetItems`);
- on the banner of a group of copies, when one copy has `duplicateId`;
- in the top left corner of layout tiles and of buffer tiles (`ItemTile` prop `duplicateId`);
- in the top left corner of the image of an entry of the Favourites sub-tab (`FavouriteEntries`). The entry shows it when it has several copies. It does not read `duplicateId`.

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
| `putInBuffer(item)` | adds one item. Returns the refusal (item named) or null. Never changes the selection |
| `takeOutOfBuffer` | removes an entry by its reference |
| `emptyBuffer` | empties the buffer |
| `closeNotice` | closes a message |
| `isBufferable(item)` | tells whether the buffer accepts the item. The item must pass `isPickable` and not be compact |
| `changeBuffer(item)` | adds the item, or removes it when it is in the buffer. It returns true when it added the item. It throws a refusal, and the message names the item |
| `toggleBuffer` | calls `changeBuffer` for a row. A toast shows an addition or a refusal |
| `bufferEntryOf` | the buffer entry of an item, if any |
| `followBuffer` | reads the buffer when a view opens, and counts the open views |

Every route answers the whole view, applied as received:

- the entries and the unverified references are replaced;
- the messages of removed and unverified references are **added** to those still open, without duplicates. The keys are `removed|<name>|<reason>` and `unverified|<reference>`;
- a closed message comes back if a later read gives it again;
- each message is closed by its ✕ "Close";
- messages keep their data, not their text, so they follow a change of language.

<a id="order-of-the-answers"></a>**Order of the answers.** A reading can still run when another reading or a change answers. `createAnswerOrder` of `answerOrder.ts` tells whether the answer of a reading is late:

| Answer | What happens |
|---|---|
| the answer of a change | it always shows, and every reading in progress becomes late |
| the answer of a reading, not late | it shows |
| the late answer or the late failure of a reading | it is dropped |

A late answer of the buffer still adds its messages of removed items, because the backend tells them only once.

### Buffer button (`BufferToggle`)

An icon-only button `.buffer-toggle`:

- class `small`, inbox pictogram `BUFFER_ICON`, class `on` when the item is in the buffer (colour `var(--buffer)`);
- its look, and why this icon-only button is framed, are in [ui-design.md, Rules](ui-design.md#rules);
- `aria-pressed`, `title` / `aria-label` `buffer.put` or `buffer.remove`, `@click.stop`.

It is rendered only for an item that the buffer accepts (`isBufferable`):

- after the item button of each row of the list of `SheetItems`. In the sheets, the `.row` itself carries the frame and background (`.row:has(> .item.sel)`). The list has a 12 px right padding;
- in the column of the buttons (`.row-buttons`) of each result or unfolded copy of the Items tab (`ItemResultRow`). When the item has no buffer button, the place of the button stays empty. A `div.result` holds the row and this column. This `div.result` carries:
  - the bottom rule;
  - a right padding of 10 px;
  - the background of hover, copy and selection (through `.result:has(> .row.sel)`), so the highlight covers the buttons;
- on each entry of the Favourites sub-tab found in the saves (`FavouriteEntries`), for its first copy;
- at the end of each row of the [Sort out sub-tab](#sort-out-sub-tab) (`SpareRow`), and of each spare copy of the overlay (`OverlaySpare`).

A click toggles (`toggleBuffer`). The optional prop `toggle(item)` replaces this function. The overlay gives this prop, because its page has no toast.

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
- Given a list of ids, it shows `×N`: the number of copies in the buffer. It shows nothing at 0. This is the case of the banner of a group of copies in the Items tab, which has no button.

The colour is the CSS variable `--buffer` (`#4fc3d9`, `style.css`).

### Reading the buffer

- `followBuffer()` is called by `CharacterDetail`, `StashDetail`, `ItemsView`, `BufferPanel`, `FavouritesView`, `SpareView` and `OverlayCardActions`. It reads the buffer when a view opens and counts the open views.
- The parts "Move buffer" and "Not as good or the same" of the overlay (`OverlayBuffer`, `OverlaySpare`) do not call it. They call `readBuffer` through `useOverlayList`.
- A single module-level `watch` of `store.revision` reads it again while at least one view is open.

### Place of a buffer entry (`bufferPlace.ts`)

The buffer gives only the id of the owner of an entry. `bufferPlace(entry, characters, stashes)` of `bufferPlace.ts` finds the rest. It returns an `ItemPlace`. An `ItemPlace` says where the item is, as a tile or a card shows it.

| Argument | What it is |
|---|---|
| `entry` | the `BufferedItem` |
| `characters` | the characters read by the page (`CharacterInfo[]`) |
| `stashes` | the shared stashes read by the page (`StashInfo[]`) |

`ItemPlace` is a type of the same module. It holds nine fields of an `ItemRecord`. So an `ItemRecord` is an `ItemPlace` too.

| Field of the result | Value for a buffer entry |
|---|---|
| `id` | `entry.itemId`: the item to open on the sheet of the owner |
| `ownerType` | `stash` when `entry.location` starts with `stash-`, `character` otherwise |
| `ownerId` | `entry.ownerId` |
| `ownerName` | the name of the character or of the shared stash with that id. The id itself until the owners are read |
| `ownerClass` | the `className` of the character. Null for a shared stash, and until the owners are read |
| `ownerClassId` | the `classId` of the character, for its portrait. Null in the same cases |
| `folder` | `entry.folder` |
| `archived` | the `archived` of the character. False for a shared stash, and until the owners are read |
| `locationLabel` | `entry.locationLabel` |

The values of `entry.location` tell the two stashes apart. A tab of a shared stash starts with `stash-`. The personal stash of a character is `stash`, without a dash.

| Caller | What it does with the result |
|---|---|
| `BufferPanel` | the owner line of a tile: `ownerLabel` of `ownerName`, `folder` and `archived` |
| `MoveView` | the `place` of the card of a hovered buffer entry. So its band shows the owner, the class, the place and the size, like the card of any other item |

### Buffer panel (`BufferPanel`)

In the Transfer tab, `BufferPanel` stands between the two owner panels. It is a window of the page (`section.buffer-panel.window`). It holds, in order:

1. the title "Buffer (N)" / "Tampon (N)" (`h2.window-title`);
2. the note `buffer.note`: the items stay in their save;
3. the read error and the refusal of the last action;
4. the body (`.window-body`): the messages of the references, then the entries. It is the only part that scrolls;
5. the invitation to drop an item (`p.drop-hint`, `buffer.empty`), always in view, right under the entries;
6. "Empty the buffer", when there is something to empty.

The entries are **tiles**:

- `ul.entries` is the grid `.tile-grid`. A tile is never wider than the window. In the width of the buffer, there is one tile per row;
- each tile is draggable;
- `BufferedItem.item` is the item described like `ItemRecord.item`.

A tile holds:

1. the reduced image (`ItemTypeIcon :item`, as in the item lists);
2. the name of the described item (`item.name`, in today's item language), in its quality colour (`qualityClass`);
3. the owner (`.owner`) and, below it, the place (`.place`, `locationLabel`), on two lines. The owner comes from `bufferPlace` (see [Place of a buffer entry](#place-of-a-buffer-entry-bufferplacets)). The owner line shows the `ownerId` while the owners are not read;
4. its ✕ (`ghost`).

The image and three lines are the component `ItemTile`, shared with the item tiles of "Move to…" and of `FavouritesPanel`:

| Prop | What it is |
|---|---|
| `item` | a `DescribedItem` or a `FavouriteItem`; its icon goes through the same `ItemTypeIcon` `item` prop |
| `owner` | the owner line |
| `place` | the place line |
| `duplicateId` (optional) | shows the `DuplicateMark` |
| `times` (optional) | the ×N after the name |

- The global `.tile-grid` of `style.css` gives the grid and the frame of the tiles. `textures.css` gives their stone. The sizes of the grid are `--tile-width`, `--tile-height` and `--tile-gap`, on `:root` (TASK-26). The tiles of "Move to…" share the frame and the stone through the class `.item-frame`.
- The rule `#app :is(.tile-grid, .item-frame, .favourites-view .entries, .spare-view .entry) .type-icon` of `style.css` gives the image an area of 40 × 56 px, without the frame nor the background of `ItemTypeIcon`. Its `height` is `!important`. So it wins over the height that `ItemTypeIcon` writes on a tall item. The image therefore stays inside its tile.
- The drag and the ✕ stay in `BufferPanel`.
- [`GrowingRows`](#rows-drawn-little-by-little-growingrows) draws the tiles little by little. The title counts the whole buffer.
- The panel has no card of its own. Hovering a tile emits `hover(entry)`. `MoveView` then opens its card.
- A click on a tile chooses nothing.
- An empty buffer keeps its title, its note and its invitation.

Other content:

- an unverified reference has its message and a framed "Remove from the buffer" button, with the icon `remove`;
- "Empty the buffer" asks a confirmation (`confirmDialog`). It is not `danger`, since the items stay in their saves. It is hidden when there is nothing to empty. It closes the messages of the unverified references only;
- the panel reads the buffer at opening and when `store.revision` changes (`followBuffer`);
- a read failure is a lasting `.load-error.error-text`;
- a failed removal or emptying is a `.refused.error-text`.

### Drops on the buffer panel

- An item dropped on the panel is put in the buffer. A refusal shows above the windows (see [What a drop does](#what-a-drop-does)).
- An entry dropped back on it stays in the buffer. This drop only clears the message of the previous one.

Outline while an item of a layout is dragged over the panel:

- the panel is a drop zone of `itemDrag.ts`, with its own `Symbol`: `enterDropZone` on `dragenter`, `leaveDropZone` on `dragleave`. The enter / leave counter keeps the outline while the pointer crosses the tiles;
- it carries the class `.drop-target`: a white frame (`var(--footprint)`). This frame replaces the gold frame of the window, hidden meanwhile. The white frame is the border colour plus a 1 px inset `box-shadow`. So it is 2 px wide without changing the size of the panel;
- the outline goes away when the item leaves the panel, at the drop (`endItemDrag`) and at `dragend`;
- an entry dragged from the buffer itself does not outline it. A flag is set at its `dragstart` and cleared at its `dragend`.

An entry dropped on a cell or slot:

1. goes through the preview and the move like a dragged item;
2. then its reference is removed (`takeOutOfBuffer`), before `changed()` and the toast;
3. if that removal fails after a successful move, the move is still refreshed and confirmed. The failure is shown too.

## Favourite lists

(Backlog task TASK-26, [`EF-FAV-01`](../functional/functional-specification.md#ef-fav-01) to [`EF-FAV-09`](../functional/functional-specification.md#ef-fav-09), [`RG-FAV-01`](../functional/functional-specification.md#rg-fav-01) to [`RG-FAV-07`](../functional/functional-specification.md#rg-fav-07))

| File or component | What it does |
|---|---|
| `favourites.ts` | shared module: the lists, their reading and their actions |
| `favouriteTicks.ts` | the ticks of a favourite list, for the open list and for the panel |
| `FavouriteTick` | the button that ticks an item of a list |
| `TransferView` | the Transfer tab, with its Move, Favourites and Sort out sub-tabs |
| `FavouritesView` | the Favourites sub-tab: its three windows, the chosen list, the filter on an item, the floating cards |
| `FavouriteLists` | the window of the lists |
| `ListRename` | the renaming of a list, in its row |
| `FavouriteEntries` | the window of the open list |
| `FavouriteAddItems` | the window "Add items" |
| `FavouritesPanel` | the favourites panel of Transfer › Move |
| `ItemFavourites` | the star of an item row, wired to the module |
| `FavouriteButtons` | the star and the opening of its menu, pure |
| `FavouriteListMenu` | the menu of the lists, pure |
| `ItemSearchPicker` | the search of items to add to a list |
| `refusal.ts` | `keepRefusal`: runs an action whose refusal shows in its window |
| `ItemFavouriteLists` | the block of the lists in a card |

| Key prefix | Texts |
|---|---|
| `transfer.*` | the three sub-tabs |
| `favourites.*` | the sub-tab, the panel, and the outcome of "Put in the buffer" |
| `favourite.*` | the star of a row, the menu of the lists, "Add to a list…" and its summary, the title of the lists block in a card |

### Shared module

(`favourites.ts`, built like `moveBuffer.ts`)

#### State and reading

- The reactive `favourites` holds `lists`: the `FavouriteList[]` of the API.
- Every route of the favourites answers the whole `FavouritesView` (the view of the API), which replaces the lists.
- A late answer of a reading is dropped, as for the buffer ([Order of the answers](#order-of-the-answers)).

Each view that shows the lists calls `followFavourites()` in its `setup`:

- `CharacterDetail`, outside the backup mode;
- `StashDetail`;
- `ItemsView`;
- `MoveSelectionBar`;
- `FavouritesView`;
- `FavouritesPanel`;
- `OverlayCardActions`, on the [card of the overlay](frontend.md#buttons-of-the-card).

`followFavourites()` counts the open views:

- the first one mounted reads the lists (`api.favourites()`);
- a view opened next to another reads nothing;
- a single module-level `watch` of `store.revision` reads them again once per change of the saves, while at least one view is open. The copies of the items may have changed;
- a failed read is an error toast, with no line in the views of the application. The lists stay as they were. `favourites.loadError` keeps the message until a read succeeds. The card of the overlay shows it, because its page has no toast.

| Read function | What it returns |
|---|---|
| `listNames()` | the names, in the order of the backend: by name regardless of case |
| `listsOf(itemId)` | the lists that hold an entry with a copy of that `ItemRecord.id` |
| `itemCount(list)` | the text of the number of items of a list (`count.items`): "6 items". Every view that shows this number uses it |

#### Actions

There are two families of actions, by where the refusal shows.

For the item rows and the pick bar, each refusal is an error toast (`toastError`, the message of the backend):

| Action | What it does |
|---|---|
| `toggleFavourite(list, record, on)` | adds the item by its `id`, or removes the entry that holds that copy, by its game identifier `FavouriteItem.id` |
| `createFavouriteList(name, record?)` | creates the list, then adds the item. A refused list receives nothing |
| `addToFavouriteList(list, records, create?)` | adds several items, see below |

For the favourites views and the card of the overlay, each refusal is thrown, and the view shows it in place:

| Action | What it does |
|---|---|
| `changeFavourite(list, record, on)` | adds the item to the list, or removes it. `toggleFavourite` calls it |
| `createList`, `renameList`, `deleteList` | change the lists |
| `addToList(list, itemId)` | adds an item at the end |
| `putBackInList(list, itemId, position)` | adds an item at an index of the entries, for "Undo" |
| `removeFromList(list, id)` | removes an entry by its game identifier |
| `favouritesToBuffer(list, ids)` | puts the chosen items in the buffer, see below |

`keepRefusal(refusal, action)` of `refusal.ts` runs such an action for a window. `FavouriteLists`, `FavouriteEntries` and `OverlayCardActions` use it.

1. It clears the last refusal.
2. It runs the action.
3. When the action is refused, it keeps the message in `refusal`.
4. It returns `true` when the action succeeded, `false` otherwise.

`addToFavouriteList`:

1. creates the list first, when `create`;
2. then adds the items one by one, skipping a compact item and an item already in the list. An item added earlier in the same series is skipped too (two copies of an item);
3. then one toast sums up. Each part shows only when it names items:
   - `favourite.addedTo` ("Added to {list}: {names}.");
   - `favourite.alreadyInNames`;
   - `favourite.cannotNames`;
4. the toast is a success (`ok`) when at least one item was added, an information otherwise.

A refusal of the backend is an error toast and stops the series (no summary). The lists keep what was already added.

`favouritesToBuffer(list, ids)` (`api.favouritesToBuffer`) sends the game identifiers (`FavouriteItem.id`) of the chosen items. Then it:

1. applies the lists received;
2. shows the new buffer with `showBuffer` of `moveBuffer.ts`. `showBuffer` applies a `BufferView`, like the routes of the buffer;
3. returns the `BufferOutcome`: the names of the items `added`, `alreadyInBuffer`, `notFound` and `firstCopyOnly`. It shows no message.

`outcomeParts(outcome)` gives the parts to write, in this order. A part without a name is left out:

| `kind` | `key` |
|---|---|
| `added` | `favourites.added` |
| `alreadyInBuffer` | `favourites.alreadyInBuffer` |
| `notFound` | `favourites.notFoundNames` |
| `firstCopyOnly` | `favourites.firstCopyOnly` |

Each view joins the names by ", ". Then it writes the parts its own way:

- `FavouriteEntries` writes one line per part, in its window. It reads `favourites.notFoundNames` with `tCount`, by the number of names;
- `FavouritesPanel` joins the parts by a space in a toast. The toast is a success when `added` is not empty, an information otherwise.

#### Ticks

(`favouriteTicks.ts`, [`EF-FAV-09`](../functional/functional-specification.md#ef-fav-09))

`useFavouriteTicks(list)` holds the ticks of the list that a place shows. `list` is a function that gives this list. `FavouriteEntries` and `FavouritesPanel` each call it. So each one has its own ticks. The ticks are apart from `selection.ts`. So `MoveSelectionBar` does not see them.

| What it returns | What it is |
|---|---|
| `isTicked(entry)`, `toggle(entry)` | the tick of an item, and its change |
| `count` | the number of ticked items |
| `allTicked` | every item found is ticked. It is also true when none is found |
| `tickAll()`, `untickAll()` | tick every item found, untick everything |
| `toBuffer()` | sends the ticked items with `favouritesToBuffer`, in the order of the list. It returns the `BufferOutcome`. A refusal is thrown |
| `label` | the text of the button: `favourites.toBufferCount` ("Put in the buffer (2)"), or `buffer.put` without a tick |
| `help` | what the button does, or why it is disabled |

| Case | `help` |
|---|---|
| no item is found | `favourites.noneFound` |
| nothing is ticked | `favourites.toBufferNone` |
| otherwise | `favourites.toBufferHelp`, read with `tCount` |

What takes the ticks away:

```mermaid
flowchart TD
  read["the list shown changes"] --> same{"same name?"}
  same -- no --> clear[everything is unticked]
  same -- yes --> prune["the ticks of the items gone or without a copy are deleted"]
  send["toBuffer()"] --> answer{accepted?}
  answer -- no --> keep["the ticks stay, the refusal is thrown"]
  answer -- yes --> open{"this list still shown?"}
  open -- yes --> clear
  open -- no --> other["the ticks of the other list stay"]
```

- The name tells whether the list is the same, since each reading replaces the objects of the lists.
- `FavouritesPanel` keeps its ticks while it is collapsed. It still follows the list then. So an item gone or without a copy loses its tick.
- The sub-tabs stay alive in the `KeepAlive` of `TransferView`. So the ticks are still there when their sub-tab is shown again. The ticked characters of `CharactersView` stay in the same way with their tab.

`FavouriteTick` is the button that ticks an item. An entry without a copy does not have it.

- Its props are `name` and `ticked`. `name` is its `aria-label`. `ticked` is its `aria-pressed`. The parent handles its click.
- It is transparent, and stretched over the whole `li.entry`. A button cannot hold another one. So the links and the buttons of the row are outside it. They are drawn above it (`z-index`).
- It holds the [`PickMark`](frontend.md#pick-mark-pickmark) of a ticked item, in the bottom left corner.
- It has the class `pick`. `textures.css` leaves this class without a stone plate.
- The entry of a ticked item has the class `picked`. See [Marks of the item shown and of the picked items](frontend.md#marks-of-the-item-shown-and-of-the-picked-items).

#### Lists box under a card

`ItemFavouriteLists` (TASK-26) has two props: `itemId` (`ItemRecord.id`) and `item`, the described item (`DescribedItem`). `ItemCardColumn` gives both.

It is the second block of the item card. `ItemCardColumn` mounts it right after the description, in every view that shows a card of a read item (see [frontend.md, Item card](frontend.md#item-card-itemcardcolumn)):

| View | Item |
|---|---|
| `CharacterDetail` (not in the backup mode) | the item of each open card on the Overview, Character and Mercenary tabs |
| `StashDetail` | the item of each open card on the Overview |
| `SheetItems` (not in the backup mode) | the selected item |
| `ItemsView` | the selected item |
| Transfer › Move | the item of each open card: a hovered item, a buffer entry (`BufferedItem.itemId`) or the first copy of a favourite |
| Transfer › Favourites | the item of each open card: the first copy of a hovered entry, or a hovered search result |

The [tabs of the item card](frontend.md#tabs-of-the-item-card) come after it. In the floating cards of the Transfer tab, only the rolls come after it.

Its content:

- a `section.card-block.item-favourite-lists` (look: [ui-design.md, `ItemFavouriteLists`](ui-design.md#itemfavouritelists));
- a header (`.card-band`), which holds two elements:
  - a `h4.title`: `t('favourite.listsTitle')`. The title is in the interface language, since the block is not part of the description;
  - the number of lists (`BandCount`): the number alone. A screen reader reads `favourite.listCount` ("3 lists") or `favourite.listCountOne` ("1 list");
- under the header, a `ul.lists`:
  - one `li` per list of `listsOf(itemId)`, in the order of the lists;
  - each `li` holds a `span.star` ★ (`aria-hidden`), a `button.link` with the name of the list, then a `span.size` with its number of items (`itemCount`);
  - a click on the name calls `openFavourites({ id: itemId, item }, list)`;
  - a long name is cut with "…". The `title` of its line gives the whole name;
  - the block shows four lines at most. Beyond four, the lines scroll.

The block changes no list. It shows nothing when the item is in no list. It appears when the item enters its first list, and disappears when the item leaves its last one.

It does not read the lists itself: the view around it calls `followFavourites()`.

### Star of an item row

([`EF-FAV-03`](../functional/functional-specification.md#ef-fav-03))

#### `ItemFavourites`

Prop `item: ItemRecord`. It stands right after `BufferToggle` on each row of:

- `SheetItems`. In the backup mode, neither of the two is rendered;
- `ItemResultRow`: each result and each unfolded copy of the Items tab.

It gives `FavouriteButtons`:

- `in-lists` = `listsOf(item.id)`;
- `lists` = `favourites.lists`;
- `disabled` = `item.compact`.

It answers the events of `FavouriteButtons`:

| Event | Answer |
|---|---|
| `toggle` | `toggleFavourite` |
| `create` | `createFavouriteList(name, item)` |
| `manage` | `openFavourites({ id, item })`, with the id and the description of the item (`DescribedItem`) |

The view calls `followFavourites()` once for all its rows.

#### `FavouriteButtons`

Pure component:

| Prop or event | Type | What it is |
|---|---|---|
| `inLists` | `string[]` | the names of the lists that hold the item |
| `lists` | `FavouriteList[]` | every list |
| `disabled` | `boolean`, optional | the item cannot be a favourite |
| event `toggle` | `(list, on)` | the item enters or leaves a list |
| event `create` | `(name)` | the user asks for a new list |
| event `manage` | none | the user asks for the Favourites sub-tab |

It is a `span.favourite-buttons`. Its clicks stop there (`@click.stop`), so they never select nor pick a row.

It holds one button, `button.small.star` (`aria-haspopup="menu"`, `aria-expanded`). This button opens or closes `FavouriteListMenu`, with `checked` = `inLists`.

| Item | Star | `title` and `aria-label` |
|---|---|---|
| in no list | `☆` | `favourite.add` |
| in a list | `★`, class `on` | `favourite.in`, with the lists joined by ", " |
| `disabled` | the star stays visible, disabled | `favourite.cannot` |

- The menu uses `useDropdown` of `dropdown.ts`: a click outside closes it.
- Escape closes it and gives the focus back to the star. When the menu does not have the focus, `useDropdown` closes it on Escape.
- Each `toggle`, `create` or `manage` closes it.

#### `FavouriteListMenu`

Pure: props `lists`, `checked?`, `unmanaged?`; events `toggle`, `add`, `create`, `manage`, `escape`.

`lists` is a `FavouriteList[]`. `checked` holds the names of the lists that hold the item.

`unmanaged` is for the card of the overlay. The menu then has no field to create a list and no link "Manage the lists".

It is a `div.menu.floats` (`role="menu"`). `favourite.listsTitle` is its `aria-label`. The menu floats under its button, aligned on the right edge of the button. In the card of the overlay, it is in the flow of the card, on its full width ([frontend.md](frontend.md#buttons-of-the-card)). It holds, in order:

1. a title band (`.card-band`): a gold ★, then `favourite.listsTitle`;
2. one line per list (`.lines`): the name of the list and its number of items (`itemCount`). The lines scroll when there are many;
3. without `unmanaged`, the form `.create-form`, which never scrolls away:
   - a field (`favourites.newPlaceholder`);
   - a `small` button "Create" (`favourite.create`) with the icon `add`, disabled while the field is blank. It emits `create` with the trimmed name;
4. with `checked` and without `unmanaged`, `.foot`, with `button.link.manage` "Manage the lists" (`favourite.manage`). It emits `manage`.

| Mode | One line per list | Emits |
|---|---|---|
| with `checked` | a `label.line` (`role="menuitemcheckbox"`, `aria-checked`) that holds a checkbox. The line has the class `on` when the checkbox is ticked | `toggle(list, checked)` |
| without it (several items, the pick bar) | a `button.ghost.line` (`role="menuitem"`) | `add(list)` |

The keyboard:

- When the menu opens, it scrolls into view as a whole. Its first field or button takes the focus.
- `trapFocus` of `focusTrap.ts` keeps the focus inside the menu. It gives the focus back to the button when the menu closes.
- Escape emits `escape`.
- The keys typed in the menu do not reach the list behind it. Tab is the exception, since `trapFocus` listens to it on the page.
- ↑ / ↓ do nothing.

### Navigation to the favourites

`openFavourites(item?, list?)` (`store.ts`) sets `store.openFavourites` to a new object `{ item, list }` on each request. `item` is an `AskedItem`: `{ id, item }`, the id of the item and its description (`DescribedItem`).

| Caller | Request |
|---|---|
| "Manage the lists" of the menu of the star (`ItemFavourites`) | the item |
| a name in the lists box of a card (`ItemFavouriteLists`) | the item and the list |

Then:

1. `App` opens the Transfer tab;
2. `TransferView` opens its Favourites sub-tab;
3. `FavouritesView` filters its lists on the item, and chooses the list asked.

`TransferView` and `FavouritesView` watch the request with `immediate`. So a request made before they were mounted still applies. `App` watches it without `immediate`.

The request is also the filter. It stays until it is set back to `null`. This happens in two cases:

- a click on "Show every list" (`favourites.itemFilterClear`);
- the creation of a list, since a new list does not hold the item.

The button "Show every list" is at the top of the [window of the lists](#window-of-the-lists).

### Favourites sub-tab

(`FavouritesView`, [`EF-FAV-02`](../functional/functional-specification.md#ef-fav-02), [`EF-FAV-07`](../functional/functional-specification.md#ef-fav-07), [`EF-FAV-08`](../functional/functional-specification.md#ef-fav-08))

The sub-tab is a CSS grid of three windows (`.layout`). It fills the height left under the strip. Each window scrolls its own content. The sub-tab never scrolls as a whole. A tall card scrolls inside itself, as in Move. Its sizes are in [ui-design.md, Favourites sub-tab](ui-design.md#favourites-sub-tab).

`FavouritesView` keeps what the windows share:

| State | What it is |
|---|---|
| `askedId` | the id of the item asked, or `undefined` without a filter |
| `shownLists` | every list, or only the lists that hold the item asked |
| `chosenName` | the name of the chosen list. It lasts while the sub-tab stays mounted. It is not in `localStorage` |
| `current` | the open list: the chosen one, or the first one shown |
| `entryRefusal` | the refusal of the last action on the items. The choice of a list clears it. A `watch` on the name of `current` also clears it: another list opens, or the open list is renamed. A new reading of the lists keeps it |

It calls `followFavourites()` and `followBuffer()`, because the rows need the lists and the buffer.

`FavouriteEntries` emits `openMove`. `FavouritesView` emits it again. `TransferView` then shows Move.

#### Window of the lists

(`FavouriteLists`, an `aside.lists-column.window.side`)

| Prop or event | What it is |
|---|---|
| `lists` | the lists shown |
| `current` | the open list |
| `filter?` | `{ item, total }`, when the lists are filtered on an item: the described item, and the number of all the lists |
| event `choose(name)` | a list was clicked |
| event `follow(name)` | the list was created, or the open list was renamed: it must be the open one. The rename of another list emits nothing |
| event `showAll` | "Show every list" was clicked. `FavouritesView` sets `store.openFavourites` back to `null` |

From top to bottom:

1. the title `favourites.title`;
2. with a `filter`, `.item-filter`, out of the part that scrolls:
   - the `BackButton` "Show every list" (`favourites.itemFilterClear`);
   - the box `.asked-item`, which holds two elements:
     - the picture of the item, an `ItemTypeIcon` with the class `picture`. It is `aria-hidden`: the name is beside it. It comes from the request and not from the lists. So it stays when the item leaves its last list;
     - `.asked-text`, two lines. The first one is `favourites.itemFilter`, written by a `SlottedText`. The name of the item is in a `<b>`. The second one, `.holding`, tells how many lists hold the item (`favourites.holding`). When no list holds it, this line is `favourites.itemInNoList`;
3. `ul.lists`, one `li` per list. The open one has the class `on`, which gives it the gold bar (`--selection-bar`). Each `li` holds:
   - its name;
   - its number of items (`itemCount`), then `favourites.notFoundCount` when an item is not found;
   - ✎ (`ghost small rename`), which mounts `ListRename` in the row;
   - the bin (`ghost small delete`, `BinIcon`). It asks a `confirmDialog` (`favourites.deleteTitle`, `favourites.deleteText`, `danger`);
4. `favourites.empty` when no list exists, even with a filter;
5. the refusal of the last action (`.refused.error-text`), out of the part that scrolls;
6. the foot (`.window-foot`), with the form `.new-list`:
   - the field `favourites.newList`;
   - the button `favourites.create` with the icon `add`, disabled while the field is blank.

"Show every list" goes away with the filter. Before that, it gives its focus to the `.window-body` of the lists (`tabindex="-1"`). So the next Tab reaches the first button of the first list. With the keyboard, this part then has a gold outline on its inside.

`ListRename` has the prop `name`. It holds, in order:

1. a field with the name selected;
2. the help `favourites.renameKeys`;
3. the button "Rename";
4. ✕.

| Action | Event |
|---|---|
| Enter, or "Rename" | `rename(text)` |
| Escape, ✕, or a `mousedown` elsewhere in the page | `cancel` |

`FavouriteLists` answers these events:

| Case | What happens |
|---|---|
| `rename` with a new name | the list is renamed and the field closes |
| `rename` with an empty or unchanged name | same as `cancel`. The list keeps its name |
| `rename` refused | the refusal shows and the field stays open |
| `cancel` | the field closes and the refusal is cleared |

#### Window of the open list

(`FavouriteEntries`, a `section.entries-column.window`)

| Prop or event | What it is |
|---|---|
| `list?` | the open list. Without it, the window shows `favourites.noneOpen` |
| `askedId?` | the item of the filter: its row has the class `target` |
| `shownId?` | the item of the front card. None without an open card. Its row has the class `shown` and `aria-current` |
| model `refusal` | the refusal of the last action on the items, kept by `FavouritesView` |
| event `hover(entry)` | a row is hovered, found or not |
| event `openMove` | the Move sub-tab is asked |

From top to bottom:

1. the title: the name of the list, or `favourites.panelList` without a list;
2. the refusal (`.refused.error-text`);
3. `.head`: `.summary`, then "Select all" and "Unselect all" ([`SelectAllButton`](frontend.md#selectallbutton)). In a narrow window, these two buttons wrap under `.summary`. `.summary` gives the numbers of items and of items found, then `favourites.order`. The number of items not found stands before `favourites.order` when it is above 0. An empty list shows `favourites.listEmpty` instead;
4. `ul.entries`, one `li.entry` per entry, in the order of the API. [`GrowingRows`](#rows-drawn-little-by-little-growingrows) draws them little by little;
5. `.outcome` (`role="status"`), the outcome of "Put in the buffer": the lines of `outcomeParts`, then "Open Move" (`favourites.openMove`) and ✕;
6. the foot: the help `.to-buffer-help`, then `button.primary.to-buffer`. Their texts are `help` and `label` of [Ticks](#ticks). When the sub-tab is 1050 px wide or less, the help is above the button.

The outcome disappears in four cases:

- a click on ✕;
- the next "Put in the buffer";
- the opening of another list;
- the rename of the open list, since the component watches the name of the list.

The button is disabled while nothing is ticked.

An entry holds:

- with a copy, the button `FavouriteTick` (see [Ticks](#ticks)). With several copies, its `title` is `favourites.firstCopyGoes`;
- `ItemTypeIcon`, with the snapshot of the entry as `item`, as in `ItemTile`. The rule `#app :is(.tile-grid, .item-frame, .favourites-view .entries, .spare-view .entry) .type-icon` of `style.css` gives the image the same area as in a tile;
- its name, with the global class `.item-name`;
- with several copies:
  - `DuplicateMark` on its image;
  - `×N` (`.times`);
  - `.first-copy`, which writes `favourites.firstCopyGoes` in full;
- one line per copy (`.copy`):
  - an `OwnerLink` with the place as `detail`;
  - then `.in-buffer` (`buffer.in`), when `bufferEntryOf` finds this copy in the buffer;
- with a copy: `BufferToggle` for the first one, then a `ghost` ✕ (`favourites.remove`);
- without a copy:
  - the class `missing`;
  - `notFoundText(entry)`;
  - `.why` (`favourites.notFoundWhy`);
  - the text button `favourites.remove`.

The removal of an entry (`removeEntry`):

```mermaid
flowchart TD
  press["✕, or the button of an item not found"] --> read[index of the entry read]
  read --> copy{a copy in the saves?}
  copy -- no --> ask{confirmDialog accepted?}
  ask -- no --> keep[nothing changes]
  ask -- yes --> removeLost[removeFromList]
  removeLost -- refused --> refusal[refusal above the items]
  removeLost -- done --> gone["no toast, no Undo"]
  copy -- yes --> remove[removeFromList]
  remove -- refused --> refusal
  remove -- done --> toast["toast favourites.removed, with Undo for 4.5 s"]
  toast -- Undo --> back["putBackInList: same list, id of the first copy, index read"]
  back -- done --> restored[the item is at its place again]
  back -- refused --> shown{"sub-tab shown, on this list?"}
  shown -- yes --> refusal
  shown -- no --> error[error toast]
```

- "Undo" sends the id of the first copy, since the API adds an item of the last scan. It does not send the game identifier of the entry.
- "Undo" names its list. So it also works while another list is open. The open list stays open.

#### Window "Add items"

(`FavouriteAddItems`, an `aside.add-items.window.side`)

- Its title is `favourites.addItems`, then `favourites.addItemsTo` with the name of the list.
- It holds an `ItemSearchPicker`. Without a list, the picker is `disabled`, and `favourites.addNeedsList` stands under it.
- `marked` gives `favourites.alreadyInList` when an entry of the open list has this copy (`ItemRecord.id`) among its copies.
- `pick` adds the result to the open list with `toggleFavourite(list, record, true)`. Its refusal is the error toast of the module.

#### Floating cards of the sub-tab

`FavouritesView` opens its cards with [`useHoverCards`](frontend.md#cards-of-the-hovered-items-usehovercards) of `hoverCards.ts`, like `MoveView` (see [Floating cards of the Move sub-tab](#floating-cards-of-the-move-sub-tab)). Each card is an `ItemCardColumn` with `floating` and `copies` false.

| Hovered row | Card |
|---|---|
| an entry with a copy | its first copy |
| an entry without a copy | none. The card without a pin closes |
| a search result, hovered or focused | the result |

The other cases of a hover are those of [Hover of an item](#hover-of-an-item). For example, the card already open of an item comes to the front.

What `FavouritesView` adds:

- The card opens beside its row. `rowsOf` gives the rows of the window. `useHoverCards` finds the row by its `data-item-id`:

  | Row of | Its `data-item-id` |
  |---|---|
  | a result | the id of the result |
  | an entry with a copy | the id of its first copy |
  | an entry without a copy | none |

- A scroll in a window closes the card without a pin. The listener is on `.layout`, in the capture phase, since a scroll does not bubble.
- A press on a row closes no card: `keep` is `.entry, .result`.
- A new read of the lists refreshes the cards (`describe`):

  | Card of | After the read |
  |---|---|
  | an entry that still has a copy | it shows its first copy as it is now |
  | an entry without a copy, or in no list any more | it closes |
  | a search result | it keeps the same record |

- The cards follow their rows (`followRows`) when `.layout` changes its size, when the open list changes, and when the refusal above the items shows or goes. A `ResizeObserver` watches `.layout` only, not each window.
- A card closes by itself 0.5 second after its row and the card are left ([frontend.md, Card that closes by itself](frontend.md#card-that-closes-by-itself-usecardautoclose)). Its row loses the class `shown` at the same time.
- The cards go when another sub-tab is shown, and come back with this one.

### Search of items to add

(`ItemSearchPicker`)

| Prop or event | What it is | Default |
|---|---|---|
| `marked?` | the reason to mark an item | none |
| `disabled?` | the field takes nothing | false |
| `shownId?` | the id of the item of the front card. None without an open card. Its row has the class `shown` and `aria-current` | none |
| event `pick(record)` | a result was chosen | |
| event `hover(record)` | a result is hovered or focused | |

#### Searching

- A `type="search"` field, under its label `items.searchLabel`. Its placeholder is `items.search`.
- The search runs 220 ms after the last keystroke, with `api.items({ q, page: 0, size: 20 })`.
- Only the last request counts.
- A blank field searches nothing. `favourites.searchHelp` stands under it, unless the field is disabled.
- `.result-count` gives the number of items found on every page (`favourites.resultCount`).
- The items of every group of the page are flattened: one copy per row `li.result`.
- `items.none` after a search without result. In a mode shown without any save, `noSaveInMode` of `gameMode.ts` shows instead.
- The error of the search shows in `.error-text`.
- The picker writes nothing to `localStorage`.
- It keeps no list of the picked items: a pick only emits `pick`.

#### A result row

The row is an `li.result`. It holds two buttons side by side, since a button cannot hold another one:

1. `button.pick`;
2. `button.add` "Add" (`favourites.addItem`), with the icon `add` of [`ButtonIcon`](frontend.md#icon-of-a-text-button-buttonicon). A marked row does not have it.

`button.pick` holds:

1. `ItemTypeIcon` `small`;
2. the name in its quality colour (`.item-name`);
3. `recordPlace(record)` in `.place`;
4. for a marked row, `span.mark`: an `aria-hidden` ✓, a space, the reason.

| Row | `title` | Click |
|---|---|---|
| compact item | `favourite.cannot` | both buttons are disabled |
| marked | the reason of `marked` | not disabled, so it keeps its look, its focus and its card. It has `aria-disabled="true"`, and its click emits nothing |
| other | `favourite.add` | either button emits `pick(record)` |

`hover` emits the record on `mouseenter` / `focusin` of its row. It emits nothing when the row is left.

### Favourites panel

(`FavouritesPanel`, [`EF-FAV-04`](../functional/functional-specification.md#ef-fav-04))

#### Head and state

- The panel is a `section.favourites-panel.window`, a window of the page. It stands at the bottom of `MoveView`, over the whole width.
- Its head is a title strip (`.head.title-strip`) with a `ghost` ▸ / ▾ button, then the `panel-title` `favourites.panelTitle`. The button is not `small`. It uses `favourites.panelShow` / `favourites.panelHide` and has `aria-expanded`.
- Its state is in `localStorage`, key `favouritesPanel`. The value `open` opens it. Any other value collapses it, so it is collapsed by default.
- When the panel is open and a list exists, the strip also holds the list selector, "Select all", "Unselect all" and "Put in the buffer". When the panel is collapsed, only the strip is left.

#### Open panel

| Case | Content |
|---|---|
| no list at all | `favourites.empty` |
| a list without entries | `favourites.listEmpty` |
| otherwise | the entries as tiles |

- The list selector is a `select` of the lists (`title` `favourites.panelList`). The choice is kept in `localStorage`, key `favouritesPanelList`. When the kept list no longer exists, the panel takes the first list.
- "Select all" and "Unselect all" are [`SelectAllButton`](frontend.md#selectallbutton).
- The `small` "Put in the buffer" sends the ticked items. Its text and its `title` are `label` and `help` of [Ticks](#ticks). It is disabled while nothing is ticked. Its refusal (`.refused.error-text`) stays until another list is chosen or the next put. Its outcome is a toast (see [Actions](#actions)).

The entries are tiles laid out like those of the buffer (TASK-26):

- `ul.entries.tile-grid`, on one row. A long list scrolls sideways. [`GrowingRows`](#rows-drawn-little-by-little-growingrows) draws its tiles little by little. Another list starts from its beginning. Each `li.entry` holds an `ItemTile`, with the favourite snapshot as `item` and no ✕. With a copy, it also holds a `FavouriteTick`;
- the name in its quality colour (UI font, no `.item-name`), followed by `×N` (`times`, from two copies on);
- then `.owner` (`recordOwner` of the first copy) and `.place` (`locationLabel` of its location), on their own lines.

Without a copy:

- the tile is `missing`;
- `.owner` is `favourites.notFound`, or `favourites.notFoundLastSeen` with the owner of `lastSeen`;
- the place of `lastSeen` is on the `.place` line, empty without `lastSeen`.

Hovering a found entry emits `hover(entry)`. `MoveView` then opens the card of its first copy.

#### Favourite mark (`FavouriteMark`)

(TASK-26)

Prop `itemId: string | string[]`. Built like `BufferMark`:

- a gold `span.favourite-mark` (`role="img"`, `title` / `aria-label` `favourite.in` with the lists joined by ", ");
- the ★ in `span.glyph`, 13 px;
- nothing when the item is in no list (`listsOf(id)`);
- given a list of ids (banner of a group of copies in the Items tab), it shows `×N`, the number of copies in a list, and names each list once.

It is shown wherever `BufferMark` is, right after it:

- the tiles of `ItemGrid` and `EquipmentDoll`, in the bottom right corner (classes `corner corner-bottom`). The buffer mark is in the top right corner, and `DuplicateMark` in the top left one;
- the rows of `SheetItems` (not in the backup mode);
- the results of the Items tab (`ItemResultRow`) and the banners of its groups (`ItemsView`).

- `ItemGrid`, `EquipmentDoll` and `CharacterLayout` take the optional `readOnly` (a backup sheet). With it, neither mark is rendered on their tiles.
- It does not read the lists itself: the views around it call `followFavourites()`. In Transfer › Move, `FavouritesPanel` does it for the tiles of `OwnerPanel`. The favourites panel is always mounted with them.

## Spare copies

(`spareCopies.ts`, [`RG-OBJ-08`](../functional/functional-specification.md#rg-obj-08), [`EF-DEP-08`](../functional/functional-specification.md#ef-dep-08), [`EF-OVL-11`](../functional/functional-specification.md#ef-ovl-11))

The backend finds the spare copies and the copies better than a worn one ([Spare copies](rules-implementation.md#spare-copies)). The front end only shows them. The Transfer tab and the [overlay](frontend.md#spare-copies-of-the-overlay) share these parts:

| File or component | What it does |
|---|---|
| `spareCopies.ts` | reads the lists, keeps the rows found, gives the title of the spare copies, compares two copies, puts the spare copies shown in the buffer |
| `foundItems.ts` | asks the backend which items a text finds |
| `SpareValues` | the comparison of the two copies of a row |
| `SpareOutcome` | the result of "Put all in the buffer", with its ✕ |
| `GrowingRows` | the rows of a long list, drawn little by little |

The texts are under the keys `spare.*`. The title of the sub-tab is `transfer.tab.spare`.

### Reading the spare copies

`spareCopies` holds what is read. It belongs to the module, so it stays when the view closes.

| Field | What it is |
|---|---|
| `lists` | the [`SpareItems`](data-model.md#spare-copies-of-an-item) of `api.spare()`. `null` before the first answer |
| `error` | why the last reading failed. `null` when it succeeded |

`followSpareCopies()` reads while its view shows. A view that a `KeepAlive` hides reads nothing.

- A reading depends on `store.revision` and on `muleRegex` of the status. The lists are read again when one of the two has changed.
- `muleRegex` counts because the charms of a mule are stored, not in use.
- After a failure, each new `store.status` starts another reading. The former lists stay.
- A late answer of a reading is dropped, as for the buffer ([Order of the answers](#order-of-the-answers)).

### Items found for a text

(`foundItems.ts`)

A text filters the spare copies, as well as the [lists of the overlay](frontend.md#filter-of-the-lists-of-the-overlay). The backend finds the items: `api.itemIds(q)` gives the `ItemRecord.id` of every copy that the item search finds.

`foundItems` holds the last answer. Everything that a view shows or counts comes from it, never from the text of the field.

| Field | What it is |
|---|---|
| `text` | the text of the answer. Empty without a filter |
| `ids` | the copies found. `null` without a filter |
| `awaited` | the view has opened with a text whose first answer is still to come. It then shows `loading`, not the whole list |
| `error` | why the last request failed. `null` when it succeeded |

`followFoundItems(text)` asks while its view shows:

| Event | What happens |
|---|---|
| the text changes | a request, 220 ms after the last key. The rows stay until the answer |
| the text becomes empty | no request. Every row shows at once |
| `store.revision` or the language of the items changes | a request at once |
| a request fails | the rows and their text stay. The next `store.status` starts another request |
| another view opens with the same text | no request |

- A late answer is dropped ([Order of the answers](#order-of-the-answers)).
- `isFound(id)` tells whether the list shows a copy.
- `emptyText(list, none)` gives the message of a list without a row: `loading`, `items.none` when the text finds nothing in `list`, or `none` when `list` is empty.

`shownSpare` and `shownBetter` of `spareCopies.ts` are the rows of both lists that the text finds. For a pair of `better`, only the stored copy counts.

### Comparison of two copies (`SpareValues`)

`differentValues(one, other)` gives the texts of the values that differ. The texts of `one` come first, then those of `other`:

1. It takes the defense, then the rolls in the order of the backend. It leaves out the rolls of the sockets, as the backend does.
2. It keeps the values that are not equal.
3. It writes the defense with `tip.defense`. It writes each roll with the line of the item that holds it (`textOf` of `rolls.ts`). Two rolls of one line give one text.
4. It adds the value with `tip.withoutSocketed` when the line does not show it. The line of an item also counts its socketed items, and the comparison does not. This step leaves out a runeword, because its runes are the same on both copies.

`SpareValues` draws a `dl` with one line per copy.

| Prop | What it is |
|---|---|
| `copy` | the copy of the row |
| `other` | the copy it is compared with |
| `against` | what `other` is: `worn` or `kept` |
| `plain?` | shows the owner of `other` as plain text |

- The overlay gives `plain`, because its page opens no sheet.
- Each label and its values have the colour of their card. The worse copy is in `--worse`, the better one in `--ok`.
- `ROW_SIDES` of `cardPair.ts` gives the label, the tone and the order of the lines. The [two cards of the row](frontend.md#two-cards-side-by-side-itempaircard) read it too.
- The better copy is always the last line. Against a worn copy, it is the copy of the row. Against a kept copy, it is the kept one.
- When no value differs, only the line of `other` shows, with `spare.sameValues`.

### Rows drawn little by little (`GrowingRows`)

The lists can hold hundreds of rows. The page freezes for a moment when it draws them all at once. So `GrowingRows` draws the first 20 rows. It draws 20 more each time the user comes near the last one.

```mermaid
flowchart TD
  open["the list opens, or shows another text or another list"] --> long{"has the list more than 20 rows?"}
  long -- no --> whole["all the rows, without an empty li"]
  long -- yes --> first["20 rows, then an empty li at the end"]
  first --> near{"is the end less than 1000 px from the part in view?"}
  near -- yes --> more["20 more rows"]
  more --> all{"are all the rows drawn?"}
  all -- no --> near
  all -- yes --> gone["the empty li leaves"]
  near -- "no: the user scrolls" --> near
```

- The component goes inside the `ul`. Its prop `rows` is the whole list. Its slot gets `shown`, the rows to draw.
- The code that counts the rows or acts on them reads the whole list. So the title and "Put all in the buffer" never depend on `shown`.
- An `IntersectionObserver` watches the empty `li`. This `li` holds an invisible box. The box is 1000 px high and 1000 px wide. It goes up and to the left over the last rows. So it comes into view before the end does, in a list that scrolls down or sideways. The component does not need to know which element scrolls.
- An observer only reports a change. So each growth starts a new observer. The new one tells whether the end is still near.
- The number of rows drawn stays when the list is read again. The scroll stays too.
- The empty `li` is hidden (`visibility`). In a `.tile-grid`, it would have the frame of a tile.
- Another text gives another `:key` to the list. The component then starts again from the top, with 20 rows.
- In `FavouriteEntries`, the key is `opening`. It changes when another list opens. A renamed list has another name and the same items: the key stays, and so do the scroll and the rows drawn.
- The keyboard reaches every row. The focus scrolls the list, so the next rows come. A screen reader does not read the empty `li` (`aria-hidden`).
- Three lists of the overlay add `content-visibility: auto` to their rows. The browser then skips the layout of the rows out of view. Without it, each growth lays out all the rows again. `contain-intrinsic-height` gives the usual height of a row, until the browser knows the real one:
  - 84 px in `OverlaySpare`, whose rows hold a comparison;
  - 48 px in `OverlayFavourites` and `OverlayBuffer` (class `plain-rows` of `overlayListPart.css`).
- A removed row leaves the list. The scroll and the number of rows drawn stay.
- The rows grow during a drag too. The held row stays the same element, so the drag goes on.
- A card can be open on an item whose row is not drawn yet. The card then stays where it is ([`follow()`](frontend.md#several-floating-cards-usefloatingcards)).

These lists use this component:

- in the overlay, `OverlaySpare`, `OverlayBetter`, `OverlayFavourites` and `OverlayBuffer`;
- in the application, both windows of `SpareView`, `FavouriteEntries`, `BufferPanel` and `FavouritesPanel`.

### Putting them all in the buffer

`spareToBuffer()` puts every copy of `shownSpare` in the buffer, one after the other. No route adds them all at once.

- It takes the rows shown at the click. A change of the text during the action does not change them.
- `toBufferText()` is the text of the button. It is `spare.toBuffer` without a filter, and `spare.toBufferShown` with the number of rows under a filter. During the action, it is `spare.sending`.

`spareSending` holds the state of the action: `running`, then `outcome`. It belongs to the module, so the action goes on when the view closes.

```mermaid
flowchart TD
  start["next copy among the rows of the click"] --> there{"is it in the buffer?"}
  there -- yes --> already["already"]
  there -- no --> still{"is it still in lists.spare, with the same id and contentHash?"}
  still -- no --> gone["gone"]
  still -- yes --> can{"does the buffer accept it? (isBufferable)"}
  can -- no --> refused["refused, with the reason"]
  can -- yes --> post["api.addToBuffer(id)"]
  post -- accepted --> added["added, and the buffer shown is the new one"]
  post -- refused --> refused
  already & gone & refused & added --> more{"is there another copy?"}
  more -- yes --> start
  more -- no --> outcome["spareSending.outcome"]
```

- The lists can be read again during the action. An `ItemRecord.id` can then name another item. So `spareToBuffer` looks for each copy again in the lists.
- `outcomeLines(outcome)` writes the result, one line per kind. The refused copies have one line per reason. `SpareOutcome` draws these lines.

### Sort out sub-tab

(`SpareView`, `SpareRow`)

`SpareView` has a search field, then two windows. The field is an `input` of type `search`. Its text filters both windows (`followFoundItems`).

| Window | Rows | Title |
|---|---|---|
| `.better-column` | `shownBetter`: a stored copy and the worn one | `spare.better` |
| `.spare-column` | `shownSpare`: a spare copy with its cells, and the kept one | `spareTitle()` |

- `SpareRow` draws a row of both windows: `ItemTypeIcon`, the name, an `OwnerLink`, `SpareValues`, then `BufferToggle`. A spare copy also shows its cells, before the button. A copy worn by a mule takes no cell, so it shows none. The row emits `hover`.
- Its image has the size of the image of a tile. The rule `.type-icon` of `style.css` sets it, as in the [buffer panel](#buffer-panel-bufferpanel).
- `spareTitle()` of `spareCopies.ts` gives `spare.title` with the cells that the rows shown free. When there is no cell to free, it gives `spare.titleAlone`. The overlay uses it too.
- The foot of `.spare-column` holds `spare.toBufferHelp` and the button (`toBufferText()`). `SpareOutcome` is above the foot.
- In a window without a row, `lacking` gives the text: `loading`, `noSaveInMode`, or `emptyText`.
- `foundItems.text` is the `key` of the body of each window. So the rows of a new text start from the top.
- When the first reading fails, the windows stay empty. Only the error shows.
- The cards show the favourite lists. `followFavourites()` reads these lists.
- The floating cards come from [`useHoverCards`](frontend.md#cards-of-the-hovered-items-usehovercards), as in the Favourites sub-tab. Each one is an [`ItemPairCard`](frontend.md#two-cards-side-by-side-itempaircard) with the two copies of the row:
  - one stored copy can be better than several worn ones. So the `data-item-id` of a row names the row. For a spare copy, it is the id of the copy. For a pair of `better`, it holds the ids of both copies;
  - the width of the pair follows the room beside the row. The CSS of `SpareView` computes it from the width of the sub-tab;
  - a scroll in a window closes the card without a pin;
  - a new reading or another text refreshes the cards. The card of a row that is gone closes, even with a pin.
