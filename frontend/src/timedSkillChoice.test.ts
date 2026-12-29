/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { GameMode, TimedSkillOption } from './api'
import { computed } from 'vue'
import {
  forgetTimedSkills,
  switchTimedSkill,
  timedSkillChoice,
  timedSkillGroups,
  timedSkillsParameter,
} from './timedSkillChoice'
import {
  CHILLING_ARMOR,
  ENCHANT,
  FERAL_RAGE,
  FORTITUDE_ARMOR,
  FROZEN_ARMOR,
  MAUL,
  SHIVER_ARMOR,
  bothSources,
  WEREBEAR,
  WEREWOLF,
} from './timedSkills.fixture'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const KEY = 'd2r.timedSkills.rotw.softcore./Anjali'

const QUICKNESS = { id: '258', excludes: ['267'] }
const CLOAK_OF_SHADOWS = { id: '264', excludes: [] }
const FADE = { id: '267', excludes: ['258'] }
const chosen = () => timedSkillChoice(SOFTCORE, '/Anjali')

beforeEach(() => localStorage.clear())

describe('active skills chosen for a character', () => {
  it('has none until the user ticks one', () => {
    expect(chosen()).toEqual([])
  })

  it('makes the skills active and inactive one by one', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    expect(chosen()).toEqual(['267', '264'])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, false)
    expect(chosen()).toEqual(['264'])
  })

  it('takes away the chosen skills that the new one excludes, and only then', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', QUICKNESS, true)
    expect(chosen()).toEqual(['264', '258'])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, false)
    expect(chosen()).toEqual(['264', '258'])
  })

  it('forgets them all at once, for this character only', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    switchTimedSkill(SOFTCORE, '/Picsou', FADE, true)
    forgetTimedSkills(SOFTCORE, '/Anjali')
    expect(chosen()).toEqual([])
    expect(timedSkillChoice(SOFTCORE, '/Picsou')).toEqual(['267'])
  })

  it('tells each change to what already shows the choice', () => {
    const shown = computed(chosen)
    expect(shown.value).toEqual([])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(shown.value).toEqual(['267'])
    forgetTimedSkills(SOFTCORE, '/Anjali')
    expect(shown.value).toEqual([])
  })

  it('keeps the choice of a character for itself, in the game mode it was made in, under its own browser key', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(timedSkillChoice(HARDCORE, '/Anjali')).toEqual([])
    expect(timedSkillChoice(SOFTCORE, '/Picsou')).toEqual([])
    expect({ ...localStorage }).toEqual({ [KEY]: '["267"]' })
  })

  it('keeps the skills that the items of the mercenary cast apart from those of the character', () => {
    const FADE_CAST = { id: '267i', excludes: [] }
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', FADE_CAST, true, 'mercenaryTimedSkills')
    expect(chosen()).toEqual(['267'])
    expect(timedSkillChoice(SOFTCORE, '/Anjali', 'mercenaryTimedSkills')).toEqual(['267i'])
    expect(localStorage.getItem('d2r.mercenaryTimedSkills.rotw.softcore./Anjali')).toBe('["267i"]')
    forgetTimedSkills(SOFTCORE, '/Anjali')
    expect(timedSkillChoice(SOFTCORE, '/Anjali', 'mercenaryTimedSkills')).toEqual(['267i'])
  })

  it('reads the numbers of an older choice as the skills of the character', () => {
    localStorage.setItem(KEY, '[264,267]')
    expect(chosen()).toEqual(['264', '267'])
    switchTimedSkill(SOFTCORE, '/Anjali', { id: '267i', excludes: ['258', '267'] }, true)
    expect(localStorage.getItem(KEY)).toBe('["264","267i"]')
  })

  it.each([
    ['text that is not JSON', '[267'],
    ['a number', '267'],
    ['a skill that is not an identifier', '[267,"fade"]'],
    ['a number that is not an integer', '[1.5]'],
  ])('starts again from none when the stored value is malformed: %s', (_, stored) => {
    localStorage.setItem(KEY, stored)
    expect(chosen()).toEqual([])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(chosen()).toEqual(['267'])
  })
})

describe('active skills in the request of the sheet', () => {
  it('are separated by commas, and left out when there is none', () => {
    expect(timedSkillsParameter(['149', '60i'])).toBe('149,60i')
    expect(timedSkillsParameter([])).toBeUndefined()
  })
})

describe('groups of the skills that exclude each other', () => {
  /** names of each group; the skills that ask for one follow it, after a colon */
  const groups = (...options: TimedSkillOption[]) =>
    timedSkillGroups(options).map((group) =>
      group.map(({ option, dependents }) => [option, ...dependents].map((o) => o.name).join(': ')),
    )

  it('holds each skill once, a skill without exclusion being alone, in the order of the list', () => {
    expect(groups(FROZEN_ARMOR, SHIVER_ARMOR, ENCHANT, CHILLING_ARMOR)).toEqual([
      ['Frozen Armor', 'Shiver Armor', 'Chilling Armor'],
      ['Enchant'],
    ])
    expect(groups()).toEqual([])
  })

  it('puts the skill of an item right after the same one of the character, wherever it is in the list', () => {
    const [own, item] = bothSources(FROZEN_ARMOR, { ...FORTITUDE_ARMOR, id: '40i', skillId: 40 })
    const chilling = { ...CHILLING_ARMOR, excludes: ['40', '50', '40i'] }
    const [group] = timedSkillGroups([own!, { ...SHIVER_ARMOR, excludes: ['40', '60', '40i'] }, chilling, item!])
    expect(group!.map(({ option }) => option.id)).toEqual(['40', '40i', '50', '60'])
  })

  it('puts a skill that asks for a shape under this shape, not in the group', () => {
    expect(groups(WEREWOLF, WEREBEAR, FERAL_RAGE, MAUL)).toEqual([['Werewolf: Feral Rage', 'Werebear: Maul']])
    expect(groups(WEREWOLF, { ...FERAL_RAGE, excludes: [] })).toEqual([['Werewolf: Feral Rage']])
  })
})
