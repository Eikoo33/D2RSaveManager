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
