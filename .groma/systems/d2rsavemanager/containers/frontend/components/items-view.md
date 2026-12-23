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
    - scanner: vue
      file: frontend/src/components/ItemFilters.vue
    - scanner: typescript
      file: frontend/src/itemFilters.ts
    - scanner: vue
      file: frontend/src/itemFilters.ts
    - scanner: vue
      file: frontend/src/components/ItemResultRow.vue
    - scanner: vue
      file: frontend/src/components/itemRow.css
    - scanner: vue
      file: frontend/src/components/CopyList.vue
    - scanner: typescript
      file: frontend/src/copyDifferences.ts
      symbol: copyDifferences
    - scanner: vue
      file: frontend/src/copyDifferences.ts
    - scanner: vue
      file: frontend/src/components/DuplicateMark.vue
  technology: Vue
description: Search across every save, set, unique and runeword panels, export
---

The Items tab: search syntax, filters, grouping of copies (those of a runeword by the family of their base), the set, unique and runeword panels with owner links, the two last sharing their loading and their display, and the export menu (CSV zip, Excel, JSON). Each result is a row with the status badges of the item and their words, separated from the next by a line; an open group lists its copies with the lines that differ between them. The arrow keys walk the rows: an arrow that reaches a group of copies opens it and closes it on leaving, while a group opened by a click stays open.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items | TypeScript |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Shows favourite buttons | Vue |
| [frontend/src/components/RunewordPanel.vue](../../../../../../frontend/src/components/RunewordPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads the copies of a runeword | TypeScript |
