---
type: C4 Component
title: Favourites view
status: stable
groma:
  id: favourites-view
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/transfer/favourites/FavouritesView.vue
    - scanner: vue
      file: frontend/src/components/transfer/favourites/ItemSearchPicker.vue
    - scanner: vue
      file: frontend/src/components/transfer/favourites/FavouriteAddItems.vue
    - scanner: vue
      file: frontend/src/components/transfer/favourites/FavouriteEntries.vue
    - scanner: vue
      file: frontend/src/components/transfer/favourites/FavouriteLists.vue
    - scanner: vue
      file: frontend/src/components/transfer/favourites/ListRename.vue
  technology: Vue
description: The Favourites sub-tab of the Transfer tab
---

Three columns: the lists with their item counts (create, rename, delete), the items of the chosen list with their copies found by the last scan or their last known place when not found, and the card of the hovered item. An item is added through a search picker that runs the search of the Items tab and offers each copy on its own line, compact items refused. Opened from the ★ of an item row, it shows only the lists holding that item until cleared.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/FavouritesView.vue](../../../../../../frontend/src/components/FavouritesView.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Changes the lists | Vue reactivity |
| [frontend/src/components/ItemSearchPicker.vue](../../../../../../frontend/src/components/ItemSearchPicker.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items to add | TypeScript |
| [frontend/src/components/transfer/favourites/FavouritesView.vue](../../../../../../frontend/src/components/transfer/favourites/FavouritesView.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Changes the lists | Vue reactivity |
| [frontend/src/components/transfer/favourites/ItemSearchPicker.vue](../../../../../../frontend/src/components/transfer/favourites/ItemSearchPicker.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items to add | TypeScript |
