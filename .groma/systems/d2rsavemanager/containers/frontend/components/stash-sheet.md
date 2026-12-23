---
type: C4 Component
title: Stash sheet
status: stable
groma:
  id: stash-sheet
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/StashDetail.vue
    - scanner: vue
      file: frontend/src/components/StashGrids.vue
    - scanner: vue
      file: frontend/src/components/StashOverview.vue
    - scanner: vue
      file: frontend/src/components/StashStacks.vue
    - scanner: vue
      file: frontend/src/components/StashTabs.vue
  technology: Vue
description: Tabs of a shared stash
---

The tabs of a shared stash as in the game, with the Runes, Gems and Materials tabs of Reign of the Warlock and their quantities.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/StashDetail.vue](../../../../../../frontend/src/components/StashDetail.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Loads a shared stash | TypeScript |
| [frontend/src/components/StashDetail.vue](../../../../../../frontend/src/components/StashDetail.vue) | [frontend/src/components/ItemGrid.vue](../../../../../../frontend/src/components/ItemGrid.vue) | Draws the tabs | Vue |
| [frontend/src/components/StashDetail.vue](../../../../../../frontend/src/components/StashDetail.vue) | [frontend/src/collapsedGroups.ts](../../../../../../frontend/src/collapsedGroups.ts) | Collapses item groups | Vue, localStorage |
| [frontend/src/components/StashDetail.vue](../../../../../../frontend/src/components/StashDetail.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Follows the lists | Vue reactivity |

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/StashTabs.vue](../../../../../../frontend/src/components/StashTabs.vue) | [frontend/src/components/OwnerPanel.vue](../../../../../../frontend/src/components/OwnerPanel.vue) | Invokes supplied callback: drop | vue |
| [frontend/src/components/StashTabs.vue](../../../../../../frontend/src/components/StashTabs.vue) | [frontend/src/selection.ts](../../../../../../frontend/src/selection.ts) | Invokes supplied callback: select | vue |
