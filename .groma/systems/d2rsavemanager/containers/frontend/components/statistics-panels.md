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

The statistics of the character and its mercenary, base and with items, with the detail of each value on hover; the mercenary card with its variant skill; the experience bar; the Auras panel of the Mercenary tab (auras given by its items, levels of a same aura added up). The colours of a source line in a composition (charms, Hellfire Torch, Annihilus, whole set bonus) are shared with the Skills tab.
