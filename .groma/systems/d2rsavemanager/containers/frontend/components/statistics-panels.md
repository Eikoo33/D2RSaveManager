---
type: C4 Component
title: Statistics and mercenary panels
status: stable
groma:
  id: statistics-panels
  parent: frontend
  code:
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
      file: frontend/src/components/character-sheet/statistics/StatsPanel.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/AdvancedStats.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/AuraChoice.vue
    - scanner: typescript
      file: frontend/src/auraChoice.ts
    - scanner: vue
      file: frontend/src/auraChoice.ts
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/SourcedValue.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/StatSources.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/MercenaryCard.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/MercenaryAuras.vue
    - scanner: typescript
      file: frontend/src/damageText.ts
    - scanner: vue
      file: frontend/src/damageText.ts
    - scanner: typescript
      file: frontend/src/storedChoice.ts
    - scanner: vue
      file: frontend/src/storedChoice.ts
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/ChoiceList.vue
    - scanner: typescript
      file: frontend/src/timedSkillChoice.ts
    - scanner: vue
      file: frontend/src/timedSkillChoice.ts
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/TimedSkillChoice.vue
  technology: Vue
description: Statistics with their sources, mercenary card and experience
---

The statistics of the character and its mercenary, base and with items, with the detail of each value on hover; the mercenary card with its variant skill; the experience bar; the Auras panel of the Mercenary tab (auras given by its items, levels of a same aura added up). The colours of a source line in a composition (charms, Hellfire Torch, Annihilus, whole set bonus) are shared with the Skills tab.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/character-sheet/statistics/ChoiceList.vue](../../../../../../frontend/src/components/character-sheet/statistics/ChoiceList.vue) | [frontend/src/components/character-sheet/statistics/AuraChoice.vue](../../../../../../frontend/src/components/character-sheet/statistics/AuraChoice.vue) | Invokes supplied callback: switch | vue |
| [frontend/src/components/character-sheet/statistics/ChoiceList.vue](../../../../../../frontend/src/components/character-sheet/statistics/ChoiceList.vue) | [frontend/src/components/character-sheet/statistics/TimedSkillChoice.vue](../../../../../../frontend/src/components/character-sheet/statistics/TimedSkillChoice.vue) | Invokes supplied callback: switch | vue |
| [frontend/src/components/character-sheet/MercenaryAuras.vue](../../../../../../frontend/src/components/character-sheet/MercenaryAuras.vue) | [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | Invokes supplied callback: pick | vue |
| [frontend/src/components/character-sheet/statistics/AuraChoice.vue](../../../../../../frontend/src/components/character-sheet/statistics/AuraChoice.vue) | [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | Invokes supplied callback: change | vue |
| [frontend/src/components/character-sheet/statistics/TimedSkillChoice.vue](../../../../../../frontend/src/components/character-sheet/statistics/TimedSkillChoice.vue) | [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | Invokes supplied callback: change | vue |
