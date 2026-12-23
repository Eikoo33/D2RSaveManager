---
type: C4 Component
title: Skills tab
status: stable
groma:
  id: skills-tab
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/SkillTreesPanel.vue
    - scanner: vue
      file: frontend/src/components/SkillDetails.vue
    - scanner: vue
      file: frontend/src/components/SkillsSummary.vue
    - scanner: typescript
      file: frontend/src/skillKeys.ts
      symbol: skillKey
    - scanner: vue
      file: frontend/src/skillKeys.ts
    - scanner: vue
      file: frontend/src/components/SkillArrows.vue
    - scanner: vue
      file: frontend/src/components/SkillLevel.vue
  technology: Vue
description: Skill trees, out-of-class skills and item skill bonuses of a character
---

The Skills tab of a character sheet, in the item language for game texts: the three trees of the class with their prerequisite arrows, the out-of-class skills and item auras in a frame below them, the summary of item skill bonuses, and the detail of a chosen skill (element, required level, prerequisites, level by weapon set and its composition). Levels follow the displayed weapon set; a level given only by items is marked. The pointer on a level shows its composition in a bubble, without links; a click chooses the skill and opens its detail at the side.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/SkillDetails.vue](../../../../../../frontend/src/components/SkillDetails.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Invokes supplied callback: pick | vue |
| [frontend/src/components/SkillsSummary.vue](../../../../../../frontend/src/components/SkillsSummary.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Invokes supplied callback: pick | vue |
