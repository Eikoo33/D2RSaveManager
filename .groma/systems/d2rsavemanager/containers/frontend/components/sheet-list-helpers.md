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
  technology: Vue, TypeScript
description: Collapsible item groups and item sizes of the sheets
---

Shared by the character and stash sheets: which item groups are collapsed (kept in local storage) and the size badge of an item.
