---
type: C4 Component
title: Characters view
status: stable
groma:
  id: characters-view
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/characters/CharactersView.vue
    - scanner: vue
      file: frontend/src/components/characters/CharacterCard.vue
    - scanner: vue
      file: frontend/src/components/characters/FolderSidebar.vue
    - scanner: vue
      file: frontend/src/components/characters/SizeSelect.vue
    - scanner: typescript
      file: frontend/src/characterName.ts
      symbol: nameSize
    - scanner: vue
      file: frontend/src/characterName.ts
  technology: Vue
description: Character and stash cards, folders and filters
---

The Characters tab: the folder sidebar (active saves, played characters, mules, shared stashes, archive folders, drag and drop to archive), the cards with their filters and sorting, and the free-space filter of mules. A character card is its own component, CharacterCard, reused read-only by the Restore sub-tab of the Backups tab.

## Relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | [frontend/src/components/CharacterDetail.vue](../../../../../../frontend/src/components/CharacterDetail.vue) | Opens a character | Vue |
| [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | [frontend/src/components/StashDetail.vue](../../../../../../frontend/src/components/StashDetail.vue) | Opens a shared stash | Vue |
| [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Lists characters and stashes | TypeScript |
| [frontend/src/components/CharactersView.vue](../../../../../../frontend/src/components/CharactersView.vue) | [frontend/src/components/FolderBadge.vue](../../../../../../frontend/src/components/FolderBadge.vue) | Shows the save's folder | Vue |
| [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | [frontend/src/components/character-sheet/CharacterDetail.vue](../../../../../../frontend/src/components/character-sheet/CharacterDetail.vue) | Opens a character | Vue |
| [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | [frontend/src/components/stash/StashDetail.vue](../../../../../../frontend/src/components/stash/StashDetail.vue) | Opens a shared stash | Vue |
| [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | [frontend/src/api.ts](../../../../../../frontend/src/api.ts) | Lists characters and stashes | TypeScript |
| [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | [frontend/src/components/common/owner/FolderBadge.vue](../../../../../../frontend/src/components/common/owner/FolderBadge.vue) | Shows the save's folder | Vue |
