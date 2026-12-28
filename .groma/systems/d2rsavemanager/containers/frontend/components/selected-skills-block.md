---
type: C4 Component
title: Selected skills block
status: stable
groma:
  id: selected-skills-block
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/SelectedSkills.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/SelectedSkillCard.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/SkillMenu.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/statistics/SkillPicture.vue
    - scanner: typescript
      file: frontend/src/skillChoice.ts
    - scanner: vue
      file: frontend/src/skillChoice.ts
    - scanner: typescript
      file: frontend/src/skillCards.ts
    - scanner: vue
      file: frontend/src/skillCards.ts
  technology: Vue, TypeScript
description: Skills of the two buttons of a character, and skills of its mercenary, with their values
---

The block Skills of the Character and Mercenary tabs. One card per button, or one per kind of skill for a mercenary, shows the icon, the level, the attack rating and the damage of the skill. A click on a card opens the menu of the skills that the button accepts, by tree.

The browser remembers the choices for each character. A link gives the buttons back to the skills of the save. The backend computes the values again after each choice.

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/character-sheet/statistics/SelectedSkills.vue](../../../../../../frontend/src/components/character-sheet/statistics/SelectedSkills.vue) | [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | Invokes supplied callbacks: choose, pick, reset, shape | vue |
| [frontend/src/components/character-sheet/statistics/SkillMenu.vue](../../../../../../frontend/src/components/character-sheet/statistics/SkillMenu.vue) | [frontend/src/dropdown.ts](../../../../../../frontend/src/dropdown.ts) | Invokes supplied callback: escape | vue |
