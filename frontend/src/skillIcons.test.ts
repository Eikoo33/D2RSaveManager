import { describe, expect, it } from 'vitest'
import { skillIcon } from './skillIcons'
import chillingArmor from './assets/skills/chillingarmor.png'
import holyFreeze from './assets/skills/holyfreeze.png'

/** compétences de variante des mercenaires (colonne `skill` de skills.txt) */
const VARIANT_SKILLS = [
  'Cold Arrow',
  'Fire Arrow',
  'Blessed Aim',
  'Defiance',
  'Holy Freeze',
  'Might',
  'Prayer',
  'Thorns',
  'Chilling Armor',
  'Fire Ball',
  'Lightning',
  'Iron Skin',
  'Stun',
]

describe('icônes des compétences', () => {
  it('trouve chaque compétence de variante par son identifiant, en minuscules et sans espaces', () => {
    expect(skillIcon('Holy Freeze')).toBe(holyFreeze)
    expect(skillIcon('Chilling Armor')).toBe(chillingArmor)
    expect(VARIANT_SKILLS.filter((skill) => !skillIcon(skill))).toEqual([])
  })

  it('ne trouve rien pour une compétence sans image ou un identifiant vide', () => {
    expect(skillIcon('Jab')).toBeUndefined()
    expect(skillIcon('')).toBeUndefined()
  })
})
