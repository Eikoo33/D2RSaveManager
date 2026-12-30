---
type: C4 Component
title: Item display
status: stable
groma:
  id: item-display
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/itemTypeIcons.ts
    - scanner: vue
      file: frontend/src/itemTypeIcons.ts
    - scanner: typescript
      file: frontend/src/itemIcons.ts
    - scanner: vue
      file: frontend/src/itemIcons.ts
    - scanner: typescript
      file: frontend/src/itemBadges.ts
    - scanner: vue
      file: frontend/src/itemBadges.ts
    - scanner: typescript
      file: frontend/src/classIcons.ts
    - scanner: vue
      file: frontend/src/classIcons.ts
    - scanner: typescript
      file: frontend/src/hoverCards.ts
    - scanner: vue
      file: frontend/src/hoverCards.ts
    - scanner: typescript
      file: frontend/src/floatingCards.ts
    - scanner: vue
      file: frontend/src/floatingCards.ts
    - scanner: typescript
      file: frontend/src/floatingPlace.ts
    - scanner: vue
      file: frontend/src/floatingPlace.ts
    - scanner: typescript
      file: frontend/src/draggableCard.ts
      symbol: useDraggableCard
    - scanner: vue
      file: frontend/src/draggableCard.ts
    - scanner: vue
      file: frontend/src/components/common/item-card/ItemTooltip.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/ItemBadges.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/ItemSize.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/ItemTypeIcon.vue
    - scanner: vue
      file: frontend/src/components/common/item-list/DuplicateMark.vue
  technology: Vue, TypeScript
description: Item card, icons and status badges
---

The item card in the item language, the image of an item or its category pictogram, the status badges of charms and jewels, and the class icons.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/i18n.ts](../../../../../../frontend/src/i18n.ts) | Labels the item card | tItem, item language |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Names the item lists | Vue reactivity |
| [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | [frontend/src/i18n.ts](../../../../../../frontend/src/i18n.ts) | Labels the item card | tItem, item language |
| [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Names the item lists | Vue reactivity |
| [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | [frontend/src/components/common/item-card/ItemPicture.vue](../../../../../../frontend/src/components/common/item-card/ItemPicture.vue) | Shows the picture | Vue |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/floatingCards.ts](../../../../../../frontend/src/floatingCards.ts) | [frontend/src/sheetCards.ts](../../../../../../frontend/src/sheetCards.ts) | Invokes supplied callbacks: anchor, bar, opener, origin | typescript |
