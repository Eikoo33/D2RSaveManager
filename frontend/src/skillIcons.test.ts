import { describe, expect, it } from 'vitest'
import { skillIcon } from './skillIcons'
import chillingArmor from './assets/skills/chillingarmor.png'
import holyFreeze from './assets/skills/holyfreeze.png'
import whirlwind from './assets/skills/whirlwind.png'
import tornado from './assets/skills/tornado.png'
import venom from './assets/skills/venom.png'
import hexBane from './assets/skills/hexbane.png'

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

  it('trouve les compétences des classes : Barbare, Druide, Assassin, Warlock', () => {
    expect(skillIcon('Whirlwind')).toBe(whirlwind)
    expect(skillIcon('Tornado')).toBe(tornado)
    expect(skillIcon('Venom')).toBe(venom)
    expect(skillIcon('Hex Bane')).toBe(hexBane)
  })

  it('ne trouve rien pour une compétence sans image ou un identifiant vide', () => {
    expect(skillIcon('Not A Skill')).toBeUndefined()
    expect(skillIcon('')).toBeUndefined()
  })
})
