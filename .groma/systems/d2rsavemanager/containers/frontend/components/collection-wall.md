---
type: C4 Component
title: Collection wall
status: stable
groma:
  id: collection-wall
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/collectionWall.ts
    - scanner: vue
      file: frontend/src/collectionWall.ts
    - scanner: vue
      file: frontend/src/components/collection/CollectionWall.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionTile.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionEntryDetail.vue
    - scanner: vue
      file: frontend/src/components/collection/NotOwnedMark.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/CollectionPicture.vue
    - scanner: vue
      file: frontend/src/components/collection/CollectionReferenceCard.vue
  technology: Vue
description: Every entry of the collection as a tile, found or missing, and where a found item is
---

Draws the tree of the collection, category, family, type and tier, each group with its count and foldable, the folds remembered in the browser; two buttons expand or collapse everything. A filter keeps every entry, the missing ones, the found ones or those no longer owned, and the counts follow it. Each entry is a tile with its picture and name, a runeword by its runes. A click on a found tile opens its detail: the find, then each copy in the saves, grouped when several lie in the sockets of one item, each line opening the sheet of its owner on the item.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/CollectionEntryDetail.vue](../../../../../../frontend/src/components/CollectionEntryDetail.vue) | [frontend/src/components/OwnerLink.vue](../../../../../../frontend/src/components/OwnerLink.vue) | Opens the owner of a copy | Vue |
| [frontend/src/components/CollectionTile.vue](../../../../../../frontend/src/components/CollectionTile.vue) | [frontend/src/itemTypeIcons.ts](../../../../../../frontend/src/itemTypeIcons.ts) | Draws the picture of an entry | TypeScript |
| [frontend/src/components/collection/CollectionEntryDetail.vue](../../../../../../frontend/src/components/collection/CollectionEntryDetail.vue) | [frontend/src/components/common/owner/OwnerLink.vue](../../../../../../frontend/src/components/common/owner/OwnerLink.vue) | Opens the owner of a copy | Vue |
| [frontend/src/components/collection/CollectionTile.vue](../../../../../../frontend/src/components/collection/CollectionTile.vue) | [frontend/src/itemTypeIcons.ts](../../../../../../frontend/src/itemTypeIcons.ts) | Draws the picture of an entry | TypeScript |
| [frontend/src/components/collection/CollectionReferenceCard.vue](../../../../../../frontend/src/components/collection/CollectionReferenceCard.vue) | [frontend/src/components/common/item-card/ReferenceItemText.vue](../../../../../../frontend/src/components/common/item-card/ReferenceItemText.vue) | Shows the reference text | Vue |
