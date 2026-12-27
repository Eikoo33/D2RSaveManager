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

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Marks favourite items | Vue |
