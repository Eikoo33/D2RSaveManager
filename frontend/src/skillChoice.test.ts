/** @module-tag unit */
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import type { GameMode } from './api'
import {
  backToSavedSkills,
  chooseMercenarySkill,
  chooseShape,
  chooseSkill,
  hasChosenSkills,
  skillChoice,
  switchHolyShield,
} from './skillChoice'

const SOFTCORE: GameMode = { gameKind: 'rotw', hardcore: false }
const HARDCORE: GameMode = { gameKind: 'rotw', hardcore: true }
const EXPANSION: GameMode = { gameKind: 'expansion', hardcore: false }
const KEY = 'd2r.skills.rotw.softcore./Qarom'

const ATTACK = 0
const SMITE = 97
const MIGHT = 98
const FIRE_BOLT = 36
const FIRE_BALL = 47
const chosen = () => skillChoice(SOFTCORE, '/Qarom')
const stored = () => localStorage.getItem(KEY)

beforeEach(() => localStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('skills chosen for a character', () => {
  it('is empty until the user changes something: the buttons follow the save', () => {
    expect(chosen()).toEqual({})
  })

  it('keeps only the buttons that the user changed', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'rightSkill1', MIGHT, ATTACK)
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill2', SMITE, ATTACK)
    expect(chosen()).toEqual({ rightSkill1: MIGHT, leftSkill2: SMITE })
    expect(stored()).toBe('{"rightSkill1":98,"leftSkill2":97}')
  })

  it('keeps Attack like any other skill', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', ATTACK, SMITE)
    expect(chosen()).toEqual({ leftSkill1: ATTACK })
  })

  it('leaves a button to the save when the skill of the save is chosen again', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', SMITE, ATTACK)
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', ATTACK, ATTACK)
    expect(stored()).toBe('{}')
  })

  it('keeps the shape chosen, the last one', () => {
    chooseShape(SOFTCORE, '/Qarom', 'werebear')
    chooseShape(SOFTCORE, '/Qarom', 'werewolf')
    expect(chosen()).toEqual({ shape: 'werewolf' })
  })

  it('keeps Holy Shield while it is ticked', () => {
    switchHolyShield(SOFTCORE, '/Qarom', true)
    expect(chosen()).toEqual({ holyShield: true })
    switchHolyShield(SOFTCORE, '/Qarom', false)
    expect(stored()).toBe('{}')
  })

  it('keeps the skill of the mercenary, until the default one is chosen again', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', SMITE, ATTACK)
    chooseMercenarySkill(SOFTCORE, '/Qarom', FIRE_BALL, FIRE_BOLT)
    expect(chosen()).toEqual({ leftSkill1: SMITE, mercenarySkill: FIRE_BALL })
    chooseMercenarySkill(SOFTCORE, '/Qarom', FIRE_BOLT, FIRE_BOLT)
    expect(chosen()).toEqual({ leftSkill1: SMITE })
  })

  it('keeps the choice of a character for itself, in the game mode it was made in only', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', SMITE, ATTACK)
    expect(skillChoice(SOFTCORE, 'Archive/Qarom')).toEqual({})
    expect(skillChoice(HARDCORE, '/Qarom')).toEqual({})
    expect(skillChoice(EXPANSION, '/Qarom')).toEqual({})
  })

  it.each([
    ['text that is not JSON', '{leftSkill1'],
    ['null', 'null'],
    ['a text', '"smite"'],
    ['a skill that is not a number', '{"leftSkill1":"smite"}'],
    ['a skill that is not an integer', '{"rightSkill2":1.5}'],
    ['a skill of the mercenary that is not a number', '{"leftSkill1":97,"mercenarySkill":"jab"}'],
    ['a shape that does not exist', '{"leftSkill1":97,"shape":"cat"}'],
    ['a Holy Shield that is neither on nor off', '{"holyShield":"yes"}'],
  ])('starts again from the save when the stored value is malformed: %s', (_, value) => {
    localStorage.setItem(KEY, value)
    expect(chosen()).toEqual({})
    chooseSkill(SOFTCORE, '/Qarom', 'rightSkill1', MIGHT, ATTACK)
    expect(chosen()).toEqual({ rightSkill1: MIGHT })
  })

  it('reads its own fields only: nothing else goes into the request of the sheet', () => {
    localStorage.setItem(KEY, '{"rightSkill1":98,"name":"Eikar"}')
    expect(chosen()).toEqual({ rightSkill1: MIGHT })
  })

  it('has the default choice when the storage of the browser cannot be read', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('storage refused')
      },
    })
    expect(chosen()).toEqual({})
  })
})

describe('back to the skills of the game', () => {
  it('forgets the chosen buttons of both weapon sets, and keeps the shape, Holy Shield and the mercenary', () => {
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill1', SMITE, ATTACK)
    chooseSkill(SOFTCORE, '/Qarom', 'rightSkill1', MIGHT, ATTACK)
    chooseSkill(SOFTCORE, '/Qarom', 'leftSkill2', SMITE, ATTACK)
    chooseSkill(SOFTCORE, '/Qarom', 'rightSkill2', MIGHT, ATTACK)
    chooseShape(SOFTCORE, '/Qarom', 'werebear')
    switchHolyShield(SOFTCORE, '/Qarom', true)
    chooseMercenarySkill(SOFTCORE, '/Qarom', FIRE_BALL, FIRE_BOLT)
    backToSavedSkills(SOFTCORE, '/Qarom')
    expect(chosen()).toEqual({ shape: 'werebear', holyShield: true, mercenarySkill: FIRE_BALL })
  })

  it('has something to forget only when a button was changed, Attack included', () => {
    expect(hasChosenSkills({})).toBe(false)
    expect(hasChosenSkills({ shape: 'werebear', holyShield: true, mercenarySkill: FIRE_BALL })).toBe(false)
    expect(hasChosenSkills({ rightSkill2: ATTACK })).toBe(true)
  })
})
