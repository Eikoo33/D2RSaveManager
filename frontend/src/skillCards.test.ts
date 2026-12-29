/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { SkillButtons, Status } from './api'
import { ATTACK, MIGHT, skillButton, SMITE, usableSkill } from './selectedSkills.fixture'
import { characterSkillCards } from './skillCards'
import { store } from './store'

const THROW = usableSkill(2, 'Throw', { level: null, base: 0, cell: null })
const TELEPORT = usableSkill(54, 'Teleport', { base: 0, cell: null })
const ZEAL = usableSkill(106, 'Zeal', { base: 20, level: 20, cell: { tree: 1, row: 4, column: 2 } })
const CHARGE = usableSkill(107, 'Charge', { base: 1, level: 1, cell: { tree: 1, row: 4, column: 1 } })
const TREES = ['Combat Skills', 'Offensive Auras', 'Defensive Auras']
const BUTTONS: SkillButtons = {
  // not in the order of the menu
  usable: [TELEPORT, ATTACK, MIGHT, ZEAL, CHARGE, SMITE, THROW],
  left: skillButton(97),
  right: skillButton(98),
  auras: [],
}

beforeEach(() => {
  store.status = { language: 'fr', itemLanguage: 'en' } as Status
})

describe('cards of the buttons of a character', () => {
  it('offer Attack and the throws, each tree in the order of its cells, then the skills of the items', () => {
    const [left, right] = characterSkillCards(BUTTONS, 0, TREES)
    const combat = [
      { name: null, skills: [ATTACK, THROW] },
      { name: 'Combat Skills', skills: [SMITE, CHARGE, ZEAL] },
    ]
    const items = { name: 'Skills from items', skills: [TELEPORT] }
    expect(left!.groups).toEqual([...combat, items])
    expect(right!.groups).toEqual([...combat, { name: 'Offensive Auras', skills: [MIGHT] }, items])
  })

  it('say what the number after the level is: the points invested', () => {
    const [left, right] = characterSkillCards(BUTTONS, 1, TREES)
    expect([left!.baseHint, right!.baseHint]).toEqual(['1 point investi', '12 points investis'])
  })
})
