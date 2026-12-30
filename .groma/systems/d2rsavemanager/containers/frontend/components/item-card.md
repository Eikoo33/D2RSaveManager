---
type: C4 Component
title: Item card
status: stable
groma:
  id: item-card
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/common/item-card/ItemCardColumn.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/CardTools.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/CopiesPanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/CopyList.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/RunewordPanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/SetPanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/UniquePanel.vue
    - scanner: vue
      file: frontend/src/components/common/item-card/ItemFavouriteLists.vue
    - scanner: typescript
      file: frontend/src/cardAutoClose.ts
    - scanner: vue
      file: frontend/src/cardAutoClose.ts
    - scanner: typescript
      file: frontend/src/setInfo.ts
    - scanner: vue
      file: frontend/src/setInfo.ts
    - scanner: vue
      file: frontend/src/components/common/item-card/BandCount.vue
    - scanner: vue
      file: frontend/src/components/common/owner/OwnerPortrait.vue
  technology: Vue
description: The card of the chosen item, with its copies, its set or runeword and its favourite lists
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/common/item-card/RunewordPanel.vue](../../../../../../frontend/src/components/common/item-card/RunewordPanel.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads the copies of a runeword | TypeScript |
| [frontend/src/components/common/item-card/ItemCardColumn.vue](../../../../../../frontend/src/components/common/item-card/ItemCardColumn.vue) | [frontend/src/components/common/item-card/CardTabs.vue](../../../../../../frontend/src/components/common/item-card/CardTabs.vue) | Splits the card in tabs | Vue |
| [frontend/src/components/common/item-card/ItemCardColumn.vue](../../../../../../frontend/src/components/common/item-card/ItemCardColumn.vue) | [frontend/src/components/common/item-card/RollsPanel.vue](../../../../../../frontend/src/components/common/item-card/RollsPanel.vue) | Shows the rolls | Vue |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/cardAutoClose.ts](../../../../../../frontend/src/cardAutoClose.ts) | [frontend/src/hoverCards.ts](../../../../../../frontend/src/hoverCards.ts) | Invokes supplied callback: close | typescript |
| [frontend/src/components/common/item-card/CardTools.vue](../../../../../../frontend/src/components/common/item-card/CardTools.vue) | [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | Invokes supplied callback: pin | vue |
| [frontend/src/components/common/item-card/ItemCardColumn.vue](../../../../../../frontend/src/components/common/item-card/ItemCardColumn.vue) | [frontend/src/components/common/item-list/SheetItems.vue](../../../../../../frontend/src/components/common/item-list/SheetItems.vue) | Invokes supplied callback: close | vue |
| [frontend/src/components/common/item-card/ItemCardColumn.vue](../../../../../../frontend/src/components/common/item-card/ItemCardColumn.vue) | [frontend/src/components/items/ItemsView.vue](../../../../../../frontend/src/components/items/ItemsView.vue) | Invokes supplied callback: close | vue |
