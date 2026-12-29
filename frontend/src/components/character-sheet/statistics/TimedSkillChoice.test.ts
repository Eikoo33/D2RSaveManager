/** @module-tag component */
import { mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it } from 'vitest'
import type { GameMode, Status, TimedSkillOption } from '../../../api'
import { store } from '../../../store'
import { switchTimedSkill, timedSkillChoice } from '../../../timedSkillChoice'
import { BATTLE_ORDERS, CONCENTRATE, FERAL_RAGE, SHOUT, WEREBEAR, WEREWOLF } from '../../../timedSkills.fixture'
import TimedSkillChoice from './TimedSkillChoice.vue'

const MODE: GameMode = { gameKind: 'rotw', hardcore: false }
const BARBARIAN = [SHOUT, CONCENTRATE, BATTLE_ORDERS]
const DRUID = [WEREWOLF, WEREBEAR, FERAL_RAGE]

const block = (options: TimedSkillOption[], over: Record<string, unknown> = {}) =>
  mount(TimedSkillChoice, { props: { options, mode: MODE, characterId: '/Picsou', weaponSet: 0, ...over } })
type W = ReturnType<typeof block>
/** lines drawn: the text of each one, `[x]` in front when it is ticked */
const lines = (w: W) =>
  w.findAll('label').map((label) => {
    const { checked } = label.get<HTMLInputElement>('input[type="checkbox"]').element
    return `${checked ? '[x]' : '[ ]'} ${label.text().replace(/\s+/g, ' ')}`
  })
const tick = (w: W, name: string, on = true) =>
  w
    .findAll('label')
    .find((label) => label.text().startsWith(name))!
    .get('input')
    .setValue(on)
const chosen = () => timedSkillChoice(MODE, '/Picsou')
/** an option as the backend gives it back once chosen */
const asked = (option: TimedSkillOption, active: boolean) => ({ ...option, chosen: true, active })

beforeEach(() => {
  localStorage.clear()
  store.status = { language: 'en' } as Status
})

