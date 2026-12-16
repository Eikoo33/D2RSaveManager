---
type: C4 Component
title: Item move interface
status: stable
groma:
  id: item-move-ui
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/MoveView.vue
    - scanner: vue
      file: frontend/src/components/MoveMenu.vue
    - scanner: vue
      file: frontend/src/components/MoveSelectionBar.vue
    - scanner: vue
      file: frontend/src/components/ItemMoveDialog.vue
    - scanner: vue
      file: frontend/src/components/OwnerPanel.vue
    - scanner: typescript
      file: frontend/src/selection.ts
    - scanner: vue
      file: frontend/src/selection.ts
    - scanner: typescript
      file: frontend/src/ownerLabel.ts
      symbol: ownerLabel
    - scanner: vue
      file: frontend/src/ownerLabel.ts
  technology: Vue
description: Selecting items and moving them between saves
---

The Transfer tab and the move menu: selection kept across sheets, choice of the destination owner and place, preview with warnings, execution.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/MoveMenu.vue](../../../../../../frontend/src/components/MoveMenu.vue) | [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | Invokes supplied callback: moved | vue |

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/MoveView.vue](../../../../../../frontend/src/components/MoveView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Previews and moves items | TypeScript |
