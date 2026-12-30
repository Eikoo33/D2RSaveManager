---
type: C4 Component
title: Overlay search panel
status: stable
groma:
  id: overlay-search-panel
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlayPanel.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayBand.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayResult.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayEntry.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayAnswer.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCopies.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayCopyCount.vue
    - scanner: typescript
      file: frontend/src/overlaySearch.ts
    - scanner: vue
      file: frontend/src/overlaySearch.ts
    - scanner: typescript
      file: frontend/src/overlayRecent.ts
    - scanner: vue
      file: frontend/src/overlayRecent.ts
    - scanner: typescript
      file: frontend/src/overlayCommands.ts
    - scanner: vue
      file: frontend/src/overlayCommands.ts
  technology: Vue
description: 'The band and the panel: search of an item, its results and whether the player owns it'
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/overlay/OverlayPanel.vue](../../../../../../frontend/src/components/overlay/OverlayPanel.vue) | [frontend/src/overlayShell.ts](../../../../../../frontend/src/overlayShell.ts) | Opens cards and folds | TypeScript |
| [frontend/src/components/overlay/OverlayPanel.vue](../../../../../../frontend/src/components/overlay/OverlayPanel.vue) | [frontend/src/components/overlay/OverlaySurface.vue](../../../../../../frontend/src/components/overlay/OverlaySurface.vue) | Draws its frame | Vue |
| [frontend/src/overlaySearch.ts](../../../../../../frontend/src/overlaySearch.ts) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Searches items and the catalogue | TypeScript |
| [frontend/src/components/overlay/OverlayResult.vue](../../../../../../frontend/src/components/overlay/OverlayResult.vue) | [frontend/src/itemGroups.ts](../../../../../../frontend/src/itemGroups.ts) | Names the owners of copies | TypeScript |
