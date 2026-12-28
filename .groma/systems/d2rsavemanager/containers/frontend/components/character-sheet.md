---
type: C4 Component
title: Character sheet
status: stable
groma:
  id: character-sheet
  parent: frontend
  code:
    - scanner: typescript
      file: frontend/src/freeSpace.ts
    - scanner: vue
      file: frontend/src/freeSpace.ts
    - scanner: typescript
      file: frontend/src/sheetCards.ts
      symbol: useSheetCards
    - scanner: vue
      file: frontend/src/sheetCards.ts
    - scanner: typescript
      file: frontend/src/weaponSets.ts
      symbol: weaponSetOptions
    - scanner: vue
      file: frontend/src/weaponSets.ts
    - scanner: vue
      file: frontend/src/components/character-sheet/CharacterDetail.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/SheetCharacter.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/SheetMercenary.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/wearer.css
    - scanner: vue
      file: frontend/src/components/character-sheet/SheetOverview.vue
    - scanner: vue
      file: frontend/src/components/character-sheet/ExperienceBar.vue
  technology: Vue
description: 'The tabs of a character: overview, character, mercenary, skills, quests, items'
---

Opens a character from its card: header, tabs, the item card column on the right, the free space of a mule and the carry conflicts of limited charms.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Loads a character | TypeScript |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/components/QuestsPanel.vue](../../../../../../frontend/src/components/QuestsPanel.vue) | Shows the quests | Vue |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/components/StatsPanel.vue](../../../../../../frontend/src/components/StatsPanel.vue) | Shows the statistics | Vue |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/components/CharacterLayout.vue](../../../../../../frontend/src/components/CharacterLayout.vue) | Draws the layout | Vue |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/components/ItemTooltip.vue](../../../../../../frontend/src/components/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/components/FolderBadge.vue](../../../../../../frontend/src/components/FolderBadge.vue) | Shows the save's folder | Vue |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/collapsedGroups.ts](../../../../../../frontend/src/collapsedGroups.ts) | Collapses item groups | Vue, localStorage |
| [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Follows the lists | Vue reactivity |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Loads a character | TypeScript |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/components/character-sheet/QuestsPanel.vue](../../../../../../frontend/src/components/character-sheet/QuestsPanel.vue) | Shows the quests | Vue |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/components/character-sheet/statistics/StatsPanel.vue](../../../../../../frontend/src/components/character-sheet/statistics/StatsPanel.vue) | Shows the statistics | Vue |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/components/common/item-layout/CharacterLayout.vue](../../../../../../frontend/src/components/common/item-layout/CharacterLayout.vue) | Draws the layout | Vue |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/components/common/item-card/ItemTooltip.vue](../../../../../../frontend/src/components/common/item-card/ItemTooltip.vue) | Shows the item card | Vue |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/components/common/owner/FolderBadge.vue](../../../../../../frontend/src/components/common/owner/FolderBadge.vue) | Shows the save's folder | Vue |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/collapsedGroups.ts](../../../../../../frontend/src/collapsedGroups.ts) | Collapses item groups | Vue, localStorage |
| [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | [frontend/src/favourites.ts](../../../../../../frontend/src/favourites.ts) | Follows the lists | Vue reactivity |
