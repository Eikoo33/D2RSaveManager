---
type: C4 Component
title: Statistics and mercenary panels
status: stable
groma:
  id: statistics-panels
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/StatsPanel.vue
    - scanner: vue
      file: frontend/src/components/StatSources.vue
    - scanner: vue
      file: frontend/src/components/MercenaryCard.vue
    - scanner: vue
      file: frontend/src/components/ExperienceBar.vue
    - scanner: typescript
      file: frontend/src/skillIcons.ts
      symbol: skillIcon
    - scanner: vue
      file: frontend/src/skillIcons.ts
    - scanner: typescript
      file: frontend/src/charmTones.ts
    - scanner: vue
      file: frontend/src/charmTones.ts
  technology: Vue
description: Statistics with their sources, mercenary card and experience
---

The statistics of the character and its mercenary, base and with items, with the detail of each value on hover; the mercenary card with its variant skill; the experience bar. The colours of a source line in a composition (charms, Hellfire Torch, Annihilus, whole set bonus) are shared with the Skills tab.
