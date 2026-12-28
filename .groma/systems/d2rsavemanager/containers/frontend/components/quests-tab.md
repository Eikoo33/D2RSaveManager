---
type: C4 Component
title: Quests tab
status: stable
groma:
  id: quests-tab
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/questIcons.ts
      symbol: questIcon
    - scanner: vue
      file: frontend/src/questIcons.ts
    - scanner: vue
      file: frontend/src/components/character-sheet/QuestsPanel.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/QuestDetails.vue
  technology: Vue
description: Quests and waypoints by difficulty
---

The Quests and Waypoints tab: grids by act for Normal, Nightmare and Hell with the quest icons, the summary of rewards to collect and unfinished quests, the detail of a quest and the legend. Hidden for mules.
