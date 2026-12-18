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
  technology: Vue, TypeScript
description: Collapsible item groups, arrow-key selection and item sizes of the sheets
---

Shared by the character and stash sheets: which item groups are collapsed (kept in local storage), the up and down arrow keys that move the selection through a list of items and keep the selected row in view (also used by the Items view), and the size badge of an item.
