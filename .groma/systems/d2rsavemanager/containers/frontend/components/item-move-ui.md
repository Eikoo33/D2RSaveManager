---
type: C4 Component
title: Item move interface
status: stable
groma:
  id: item-move-ui
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/selection.ts
    - scanner: vue
      file: frontend/src/selection.ts
    - scanner: typescript
      file: frontend/src/ownerLabel.ts
      symbol: ownerLabel
    - scanner: vue
      file: frontend/src/ownerLabel.ts
    - scanner: typescript
      file: frontend/src/moveUndo.ts
    - scanner: vue
      file: frontend/src/moveUndo.ts
    - scanner: typescript
      file: frontend/src/rereadItem.ts
      symbol: rereadItem
    - scanner: vue
      file: frontend/src/rereadItem.ts
    - scanner: typescript
      file: frontend/src/shownOwners.ts
    - scanner: vue
      file: frontend/src/shownOwners.ts
    - scanner: vue
      file: frontend/src/components/transfer/move/MoveView.vue
    - scanner: vue
      file: frontend/src/components/transfer/TransferView.vue
    - scanner: vue
      file: frontend/src/components/common/item-move/ItemMoveDialog.vue
    - scanner: vue
      file: frontend/src/components/common/item-move/CarryConflicts.vue
    - scanner: vue
      file: frontend/src/components/common/item-move/ItemTile.vue
    - scanner: vue
      file: frontend/src/components/common/item-move/MoveSelectionBar.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/OwnerPanel.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/OwnerPicker.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/OwnerTitle.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/RefusedDrop.vue
    - scanner: vue
      file: frontend/src/components/transfer/move/StashTabs.vue
  technology: Vue
description: Selecting items and moving them between saves
---

The Transfer tab, with its Move and Favourites sub-tabs (the last one chosen is remembered), and the move menu: selection kept across sheets, choice of the destination owner and place, preview with warnings, execution. The Move sub-tab shows two owners side by side, each chosen at the top of its window and remembered per game mode, the move buffer and the favourites panel under it; the selection bar can add the chosen items to a favourite list. After a drop, the message carries an Undo button for 10 seconds: the undo is a second move that puts the item back at its place of origin, refused with its reason when that place is taken. A refused drop is explained where it happened.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/MoveView.vue](../../../../../../frontend/src/components/MoveView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Previews and moves items | TypeScript |
| [frontend/src/components/TransferView.vue](../../../../../../frontend/src/components/TransferView.vue) | [frontend/src/components/FavouritesView.vue](../../../../../../frontend/src/components/FavouritesView.vue) | Shows the Favourites sub-tab | Vue |
| [frontend/src/components/MoveView.vue](../../../../../../frontend/src/components/MoveView.vue) | [frontend/src/components/FavouritesPanel.vue](../../../../../../frontend/src/components/FavouritesPanel.vue) | Shows the favourites panel | Vue |
| [frontend/src/components/transfer/move/MoveView.vue](../../../../../../frontend/src/components/transfer/move/MoveView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Previews and moves items | TypeScript |
| [frontend/src/components/transfer/TransferView.vue](../../../../../../frontend/src/components/transfer/TransferView.vue) | [frontend/src/components/transfer/favourites/FavouritesView.vue](../../../../../../frontend/src/components/transfer/favourites/FavouritesView.vue) | Shows the Favourites sub-tab | Vue |
| [frontend/src/components/transfer/move/MoveView.vue](../../../../../../frontend/src/components/transfer/move/MoveView.vue) | [frontend/src/components/transfer/move/FavouritesPanel.vue](../../../../../../frontend/src/components/transfer/move/FavouritesPanel.vue) | Shows the favourites panel | Vue |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/transfer/move/OwnerPanel.vue](../../../../../../frontend/src/components/transfer/move/OwnerPanel.vue) | [frontend/src/floatingCards.ts](../../../../../../frontend/src/floatingCards.ts) | Invokes supplied callback: moved | vue |
