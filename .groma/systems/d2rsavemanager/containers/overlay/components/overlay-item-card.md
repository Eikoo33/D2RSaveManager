---
type: C4 Component
title: Overlay item card
status: stable
groma:
  id: overlay-item-card
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCard.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCardActions.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCardSet.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayReferenceCard.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCopiesList.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayPlace.vue
    - scanner: vue
      file: frontend/src/components/overlay/overlayCardPart.css
    - scanner: typescript
      file: frontend/src/overlayItemCopies.ts
      symbol: useItemCopies
    - scanner: vue
      file: frontend/src/overlayItemCopies.ts
    - scanner: typescript
      file: frontend/src/overlayMove.ts
      symbol: moveWindow
    - scanner: vue
      file: frontend/src/overlayMove.ts
  technology: Vue
description: The card of an item in its own window, its copies, its set and its reference description
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | [frontend/src/overlayShell.ts](../../../../../../frontend/src/overlayShell.ts) | Moves and closes its window | TypeScript |
| [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | [frontend/src/components/overlay/OverlaySurface.vue](../../../../../../frontend/src/components/overlay/OverlaySurface.vue) | Draws its frame | Vue |
| [frontend/src/overlayItemCopies.ts](../../../../../../frontend/src/overlayItemCopies.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Reads the copies | TypeScript |
| [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | Shows the item text | Vue |
| [frontend/src/components/overlay/OverlayCard.vue](../../../../../../frontend/src/components/overlay/OverlayCard.vue) | [frontend/src/components/common/item-card/RollsList.vue](../../../../../../frontend/src/components/common/item-card/RollsList.vue) | Shows the rolls | Vue |
| [frontend/src/components/overlay/OverlayReferenceCard.vue](../../../../../../frontend/src/components/overlay/OverlayReferenceCard.vue) | [frontend/src/components/common/item-card/ReferenceItemText.vue](../../../../../../frontend/src/components/common/item-card/ReferenceItemText.vue) | Shows the reference text | Vue |
| [frontend/src/components/overlay/OverlayCardSet.vue](../../../../../../frontend/src/components/overlay/OverlayCardSet.vue) | [frontend/src/setInfo.ts](../../../../../../frontend/src/setInfo.ts) | Reads the set | Vue |
| [frontend/src/components/overlay/OverlayCardActions.vue](../../../../../../frontend/src/components/overlay/OverlayCardActions.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Changes the favourite lists | TypeScript |
| [frontend/src/components/overlay/OverlayCardActions.vue](../../../../../../frontend/src/components/overlay/OverlayCardActions.vue) | [frontend/src/moveBuffer.ts](../../../../../../frontend/src/moveBuffer.ts) | Fills the move buffer | TypeScript |
