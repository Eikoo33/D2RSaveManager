---
type: C4 Component
title: Items view
status: stable
groma:
  id: items-view
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/ItemsView.vue
    - scanner: vue
      file: frontend/src/components/SetPanel.vue
    - scanner: vue
      file: frontend/src/components/UniquePanel.vue
    - scanner: vue
      file: frontend/src/components/OwnerLink.vue
    - scanner: vue
      file: frontend/src/components/ExportMenu.vue
    - scanner: vue
      file: frontend/src/components/RunewordPanel.vue
    - scanner: vue
      file: frontend/src/components/CopiesPanel.vue
    - scanner: typescript
      file: frontend/src/copiesLoading.ts
      symbol: useCopiesLoading
    - scanner: vue
      file: frontend/src/copiesLoading.ts
  technology: Vue
description: Search across every save, set, unique and runeword panels, export
---

The Items tab: search syntax, filters, grouping of copies (those of a runeword by the family of their base), the set, unique and runeword panels with owner links, the two last sharing their loading and their display, and the export menu (CSV zip, Excel, JSON).

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items | TypeScript |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Shows favourite buttons | Vue |
| [frontend/src/components/RunewordPanel.vue](../../../../../../frontend/src/components/RunewordPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads the copies of a runeword | TypeScript |
