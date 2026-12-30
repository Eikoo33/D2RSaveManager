---
type: C4 Component
title: Favourites interface
status: stable
groma:
  id: favourites-ui
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/favourites.ts
    - scanner: vue
      file: frontend/src/favourites.ts
    - scanner: vue
      file: frontend/src/components/common/item-list/ItemFavourites.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/FavouritesPanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/FavouriteButtons.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/FavouriteListMenu.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/FavouriteMark.vue
    - scanner: vue
      file: frontend/src/components/transfer/FavouriteTick.vue
    - scanner: typescript
      file: frontend/src/favouriteTicks.ts
      symbol: useFavouriteTicks
    - scanner: vue
      file: frontend/src/favouriteTicks.ts
  technology: Vue, TypeScript
description: The shared favourite lists and their buttons, marks, lists box and panel
---

The favourites module holds the lists for every view, reads them when the first view that follows them opens and again when the saves revision changes, and sends each change to the favourites routes (each route answers every list). Around it: the ★ and + buttons at the end of item rows (sheets, Items tab), with the menu of lists to tick or create one, also used by the selection bar of the move; the gold ★ mark of an item that is in a list; the read-only box under an item card that names every list the item is in; the collapsible favourites panel under the move buffer; and the ticks, shared by this panel and the Favourites sub-tab, which choose the items of a list to put in the buffer.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads and changes lists | TypeScript |
| [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | [frontend/src/moveBuffer.ts](../../../../../../frontend/src/moveBuffer.ts) | Shows the buffer | TypeScript |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/common/item-list/FavouriteListMenu.vue](../../../../../../frontend/src/components/common/item-list/FavouriteListMenu.vue) | [frontend/src/components/common/item-move/MoveSelectionBar.vue](../../../../../../frontend/src/components/common/item-move/MoveSelectionBar.vue) | Invokes supplied callback: add | vue |
| [frontend/src/components/common/item-list/FavouriteListMenu.vue](../../../../../../frontend/src/components/common/item-list/FavouriteListMenu.vue) | [frontend/src/components/overlay/OverlayCardActions.vue](../../../../../../frontend/src/components/overlay/OverlayCardActions.vue) | Invokes supplied callback: toggle | vue |
| [frontend/src/components/common/item-list/FavouriteListMenu.vue](../../../../../../frontend/src/components/common/item-list/FavouriteListMenu.vue) | [frontend/src/dropdown.ts](../../../../../../frontend/src/dropdown.ts) | Invokes supplied callback: escape | vue |
