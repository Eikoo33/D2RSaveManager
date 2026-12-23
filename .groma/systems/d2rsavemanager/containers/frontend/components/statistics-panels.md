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
    - scanner: vue
      file: frontend/src/components/MercenaryAuras.vue
    - scanner: vue
      file: frontend/src/components/SheetMercenary.vue
    - scanner: vue
      file: frontend/src/components/wearer.css
    - scanner: vue
      file: frontend/src/components/SourcedValue.vue
    - scanner: typescript
      file: frontend/src/statRow.ts
      symbol: STAT_ROW
    - scanner: vue
      file: frontend/src/statRow.ts
  technology: Vue
description: Statistics with their sources, mercenary card and experience
---

The statistics of the character and its mercenary, base and with items, with the detail of each value on hover; the mercenary card with its variant skill; the experience bar; the Auras panel of the Mercenary tab (auras given by its items, levels of a same aura added up). The colours of a source line in a composition (charms, Hellfire Torch, Annihilus, whole set bonus) are shared with the Skills tab.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/SheetMercenary.vue](../../../../../../frontend/src/components/SheetMercenary.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Invokes supplied callback: pick | vue |
| [frontend/src/components/MercenaryAuras.vue](../../../../../../frontend/src/components/MercenaryAuras.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Invokes supplied callback: pick | vue |
