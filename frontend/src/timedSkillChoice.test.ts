/** @module-tag unit */
import { beforeEach, describe, expect, it } from 'vitest'
import type { GameMode } from './api'
import { computed } from 'vue'
import { forgetTimedSkills, switchTimedSkill, timedSkillChoice, timedSkillsParameter } from './timedSkillChoice'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const KEY = 'd2r.timedSkills.rotw.softcore./Anjali'

const QUICKNESS = { skillId: 258, excludes: [267] }
const CLOAK_OF_SHADOWS = { skillId: 264, excludes: [] }
const FADE = { skillId: 267, excludes: [258] }
const chosen = () => timedSkillChoice(SOFTCORE, '/Anjali')

beforeEach(() => localStorage.clear())

describe('active skills chosen for a character', () => {
  it('has none until the user ticks one', () => {
    expect(chosen()).toEqual([])
  })

  it('makes the skills active and inactive one by one', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    expect(chosen()).toEqual([267, 264])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, false)
    expect(chosen()).toEqual([264])
  })

  it('takes away the chosen skills that the new one excludes, and only then', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', QUICKNESS, true)
    expect(chosen()).toEqual([264, 258])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, false)
    expect(chosen()).toEqual([264, 258])
  })

  it('forgets them all at once, for this character only', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    switchTimedSkill(SOFTCORE, '/Anjali', CLOAK_OF_SHADOWS, true)
    switchTimedSkill(SOFTCORE, '/Picsou', FADE, true)
    forgetTimedSkills(SOFTCORE, '/Anjali')
    expect(chosen()).toEqual([])
    expect(timedSkillChoice(SOFTCORE, '/Picsou')).toEqual([267])
  })

  it('tells each change to what already shows the choice', () => {
    const shown = computed(chosen)
    expect(shown.value).toEqual([])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(shown.value).toEqual([267])
    forgetTimedSkills(SOFTCORE, '/Anjali')
    expect(shown.value).toEqual([])
  })

  it('keeps the choice of a character for itself, in the game mode it was made in, under its own browser key', () => {
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(timedSkillChoice(HARDCORE, '/Anjali')).toEqual([])
    expect(timedSkillChoice(SOFTCORE, '/Picsou')).toEqual([])
    expect({ ...localStorage }).toEqual({ [KEY]: '[267]' })
  })

  it.each([
    ['text that is not JSON', '[267'],
    ['a number', '267'],
    ['a skill that is not a number', '[267,"fade"]'],
    ['a skill that is not an integer', '[1.5]'],
  ])('starts again from none when the stored value is malformed: %s', (_, stored) => {
    localStorage.setItem(KEY, stored)
    expect(chosen()).toEqual([])
    switchTimedSkill(SOFTCORE, '/Anjali', FADE, true)
    expect(chosen()).toEqual([267])
  })
})

describe('active skills in the request of the sheet', () => {
  it('are separated by commas, and left out when there is none', () => {
    expect(timedSkillsParameter([149, 138])).toBe('149,138')
    expect(timedSkillsParameter([])).toBeUndefined()
  })
})
