---
type: C4 Component
title: Item layouts
status: stable
groma:
  id: item-layouts
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/CharacterLayout.vue
    - scanner: vue
      file: frontend/src/components/EquipmentDoll.vue
    - scanner: vue
      file: frontend/src/components/ItemGrid.vue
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
  technology: Vue
description: Inventory, stash, cube grids and equipment dolls as in the game
---

Draws items at their real size and position in the grids and on the equipment dolls of the character and the mercenary, the hidden cells, and starts the drag of an item.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/CharacterLayout.vue](../../../../../../frontend/src/components/CharacterLayout.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Invokes supplied callback: select | vue |
| [frontend/src/components/CharacterLayout.vue](../../../../../../frontend/src/components/CharacterLayout.vue) | [frontend/src/components/OwnerPanel.vue](../../../../../../frontend/src/components/OwnerPanel.vue) | Invokes supplied callback: drop | vue |
| [frontend/src/components/CharacterLayout.vue](../../../../../../frontend/src/components/CharacterLayout.vue) | [frontend/src/selection.ts](../../../../../../frontend/src/selection.ts) | Invokes supplied callback: select | vue |
| [frontend/src/components/EquipmentDoll.vue](../../../../../../frontend/src/components/EquipmentDoll.vue) | [frontend/src/components/ItemMoveDialog.vue](../../../../../../frontend/src/components/ItemMoveDialog.vue) | Invokes supplied callback: drag | vue |
| [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | [frontend/src/components/ItemMoveDialog.vue](../../../../../../frontend/src/components/ItemMoveDialog.vue) | Invokes supplied callback: drag | vue |
| [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | [frontend/src/selection.ts](../../../../../../frontend/src/selection.ts) | Invokes supplied callback: select | vue |

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Marks favourite items | Vue |
