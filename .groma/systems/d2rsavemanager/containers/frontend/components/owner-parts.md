---
type: C4 Component
title: Owner parts
status: stable
groma:
  id: owner-parts
  parent: frontend
  code:
    - scanner: vue
      file: frontend/src/components/common/owner/OwnerLink.vue
    - scanner: vue
      file: frontend/src/components/common/owner/CharacterRow.vue
    - scanner: vue
      file: frontend/src/components/common/owner/GoldLine.vue
    - scanner: vue
      file: frontend/src/components/common/owner/HardcoreBanner.vue
    - scanner: vue
      file: frontend/src/components/common/owner/HomonymBadge.vue
    - scanner: vue
      file: frontend/src/components/common/owner/MoveMenu.vue
  technology: Vue
description: 'What the views show of an owner: its row, the link to its sheet, its gold and its marks'
---

## Derived relationships

| Source | Target | Description | Technology |
| --- | --- | --- | --- |
| [frontend/src/components/common/owner/MoveMenu.vue](../../../../../../frontend/src/components/common/owner/MoveMenu.vue) | [frontend/src/components/characters/CharactersView.vue](../../../../../../frontend/src/components/characters/CharactersView.vue) | Invokes supplied callback: moved | vue |
