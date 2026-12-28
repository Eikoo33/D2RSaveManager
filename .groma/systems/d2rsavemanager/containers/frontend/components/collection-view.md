---
type: C4 Component
title: Collection view
status: stable
groma:
  id: collection-view
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/collection.ts
    - scanner: vue
      file: frontend/src/collection.ts
    - scanner: vue
      file: frontend/src/components/collection/CollectionView.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionBar.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionSelector.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionRestoreDialog.vue
  technology: Vue
description: 'The Collection tab: start of a collection, then its statistics and wall'
---

Reads the collection of the game mode shown and follows the scans. While the collection is not started, it says how much there is to find and offers the two ways to start it, new or take-over, with a confirmation. Once started, it shows the statistics and the wall, and tells the backend that the new finds were seen, which clears the badge of the tab.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/collection.ts](../../../../../../frontend/src/collection.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads and starts the collection | TypeScript |
| [frontend/src/components/CollectionView.vue](../../../../../../frontend/src/components/CollectionView.vue) | [frontend/src/components/CollectionStats.vue](../../../../../../frontend/src/components/CollectionStats.vue) | Shows the statistics | Vue |
| [frontend/src/components/CollectionView.vue](../../../../../../frontend/src/components/CollectionView.vue) | [frontend/src/components/CollectionWall.vue](../../../../../../frontend/src/components/CollectionWall.vue) | Shows the wall | Vue |
| [frontend/src/components/collection/CollectionView.vue](../../../../../../frontend/src/components/collection/CollectionView.vue) | [frontend/src/components/collection/CollectionStats.vue](../../../../../../frontend/src/components/collection/CollectionStats.vue) | Shows the statistics | Vue |
| [frontend/src/components/collection/CollectionView.vue](../../../../../../frontend/src/components/collection/CollectionView.vue) | [frontend/src/components/collection/CollectionWall.vue](../../../../../../frontend/src/components/collection/CollectionWall.vue) | Shows the wall | Vue |
