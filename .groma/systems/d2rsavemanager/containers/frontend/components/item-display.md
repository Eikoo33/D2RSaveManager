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
  technology: Vue, TypeScript
description: Item card, icons and status badges
---

The item card in the item language, the image of an item or its category pictogram, the status badges of charms and jewels, and the class icons.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/i18n.ts](../../../../../../frontend/src/i18n.ts) | Labels the item card | tItem, item language |
| [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Names the item lists | Vue reactivity |
