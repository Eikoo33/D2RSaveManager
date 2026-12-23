---
type: C4 Component
title: Item display
status: stable
groma:
  id: item-display
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/ItemTooltip.vue
    - scanner: vue
      file: frontend/src/components/ItemTypeIcon.vue
    - scanner: typescript
      file: frontend/src/itemTypeIcons.ts
    - scanner: vue
      file: frontend/src/itemTypeIcons.ts
    - scanner: typescript
      file: frontend/src/itemIcons.ts
    - scanner: vue
      file: frontend/src/itemIcons.ts
    - scanner: vue
      file: frontend/src/components/ItemBadges.vue
    - scanner: typescript
      file: frontend/src/itemBadges.ts
    - scanner: vue
      file: frontend/src/itemBadges.ts
    - scanner: typescript
      file: frontend/src/classIcons.ts
    - scanner: vue
      file: frontend/src/classIcons.ts
    - scanner: vue
      file: frontend/src/components/ItemCardColumn.vue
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
  technology: Vue, TypeScript
description: Item card, icons and status badges
---

The item card in the item language, the image of an item or its category pictogram, the status badges of charms and jewels, and the class icons.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/i18n.ts](../../../../../../frontend/src/i18n.ts) | Labels the item card | tItem, item language |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Names the item lists | Vue reactivity |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemCardColumn.vue](../../../../../../frontend/src/components/ItemCardColumn.vue) | [frontend/src/components/ItemsView.vue](../../../../../../frontend/src/components/ItemsView.vue) | Invokes supplied callback: close | vue |
| [frontend/src/components/ItemCardColumn.vue](../../../../../../frontend/src/components/ItemCardColumn.vue) | [frontend/src/components/SheetItems.vue](../../../../../../frontend/src/components/SheetItems.vue) | Invokes supplied callback: close | vue |
| [frontend/src/floatingCards.ts](../../../../../../frontend/src/floatingCards.ts) | [frontend/src/sheetCards.ts](../../../../../../frontend/src/sheetCards.ts) | Invokes supplied callbacks: anchor, bar, opener, origin | typescript |
