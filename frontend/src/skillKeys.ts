import type { ItemSkillLine, SkillCell } from './api'

/**
 * clé du choix d'une compétence de l'onglet Compétences (`SkillTreesPanel`, `CharacterDetail`) : une même compétence
 * peut être à la fois dans un arbre, donnée par les objets et aura d'un objet, chacune choisie à part
 */
export const skillKey = (s: SkillCell | ItemSkillLine) =>
  'base' in s ? `tree-${s.id}` : `${s.aura ? 'aura' : 'item'}-${s.id}`
