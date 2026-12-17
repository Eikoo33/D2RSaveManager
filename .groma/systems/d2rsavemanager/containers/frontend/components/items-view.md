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
  technology: Vue
description: Search across every save, set and unique panels, export
---

The Items tab: search syntax, filters, grouping of copies, the set and unique panels with owner links, and the export menu (CSV zip, Excel, JSON).

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items | TypeScript |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | [frontend/src/components/ItemFavourites.vue](../../../../../../frontend/src/components/ItemFavourites.vue) | Shows favourite buttons | Vue |
