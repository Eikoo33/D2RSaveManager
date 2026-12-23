import type { ItemSkillLine, SkillCell } from './api'

/**
 * key of the choice of a skill in the Skills tab (`SkillTreesPanel`, `CharacterDetail`): the same skill can be at once
 * in a tree, given by the items and the aura of an item, each one chosen on its own
 */
export const skillKey = (s: SkillCell | ItemSkillLine) =>
  'base' in s ? `tree-${s.id}` : `${s.aura ? 'aura' : 'item'}-${s.id}`
