---
type: C4 Component
title: Move buffer interface
status: stable
groma:
  id: move-buffer-ui
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/moveBuffer.ts
    - scanner: vue
      file: frontend/src/moveBuffer.ts
    - scanner: typescript
      file: frontend/src/bufferPlace.ts
    - scanner: vue
      file: frontend/src/bufferPlace.ts
    - scanner: vue
      file: frontend/src/components/transfer/move/BufferPanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/BufferMark.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/BufferToggle.vue
  technology: Vue
description: The buffer of items set aside for a later move
---

Toggle and panel of the move buffer, marks on buffered items, and the item tiles shared with the move dialog.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/transfer/move/BufferPanel.vue](../../../../../../frontend/src/components/transfer/move/BufferPanel.vue) | [frontend/src/components/transfer/move/MoveView.vue](../../../../../../frontend/src/components/transfer/move/MoveView.vue) | Invokes supplied callbacks: drag, drop | vue |

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/BufferPanel.vue](../../../../../../frontend/src/components/BufferPanel.vue) | [frontend/src/moveBuffer.ts](../../../../../../frontend/src/moveBuffer.ts) | Reads the buffer | Vue |
| [frontend/src/moveBuffer.ts](../../../../../../frontend/src/moveBuffer.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Changes the move buffer | TypeScript |
| [frontend/src/components/transfer/move/BufferPanel.vue](../../../../../../frontend/src/components/transfer/move/BufferPanel.vue) | [frontend/src/moveBuffer.ts](../../../../../../frontend/src/moveBuffer.ts) | Reads the buffer | Vue |
