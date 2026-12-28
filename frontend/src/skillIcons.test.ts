/** @module-tag unit */
import { describe, expect, it } from 'vitest'
import { skillIcon } from './skillIcons'
import chillingArmor from './assets/skills/chillingarmor.png'
import holyFreeze from './assets/skills/holyfreeze.png'
import whirlwind from './assets/skills/whirlwind.png'
import tornado from './assets/skills/tornado.png'
import venom from './assets/skills/venom.png'
import hexBane from './assets/skills/hexbane.png'

/** variant skills of the mercenaries (`skill` column of skills.txt) */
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

describe('icons of the skills', () => {
  it('finds each variant skill by its identifier, in lower case and without spaces', () => {
    expect(skillIcon('Holy Freeze')).toBe(holyFreeze)
    expect(skillIcon('Chilling Armor')).toBe(chillingArmor)
    expect(VARIANT_SKILLS.filter((skill) => !skillIcon(skill))).toEqual([])
  })

  it('finds the skills of the classes: Barbarian, Druid, Assassin, Warlock', () => {
    expect(skillIcon('Whirlwind')).toBe(whirlwind)
    expect(skillIcon('Tornado')).toBe(tornado)
    expect(skillIcon('Venom')).toBe(venom)
    expect(skillIcon('Hex Bane')).toBe(hexBane)
  })

  it('finds nothing for a skill without an image or an empty identifier', () => {
    expect(skillIcon('Not A Skill')).toBeUndefined()
    expect(skillIcon('')).toBeUndefined()
  })
})
