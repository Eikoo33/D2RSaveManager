---
type: C4 Component
title: Item layouts
status: stable
groma:
  id: item-layouts
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/dollSlots.ts
    - scanner: vue
      file: frontend/src/dollSlots.ts
    - scanner: typescript
      file: frontend/src/hiddenItems.ts
      symbol: unservedCells
    - scanner: vue
      file: frontend/src/hiddenItems.ts
    - scanner: typescript
      file: frontend/src/itemDrag.ts
    - scanner: vue
      file: frontend/src/itemDrag.ts
    - scanner: vue
      file: frontend/src/components/common/item-layout/CharacterLayout.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/ItemGrid.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/EquipmentDoll.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/FreeSpacePanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/LayoutLegend.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/PickMark.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/RefusedHere.vue
    - scanner: vue
      file: frontend/src/components/common/item-layout/StashGrids.vue
  technology: Vue
description: Inventory, stash, cube grids and equipment dolls as in the game
---

Draws items at their real size and position in the grids and on the equipment dolls of the character and the mercenary, the hidden cells, and starts the drag of an item.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/common/item-layout/CharacterLayout.vue](../../../../../../frontend/src/components/common/item-layout/CharacterLayout.vue) | [frontend/src/components/transfer/move/OwnerPanel.vue](../../../../../../frontend/src/components/transfer/move/OwnerPanel.vue) | Invokes supplied callback: drop | vue |
| [frontend/src/components/common/item-layout/CharacterLayout.vue](../../../../../../frontend/src/components/common/item-layout/CharacterLayout.vue) | [frontend/src/selection.ts](../../../../../../frontend/src/selection.ts) | Invokes supplied callback: select | vue |
| [frontend/src/components/common/item-layout/EquipmentDoll.vue](../../../../../../frontend/src/components/common/item-layout/EquipmentDoll.vue) | [frontend/src/components/common/item-move/ItemMoveDialog.vue](../../../../../../frontend/src/components/common/item-move/ItemMoveDialog.vue) | Invokes supplied callback: drag | vue |
| [frontend/src/components/common/item-layout/ItemGrid.vue](../../../../../../frontend/src/components/common/item-layout/ItemGrid.vue) | [frontend/src/components/common/item-move/ItemMoveDialog.vue](../../../../../../frontend/src/components/common/item-move/ItemMoveDialog.vue) | Invokes supplied callback: drag | vue |

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Marks favourite items | Vue |
| [frontend/src/components/common/item-layout/ItemGrid.vue](../../../../../../frontend/src/components/common/item-layout/ItemGrid.vue) | [frontend/src/components/common/item-list/ItemFavourites.vue](../../../../../../frontend/src/components/common/item-list/ItemFavourites.vue) | Marks favourite items | Vue |
