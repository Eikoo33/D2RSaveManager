---
type: C4 Component
title: Items view
status: stable
groma:
  id: items-view
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/copiesLoading.ts
      symbol: useCopiesLoading
    - scanner: vue
      file: frontend/src/copiesLoading.ts
    - scanner: typescript
      file: frontend/src/itemFilters.ts
    - scanner: vue
      file: frontend/src/itemFilters.ts
    - scanner: typescript
      file: frontend/src/copyDifferences.ts
      symbol: copyDifferences
    - scanner: vue
      file: frontend/src/copyDifferences.ts
    - scanner: vue
      file: frontend/src/components/items/ItemsView.vue
    - scanner: vue
      file: frontend/src/components/items/ItemFilters.vue
    - scanner: vue
      file: frontend/src/components/items/ItemResultRow.vue
    - scanner: vue
      file: frontend/src/components/items/itemRow.css
    - scanner: vue
      file: frontend/src/components/items/ExportMenu.vue
    - scanner: typescript
      file: frontend/src/itemGroups.ts
    - scanner: vue
      file: frontend/src/itemGroups.ts
  technology: Vue
description: Search across every save, with filters, groups of copies and the export
---

The Items tab: search syntax, filters, grouping of copies (those of a runeword by the family of their base), and the export menu (CSV zip, Excel, JSON). The set, unique and runeword panels are in the component Item card; the loading of the copies and the lines that differ between them stay here. Each result is a row with the status badges of the item and their words, separated from the next by a line; an open group lists its copies with the lines that differ between them. The arrow keys walk the rows: an arrow that reaches a group of copies opens it and closes it on leaving, while a group opened by a click stays open.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items | TypeScript |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Shows favourite buttons | Vue |
| [frontend/src/components/RunewordPanel.vue](../../../../../../frontend/src/components/RunewordPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads the copies of a runeword | TypeScript |
| [frontend/src/components/items/ItemsView.vue](../../../../../../frontend/src/components/items/ItemsView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items | TypeScript |
| [frontend/src/components/items/ItemsView.vue](../../../../../../frontend/src/components/items/ItemsView.vue) | [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/items/ItemsView.vue](../../../../../../frontend/src/components/items/ItemsView.vue) | [frontend/src/components/common/item-list/ItemFavourites.vue](../../../../../../frontend/src/components/common/item-list/ItemFavourites.vue) | Shows favourite buttons | Vue |
