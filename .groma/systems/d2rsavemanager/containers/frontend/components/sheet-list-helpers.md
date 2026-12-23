---
type: C4 Component
title: Sheet list helpers
status: stable
groma:
  id: sheet-list-helpers
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/collapsedGroups.ts
      symbol: useCollapsedGroups
    - scanner: vue
      file: frontend/src/collapsedGroups.ts
    - scanner: vue
      file: frontend/src/components/ItemSize.vue
    - scanner: typescript
      file: frontend/src/searchText.ts
      symbol: normalizeSearchText
    - scanner: vue
      file: frontend/src/searchText.ts
    - scanner: typescript
      file: frontend/src/listKeys.ts
      symbol: useListKeys
    - scanner: vue
      file: frontend/src/listKeys.ts
    - scanner: vue
      file: frontend/src/components/SheetItems.vue
    - scanner: typescript
      file: frontend/src/itemMatch.ts
      symbol: itemFilter
    - scanner: vue
      file: frontend/src/itemMatch.ts
    - scanner: typescript
      file: frontend/src/itemPlace.ts
      symbol: itemPlace
    - scanner: vue
      file: frontend/src/itemPlace.ts
  technology: Vue, TypeScript
description: Collapsible item groups, arrow-key selection and item sizes of the sheets
---

Shared by the character and stash sheets: the Items tab of a sheet, a list of the items by place with a text filter, the status badges with their words when the row is wide enough, and a line between the rows; which item groups are collapsed (kept in local storage); the up and down arrow keys that move the selection through a list of items and keep the selected row in view (also used by the Items view); and the size badge of an item.