describe('choice of the active skills', () => {
  it('draws nothing without a skill to choose', () => {
    expect(block([]).find('*').exists()).toBe(false)
  })

  it('has a box per skill, none ticked at first, and tells the weapon set that gives the level when it is not shown', async () => {
    const w = block(BARBARIAN)
    expect(w.get('legend').text()).toBe('Active skills')
    expect(w.get('legend').attributes('title')).toBe(
      'The save does not tell which skills are active. Tick the ones to count.',
    )
    expect(lines(w)).toEqual([
      '[ ] Shout · lvl 13 (weapon set II)',
      '[ ] Concentrate · lvl 8 (weapon set II)',
      '[ ] Battle Orders · lvl 32 (weapon set II)',
    ])
    expect(w.findAll('input:disabled')).toHaveLength(0)
    await w.setProps({ weaponSet: 1 })
    expect(lines(w)[0]).toBe('[ ] Shout · lvl 13')
  })

  it('remembers each tick for the character, and tells it to the parent', async () => {
    const w = block(BARBARIAN)
    await tick(w, 'Battle Orders')
    await tick(w, 'Shout')
    expect(lines(w).map((l) => l.slice(0, 7))).toEqual(['[x] Sho', '[ ] Con', '[x] Bat'])
    expect(chosen()).toEqual([149, 138])
    await tick(w, 'Battle Orders', false)
    expect(chosen()).toEqual([138])
    expect(w.emitted('change')).toHaveLength(3)
  })

  it('unticks at once the skills that the new one excludes', async () => {
    const w = block(DRUID)
    await tick(w, 'Werewolf')
    await tick(w, 'Feral Rage')
    expect(lines(w).map((l) => l.slice(0, 8))).toEqual(['[x] Were', '[ ] Were', '[x] Fera'])
    await tick(w, 'Werebear')
    expect(lines(w).map((l) => l.slice(0, 8))).toEqual(['[ ] Were', '[x] Were', '[ ] Fera'])
  })

  it('reads the choice again when the character, the mode or the skills offered change', async () => {
    switchTimedSkill(MODE, '/Eikar', SHOUT, true)
    const w = block([SHOUT])
    await w.setProps({ characterId: '/Eikar' })
    expect(lines(w)[0]).toMatch(/^\[x\]/)
    await w.setProps({ mode: { ...MODE, hardcore: true } })
    expect(lines(w)[0]).toMatch(/^\[ \]/)
    // written by another part of the page
    switchTimedSkill({ ...MODE, hardcore: true }, '/Eikar', SHOUT, true)
    await w.setProps({ options: [{ ...SHOUT }] })
    expect(lines(w)[0]).toMatch(/^\[x\]/)
    expect(w.emitted('change')).toBeUndefined()
  })

  describe('chosen skill that does not count', () => {
    /** reasons of the lines that are dimmed */
    const dimmed = (w: W) => w.findAll('.inactive').map((l) => l.get('.reason').text())
    const choose = (...options: TimedSkillOption[]) => options.forEach((o) => switchTimedSkill(MODE, '/Picsou', o, true))

    it('stays ticked, dimmed, and names the shape that it needs', () => {
      choose(FERAL_RAGE)
      const w = block([WEREWOLF, WEREBEAR, asked(FERAL_RAGE, false)])
      expect(lines(w)[2]).toBe('[x] Feral Rage · lvl 7 Needs Werewolf active')
      expect(dimmed(w)).toEqual(['Needs Werewolf active'])
    })

    it('is a line like the others once its shape is active', () => {
      choose(WEREWOLF, FERAL_RAGE)
      expect(dimmed(block([asked(WEREWOLF, true), WEREBEAR, asked(FERAL_RAGE, true)]))).toEqual([])
    })

    it('names the chosen skill that counts in its place', () => {
      localStorage.setItem('d2r.timedSkills.rotw.softcore./Picsou', '[223,228]')
      const w = block([asked(WEREWOLF, true), asked(WEREBEAR, false), FERAL_RAGE])
      expect(dimmed(w)).toEqual(['Cannot be active with Werewolf'])
    })

    it('names the skill in its place, not its shape, when its shape is active', () => {
      choose(WEREWOLF, FERAL_RAGE)
      const rage = { ...FERAL_RAGE, excludes: [228, 138] }
      const w = block([asked(WEREWOLF, true), WEREBEAR, asked(SHOUT, true), asked(rage, false)])
      expect(dimmed(w)).toEqual(['Cannot be active with Shout'])
    })

    it('is no longer dimmed as soon as it is unticked, before the answer', async () => {
      choose(FERAL_RAGE)
      const w = block([WEREWOLF, WEREBEAR, asked(FERAL_RAGE, false)])
      await tick(w, 'Feral Rage', false)
      expect(dimmed(w)).toEqual([])
    })
  })

  it('has only the skills that reach the mercenary in its tab, under the title that says whose they are', () => {
    const w = block(BARBARIAN, { mercenary: true })
    expect(w.get('legend').text()).toBe('Active skills of the character')
    expect(lines(w).map((l) => l.slice(0, 7))).toEqual(['[ ] Sho', '[ ] Bat'])
    expect(block(DRUID, { mercenary: true }).find('*').exists()).toBe(false)
  })

  it('writes its words in the language of the interface, and the names as received', () => {
    store.status = { language: 'fr', itemLanguage: 'en' } as Status
    switchTimedSkill(MODE, '/Picsou', FERAL_RAGE, true)
    const w = block([SHOUT, WEREWOLF, asked(FERAL_RAGE, false)])
    expect(w.get('legend').text()).toBe('Compétences actives')
    expect(lines(w)).toEqual([
      "[ ] Shout · niv. 13 (jeu d'armes II)",
      '[ ] Werewolf · niv. 7',
      '[x] Feral Rage · niv. 7 Demande Werewolf actif',
    ])
    expect(block([SHOUT], { mercenary: true }).get('legend').text()).toBe('Compétences actives du personnage')
  })
})
