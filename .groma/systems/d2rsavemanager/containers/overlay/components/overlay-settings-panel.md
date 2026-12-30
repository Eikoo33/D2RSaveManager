---
type: C4 Component
title: Overlay settings
status: stable
groma:
  id: overlay-settings-panel
  parent: overlay
  code:
    - scanner: vue
      file: frontend/src/components/overlay/OverlaySettings.vue
    - scanner: vue
      file: frontend/src/components/overlay/OverlayShortcut.vue
    - scanner: typescript
      file: frontend/src/overlayShortcut.ts
    - scanner: vue
      file: frontend/src/overlayShortcut.ts
  technology: Vue
description: The settings of the overlay, its shortcut included, in the place of the search
---

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/overlay/OverlayShortcut.vue](../../../../../../frontend/src/components/overlay/OverlayShortcut.vue) | [frontend/src/overlayShell.ts](../../../../../../frontend/src/overlayShell.ts) | Tries a shortcut | TypeScript |
| [frontend/src/components/overlay/OverlaySettings.vue](../../../../../../frontend/src/components/overlay/OverlaySettings.vue) | [frontend/src/components/overlay/OverlaySurface.vue](../../../../../../frontend/src/components/overlay/OverlaySurface.vue) | Draws its frame | Vue |
| [frontend/src/components/overlay/OverlaySettings.vue](../../../../../../frontend/src/components/overlay/OverlaySettings.vue) | [frontend/src/config.ts](../../../../../../frontend/src/config.ts) | Saves the settings | TypeScript |
